fn main() {
    let url = url::Url::parse("http://0.0.0.0").unwrap();
    println!("0.0.0.0 host: {:?}", url.host());
    let url2 = url::Url::parse("http://[::ffff:127.0.0.1]").unwrap();
    println!("::ffff:127.0.0.1 host: {:?}", url2.host());
}
