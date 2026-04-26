## 2024-04-25 - Prevent SSRF via IPv4-mapped IPv6 and Unspecified Addresses
**Vulnerability:** The HTTP client's SSRF protection missed IPv4-mapped IPv6 addresses (e.g. `::ffff:127.0.0.1`) and unspecified addresses (`0.0.0.0`, `::`).
**Learning:** Rust's `Url::parse` and `Ipv6Addr::is_loopback` do not treat IPv4-mapped loopback addresses as loopback. `0.0.0.0` is also routed to `localhost` on some platforms like Linux.
**Prevention:** Always check `.to_ipv4()` or `.to_ipv4_mapped()` when validating IPv6 addresses against SSRF protections. Also remember to check for `.is_unspecified()`.
