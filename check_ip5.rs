fn main() {
    let url = url::Url::parse("http://[::ffff:127.0.0.1]").unwrap();
    if let url::Host::Ipv6(ip) = url.host().unwrap() {
        println!("::ffff:127.0.0.1 is_loopback: {}, is_unspecified: {}", ip.is_loopback(), ip.is_unspecified());
    }
}
