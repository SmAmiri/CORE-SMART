use std::time::Duration;

fn main() {
    let server = coresmart_mcp::Server::start().expect("bind the loopback MCP server");
    eprintln!("MCP SSE endpoint: http://{}/sse", server.addr());
    loop {
        std::thread::sleep(Duration::from_secs(3600));
    }
}
