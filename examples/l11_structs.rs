#[derive(Debug)]
struct Model {
    name: String,
    enabled: bool,
}
impl Model {
    fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            enabled: true,
        }
    }
    fn disable(&mut self) {
        self.enabled = false;
    }
    fn name(&self) -> &str {
        &self.name
    }
}
fn main() {
    let mut model = Model::new("embedding");
    model.disable();
    assert!(!model.enabled);
    println!("{}", model.name());
}
