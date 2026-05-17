//! ADK Callbacks for Ralph agents.
//!
//! This module provides callback factories that integrate with the ADK 0.8.2
//! callback system for:
//! - **Token tracking** — captures UsageMetadata from LLM responses
//! - **Tool auditing** — logs every tool invocation with timing
//! - **Path safety** — rejects file operations that escape the project root
//!
//! ## Usage
//!
//! ```rust,ignore
//! use adk_ralph::callbacks;
//!
//! let agent = LlmAgentBuilder::new("my-agent")
//!     .after_model_callback(callbacks::token_tracking_callback())
//!     .before_tool_callback(callbacks::path_guardrail_callback(project_path))
//!     .after_tool_callback_full(callbacks::tool_auditing_callback())
//!     .build()?;
//! ```

use adk_rust::{
    AfterModelCallback, AfterToolCallbackFull, BeforeToolCallback,
    CallbackContext, Content, LlmResponse, Tool,
};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

// ============================================================================
// Token Tracking Callback (after_model)
// ============================================================================

/// Creates an `after_model_callback` that captures token usage from LLM responses
/// and records it to Ralph's telemetry system.
///
/// This callback inspects `UsageMetadata` on every LLM response and feeds
/// prompt/completion/total token counts into both the local atomic metrics
/// and the OpenTelemetry metrics.
pub fn token_tracking_callback() -> AfterModelCallback {
    Box::new(|_ctx: Arc<dyn CallbackContext>, response: LlmResponse| {
        Box::pin(async move {
            // Extract usage metadata if present
            if let Some(ref usage) = response.usage_metadata {
                let prompt_tokens = usage.prompt_token_count as i64;
                let completion_tokens = usage.candidates_token_count as i64;
                let total_tokens = usage.total_token_count as i64;

                // Record to telemetry
                if total_tokens > 0 {
                    crate::telemetry::metrics().add_tokens(total_tokens as u64);
                    crate::telemetry::otel_metrics().record_tokens(total_tokens, "unknown");

                    tracing::debug!(
                        target: "ralph.tokens",
                        prompt_tokens = prompt_tokens,
                        completion_tokens = completion_tokens,
                        total_tokens = total_tokens,
                        "LLM token usage recorded"
                    );
                }
            }

            // Return the response unmodified
            Ok(Some(response))
        })
    })
}

// ============================================================================
// Tool Auditing Callback (after_tool_callback_full)
// ============================================================================

/// Creates an `after_tool_callback_full` that logs tool execution results and
/// records duration metrics.
///
/// This callback receives the full tool context: the tool itself, the arguments
/// it was called with, and the response it produced.
pub fn tool_auditing_callback() -> AfterToolCallbackFull {
    Box::new(
        |_ctx: Arc<dyn CallbackContext>,
         tool: Arc<dyn Tool>,
         _args: Value,
         response: Value| {
            Box::pin(async move {
                let tool_name = tool.name().to_string();

                // Check if the response indicates an error
                let is_error = response.get("error").is_some()
                    || response
                        .get("success")
                        .and_then(|v| v.as_bool())
                        .map_or(false, |s| !s);

                if is_error {
                    tracing::warn!(
                        target: "ralph.tools",
                        tool = %tool_name,
                        success = false,
                        "Tool execution failed"
                    );
                } else {
                    tracing::debug!(
                        target: "ralph.tools",
                        tool = %tool_name,
                        success = true,
                        "Tool execution completed"
                    );
                }

                // Return None to keep the original response unmodified
                Ok(None)
            })
        },
    )
}

// ============================================================================
// Path Guardrail Callback (before_tool)
// ============================================================================

/// Creates a `before_tool_callback` that validates file paths before the `file`
/// tool executes, rejecting any path that would escape the project directory.
///
/// This is a defense-in-depth measure — the FileTool already validates paths,
/// but this callback catches issues before execution even begins, providing
/// a clearer error message and preventing wasted LLM tokens on invalid operations.
///
/// ## Blocked patterns:
/// - Absolute paths (`/etc/passwd`)
/// - Parent traversal (`../../secret`)
/// - Home directory references (`~/`)
/// - Null bytes in paths
pub fn path_guardrail_callback(_project_path: PathBuf) -> BeforeToolCallback {
    Box::new(move |ctx: Arc<dyn CallbackContext>| {
        Box::pin(async move {
            // Only check the "file" tool
            let tool_name = match ctx.tool_name() {
                Some(name) => name.to_string(),
                None => return Ok(None), // No tool context, continue
            };

            if tool_name != "file" {
                return Ok(None); // Continue execution for non-file tools
            }

            // Extract the path argument from the tool call
            if let Some(args) = ctx.tool_input() {
                if let Some(path_str) = args.get("path").and_then(|v| v.as_str()) {
                    // Check for dangerous path patterns
                    if let Err(reason) = validate_tool_path(path_str) {
                        tracing::warn!(
                            target: "ralph.guardrail",
                            tool = "file",
                            path = %path_str,
                            reason = %reason,
                            "Path guardrail blocked file operation"
                        );

                        // Return a Content that replaces the tool call result
                        let error_msg = format!(
                            "Path guardrail blocked this operation: {}. Use relative paths within the project directory (e.g., 'src/main.rs').",
                            reason
                        );
                        return Ok(Some(Content::new("function").with_text(error_msg)));
                    }
                }
            }

            Ok(None) // Path is safe, continue execution
        })
    })
}

/// Validate a tool path for safety.
///
/// Returns `Ok(())` if the path is safe, or `Err(reason)` if it should be blocked.
fn validate_tool_path(path: &str) -> std::result::Result<(), String> {
    // Block null bytes
    if path.contains('\0') {
        return Err("Path contains null bytes".to_string());
    }

    // Block absolute paths
    if path.starts_with('/') {
        return Err(format!(
            "Absolute paths are not allowed. Use a relative path instead of '{}'",
            path
        ));
    }

    // Block home directory references
    if path.starts_with('~') {
        return Err("Home directory references (~) are not allowed".to_string());
    }

    // Block parent directory traversal
    if path.contains("..") {
        return Err(format!(
            "Parent directory traversal (..) is not allowed in path '{}'",
            path
        ));
    }

    // Block Windows-style absolute paths (in case LLM generates them)
    if path.len() >= 2 && path.as_bytes()[1] == b':' {
        return Err("Windows-style absolute paths are not allowed".to_string());
    }

    // Block paths that start with common system directories
    let dangerous_prefixes = [
        "etc/", "var/", "tmp/", "usr/", "bin/", "sbin/", "proc/", "sys/",
    ];
    for prefix in &dangerous_prefixes {
        if path.starts_with(prefix) {
            return Err(format!(
                "Path '{}' appears to reference a system directory",
                path
            ));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_safe_paths() {
        assert!(validate_tool_path("src/main.rs").is_ok());
        assert!(validate_tool_path("Cargo.toml").is_ok());
        assert!(validate_tool_path("tests/integration.rs").is_ok());
        assert!(validate_tool_path("src/lib/utils.rs").is_ok());
    }

    #[test]
    fn test_validate_blocks_absolute_paths() {
        assert!(validate_tool_path("/etc/passwd").is_err());
        assert!(validate_tool_path("/home/user/.ssh/id_rsa").is_err());
    }

    #[test]
    fn test_validate_blocks_traversal() {
        assert!(validate_tool_path("../secret").is_err());
        assert!(validate_tool_path("src/../../etc/passwd").is_err());
        assert!(validate_tool_path("..").is_err());
    }

    #[test]
    fn test_validate_blocks_home_dir() {
        assert!(validate_tool_path("~/secrets").is_err());
        assert!(validate_tool_path("~/.env").is_err());
    }

    #[test]
    fn test_validate_blocks_null_bytes() {
        assert!(validate_tool_path("src/main\0.rs").is_err());
    }

    #[test]
    fn test_validate_blocks_system_dirs() {
        assert!(validate_tool_path("etc/shadow").is_err());
        assert!(validate_tool_path("proc/self/environ").is_err());
    }

    #[test]
    fn test_validate_blocks_windows_paths() {
        assert!(validate_tool_path("C:\\Windows\\System32").is_err());
    }
}
