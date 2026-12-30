use serde_json::json;
fn main() {
    let request = json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"gateway_stats","arguments":{}}});
    let wire = serde_json::to_string(&request).unwrap();
    assert!(!wire.contains('\n'));
    println!("{wire}");
}
