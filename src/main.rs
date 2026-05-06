mod dns_mcp;

use dns_mcp::DnsService;
use rmcp::{ServiceExt, transport::stdio};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    DnsService.serve(stdio()).await?.waiting().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use rmcp::{
        ClientHandler, ServiceExt,
        model::{CallToolRequestParams, ClientInfo},
    };
    use super::dns_mcp::DnsService;

    #[derive(Debug, Clone, Default)]
    struct TestClient;

    impl ClientHandler for TestClient {
        fn get_info(&self) -> ClientInfo {
            ClientInfo::default()
        }
    }

    #[tokio::test]
    async fn test_dns_lookup_google() -> anyhow::Result<()> {
        let (server_transport, client_transport) = tokio::io::duplex(4096);

        let server = tokio::spawn(async move {
            DnsService.serve(server_transport).await?.waiting().await?;
            anyhow::Ok(())
        });

        let client = TestClient.serve(client_transport).await?;

        let result = client
            .call_tool(
                CallToolRequestParams::new("dns_lookup")
                    .with_arguments(serde_json::json!({ "domain": "google.com" })
                        .as_object()
                        .unwrap()
                        .clone()),
            )
            .await?;

        assert!(!result.is_error.unwrap_or(false), "expected no error");

        let text = result.content
            .first()
            .and_then(|c| c.raw.as_text())
            .map(|t| t.text.as_str())
            .expect("expected text content");

        assert!(!text.is_empty(), "expected non-empty response");
        assert!(text.contains("A :"), "expected A record in response");
        assert!(text.contains("NS :"), "expected NS record in response");

        client.cancel().await?;
        server.await??;
        Ok(())
    }
}
