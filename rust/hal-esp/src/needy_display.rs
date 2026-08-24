//! Port of `utils/needy_display.{h,cpp}`.
//!
//! A two-digit seven-segment display behind a shift register, multiplexed one
//! digit per `update()`. Bit-banged, so this is a direct transcription -- only
//! the `digitalWrite` calls change.

use esp_hal::gpio::{Level, Output};

const DIGIT_TO_SEGMENTS: [u8; 10] = [
    0b0011_1111, // 0  ABCDEF
    0b0000_0110, // 1  BC
    0b0101_1011, // 2  ABDEG
    0b0100_1111, // 3  ABCDG
    0b0110_0110, // 4  BCFG
    0b0110_1101, // 5  ACDFG
    0b0111_1101, // 6  ACDEFG
    0b0000_0111, // 7  ABC
    0b0111_1111, // 8  ABCDEFG
    0b0110_1111, // 9  ABCDFG
];

const EMPTY: u8 = 0b0000_0000;

pub struct NeedyDisplayPins<'d> {
    pub serial: Output<'d>,
    pub clock: Output<'d>,
    pub latch: Output<'d>,
    pub digit_1: Output<'d>,
    pub digit_2: Output<'d>,
}

pub struct NeedyDisplay<'d> {
    pins: NeedyDisplayPins<'d>,
    number: u64,
    show_digit_1: bool,
    is_off: bool,
}

impl<'d> NeedyDisplay<'d> {
    pub fn new(pins: NeedyDisplayPins<'d>) -> Self {
        Self { pins, number: 0, show_digit_1: true, is_off: true }
    }

    pub fn set(&mut self, number: u64) {
        self.is_off = false;
        self.number = number;
    }

    pub fn off(&mut self) {
        self.is_off = true;
    }

    fn refresh_display(&mut self) {
        let ones = (self.number % 10) as usize;
        let tenths = ((self.number / 10) % 10) as usize;
        let mut segments =
            if self.show_digit_1 { DIGIT_TO_SEGMENTS[tenths] } else { DIGIT_TO_SEGMENTS[ones] };
        if self.is_off {
            segments = EMPTY;
        }

        // Blank both digits before shifting, so the previous digit does not
        // ghost onto the new segment pattern.
        self.pins.digit_1.set_level(Level::Low);
        self.pins.digit_2.set_level(Level::Low);

        self.pins.latch.set_level(Level::Low);
        for i in (0..8).rev() {
            self.pins.clock.set_level(Level::Low);
            let bit = (segments >> i) & 1 == 1;
            self.pins.serial.set_level(if bit { Level::High } else { Level::Low });
            self.pins.clock.set_level(Level::High);
        }
        self.pins.latch.set_level(Level::High);

        if self.show_digit_1 {
            self.pins.digit_1.set_level(Level::High);
        } else {
            self.pins.digit_2.set_level(Level::High);
        }

        self.show_digit_1 = !self.show_digit_1;
    }

    pub fn update(&mut self) {
        self.refresh_display();
    }
}
