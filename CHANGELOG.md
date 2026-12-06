# Changelog

All notable changes to this project will be documented in this file.

## [3.1.0] - 2026-12-06

### Added

- **Provider choice** — `--provider` and `--model` flags, and `RALPH_PROVIDER` and `RALPH_MODEL`, select the provider and model for all three agents. Without them Ralph uses the provider whose API key is set (Anthropic, OpenAI, Gemini, DeepSeek, Groq, OpenRouter, in that order), else `anthropic`.
- **Default models per provider** — a planning and an implementation model for `anthropic`, `openai`, `gemini`, `deepseek`, `groq`, `ollama` and `openrouter` (`default_models`, `AgentModelConfig::for_provider`).

### Changed

- **No Google default** — the built-in default moves from Gemini to `anthropic` with `claude-sonnet-5-5`.
- **Gemini models** — defaults are `gemini-4-carbon` and `gemini-4-hydrogen`; the deprecated `gemini-3.1-pro-preview` and `gemini-3.7-flash` are gone. Temperature is not sent to Gemini, whose current models reject it.
- **Per-agent provider** — an agent moved to another provider without a model takes that provider's default model.

## [3.0.0] - 2026-12-06

### Upgraded to ADK-Rust 3.0

### Changed

- **Dependency** — `adk-rust` 3.0.0 from crates.io replaces the local 2.0.0 path dependency. The `fireworks`, `together`, `mistral`, `perplexity`, `cerebras` and `sambanova` crate features no longer exist; those providers still work through the OpenAI-compatible presets.
- **Runners** — every agent builds its runner with `Runner::builder()`.
- **Intra-compaction** — the loop agent's threshold follows the configured model's context window instead of a fixed 50,000 tokens.
- **Anthropic thinking** — `RALPH_*_THINKING=true` selects adaptive thinking; current Claude models reject a thinking token budget.
- **Temperature** — not sent to Anthropic or OpenAI, whose current models reject sampling parameters (`ModelConfig::sends_temperature`).
- **Default models** — Architect `gemini-3.1-pro-preview`, loop `gemini-3.7-flash`; the retired `gemini-3-pro-preview` and `gemini-2.5-flash` defaults are gone.

### Fixed

- **Streamed answers** — the PRD and Architect agents read the complete event instead of appending it to the streamed chunks, which made the JSON unparseable on streaming providers. The chat REPL no longer prints a streamed answer twice.
- **Tests** — the two pipeline tests that call a model provider are `#[ignore]`d like the others.

## [0.6.0] - 2026-05-11

### ⚡ Upgraded to ADK-Rust 0.8.0

Major upgrade from adk-rust 0.5.0 to 0.8.0, adopting the new tiered feature system and gaining access to new capabilities.

### Added

- **OpenRouter provider** — New `openrouter` provider support via `adk_rust::model::openrouter`
- **MCP tool support** — Enabled `mcp` feature for Model Context Protocol tool integration
- **Standard tier features** — Now using the `standard` feature tier which includes:
  - `tools` — Full tool framework
  - `auth` — Declarative security with scope guards
  - `guardrail` — Input/output guardrails
  - `plugin` — Plugin lifecycle hooks
  - `eval` — Agent evaluation framework
  - `graph` — Graph-based workflow agents
  - `server` — HTTP server and A2A protocol
  - `skills` — Reusable agent skills
  - `artifacts` — Artifact storage
  - `memory` — Memory services
  - `anthropic-client` — Direct Anthropic client access
- **OTLP telemetry** — Enabled `telemetry-otlp` feature for OpenTelemetry OTLP export
- **Intra-compaction support** — `RunnerConfig` now supports `intra_compaction_config` and `intra_compaction_summarizer` for within-invocation context compaction

### Changed

- **Feature flags restructured** — Moved from individual feature flags (`agents`, `models`, `tools`, `runner`, `sessions`, `telemetry`) to the `standard` tier which bundles production-ready features
- **Model constructors now take references** — `GeminiModel::new(&api_key, model)`, `OpenAIConfig::new(&api_key, model)`, `AnthropicConfig::new(&api_key, model)`, etc. now take `&str` references instead of owned `String`
- **`RunnerConfig`** — Added new fields: `intra_compaction_config`, `intra_compaction_summarizer`
- **`SUPPORTED_PROVIDERS`** expanded from 14 to 15 providers (added `openrouter`)

### Removed

- Individual feature flags (`agents`, `models`, `tools`, `runner`, `sessions`, `telemetry`, `gemini`, `openai`, `anthropic`) replaced by `standard` tier which includes all of these

## [0.5.0] - 2026-04-03

### ⚡ Upgraded to ADK-Rust 0.5.0

Major upgrade from adk-rust 0.3.2 to 0.5.0, bringing significant new capabilities.

### Added

- **14 LLM Providers** — Gemini, OpenAI, Anthropic, DeepSeek, Groq, Ollama, Fireworks, Together, Mistral, Perplexity, Cerebras, SambaNova, Amazon Bedrock, Azure AI
- **Shared Model Factory** (`src/model_factory.rs`) — Centralized model creation for all providers, eliminating code duplication across agents
- **Tool Resilience** — All agents now use:
  - `tool_timeout(5 min)` to prevent hung tool calls
  - `default_retry_budget(2 retries)` for automatic transient failure recovery
  - `circuit_breaker_threshold(5)` to disable tools after consecutive failures
- **Context Compaction** — Loop agent uses `LlmEventSummarizer` to automatically summarize older conversation events, keeping context bounded during long sessions
- **Per-Agent Generation Config** — PRD and Architect agents now pass `temperature` and `max_output_tokens` directly to the LLM builder
- **DeepSeek auto-selection** — Automatically uses `reasoner` or `chat` client based on model name
- **Anthropic thinking mode** — Automatically enables `with_thinking()` when `thinking_enabled` is set in config
- **`schemars` dependency** — For future tool parameter schema generation

### Changed

- **`GOOGLE_API_KEY`** is now the primary env var for Gemini (with `GEMINI_API_KEY` fallback)
- **`SUPPORTED_PROVIDERS`** expanded from 4 to 14 providers
- **OpenTelemetry** upgraded from 0.21 to 0.31 (metrics API: `.init()` → `.build()`)
- **`AdkError::Tool()`** → `AdkError::tool()` (adk-core 0.5.0 API change)
- **`RunnerConfig`** — Added new fields: `context_cache_config`, `cache_capable`, `request_context`, `cancellation_token`
- **`Runner.run()`** — Now takes typed `UserId`/`SessionId` instead of `String`
- **`Content::new("user").with_text()`** builder pattern replaces manual struct construction
- **Default models updated** — PRD: `gemini-3.1-pro-preview`, Architect: `gemini-3-pro-preview`, Loop: `gemini-2.5-flash`

### Removed

- Duplicated `create_model_from_config` functions (was copy-pasted in 4 files)

## [0.3.2] - 2026-02-21

### Added

- Initial public release
- Three-agent pipeline: PRD → Architect → Loop
- Interactive chat mode with session persistence
- Multi-language support: Rust, Python, TypeScript, Go, Java
- OpenTelemetry integration
- Support for Gemini, OpenAI, Anthropic, Ollama providers
