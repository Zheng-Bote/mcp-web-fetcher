use chromiumoxide::browser::{Browser, BrowserConfig};
use dom_smoothie::Readability;
use futures::StreamExt;
use rmcp::{
    ErrorData, ServerHandler, ServiceExt,
    handler::server::{tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;
use std::time::Duration;

#[derive(Deserialize, JsonSchema)]
struct FetchArgs {
    /// Vollstaendige URL der Webseite (inkl. https://)
    url: String,
}

#[derive(Clone)]
struct WebFetcherServer {
    #[allow(dead_code)]
    tool_router: ToolRouter<Self>,
}

async fn fetch_markdown(url: &str) -> Result<String, String> {
    let config = BrowserConfig::builder()
        .arg("--no-sandbox")
        .arg("--disable-gpu")
        .arg("--disable-dev-shm-usage")
        .build()
        .map_err(|e| e.to_string())?;

    let (mut browser, mut handler) = Browser::launch(config)
        .await
        .map_err(|e| e.to_string())?;

    // Handler darf bei einzelnen CDP-Warnungen NICHT abbrechen (verhindert "oneshot canceled")
    let handle = tokio::spawn(async move {
        while let Some(_event) = handler.next().await {}
    });

    // Erst leeren Tab oeffnen, dann navigieren
    let page = browser
        .new_page("about:blank")
        .await
        .map_err(|e| e.to_string())?;

    page.goto(url).await.map_err(|e| e.to_string())?;

    // Warten, bis JavaScript-Inhalte gerendert sind
    tokio::time::sleep(Duration::from_millis(2000)).await;

    let html = page.content().await.map_err(|e| e.to_string())?;

    browser.close().await.ok();
    handle.abort();

    // Readability (dom_smoothie) filtert Navigation, Footer & Werbung heraus
    let cleaned_html = match Readability::new(html.as_str(), Some(url), None) {
        Ok(mut readability) => match readability.parse() {
            Ok(article) => format!("<h1>{}</h1>\n{}", article.title, article.content),
            Err(_) => html, // Fallback auf gesamtes HTML, falls kein Artikel erkannt wurde
        },
        Err(_) => html,
    };

    Ok(htmd::convert(&cleaned_html).unwrap_or(cleaned_html))
}

#[tool_router]
impl WebFetcherServer {
    fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "Laedt eine Webseite mit JavaScript und gibt den bereinigten Hauptinhalt als Markdown zurueck")]
    async fn fetch_page_markdown(
        &self,
        Parameters(args): Parameters<FetchArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        match fetch_markdown(&args.url).await {
            Ok(markdown) => Ok(CallToolResult::success(vec![ContentBlock::text(markdown)])),
            Err(e) => Err(ErrorData::internal_error(e, None)),
        }
    }
}

#[tool_handler]
impl ServerHandler for WebFetcherServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "mcp-web-fetcher",
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions("Web-to-Markdown MCP Server")
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    // CLI-Modus: URL wurde als Argument uebergeben
    if args.len() > 1 {
        match fetch_markdown(&args[1]).await {
            Ok(md) => println!("{}", md),
            Err(e) => {
                eprintln!("Fehler: {}", e);
                std::process::exit(1);
            }
        }
        return Ok(());
    }

    // MCP-Modus: Startet den Server ueber stdio
    let service = WebFetcherServer::new()
        .serve(rmcp::transport::stdio())
        .await?;
    service.waiting().await?;
    Ok(())
}

