use std::io::{self, BufRead, Cursor};
fn nonempty(reader: impl BufRead) -> io::Result<usize> {
    let mut count = 0;
    for line in reader.lines() {
        if !line?.trim().is_empty() {
            count += 1;
        }
    }
    Ok(count)
}
fn main() -> io::Result<()> {
    assert_eq!(
        nonempty(Cursor::new(
            "a

b
"
        ))?,
        2
    );
    Ok(())
}
