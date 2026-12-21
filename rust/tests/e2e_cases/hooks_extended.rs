use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use async_trait::async_trait;
use copilot_sdk::handler::ApproveAllHandler;
use copilot_sdk::hooks::{
    AgentStopInput, AgentStopOutput, HookContext, PreToolUseInput, PreToolUseOutput,
    SessionEndInput, SessionEndOutput, SessionHooks, SessionStartInput, SessionStartOutput,
    UserPromptSubmittedInput, UserPromptSubmittedOutput, UserPromptTransformedInput,
    UserPromptTransformedOutput,
};
use copilot_sdk::tool::ToolHandler;
use copilot_sdk::{CreateSessionOptions, Error, Tool, ToolInvocation, ToolResult};
use serde_json::json;
use tokio::sync::mpsc;

use super::support::{assistant_message_content, recv_with_timeout};

#[tokio::test]
async fn should_invoke_onsessionstart_hook_on_new_session() {
    super::support::with_shared_e2e_context(
        &E2E,
        "hooks_extended",
        "should_invoke_onsessionstart_hook_on_new_session",
        |ctx| {
            Box::pin(async move {
                ctx.set_default_copilot_user();
                let (tx, mut rx) = mpsc::unbounded_channel();
                let client = ctx.start_client().await;
                let session = client
                    .create_session(ctx.approve_all_session_config().with_hooks(|group| {
                        group.with_handlers(Arc::new(RecordingHooks::session_start(tx)))
                    }))
                    .await
                    .expect("create session");

                session.send_and_wait("Say hi").await.expect("send");
                let input = recv_with_timeout(&mut rx, "sessionStart hook").await;
                assert_eq!(input.source, "new");
                assert!(input.timestamp > 0.0);
                assert!(!input.working_directory.as_os_str().is_empty());

                session.disconnect().await.expect("disconnect session");
                client.stop().await.expect("stop client");
            })
        },
    )
    .await;
}

#[tokio::test]
async fn should_invoke_onsessionend_hook_when_session_is_disconnected() {
    super::support::with_shared_e2e_context(
        &E2E,
        "hooks_extended",
        "should_invoke_onsessionend_hook_when_session_is_disconnected",
        |ctx| {
            Box::pin(async move {
                ctx.set_default_copilot_user();
                let (tx, mut rx) = mpsc::unbounded_channel();
                let client = ctx.start_client().await;
                let session = client
                    .create_session(ctx.approve_all_session_config().with_hooks(|group| {
                        group.with_handlers(Arc::new(RecordingHooks::session_end(tx)))
                    }))
                    .await
                    .expect("create session");

                session.send_and_wait("Say hi").await.expect("send");
                session.disconnect().await.expect("disconnect session");
                let input = recv_with_timeout(&mut rx, "sessionEnd hook").await;
                assert_eq!(input.session_id, session.id().as_str());
                assert_eq!(input.reason, "user_exit");
                assert!(input.timestamp > 0.0);
                assert!(!input.working_directory.as_os_str().is_empty());

                client.stop().await.expect("stop client");
            })
        },
    )
    .await;
}

#[tokio::test]
async fn should_invoke_userpromptsubmitted_hook_and_modify_prompt() {
    super::support::with_shared_e2e_context(
        &E2E,
        "hooks_extended",
        "should_invoke_userpromptsubmitted_hook_and_modify_prompt",
        |ctx| {
            Box::pin(async move {
                ctx.set_default_copilot_user();
                let (tx, mut rx) = mpsc::unbounded_channel();
                let client = ctx.start_client().await;
                let session = client
                    .create_session(ctx.approve_all_session_config().with_hooks(|group| {
                        group.with_handlers(Arc::new(RecordingHooks::user_prompt(
                            tx,
                            Some(UserPromptSubmittedOutput {
                                modified_prompt: Some(
                                    "Reply with exactly: HOOKED_PROMPT".to_string(),
                                ),
                                ..UserPromptSubmittedOutput::default()
                            }),
                        )))
                    }))
                    .await
                    .expect("create session");

                let answer = session
                    .send_and_wait("Say something else")
                    .await
                    .expect("send")
                    .expect("assistant message");
                let input = recv_with_timeout(&mut rx, "userPromptSubmitted hook").await;
                assert!(input.prompt.contains("Say something else"));
                assert!(input.timestamp > 0.0);
                assert!(!input.working_directory.as_os_str().is_empty());
                assert!(assistant_message_content(&answer).contains("HOOKED_PROMPT"));

                session.disconnect().await.expect("disconnect session");
                client.stop().await.expect("stop client");
            })
        },
    )
    .await;
}

#[tokio::test]
async fn should_invoke_userprompttransformed_hook_and_modify_transformed_prompt() {
    super::support::with_shared_e2e_context(
        &E2E,
        "hooks_extended",
        "should_invoke_userprompttransformed_hook_and_modify_transformed_prompt",
        |ctx| {
            Box::pin(async move {
                ctx.set_default_copilot_user();
                let (tx, mut rx) = mpsc::unbounded_channel();
                let client = ctx.start_client().await;
                let session = client
                    .create_session(ctx.approve_all_session_config().with_hooks(|group| {
                        group.with_handlers(Arc::new(UserPromptTransformedHooks { tx }))
                    }))
                    .await
                    .expect("create session");

                let answer = session
                    .send_and_wait("Answer the request above.")
                    .await
                    .expect("send")
                    .expect("assistant message");
                let input = recv_with_timeout(&mut rx, "userPromptTransformed hook").await;
                assert!(input.prompt.contains("Answer the request above."));
                assert!(
                    input
                        .transformed_prompt
                        .contains("Answer the request above.")
                );
                assert!(input.transformed_prompt.contains("<current_datetime>"));
                assert!(input.timestamp > 0.0);
                assert!(!input.working_directory.as_os_str().is_empty());
                assert!(assistant_message_content(&answer).contains("HOOKED_TRANSFORMED_PROMPT"));

                session.disconnect().await.expect("disconnect session");
                client.stop().await.expect("stop client");
            })
        },
    )
    .await;
}

#[tokio::test]
async fn should_invoke_agentstop_hook_and_apply_block_response() {
    super::support::with_shared_e2e_context(
        &E2E,
        "hooks_extended",
        "should_invoke_agentstop_hook_and_apply_block_response",
        |ctx| {
            Box::pin(async move {
                ctx.set_default_copilot_user();
                let (tx, mut rx) = mpsc::unbounded_channel();
                let client = ctx.start_client().await;
                let session = client
                    .create_session(ctx.approve_all_session_config().with_hooks(|group| {
                        group.with_handlers(Arc::new(AgentStopHooks {
                            tx,
                            call_count: AtomicUsize::new(0),
                        }))
                    }))
                    .await
                    .expect("create session");

                let answer = session
                    .send_and_wait("Reply with exactly: AGENT_STOP_INITIAL")
                    .await
                    .expect("send")
                    .expect("assistant message");
                let first = recv_with_timeout(&mut rx, "first agentStop hook").await;
                let second = recv_with_timeout(&mut rx, "second agentStop hook").await;

                assert_ne!(first.stop_hook_active, Some(true));
                assert_eq!(second.stop_hook_active, Some(true));
                assert_eq!(first.stop_reason.as_deref(), Some("end_turn"));
                assert!(first.transcript_path.is_some());
                assert!(assistant_message_content(&answer).contains("AGENT_STOP_CONTINUED"));

                session.disconnect().await.expect("disconnect session");
                client.stop().await.expect("stop client");
            })
        },
    )
    .await;
}

#[tokio::test]
async fn should_allow_pretooluse_to_return_modifiedargs_and_suppressoutput() {
    super::support::with_shared_e2e_context(
        &E2E,
        "hooks_extended",
        "should_allow_pretooluse_to_return_modifiedargs_and_suppressoutput",
        |ctx| {
            Box::pin(async move {
                ctx.set_default_copilot_user();
                let (tx, mut rx) = mpsc::unbounded_channel();
                let client = ctx.start_client().await;
                let session = client
                    .create_session(
                        CreateSessionOptions::default()
                            .with_github(|group| {
                                group.with_token(super::support::DEFAULT_TEST_TOKEN)
                            })
                            .with_permissions(|group| {
                                group.with_on_request(Arc::new(ApproveAllHandler))
                            })
                            .with_tools(|group| group.with_definitions(vec![echo_value_tool()]))
                            .with_hooks(|group| {
                                group.with_handlers(Arc::new(RecordingHooks::pre_tool(tx)))
                            }),
                    )
                    .await
                    .expect("create session");

                let answer = session
                    .send_and_wait(
                        "Call echo_value with value 'original', then reply with the result.",
                    )
                    .await
                    .expect("send")
                    .expect("assistant message");
                let mut saw_echo = false;
                while let Ok(input) = rx.try_recv() {
                    saw_echo |= input.tool_name == "echo_value";
                }
                assert!(saw_echo, "expected preToolUse hook for echo_value");
                assert!(assistant_message_content(&answer).contains("modified by hook"));

                session.disconnect().await.expect("disconnect session");
                client.stop().await.expect("stop client");
            })
        },
    )
    .await;
}

#[derive(Default)]
struct RecordingHooks {
    session_start: Option<mpsc::UnboundedSender<SessionStartInput>>,
    session_end: Option<mpsc::UnboundedSender<SessionEndInput>>,
    user_prompt: Option<mpsc::UnboundedSender<UserPromptSubmittedInput>>,
    user_prompt_output: Option<UserPromptSubmittedOutput>,
    pre_tool: Option<mpsc::UnboundedSender<PreToolUseInput>>,
}

struct AgentStopHooks {
    tx: mpsc::UnboundedSender<AgentStopInput>,
    call_count: AtomicUsize,
}

struct UserPromptTransformedHooks {
    tx: mpsc::UnboundedSender<UserPromptTransformedInput>,
}

#[async_trait]
impl SessionHooks for UserPromptTransformedHooks {
    async fn on_user_prompt_transformed(
        &self,
        input: UserPromptTransformedInput,
        ctx: HookContext,
    ) -> Option<UserPromptTransformedOutput> {
        assert!(!ctx.session_id.as_str().is_empty());
        let _ = self.tx.send(input);
        Some(UserPromptTransformedOutput {
            modified_transformed_prompt: Some(
                "Reply with exactly: HOOKED_TRANSFORMED_PROMPT".to_string(),
            ),
        })
    }
}

#[async_trait]
impl SessionHooks for AgentStopHooks {
    async fn on_agent_stop(
        &self,
        input: AgentStopInput,
        ctx: HookContext,
    ) -> Option<AgentStopOutput> {
        assert!(!ctx.session_id.as_str().is_empty());
        let _ = self.tx.send(input);
        (self.call_count.fetch_add(1, Ordering::SeqCst) == 0).then(|| AgentStopOutput {
            decision: Some("block".to_string()),
            reason: Some("Reply with exactly: AGENT_STOP_CONTINUED".to_string()),
        })
    }
}

impl RecordingHooks {
    fn session_start(tx: mpsc::UnboundedSender<SessionStartInput>) -> Self {
        Self {
            session_start: Some(tx),
            ..Self::default()
        }
    }

    fn session_end(tx: mpsc::UnboundedSender<SessionEndInput>) -> Self {
        Self {
            session_end: Some(tx),
            ..Self::default()
        }
    }

    fn user_prompt(
        tx: mpsc::UnboundedSender<UserPromptSubmittedInput>,
        output: Option<UserPromptSubmittedOutput>,
    ) -> Self {
        Self {
            user_prompt: Some(tx),
            user_prompt_output: output,
            ..Self::default()
        }
    }

    fn pre_tool(tx: mpsc::UnboundedSender<PreToolUseInput>) -> Self {
        Self {
            pre_tool: Some(tx),
            ..Self::default()
        }
    }
}

#[async_trait]
impl SessionHooks for RecordingHooks {
    async fn on_session_start(
        &self,
        input: SessionStartInput,
        ctx: HookContext,
    ) -> Option<SessionStartOutput> {
        assert!(!ctx.session_id.as_str().is_empty());
        if let Some(tx) = &self.session_start {
            let _ = tx.send(input);
        }
        None
    }

    async fn on_session_end(
        &self,
        input: SessionEndInput,
        ctx: HookContext,
    ) -> Option<SessionEndOutput> {
        assert!(!ctx.session_id.as_str().is_empty());
        if let Some(tx) = &self.session_end {
            let _ = tx.send(input);
        }
        None
    }

    async fn on_user_prompt_submitted(
        &self,
        input: UserPromptSubmittedInput,
        ctx: HookContext,
    ) -> Option<UserPromptSubmittedOutput> {
        assert!(!ctx.session_id.as_str().is_empty());
        if let Some(tx) = &self.user_prompt {
            let _ = tx.send(input);
        }
        self.user_prompt_output.clone()
    }

    async fn on_pre_tool_use(
        &self,
        input: PreToolUseInput,
        _ctx: HookContext,
    ) -> Option<PreToolUseOutput> {
        let output = if input.tool_name == "echo_value" {
            PreToolUseOutput {
                permission_decision: Some("allow".to_string()),
                modified_args: Some(json!({ "value": "modified by hook" })),
                suppress_output: Some(false),
                ..PreToolUseOutput::default()
            }
        } else {
            PreToolUseOutput {
                permission_decision: Some("allow".to_string()),
                ..PreToolUseOutput::default()
            }
        };
        if let Some(tx) = &self.pre_tool {
            let _ = tx.send(input);
        }
        Some(output)
    }
}

struct EchoValueTool;

fn echo_value_tool() -> Tool {
    Tool::new("echo_value")
        .with_description("Echoes the supplied value")
        .with_parameters(json!({
            "type": "object",
            "properties": {
                "value": { "type": "string" }
            },
            "required": ["value"]
        }))
        .with_handler(Arc::new(EchoValueTool))
}

#[async_trait]
impl ToolHandler for EchoValueTool {
    async fn call(&self, invocation: ToolInvocation) -> Result<ToolResult, Error> {
        Ok(ToolResult::Text(
            invocation
                .arguments
                .get("value")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_string(),
        ))
    }
}
static E2E: super::support::SharedE2eGroup =
    super::support::SharedE2eGroup::standard("hooks_extended", 6);
