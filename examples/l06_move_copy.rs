fn main() {
    let a = String::from("payload");
    let b = a;
    // println!("{a}"); // 故意失败：复制到临时文件后观察 E0382。
    let x = 7;
    let y = x;
    assert_eq!(x, y);
    let c = b.clone();
    println!("{b} {c}");
}
