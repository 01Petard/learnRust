fn level(score: u8) -> &'static str {
    match score {
        90..=100 => "优秀",
        60..=89 => "合格",
        0..=59 => "待提高",
        _ => "无效",
    }
}
fn main() {
    let scores = [59, 60, 95, 101];
    for score in scores {
        println!("{score}: {}", level(score));
    }

    let mut counter = 0;
    let n = loop {
        counter += 1;
        if counter == 3 {
            break counter;
        }
    };
    assert_eq!(n, 3);
}
