mod model {
    pub(crate) struct Model {
        name: String,
    }
    impl Model {
        pub(crate) fn new(name: &str) -> Self {
            Self { name: name.into() }
        }
        pub(crate) fn name(&self) -> &str {
            &self.name
        }
    }
}
fn main() {
    let model = model::Model::new("rerank");
    println!("{}", model.name());
}
