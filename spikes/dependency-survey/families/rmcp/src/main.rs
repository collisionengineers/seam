use rmcp::handler::{client::ClientHandler, server::ServerHandler};
use rmcp::model::{ClientInfo, ServerInfo};
use rmcp::ServiceExt;

struct Server;
impl ServerHandler for Server {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::default()
    }
}
struct Client;
impl ClientHandler for Client {
    fn get_info(&self) -> ClientInfo {
        ClientInfo::default()
    }
}

fn main() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        // an MCP server and client over an in-memory byte stream
        let (a, b) = tokio::io::duplex(64);
        let server = Server.serve(a).await.unwrap();
        let client = Client.serve(b).await.unwrap();
        let _ = (server, client);
    });
}
