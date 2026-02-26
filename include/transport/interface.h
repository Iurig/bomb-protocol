#pragma once
#include <cstdint>
#include <functional>

using MacAddress = std::array<uint8_t, 6>;

class ITransport {
public:
    virtual ~ITransport() = default;
    
    virtual bool init() = 0;
    virtual bool send(MacAddress mac, const uint8_t* data, size_t len) = 0;
    virtual bool broadcast(const uint8_t* data, size_t len) = 0;
    virtual bool add_peer(MacAddress mac) = 0;
    virtual void on_receive(std::function<void(MacAddress mac, const uint8_t* data, size_t len)> callback) = 0;
};