fn main() {
    let port = "8080";
    let port: u16 = port.parse().expect("固定示例端口合法");
    let mut count = 0_u32;
    count += 1;
    assert_eq!(count.checked_add(u32::MAX), None);
    assert!(u16::try_from(65536_u32).is_err());
    println!("port={port}, count={count}");
}
