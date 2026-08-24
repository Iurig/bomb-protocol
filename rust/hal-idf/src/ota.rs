//! Port of `ota/esp_async_web_server_ota.{h,cpp}`.
//!
//! Entered by power-cycling the module three times: each boot bumps a counter
//! in NVS, and a timer clears it once the module has been up long enough to
//! count as a real boot rather than a cycle.
//!
//! This is the piece that does not fit on bare metal. Here it is NVS, a Wi-Fi
//! driver, an HTTP server and an OTA partition writer -- four things ESP-IDF
//! provides; on `esp-hal` all four would have to be built from a TCP stack up.

use anyhow::Result;
use esp_idf_hal::modem::Modem;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::http::server::{Configuration as HttpConfig, EspHttpServer};
use esp_idf_svc::io::{Read, Write};
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs, NvsDefault};
use esp_idf_svc::ota::EspOta;
use esp_idf_svc::wifi::{
    AccessPointConfiguration, ClientConfiguration, Configuration as WifiConfig, EspWifi,
};
use esp_idf_svc::http::Method;
use protocol_rs::clock::Clock;
use protocol_rs::timer::Timer;
use std::sync::{Arc, Mutex};

const POWER_CYCLE_COUNT_KEY: &str = "cycle_count";
const POWER_CYCLE_THRESHOLD_MS: u64 = 3000;
const NUMBER_OF_POWER_CYCLES_FOR_OTA: u32 = 3;
const WIFI_WAIT_MS: u64 = 10_000;

pub struct Ota {
    nvs: EspNvs<NvsDefault>,
    partition: EspDefaultNvsPartition,
    power_cycle_timeout_timer: Timer,
    could_be_power_cycle: bool,
    running: bool,
    // Held so the server, Wi-Fi driver and mDNS responder stay alive.
    _server: Option<EspHttpServer<'static>>,
    _wifi: Option<Box<EspWifi<'static>>>,
}

impl Ota {
    pub fn new(clock: &impl Clock) -> Result<Self> {
        let partition = EspDefaultNvsPartition::take()?;
        let nvs = EspNvs::new(partition.clone(), "ota", true)?;
        let mut timer = Timer::new();
        timer.start(clock, POWER_CYCLE_THRESHOLD_MS, false);
        Ok(Self {
            nvs,
            partition,
            power_cycle_timeout_timer: timer,
            could_be_power_cycle: true,
            running: false,
            _server: None,
            _wifi: None,
        })
    }

    fn reset_power_cycle_count(&mut self) {
        let _ = self.nvs.set_u32(POWER_CYCLE_COUNT_KEY, 0);
    }

    /// Bumps the boot counter and reports whether this boot should enter OTA.
    pub fn should_start(&mut self) -> bool {
        let count = self.nvs.get_u32(POWER_CYCLE_COUNT_KEY).ok().flatten().unwrap_or(0) + 1;
        if count >= NUMBER_OF_POWER_CYCLES_FOR_OTA {
            return true;
        }
        let _ = self.nvs.set_u32(POWER_CYCLE_COUNT_KEY, count);
        false
    }

    /// Once the module has been up past the threshold, this boot was not a
    /// power cycle, so clear the counter.
    pub fn update(&mut self, clock: &impl Clock) {
        if !self.could_be_power_cycle {
            return;
        }
        if self.power_cycle_timeout_timer.check(clock) {
            self.reset_power_cycle_count();
            self.could_be_power_cycle = false;
        }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Brings up Wi-Fi (station if credentials are stored, otherwise a captive
    /// access point) and serves the upload page.
    pub fn start(
        &mut self,
        modem: Modem,
        sysloop: EspSystemEventLoop,
        version: &str,
        name: &str,
    ) -> Result<()> {
        self.running = true;

        let mut wifi = Box::new(EspWifi::new(modem, sysloop, Some(self.partition.clone()))?);

        let wifi_nvs = EspNvs::new(self.partition.clone(), "wifi", true)?;
        let mut ssid_buf = [0u8; 64];
        let mut pass_buf = [0u8; 64];
        let ssid = wifi_nvs.get_str("ssid", &mut ssid_buf).ok().flatten().unwrap_or("");
        let password = wifi_nvs.get_str("password", &mut pass_buf).ok().flatten().unwrap_or("");

        let mut connected = false;
        if !ssid.is_empty() {
            wifi.set_configuration(&WifiConfig::Client(ClientConfiguration {
                ssid: ssid.try_into().unwrap_or_default(),
                password: password.try_into().unwrap_or_default(),
                ..Default::default()
            }))?;
            wifi.start()?;
            let _ = wifi.connect();
            let deadline = std::time::Instant::now()
                + std::time::Duration::from_millis(WIFI_WAIT_MS);
            while std::time::Instant::now() < deadline {
                if wifi.is_connected().unwrap_or(false) {
                    connected = true;
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        }

        let mac = wifi.sta_netif().get_mac().map(format_mac).unwrap_or_default();

        if !connected {
            // Same fallback as the C++: an open AP named after the module and
            // the tail of its MAC, so several modules do not collide.
            let tail: String = mac.chars().filter(|c| *c != ':').rev().take(4).collect();
            let ap_ssid = format!("KTANE OTA {} {}", name, tail);
            wifi.set_configuration(&WifiConfig::AccessPoint(AccessPointConfiguration {
                ssid: ap_ssid.as_str().try_into().unwrap_or_default(),
                ..Default::default()
            }))?;
            wifi.start()?;
        }

        let page = Arc::new(render_page(version, name, &mac));
        let mut server = EspHttpServer::new(&HttpConfig::default())?;

        let index = page.clone();
        server.fn_handler::<anyhow::Error, _>("/", Method::Get, move |req| {
            req.into_ok_response()?.write_all(index.as_bytes())?;
            Ok(())
        })?;

        let creds = Arc::new(Mutex::new(EspNvs::new(self.partition.clone(), "wifi", true)?));
        server.fn_handler::<anyhow::Error, _>("/set-wifi", Method::Post, move |mut req| {
            let mut body = Vec::new();
            let mut buf = [0u8; 256];
            while let Ok(n) = req.read(&mut buf) {
                if n == 0 {
                    break;
                }
                body.extend_from_slice(&buf[..n]);
            }
            let body = String::from_utf8_lossy(&body).into_owned();
            let mut nvs = creds.lock().unwrap();
            for (key, value) in parse_form(&body) {
                if key == "ssid" || key == "password" {
                    let _ = nvs.set_str(&key, &value);
                }
            }
            req.into_ok_response()?.write_all(b"OK")?;
            esp_idf_hal::reset::restart();
        })?;

        server.fn_handler::<anyhow::Error, _>("/update", Method::Post, move |mut req| {
            let result = write_firmware(&mut req);
            let message: &[u8] = if result.is_ok() { b"OK" } else { b"FAIL" };
            req.into_ok_response()?.write_all(message)?;
            esp_idf_hal::reset::restart();
        })?;

        self._server = Some(server);
        self._wifi = Some(wifi);
        Ok(())
    }
}

/// Streams the uploaded image into the inactive OTA partition.
///
/// The browser posts `multipart/form-data`, so the part header has to be
/// skipped and the trailing boundary held back. A fixed tail buffer does that:
/// bytes are only committed once enough have arrived that they cannot be part
/// of the closing boundary.
fn write_firmware<R: Read>(req: &mut R) -> Result<()> {
    const TAIL: usize = 128; // longer than any multipart boundary line

    let mut ota = EspOta::new()?;
    let mut update = ota.initiate_update()?;

    let mut buf = [0u8; 1024];
    let mut pending: Vec<u8> = Vec::new();
    let mut header_done = false;

    loop {
        let n = req.read(&mut buf).unwrap_or(0);
        if n == 0 {
            break;
        }
        pending.extend_from_slice(&buf[..n]);

        if !header_done {
            if let Some(pos) = find(&pending, b"\r\n\r\n") {
                pending.drain(..pos + 4);
                header_done = true;
            } else {
                continue;
            }
        }

        if pending.len() > TAIL {
            let commit = pending.len() - TAIL;
            update.write(&pending[..commit])?;
            pending.drain(..commit);
        }
    }

    // Whatever is left is the closing boundary, minus any real trailing bytes
    // before the final CRLF.
    if let Some(pos) = rfind(&pending, b"\r\n--") {
        pending.truncate(pos);
    }
    if !pending.is_empty() {
        update.write(&pending)?;
    }

    update.complete()?;
    Ok(())
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn rfind(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).rposition(|w| w == needle)
}

fn format_mac(mac: [u8; 6]) -> String {
    mac.iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(":")
}

fn parse_form(body: &str) -> Vec<(String, String)> {
    body.split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(k, v)| (url_decode(k), url_decode(v)))
        .collect()
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(b) => {
                        out.push(b);
                        i += 3;
                    }
                    Err(_) => {
                        out.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The upload page, kept visually identical to the C++ so the flow is the same.
fn render_page(version: &str, name: &str, mac: &str) -> String {
    format!(
        r#"<!DOCTYPE html><html lang="en"><head><meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>KTANE OTA</title><style>
body {{ background-color: #555; color: #ccc; font-family: sans-serif; text-align: center; padding: 20px; }}
h1 {{ font-size: 2em; text-transform: uppercase; letter-spacing: 3px; text-shadow: 2px 2px 4px rgba(0,0,0,0.7); }}
p {{ font-size: 1.2em; margin: 10px 0; }}
form {{ display: inline-block; padding: 15px; border-radius: 8px; box-shadow: 0 0 10px rgba(0,0,0,0.5);
       border: 2px solid #b22222; margin-bottom: 20px; }}
.file-label, .input-label {{ display: block; font-weight: bold; margin: 10px 0 5px; color: #fff; }}
.file-label {{ background-color: #b22222; color: white; padding: 8px 12px; font-size: 1em; border-radius: 5px;
              cursor: pointer; border: 2px solid #8b1a1a; display: inline-block; }}
.file-label:hover {{ background-color: #d32f2f; }}
input[type="file"] {{ display: none; }}
input[type="text"], input[type="password"] {{ width: 90%; padding: 8px; border: 2px solid #b22222;
  border-radius: 5px; font-size: 1em; background-color: #444; color: white; }}
#file-name {{ margin-top: 8px; font-size: 1em; color: #fff; }}
button {{ background-color: #b22222; color: white; font-size: 1.2em; font-weight: bold; border: 2px solid #8b1a1a;
         padding: 8px 16px; border-radius: 5px; cursor: pointer; margin-top: 10px; }}
button:hover {{ background-color: #d32f2f; }}
.forms {{ max-width: 500px; margin: auto; display: flex; flex-direction: column; justify-content: center; gap: 20px; }}
</style></head><body>
<h1>KTANE OTA</h1><p>{name} ({version})</p><p>{mac}</p>
<div class="forms">
<form method="POST" action="/update" enctype="multipart/form-data">
<label for="firmware" class="file-label">Choose File</label>
<input type="file" id="firmware" name="firmware"><p id="file-name">No file chosen</p>
<button>Upload</button></form>
<form method="POST" action="/set-wifi">
<label class="input-label" for="ssid">Wi-Fi SSID</label><input type="text" id="ssid" name="ssid">
<label class="input-label" for="password">Wi-Fi Password</label>
<input type="password" id="password" name="password">
<button type="submit">Save Wi-Fi Settings</button></form>
</div>
<script>document.getElementById("firmware").addEventListener("change", function() {{
  document.getElementById("file-name").textContent = this.files[0] ? this.files[0].name : "No file chosen";
}});</script></body></html>"#
    )
}
