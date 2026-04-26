use std::net::{Ipv4Addr, Ipv6Addr};

fn main() {
    let ipv4 = Ipv4Addr::new(0, 0, 0, 0);
    println!("0.0.0.0 is_loopback: {}, is_private: {}, is_link_local: {}, is_broadcast: {}, is_documentation: {}",
             ipv4.is_loopback(), ipv4.is_private(), ipv4.is_link_local(), ipv4.is_broadcast(), ipv4.is_documentation());

    let ipv4_local = Ipv4Addr::new(127, 0, 0, 1);
    println!("127.0.0.1 is_loopback: {}, is_private: {}, is_link_local: {}, is_broadcast: {}, is_documentation: {}",
             ipv4_local.is_loopback(), ipv4_local.is_private(), ipv4_local.is_link_local(), ipv4_local.is_broadcast(), ipv4_local.is_documentation());

    let ipv6_mapped = Ipv6Addr::new(0, 0, 0, 0, 0, 0xffff, 0x7f00, 1);
    println!("::ffff:127.0.0.1 is_loopback: {}, is_unicast_link_local: {}",
             ipv6_mapped.is_loopback(), ipv6_mapped.is_unicast_link_local());
}
