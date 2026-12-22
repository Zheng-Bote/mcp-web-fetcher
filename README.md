# mcp-web-fetcher

A small Rust MCP server (with a built-in CLI mode) that fetches web pages, renders
JavaScript with headless Chromium, extracts the main article content, and returns it
as clean Markdown.

## Features

- **Full JavaScript rendering** via headless Chromium ([chromiumoxide](https://github.com/mattschneidman/chromiumoxide))
- **Main-content extraction** with Readability ([dom_smoothie](https://github.com/gndelia/dom_smoothie)) — navigation, footers, and ads are filtered out
- **Markdown conversion** with [htmd](https://crates.io/crates/htmd)
- **Dual mode**: standalone CLI or MCP server over stdio (`rmcp` `3.16.0`, supporting protocol versions `2024-11-05` through `2026-07-28`, including `server/discover`)
- **Single MCP tool**: `fetch_page_markdown`

## Architecture

![Architecture](docs/diagrams/architecture.svg)

## Prerequisites

- Rust toolchain (stable, >= 1.88 required by `rmcp` 3.16.0, crate edition 2021)
- A Chromium/Chrome installation on the machine (used by Chromiumoxide for headless rendering)

## Build

```bash
cargo build --release
```

The binary is written to `./target/release/mcp-web-fetcher`.

## Usage

### CLI mode

Pass a URL as the first argument; the cleaned Markdown is printed to stdout:

```bash
./target/release/mcp-web-fetcher https://www.example.com/article
```

Errors are written to stderr and the process exits with code `1`.

### MCP server mode

Run the binary **without arguments** to start the MCP server over stdio. Built on the
official [`rmcp`](https://github.com/modelcontextprotocol/rust-sdk) `3.16.0` SDK, it
supports MCP protocol versions `2024-11-05`, `2025-03-26`, `2025-06-18`, `2025-11-25`,
and `2026-07-28` (including `server/discover`).

#### OpenCode configuration

Add the server to your OpenCode config (`~/.config/opencode/opencode.json`):

```json
{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "web-fetcher": {
      "type": "local",
      "command": ["/absolute/path/to/target/release/mcp-web-fetcher"],
      "enabled": true
    }
  }
}
```

#### Tool reference

| Tool | Parameter | Description |
| --- | --- | --- |
| `fetch_page_markdown` | `url` (string, required) — full URL including `https://` | Loads the page with JavaScript enabled and returns the cleaned main content as Markdown. |

## How it works

1. Launches a headless Chromium instance (sandbox disabled for container-friendly operation).
2. Opens a new tab and navigates to the given URL.
3. Waits 2 seconds so JavaScript-rendered content is available.
4. Runs Readability to extract the article (title + main content); falls back to the
   full HTML if no article can be detected.
5. Converts the cleaned HTML to Markdown and returns it (CLI: stdout, MCP: tool result).

## Changelog

Notable changes are documented in [CHANGELOG.md](CHANGELOG.md).

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) for the full license text.