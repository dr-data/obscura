use std::net::Ipv6Addr;
fn main() {
    let ipv6_mapped: Ipv6Addr = "::ffff:127.0.0.1".parse().unwrap();
    if let Some(ipv4) = ipv6_mapped.to_ipv4_mapped() {
        println!("is mapped ipv4 loopback: {}", ipv4.is_loopback());
        println!("is mapped ipv4 private: {}", ipv4.is_private());
        println!("is mapped ipv4 link_local: {}", ipv4.is_link_local());
        println!("is mapped ipv4 broadcast: {}", ipv4.is_broadcast());
        println!("is mapped ipv4 documentation: {}", ipv4.is_documentation());
        println!("is mapped ipv4 unspecified: {}", ipv4.is_unspecified());
    }
}
