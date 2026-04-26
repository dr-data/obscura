use std::net::Ipv4Addr;
fn main() {
    let ipv4 = Ipv4Addr::new(0, 0, 0, 0);
    println!("0.0.0.0 is_unspecified: {}", ipv4.is_unspecified());
}
