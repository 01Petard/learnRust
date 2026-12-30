trait Scorer {
    fn score(&self, n: u32) -> u32;
}
struct Double;
impl Scorer for Double {
    fn score(&self, n: u32) -> u32 {
        n.saturating_mul(2)
    }
}
fn static_score(s: &impl Scorer) -> u32 {
    s.score(3)
}
fn dynamic_score(s: &dyn Scorer) -> u32 {
    s.score(3)
}
fn main() {
    assert_eq!(static_score(&Double), dynamic_score(&Double));
}
