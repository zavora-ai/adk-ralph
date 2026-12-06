//! Agent implementations for the Ralph multi-agent autonomous development system.
//!
//! This module provides specialized agents for each phase of the development pipeline:
//! - [`PrdAgent`] - Generates structured requirements from user prompts
//! - [`ArchitectAgent`] - Creates system design and task breakdown from PRD
//! - [`RalphLoopAgent`] - Iteratively implements tasks until completion

pub mod architect_agent;
pub mod loop_agent;
pub mod prd_agent;

pub use architect_agent::ArchitectAgent;
pub use loop_agent::{CompletionStatus, RalphLoopAgent, RalphLoopAgentBuilder};
pub use prd_agent::{PrdAgent, PrdAgentBuilder, PrdResult};

/// Collects an agent's answer from its event stream.
///
/// A streaming provider sends the answer as partial chunks and then once more in the
/// complete event, so the complete text replaces the chunks instead of following them.
#[derive(Debug, Default)]
pub(crate) struct ResponseText {
    streamed: String,
    complete: String,
}

impl ResponseText {
    pub(crate) fn push(&mut self, text: &str, partial: bool) {
        if partial {
            self.streamed.push_str(text);
        } else {
            self.complete.push_str(text);
        }
    }

    pub(crate) fn finish(self) -> String {
        if self.complete.is_empty() {
            self.streamed
        } else {
            self.complete
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ResponseText;

    #[test]
    fn complete_text_replaces_streamed_chunks() {
        let mut text = ResponseText::default();
        text.push("{\"a\":", true);
        text.push("1}", true);
        text.push("{\"a\":1}", false);
        assert_eq!(text.finish(), "{\"a\":1}");
    }

    #[test]
    fn chunks_are_the_answer_when_no_complete_event_carries_text() {
        let mut text = ResponseText::default();
        text.push("{\"a\":", true);
        text.push("1}", true);
        assert_eq!(text.finish(), "{\"a\":1}");
    }

    #[test]
    fn unstreamed_answers_are_joined() {
        let mut text = ResponseText::default();
        text.push("{\"a\":", false);
        text.push("1}", false);
        assert_eq!(text.finish(), "{\"a\":1}");
    }
}
