use std::net::Ipv6Addr;
fn main() {
    let ipv6_mapped: Ipv6Addr = "::ffff:127.0.0.1".parse().unwrap();
    println!("ip: {}", ipv6_mapped);
    println!("is_loopback: {}", ipv6_mapped.is_loopback());
    println!("to_ipv4: {:?}", ipv6_mapped.to_ipv4_mapped());

    let ipv6_0 = Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 0);
    println!(":: is_loopback: {}, to_ipv4: {:?}", ipv6_0.is_loopback(), ipv6_0.to_ipv4());
}
