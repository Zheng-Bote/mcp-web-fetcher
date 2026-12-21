# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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