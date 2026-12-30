use serde::{Deserialize, Serialize};
#[derive(Deserialize, Serialize, Debug)]
struct ModelReq {
    name: String,
    #[serde(default)]
    enabled: bool,
}
fn main() -> serde_json::Result<()> {
    let model: ModelReq = serde_json::from_str(r#"{"name":"model-a"}"#)?;
    assert!(!model.enabled);
    assert!(serde_json::from_str::<ModelReq>("{}").is_err());
    println!("{}", serde_json::to_string(&model)?);
    Ok(())
}
