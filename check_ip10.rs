use std::net::Ipv6Addr;
fn main() {
    let ipv6_mapped: Ipv6Addr = "::ffff:127.0.0.1".parse().unwrap();
    if let Some(ipv4) = ipv6_mapped.to_ipv4() {
        println!("is ipv4 loopback: {}", ipv4.is_loopback());
        println!("is ipv4 private: {}", ipv4.is_private());
        println!("is ipv4 link_local: {}", ipv4.is_link_local());
        println!("is ipv4 broadcast: {}", ipv4.is_broadcast());
        println!("is ipv4 documentation: {}", ipv4.is_documentation());
        println!("is ipv4 unspecified: {}", ipv4.is_unspecified());
    }
}
