# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Upgraded `rmcp` from `0.1.5` (legacy `4t145/rmcp` fork) to `3.16.0` (official
  `modelcontextprotocol/rust-sdk`) and `schemars` from `0.8` to `1` (`1.2.3`).
- Migrated `src/main.rs` to the `rmcp` 3.x server API (`ToolRouter`, `Parameters`,
  `#[tool_router]`, `#[tool_handler]`, `ContentBlock`, `ErrorData`, and `ServerConfig`).
- `serverInfo` now reports `mcp-web-fetcher` with `CARGO_PKG_VERSION` instead of `rmcp`
  `0.1.5`, and tool input schemas use JSON Schema draft `2020-12`.

### Fixed

- Fixed MCP initialization `UnexpectedEof` failures in modern clients (e.g. Antigravity
  `agy`) by supporting protocol versions `2024-11-05` through `2026-07-28` (including
  `server/discover`) and returning explicit JSON-RPC `-32602` errors instead of silently
  dropping malformed requests.

### Added

- Initial implementation of `mcp-web-fetcher`: a Rust MCP server with a built-in CLI mode
  that fetches web pages, renders JavaScript with headless Chromium, and returns the main
  content as clean Markdown.
- CLI mode: pass a URL as the first argument; the cleaned Markdown is printed to stdout
  (errors go to stderr, exit code `1`).
- MCP server mode over stdio (run the binary without arguments) with the single tool
  `fetch_page_markdown` (`url` parameter).
- Content pipeline: chromiumoxide (headless Chromium) → 2-second wait for JavaScript
  rendering → Readability main-content extraction (dom_smoothie) with full-HTML fallback →
  htmd Markdown conversion.
- Architecture diagram for the main README (`docs/diagrams/architecture.svg`).
- Apache-2.0 license.