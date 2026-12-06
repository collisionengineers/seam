use schemars::JsonSchema;
use serde::Deserialize;
#[derive(JsonSchema, Deserialize)]
struct C {
    name: String,
    n: u32,
}
fn main() {
    let s = schemars::schema_for!(C);
    println!("{}", serde_json::to_string(&s).unwrap().len());
}
