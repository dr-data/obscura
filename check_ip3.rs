use std::net::{Ipv4Addr, Ipv6Addr};

fn main() {
    let ipv4 = Ipv4Addr::new(0, 0, 0, 0);
    println!("0.0.0.0 is_unspecified: {}", ipv4.is_unspecified());

    let ipv6 = Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 0);
    println!(":: is_unspecified: {}", ipv6.is_unspecified());
}
