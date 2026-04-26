fn main() {
    let url = url::Url::parse("http://0.0.0.0").unwrap();
    if let url::Host::Ipv4(ip) = url.host().unwrap() {
        println!("0.0.0.0 is_loopback: {}, is_unspecified: {}", ip.is_loopback(), ip.is_unspecified());
    }
}
