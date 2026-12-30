use std::{fmt, num::ParseIntError};
#[derive(Debug)]
enum PortError {
    Parse(ParseIntError),
    Zero,
}
impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(e) => write!(f, "invalid port: {e}"),
            Self::Zero => write!(f, "port cannot be zero"),
        }
    }
}
impl std::error::Error for PortError {}
impl From<ParseIntError> for PortError {
    fn from(e: ParseIntError) -> Self {
        Self::Parse(e)
    }
}
fn parse(s: &str) -> Result<u16, PortError> {
    let port = s.parse()?;
    if port == 0 {
        return Err(PortError::Zero);
    }
    Ok(port)
}
fn main() {
    assert_eq!(parse("8080").unwrap(), 8080);
    assert!(parse("0").is_err());
    assert!(parse("x").is_err());
}
