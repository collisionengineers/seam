fn main() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let c = reqwest::Client::new();
        let _ = c.get("http://127.0.0.1:9/").send().await;
    });
}
