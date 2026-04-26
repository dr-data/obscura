fn main() {
    let ip: std::net::Ipv6Addr = "::ffff:127.0.0.1".parse().unwrap();
    if let Some(ipv4) = ip.to_ipv4_mapped() {
        println!("mapped ipv4 is_loopback: {}", ipv4.is_loopback());
    } else if let Some(ipv4) = ip.to_ipv4() {
        println!("to_ipv4 is_loopback: {}", ipv4.is_loopback());
    }
}
