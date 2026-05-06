use rmcp::{
    ServerHandler, tool, tool_handler, tool_router,
    handler::server::wrapper::Parameters,
};
use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct DnsService;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DnsLookupRequest {
    #[schemars(description = "The domain name to lookup")]
    pub domain: String,
}

#[tool_router]
impl DnsService {
    #[tool(description = "Perform a DNS lookup for the given domain name")]
    async fn dns_lookup(
        &self,
        Parameters(req): Parameters<DnsLookupRequest>,
    ) -> Result<rmcp::model::CallToolResult, rmcp::ErrorData> {
        let url = format!("https://api.hackertarget.com/dnslookup/?q={}", req.domain);
        let response = reqwest::get(&url)
            .await
            .map_err(|e| rmcp::ErrorData::internal_error(e.to_string(), None))?
            .text()
            .await
            .map_err(|e| rmcp::ErrorData::internal_error(e.to_string(), None))?;

        Ok(rmcp::model::CallToolResult::success(vec![
            rmcp::model::Content::text(response),
        ]))
    }
}

#[tool_handler(instructions = "DNS lookup MCP server")]
impl ServerHandler for DnsService {}
