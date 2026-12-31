//! Auto-generated from session-events.schema.json — do not edit manually.

#![allow(deprecated)]

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::types::{RequestId, SessionId};

/// Identifies the kind of session event.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SessionEventType {
    #[serde(rename = "session.sandbox_state_changed")]
    SessionSandboxStateChanged,
    #[serde(rename = "ide.connection_changed")]
    IdeConnectionChanged,
    #[serde(rename = "ide.selection_changed")]
    IdeSelectionChanged,
    #[serde(rename = "ide.add_file_reference")]
    IdeAddFileReference,
    #[serde(rename = "ide.elicitation_complete")]
    IdeElicitationComplete,
    #[serde(rename = "session.journal_link")]
    SessionJournalLink,
    #[serde(rename = "session.start")]
    SessionStart,
    #[serde(rename = "session.resume")]
    SessionResume,
    #[serde(rename = "session.remote_steerable_changed")]
    SessionRemoteSteerableChanged,
    #[serde(rename = "session.error")]
    SessionError,
    #[serde(rename = "session.idle")]
    SessionIdle,
    #[serde(rename = "session.autopilot_stopped")]
    SessionAutopilotStopped,
    #[serde(rename = "session.title_changed")]
    SessionTitleChanged,
    #[serde(rename = "session.schedule_created")]
    SessionScheduleCreated,
    #[serde(rename = "session.schedule_cancelled")]
    SessionScheduleCancelled,
    #[serde(rename = "session.schedule_rearmed")]
    SessionScheduleRearmed,
    #[serde(rename = "session.autopilot_objective_changed")]
    SessionAutopilotObjectiveChanged,
    #[serde(rename = "session.info")]
    SessionInfo,
    #[serde(rename = "session.indexed_search")]
    SessionIndexedSearch,
    #[serde(rename = "session.warning")]
    SessionWarning,
    #[serde(rename = "session.model_change")]
    SessionModelChange,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.service_tier_changed")]
    SessionServiceTierChanged,
    #[serde(rename = "session.model_deselected")]
    SessionModelDeselected,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.auto_tier_recommendation")]
    SessionAutoTierRecommendation,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.feedback_nudge")]
    SessionFeedbackNudge,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.fusion_feedback_requested")]
    SessionFusionFeedbackRequested,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.fusion_feedback_completed")]
    SessionFusionFeedbackCompleted,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.fusion_feedback_detail_submitted")]
    SessionFusionFeedbackDetailSubmitted,
    #[serde(rename = "session.auto_tier_switch_failed")]
    SessionAutoTierSwitchFailed,
    #[serde(rename = "session.mode_changed")]
    SessionModeChanged,
    #[serde(rename = "session.mode_notice_delivered")]
    SessionModeNoticeDelivered,
    #[serde(rename = "session.session_limits_changed")]
    SessionSessionLimitsChanged,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.permissions_changed")]
    SessionPermissionsChanged,
    #[serde(rename = "session.plan_changed")]
    SessionPlanChanged,
    #[serde(rename = "session.todos_changed")]
    SessionTodosChanged,
    #[serde(rename = "session.workspace_file_changed")]
    SessionWorkspaceFileChanged,
    #[serde(rename = "session.handoff")]
    SessionHandoff,
    #[serde(rename = "session.truncation")]
    SessionTruncation,
    #[serde(rename = "session.snapshot_rewind")]
    SessionSnapshotRewind,
    #[serde(rename = "session.shutdown")]
    SessionShutdown,
    #[serde(rename = "session.usage_checkpoint")]
    SessionUsageCheckpoint,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.sensitivity_label_observation")]
    SessionSensitivityLabelObservation,
    #[serde(rename = "session.context_changed")]
    SessionContextChanged,
    #[serde(rename = "session.usage_info")]
    SessionUsageInfo,
    #[serde(rename = "session.context_cleared")]
    SessionContextCleared,
    #[serde(rename = "session.compaction_start")]
    SessionCompactionStart,
    #[serde(rename = "session.compaction_summarized")]
    SessionCompactionSummarized,
    #[serde(rename = "session.compaction_complete")]
    SessionCompactionComplete,
    #[serde(rename = "session.task_complete")]
    SessionTaskComplete,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.completion_receipt")]
    SessionCompletionReceipt,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.fusion_route_started")]
    SessionFusionRouteStarted,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.fusion_route_failed")]
    SessionFusionRouteFailed,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.fusion_resolved")]
    SessionFusionResolved,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.fusion_completed")]
    SessionFusionCompleted,
    #[serde(rename = "session.permission_recovery")]
    SessionPermissionRecovery,
    #[serde(rename = "user.message")]
    UserMessage,
    #[serde(rename = "pending_messages.modified")]
    PendingMessagesModified,
    #[serde(rename = "assistant.turn_start")]
    AssistantTurnStart,
    #[serde(rename = "assistant.turn_retry")]
    AssistantTurnRetry,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "assistant.service_tier_wait")]
    AssistantServiceTierWait,
    #[serde(rename = "agent.interrupted")]
    AgentInterrupted,
    #[serde(rename = "assistant.intent")]
    AssistantIntent,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "assistant.fusion_phase_started")]
    AssistantFusionPhaseStarted,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "assistant.fusion_phase_activity")]
    AssistantFusionPhaseActivity,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "assistant.fusion_phase_completed")]
    AssistantFusionPhaseCompleted,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "assistant.fusion_phase_failed")]
    AssistantFusionPhaseFailed,
    #[serde(rename = "assistant.server_tool_progress")]
    AssistantServerToolProgress,
    #[serde(rename = "assistant.reasoning")]
    AssistantReasoning,
    #[serde(rename = "assistant.reasoning_delta")]
    AssistantReasoningDelta,
    #[serde(rename = "assistant.tool_call_delta")]
    AssistantToolCallDelta,
    #[serde(rename = "assistant.streaming_delta")]
    AssistantStreamingDelta,
    #[serde(rename = "assistant.message")]
    AssistantMessage,
    #[serde(rename = "assistant.message_start")]
    AssistantMessageStart,
    #[serde(rename = "assistant.message_delta")]
    AssistantMessageDelta,
    #[serde(rename = "assistant.turn_end")]
    AssistantTurnEnd,
    #[serde(rename = "assistant.idle")]
    AssistantIdle,
    #[serde(rename = "assistant.usage")]
    AssistantUsage,
    #[serde(rename = "prompt_cache_break")]
    PromptCacheBreak,
    #[serde(rename = "model.call_failure")]
    ModelCallFailure,
    #[serde(rename = "model.call_final_result")]
    ModelCallFinalResult,
    #[serde(rename = "model.call_finished")]
    ModelCallFinished,
    #[serde(rename = "model.call_start")]
    ModelCallStart,
    #[serde(rename = "abort")]
    Abort,
    #[serde(rename = "tool.user_requested")]
    ToolUserRequested,
    #[serde(rename = "tool.execution_start")]
    ToolExecutionStart,
    #[serde(rename = "tool.shell_output")]
    ToolShellOutput,
    #[serde(rename = "tool.execution_progress")]
    ToolExecutionProgress,
    #[serde(rename = "tool.execution_complete")]
    ToolExecutionComplete,
    #[serde(rename = "tool_search.activated")]
    ToolSearchActivated,
    #[serde(rename = "skill.invoked")]
    SkillInvoked,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "skill.invoked_ref")]
    SkillInvokedRef,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "skill.context_delivered")]
    SkillContextDelivered,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "skill.context_delivered_ref")]
    SkillContextDeliveredRef,
    #[serde(rename = "sandbox.decision")]
    SandboxDecision,
    #[serde(rename = "subagent.started")]
    SubagentStarted,
    #[serde(rename = "subagent.configured")]
    SubagentConfigured,
    #[serde(rename = "subagent.completed")]
    SubagentCompleted,
    #[serde(rename = "subagent.failed")]
    SubagentFailed,
    #[serde(rename = "subagent.selected")]
    SubagentSelected,
    #[serde(rename = "subagent.deselected")]
    SubagentDeselected,
    #[serde(rename = "hook.start")]
    HookStart,
    #[serde(rename = "hook.end")]
    HookEnd,
    #[serde(rename = "hook.progress")]
    HookProgress,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.binary_asset")]
    SessionBinaryAsset,
    #[serde(rename = "system.message")]
    SystemMessage,
    #[serde(rename = "instruction.update")]
    InstructionUpdate,
    #[serde(rename = "system.notification")]
    SystemNotification,
    #[serde(rename = "permission.requested")]
    PermissionRequested,
    #[serde(rename = "permission.completed")]
    PermissionCompleted,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "permission.carriedForward")]
    PermissionCarriedForward,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "permission.messageAuthorization")]
    PermissionMessageAuthorization,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "permission.messageAuthorizationRead")]
    PermissionMessageAuthorizationRead,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "permission.messageAuthorizationDegraded")]
    PermissionMessageAuthorizationDegraded,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "permission.assentDetected")]
    PermissionAssentDetected,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "permission.contextualAuthorization")]
    PermissionContextualAuthorization,
    #[serde(rename = "user_input.requested")]
    UserInputRequested,
    #[serde(rename = "user_input.completed")]
    UserInputCompleted,
    #[serde(rename = "elicitation.requested")]
    ElicitationRequested,
    #[serde(rename = "elicitation.completed")]
    ElicitationCompleted,
    #[serde(rename = "sampling.requested")]
    SamplingRequested,
    #[serde(rename = "sampling.completed")]
    SamplingCompleted,
    #[serde(rename = "mcp.oauth_required")]
    McpOauthRequired,
    #[serde(rename = "mcp.oauth_completed")]
    McpOauthCompleted,
    #[serde(rename = "mcp.oauth_recovery_completed")]
    McpOauthRecoveryCompleted,
    #[serde(rename = "mcp.headers_refresh_required")]
    McpHeadersRefreshRequired,
    #[serde(rename = "mcp.headers_refresh_completed")]
    McpHeadersRefreshCompleted,
    #[serde(rename = "session.custom_notification")]
    SessionCustomNotification,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "ui.ephemeral_query")]
    UiEphemeralQuery,
    #[serde(rename = "external_tool.requested")]
    ExternalToolRequested,
    #[serde(rename = "external_tool.completed")]
    ExternalToolCompleted,
    #[serde(rename = "command.queued")]
    CommandQueued,
    #[serde(rename = "command.execute")]
    CommandExecute,
    #[serde(rename = "command.completed")]
    CommandCompleted,
    #[serde(rename = "auto_mode_switch.requested")]
    AutoModeSwitchRequested,
    #[serde(rename = "auto_mode_switch.completed")]
    AutoModeSwitchCompleted,
    #[serde(rename = "auto_mode_recovery_consent.requested")]
    AutoModeRecoveryConsentRequested,
    #[serde(rename = "auto_mode_recovery_consent.completed")]
    AutoModeRecoveryConsentCompleted,
    #[serde(rename = "auto_mode_recovery.outcome")]
    AutoModeRecoveryOutcome,
    #[serde(rename = "session_limits_exhausted.requested")]
    SessionLimitsExhaustedRequested,
    #[serde(rename = "session_limits_exhausted.completed")]
    SessionLimitsExhaustedCompleted,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.auto_mode_resolved")]
    SessionAutoModeResolved,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.escalated")]
    SessionEscalated,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.escalation_reset")]
    SessionEscalationReset,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.managed_plugin_progress")]
    SessionManagedPluginProgress,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.managed_settings_resolved")]
    SessionManagedSettingsResolved,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.managed_settings_enforced")]
    SessionManagedSettingsEnforced,
    #[serde(rename = "commands.changed")]
    CommandsChanged,
    #[serde(rename = "capabilities.changed")]
    CapabilitiesChanged,
    #[serde(rename = "exit_plan_mode.requested")]
    ExitPlanModeRequested,
    #[serde(rename = "exit_plan_mode.completed")]
    ExitPlanModeCompleted,
    #[serde(rename = "human_response.recorded")]
    HumanResponseRecorded,
    #[serde(rename = "session.tools_updated")]
    SessionToolsUpdated,
    #[serde(rename = "session.background_tasks_changed")]
    SessionBackgroundTasksChanged,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "workflow.run_updated")]
    WorkflowRunUpdated,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "workflow.run_started")]
    WorkflowRunStarted,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "workflow.run_settled")]
    WorkflowRunSettled,
    #[serde(rename = "session.skills_loaded")]
    SessionSkillsLoaded,
    #[serde(rename = "session.custom_agents_updated")]
    SessionCustomAgentsUpdated,
    #[serde(rename = "session.mcp_servers_loaded")]
    SessionMcpServersLoaded,
    #[serde(rename = "session.mcp_server_status_changed")]
    SessionMcpServerStatusChanged,
    #[serde(rename = "session.mcp_server_tools_loaded")]
    SessionMcpServerToolsLoaded,
    #[serde(rename = "session.mcp_server_removed")]
    SessionMcpServerRemoved,
    #[serde(rename = "session.mcp_server_needs_reconnect")]
    SessionMcpServerNeedsReconnect,
    #[serde(rename = "mcp.tools.list_changed")]
    McpToolsListChanged,
    #[serde(rename = "mcp.resources.list_changed")]
    McpResourcesListChanged,
    #[serde(rename = "mcp.prompts.list_changed")]
    McpPromptsListChanged,
    #[serde(rename = "session.extensions_loaded")]
    SessionExtensionsLoaded,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.canvas.opened")]
    SessionCanvasOpened,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.canvas.registry_changed")]
    SessionCanvasRegistryChanged,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.canvas.closed")]
    SessionCanvasClosed,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.canvas.unavailable")]
    SessionCanvasUnavailable,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.canvas.recorded")]
    SessionCanvasRecorded,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.canvas.removed")]
    SessionCanvasRemoved,
    #[serde(rename = "session.extensions.attachments_pushed")]
    SessionExtensionsAttachmentsPushed,
    #[serde(rename = "mcp_app.tool_call_complete")]
    McpAppToolCallComplete,
    #[doc = experimental_type_docs!()]
    #[serde(rename = "next_action_prediction.changed")]
    NextActionPredictionChanged,
    /// Unknown event type for forward compatibility.
    #[default]
    #[serde(other)]
    Unknown,
}

/// Typed session event data, discriminated by the event `type` field.
///
/// Use with [`TypedSessionEvent`] for fully typed event handling.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum SessionEventData {
    #[serde(rename = "session.sandbox_state_changed")]
    SessionSandboxStateChanged(SessionSandboxStateChangedData),
    #[serde(rename = "ide.connection_changed")]
    IdeConnectionChanged(IdeConnectionChangedData),
    #[serde(rename = "ide.selection_changed")]
    IdeSelectionChanged(IdeSelectionChangedData),
    #[serde(rename = "ide.add_file_reference")]
    IdeAddFileReference(IdeAddFileReferenceData),
    #[serde(rename = "ide.elicitation_complete")]
    IdeElicitationComplete(IdeElicitationCompleteData),
    #[serde(rename = "session.journal_link")]
    SessionJournalLink(SessionJournalLinkData),
    #[serde(rename = "session.start")]
    SessionStart(SessionStartData),
    #[serde(rename = "session.resume")]
    SessionResume(SessionResumeData),
    #[serde(rename = "session.remote_steerable_changed")]
    SessionRemoteSteerableChanged(SessionRemoteSteerableChangedData),
    #[serde(rename = "session.error")]
    SessionError(SessionErrorData),
    #[serde(rename = "session.idle")]
    SessionIdle(SessionIdleData),
    #[serde(rename = "session.autopilot_stopped")]
    SessionAutopilotStopped(SessionAutopilotStoppedData),
    #[serde(rename = "session.title_changed")]
    SessionTitleChanged(SessionTitleChangedData),
    #[serde(rename = "session.schedule_created")]
    SessionScheduleCreated(SessionScheduleCreatedData),
    #[serde(rename = "session.schedule_cancelled")]
    SessionScheduleCancelled(SessionScheduleCancelledData),
    #[serde(rename = "session.schedule_rearmed")]
    SessionScheduleRearmed(SessionScheduleRearmedData),
    #[serde(rename = "session.autopilot_objective_changed")]
    SessionAutopilotObjectiveChanged(SessionAutopilotObjectiveChangedData),
    #[serde(rename = "session.info")]
    SessionInfo(SessionInfoData),
    #[serde(rename = "session.indexed_search")]
    SessionIndexedSearch(SessionIndexedSearchData),
    #[serde(rename = "session.warning")]
    SessionWarning(SessionWarningData),
    #[serde(rename = "session.model_change")]
    SessionModelChange(SessionModelChangeData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.service_tier_changed")]
    SessionServiceTierChanged(SessionServiceTierChangedData),
    #[serde(rename = "session.model_deselected")]
    SessionModelDeselected(SessionModelDeselectedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.auto_tier_recommendation")]
    SessionAutoTierRecommendation(SessionAutoTierRecommendationData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.feedback_nudge")]
    SessionFeedbackNudge(SessionFeedbackNudgeData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.fusion_feedback_requested")]
    SessionFusionFeedbackRequested(SessionFusionFeedbackRequestedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.fusion_feedback_completed")]
    SessionFusionFeedbackCompleted(SessionFusionFeedbackCompletedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.fusion_feedback_detail_submitted")]
    SessionFusionFeedbackDetailSubmitted(SessionFusionFeedbackDetailSubmittedData),
    #[serde(rename = "session.auto_tier_switch_failed")]
    SessionAutoTierSwitchFailed(SessionAutoTierSwitchFailedData),
    #[serde(rename = "session.mode_changed")]
    SessionModeChanged(SessionModeChangedData),
    #[serde(rename = "session.mode_notice_delivered")]
    SessionModeNoticeDelivered(SessionModeNoticeDeliveredData),
    #[serde(rename = "session.session_limits_changed")]
    SessionSessionLimitsChanged(SessionSessionLimitsChangedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.permissions_changed")]
    SessionPermissionsChanged(SessionPermissionsChangedData),
    #[serde(rename = "session.plan_changed")]
    SessionPlanChanged(SessionPlanChangedData),
    #[serde(rename = "session.todos_changed")]
    SessionTodosChanged(SessionTodosChangedData),
    #[serde(rename = "session.workspace_file_changed")]
    SessionWorkspaceFileChanged(SessionWorkspaceFileChangedData),
    #[serde(rename = "session.handoff")]
    SessionHandoff(SessionHandoffData),
    #[serde(rename = "session.truncation")]
    SessionTruncation(SessionTruncationData),
    #[serde(rename = "session.snapshot_rewind")]
    SessionSnapshotRewind(SessionSnapshotRewindData),
    #[serde(rename = "session.shutdown")]
    SessionShutdown(SessionShutdownData),
    #[serde(rename = "session.usage_checkpoint")]
    SessionUsageCheckpoint(SessionUsageCheckpointData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.sensitivity_label_observation")]
    SessionSensitivityLabelObservation(SessionSensitivityLabelObservationData),
    #[serde(rename = "session.context_changed")]
    SessionContextChanged(SessionContextChangedData),
    #[serde(rename = "session.usage_info")]
    SessionUsageInfo(SessionUsageInfoData),
    #[serde(rename = "session.context_cleared")]
    SessionContextCleared(SessionContextClearedData),
    #[serde(rename = "session.compaction_start")]
    SessionCompactionStart(SessionCompactionStartData),
    #[serde(rename = "session.compaction_summarized")]
    SessionCompactionSummarized(SessionCompactionSummarizedData),
    #[serde(rename = "session.compaction_complete")]
    SessionCompactionComplete(SessionCompactionCompleteData),
    #[serde(rename = "session.task_complete")]
    SessionTaskComplete(SessionTaskCompleteData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.completion_receipt")]
    SessionCompletionReceipt(SessionCompletionReceiptData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.fusion_route_started")]
    SessionFusionRouteStarted(SessionFusionRouteStartedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.fusion_route_failed")]
    SessionFusionRouteFailed(SessionFusionRouteFailedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.fusion_resolved")]
    SessionFusionResolved(SessionFusionResolvedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.fusion_completed")]
    SessionFusionCompleted(SessionFusionCompletedData),
    #[serde(rename = "session.permission_recovery")]
    SessionPermissionRecovery(SessionPermissionRecoveryData),
    #[serde(rename = "user.message")]
    UserMessage(UserMessageData),
    #[serde(rename = "pending_messages.modified")]
    PendingMessagesModified(PendingMessagesModifiedData),
    #[serde(rename = "assistant.turn_start")]
    AssistantTurnStart(AssistantTurnStartData),
    #[serde(rename = "assistant.turn_retry")]
    AssistantTurnRetry(AssistantTurnRetryData),
    #[serde(rename = "assistant.service_tier_wait")]
    AssistantServiceTierWait(AssistantServiceTierWaitData),
    #[serde(rename = "agent.interrupted")]
    AgentInterrupted(AgentInterruptedData),
    #[serde(rename = "assistant.intent")]
    AssistantIntent(AssistantIntentData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "assistant.fusion_phase_started")]
    AssistantFusionPhaseStarted(AssistantFusionPhaseStartedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "assistant.fusion_phase_activity")]
    AssistantFusionPhaseActivity(AssistantFusionPhaseActivityData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "assistant.fusion_phase_completed")]
    AssistantFusionPhaseCompleted(AssistantFusionPhaseCompletedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "assistant.fusion_phase_failed")]
    AssistantFusionPhaseFailed(AssistantFusionPhaseFailedData),
    #[serde(rename = "assistant.server_tool_progress")]
    AssistantServerToolProgress(AssistantServerToolProgressData),
    #[serde(rename = "assistant.reasoning")]
    AssistantReasoning(AssistantReasoningData),
    #[serde(rename = "assistant.reasoning_delta")]
    AssistantReasoningDelta(AssistantReasoningDeltaData),
    #[serde(rename = "assistant.tool_call_delta")]
    AssistantToolCallDelta(AssistantToolCallDeltaData),
    #[serde(rename = "assistant.streaming_delta")]
    AssistantStreamingDelta(AssistantStreamingDeltaData),
    #[serde(rename = "assistant.message")]
    AssistantMessage(AssistantMessageData),
    #[serde(rename = "assistant.message_start")]
    AssistantMessageStart(AssistantMessageStartData),
    #[serde(rename = "assistant.message_delta")]
    AssistantMessageDelta(AssistantMessageDeltaData),
    #[serde(rename = "assistant.turn_end")]
    AssistantTurnEnd(AssistantTurnEndData),
    #[serde(rename = "assistant.idle")]
    AssistantIdle(AssistantIdleData),
    #[serde(rename = "assistant.usage")]
    AssistantUsage(AssistantUsageData),
    #[serde(rename = "prompt_cache_break")]
    PromptCacheBreak(PromptCacheBreakData),
    #[serde(rename = "model.call_failure")]
    ModelCallFailure(ModelCallFailureData),
    #[serde(rename = "model.call_final_result")]
    ModelCallFinalResult(ModelCallFinalResultData),
    #[serde(rename = "model.call_finished")]
    ModelCallFinished(ModelCallFinishedData),
    #[serde(rename = "model.call_start")]
    ModelCallStart(ModelCallStartData),
    #[serde(rename = "abort")]
    Abort(AbortData),
    #[serde(rename = "tool.user_requested")]
    ToolUserRequested(ToolUserRequestedData),
    #[serde(rename = "tool.execution_start")]
    ToolExecutionStart(ToolExecutionStartData),
    #[serde(rename = "tool.shell_output")]
    ToolShellOutput(ToolShellOutputData),
    #[serde(rename = "tool.execution_progress")]
    ToolExecutionProgress(ToolExecutionProgressData),
    #[serde(rename = "tool.execution_complete")]
    ToolExecutionComplete(ToolExecutionCompleteData),
    #[serde(rename = "tool_search.activated")]
    ToolSearchActivated(ToolSearchActivatedData),
    #[serde(rename = "skill.invoked")]
    SkillInvoked(SkillInvokedData),
    #[serde(rename = "skill.invoked_ref")]
    SkillInvokedRef(SkillInvokedRefData),
    #[serde(rename = "skill.context_delivered")]
    SkillContextDelivered(SkillContextDeliveredData),
    #[serde(rename = "skill.context_delivered_ref")]
    SkillContextDeliveredRef(SkillContextDeliveredRefData),
    #[serde(rename = "sandbox.decision")]
    SandboxDecision(SandboxDecisionData),
    #[serde(rename = "subagent.started")]
    SubagentStarted(SubagentStartedData),
    #[serde(rename = "subagent.configured")]
    SubagentConfigured(SubagentConfiguredData),
    #[serde(rename = "subagent.completed")]
    SubagentCompleted(SubagentCompletedData),
    #[serde(rename = "subagent.failed")]
    SubagentFailed(SubagentFailedData),
    #[serde(rename = "subagent.selected")]
    SubagentSelected(SubagentSelectedData),
    #[serde(rename = "subagent.deselected")]
    SubagentDeselected(SubagentDeselectedData),
    #[serde(rename = "hook.start")]
    HookStart(HookStartData),
    #[serde(rename = "hook.end")]
    HookEnd(HookEndData),
    #[serde(rename = "hook.progress")]
    HookProgress(HookProgressData),
    #[serde(rename = "session.binary_asset")]
    SessionBinaryAsset(SessionBinaryAssetData),
    #[serde(rename = "system.message")]
    SystemMessage(SystemMessageData),
    #[serde(rename = "instruction.update")]
    InstructionUpdate(InstructionUpdateData),
    #[serde(rename = "system.notification")]
    SystemNotification(SystemNotificationData),
    #[serde(rename = "permission.requested")]
    PermissionRequested(PermissionRequestedData),
    #[serde(rename = "permission.completed")]
    PermissionCompleted(PermissionCompletedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "permission.carriedForward")]
    PermissionCarriedForward(PermissionCarriedForwardData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "permission.messageAuthorization")]
    PermissionMessageAuthorization(PermissionMessageAuthorizationData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "permission.messageAuthorizationRead")]
    PermissionMessageAuthorizationRead(PermissionMessageAuthorizationReadData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "permission.messageAuthorizationDegraded")]
    PermissionMessageAuthorizationDegraded(PermissionMessageAuthorizationDegradedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "permission.assentDetected")]
    PermissionAssentDetected(PermissionAssentDetectedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "permission.contextualAuthorization")]
    PermissionContextualAuthorization(PermissionContextualAuthorizationData),
    #[serde(rename = "user_input.requested")]
    UserInputRequested(UserInputRequestedData),
    #[serde(rename = "user_input.completed")]
    UserInputCompleted(UserInputCompletedData),
    #[serde(rename = "elicitation.requested")]
    ElicitationRequested(ElicitationRequestedData),
    #[serde(rename = "elicitation.completed")]
    ElicitationCompleted(ElicitationCompletedData),
    #[serde(rename = "sampling.requested")]
    SamplingRequested(SamplingRequestedData),
    #[serde(rename = "sampling.completed")]
    SamplingCompleted(SamplingCompletedData),
    #[serde(rename = "mcp.oauth_required")]
    McpOauthRequired(McpOauthRequiredData),
    #[serde(rename = "mcp.oauth_completed")]
    McpOauthCompleted(McpOauthCompletedData),
    #[serde(rename = "mcp.oauth_recovery_completed")]
    McpOauthRecoveryCompleted(McpOauthRecoveryCompletedData),
    #[serde(rename = "mcp.headers_refresh_required")]
    McpHeadersRefreshRequired(McpHeadersRefreshRequiredData),
    #[serde(rename = "mcp.headers_refresh_completed")]
    McpHeadersRefreshCompleted(McpHeadersRefreshCompletedData),
    #[serde(rename = "session.custom_notification")]
    SessionCustomNotification(SessionCustomNotificationData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "ui.ephemeral_query")]
    UiEphemeralQuery(UiEphemeralQueryData),
    #[serde(rename = "external_tool.requested")]
    ExternalToolRequested(ExternalToolRequestedData),
    #[serde(rename = "external_tool.completed")]
    ExternalToolCompleted(ExternalToolCompletedData),
    #[serde(rename = "command.queued")]
    CommandQueued(CommandQueuedData),
    #[serde(rename = "command.execute")]
    CommandExecute(CommandExecuteData),
    #[serde(rename = "command.completed")]
    CommandCompleted(CommandCompletedData),
    #[serde(rename = "auto_mode_switch.requested")]
    AutoModeSwitchRequested(AutoModeSwitchRequestedData),
    #[serde(rename = "auto_mode_switch.completed")]
    AutoModeSwitchCompleted(AutoModeSwitchCompletedData),
    #[serde(rename = "auto_mode_recovery_consent.requested")]
    AutoModeRecoveryConsentRequested(AutoModeRecoveryConsentRequestedData),
    #[serde(rename = "auto_mode_recovery_consent.completed")]
    AutoModeRecoveryConsentCompleted(AutoModeRecoveryConsentCompletedData),
    #[serde(rename = "auto_mode_recovery.outcome")]
    AutoModeRecoveryOutcome(AutoModeRecoveryOutcomeData),
    #[serde(rename = "session_limits_exhausted.requested")]
    SessionLimitsExhaustedRequested(SessionLimitsExhaustedRequestedData),
    #[serde(rename = "session_limits_exhausted.completed")]
    SessionLimitsExhaustedCompleted(SessionLimitsExhaustedCompletedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.auto_mode_resolved")]
    SessionAutoModeResolved(SessionAutoModeResolvedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.escalated")]
    SessionEscalated(SessionEscalatedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.escalation_reset")]
    SessionEscalationReset(SessionEscalationResetData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.managed_plugin_progress")]
    SessionManagedPluginProgress(SessionManagedPluginProgressData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.managed_settings_resolved")]
    SessionManagedSettingsResolved(SessionManagedSettingsResolvedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.managed_settings_enforced")]
    SessionManagedSettingsEnforced(SessionManagedSettingsEnforcedData),
    #[serde(rename = "commands.changed")]
    CommandsChanged(CommandsChangedData),
    #[serde(rename = "capabilities.changed")]
    CapabilitiesChanged(CapabilitiesChangedData),
    #[serde(rename = "exit_plan_mode.requested")]
    ExitPlanModeRequested(ExitPlanModeRequestedData),
    #[serde(rename = "exit_plan_mode.completed")]
    ExitPlanModeCompleted(ExitPlanModeCompletedData),
    #[serde(rename = "human_response.recorded")]
    HumanResponseRecorded(HumanResponseRecordedData),
    #[serde(rename = "session.tools_updated")]
    SessionToolsUpdated(SessionToolsUpdatedData),
    #[serde(rename = "session.background_tasks_changed")]
    SessionBackgroundTasksChanged(SessionBackgroundTasksChangedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "workflow.run_updated")]
    WorkflowRunUpdated(WorkflowRunUpdatedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "workflow.run_started")]
    WorkflowRunStarted(WorkflowRunStartedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "workflow.run_settled")]
    WorkflowRunSettled(WorkflowRunSettledData),
    #[serde(rename = "session.skills_loaded")]
    SessionSkillsLoaded(SessionSkillsLoadedData),
    #[serde(rename = "session.custom_agents_updated")]
    SessionCustomAgentsUpdated(SessionCustomAgentsUpdatedData),
    #[serde(rename = "session.mcp_servers_loaded")]
    SessionMcpServersLoaded(SessionMcpServersLoadedData),
    #[serde(rename = "session.mcp_server_status_changed")]
    SessionMcpServerStatusChanged(SessionMcpServerStatusChangedData),
    #[serde(rename = "session.mcp_server_tools_loaded")]
    SessionMcpServerToolsLoaded(SessionMcpServerToolsLoadedData),
    #[serde(rename = "session.mcp_server_removed")]
    SessionMcpServerRemoved(SessionMcpServerRemovedData),
    #[serde(rename = "session.mcp_server_needs_reconnect")]
    SessionMcpServerNeedsReconnect(SessionMcpServerNeedsReconnectData),
    #[serde(rename = "mcp.tools.list_changed")]
    McpToolsListChanged(McpToolsListChangedData),
    #[serde(rename = "mcp.resources.list_changed")]
    McpResourcesListChanged(McpResourcesListChangedData),
    #[serde(rename = "mcp.prompts.list_changed")]
    McpPromptsListChanged(McpPromptsListChangedData),
    #[serde(rename = "session.extensions_loaded")]
    SessionExtensionsLoaded(SessionExtensionsLoadedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.canvas.opened")]
    SessionCanvasOpened(SessionCanvasOpenedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.canvas.registry_changed")]
    SessionCanvasRegistryChanged(SessionCanvasRegistryChangedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.canvas.closed")]
    SessionCanvasClosed(SessionCanvasClosedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.canvas.unavailable")]
    SessionCanvasUnavailable(SessionCanvasUnavailableData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.canvas.recorded")]
    SessionCanvasRecorded(SessionCanvasRecordedData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "session.canvas.removed")]
    SessionCanvasRemoved(SessionCanvasRemovedData),
    #[serde(rename = "session.extensions.attachments_pushed")]
    SessionExtensionsAttachmentsPushed(SessionExtensionsAttachmentsPushedData),
    #[serde(rename = "mcp_app.tool_call_complete")]
    McpAppToolCallComplete(McpAppToolCallCompleteData),
    #[doc = experimental_type_docs!()]
    #[serde(rename = "next_action_prediction.changed")]
    NextActionPredictionChanged(NextActionPredictionChangedData),
}

/// A session event with typed data payload.
///
/// The common event fields (id, timestamp, parentId, ephemeral, agentId)
/// are available directly. The event-specific data is in the `payload`
/// field as a [`SessionEventData`] enum.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypedSessionEvent {
    /// Unique event identifier (UUID v4).
    pub id: String,
    /// ISO 8601 timestamp when the event was created.
    pub timestamp: String,
    /// ID of the preceding event in the chain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    /// When true, the event is transient and not persisted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral: Option<bool>,
    /// Sub-agent instance identifier. Absent for events from the root /
    /// main agent and session-level events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    /// The typed event payload (discriminated by event type).
    #[serde(flatten)]
    pub payload: SessionEventData,
}

wire_struct! {
    /// Read-only sandbox state after a live session policy transition.
    pub struct SessionSandboxStateChangedData {
        /// Whether queued sandbox bypass requests may use the session opt-out.
        "autoApproveBypass" => pub auto_approve_bypass: bool,
        /// Effective sandbox configuration, including the current managed floor.
        "config" => pub config: serde_json::Value,
        /// Exact runtime attribution of the effective sandbox choice.
        "configSource" => pub config_source: String,
        /// Whether this session holds an authorized or local session opt-out.
        "disabledForSession" => pub disabled_for_session: bool,
        /// Runtime incarnation of the live session.
        "incarnation" => pub incarnation: i64,
        /// Monotonic revision of this live session's sandbox projection.
        "revision" => pub revision: i64,
        /// Explicit session enable choice, when one exists.
        "sessionOverride" => pub session_override: Option<bool>,
    }

    /// Read-only sandbox state after a live session policy transition.
    ///
    /// Expanded projection for the existing `Client::call` API. It includes fields added after `SessionSandboxStateChangedData` was published.
    #[non_exhaustive]
    pub struct SessionSandboxStateChangedDataDetails {
        /// Whether queued sandbox bypass requests may use the session opt-out.
        "autoApproveBypass" => pub auto_approve_bypass: bool,
        /// Revision of explicit session choices, unchanged by policy refreshes.
        "choiceRevision" if is_none => pub choice_revision: Option<i64>,
        /// Effective sandbox configuration, including the current managed floor.
        "config" => pub config: serde_json::Value,
        /// Exact runtime attribution of the effective sandbox choice.
        "configSource" => pub config_source: String,
        /// Whether this session holds an authorized or local session opt-out.
        "disabledForSession" => pub disabled_for_session: bool,
        /// Runtime incarnation of the live session.
        "incarnation" => pub incarnation: i64,
        /// Monotonic revision of this live session's sandbox projection.
        "revision" => pub revision: i64,
        /// Explicit session enable choice, when one exists.
        "sessionOverride" => pub session_override: Option<bool>,
    }

    /// An IDE connection on the runtime host.
    pub struct IdeConnectedInfo {
        /// IDE display name.
        "ideName" => pub ide_name: String,
        /// IDE lock file path on the runtime host.
        "lockFilePath" => pub lock_file_path: String,
        /// IDE process identifier on the runtime host.
        "pid" => pub pid: i64,
        /// Registered MCP server name.
        "serverName" => pub server_name: String,
        /// Absolute workspace path on the runtime host.
        "workspaceFolder" => pub workspace_folder: String,
    }

    /// A zero-based location in an IDE document.
    pub struct IdePosition {
        /// Zero-based character offset.
        "character" => pub character: f64,
        /// Zero-based line number.
        "line" => pub line: f64,
    }

    /// The active selection range in an IDE document.
    pub struct IdeSelectionRange {
        /// End position.
        "end" => pub end: IdePosition,
        /// Whether the selection contains no text.
        "isEmpty" => pub is_empty: bool,
        /// Start position.
        "start" => pub start: IdePosition,
    }

    /// A validated live IDE selection.
    pub struct IdeSelection {
        /// Whether the selection is current.
        "current" if is_none => pub current: Option<bool>,
        /// Document path on the runtime host.
        "filePath" => pub file_path: String,
        /// Document URL supplied by the IDE.
        "fileUrl" => pub file_url: String,
        /// Selection endpoints and empty state.
        "selection" => pub selection: IdeSelectionRange,
        /// Selected document text.
        "text" => pub text: String,
    }

    /// Session event "ide.connection_changed". Live IDE state. This state never restores a connection from session history.
    pub struct IdeConnectionChangedData {
        /// Currently available IDE, absent during an outage.
        "connectedIde" if is_none => pub connected_ide: Option<IdeConnectedInfo>,
        /// IDE whose tool definitions remain registered, including during an outage.
        "retainedIde" if is_none => pub retained_ide: Option<IdeConnectedInfo>,
        /// Latest observed selection, absent after disconnect.
        "selection" if is_none => pub selection: Option<IdeSelection>,
    }

    /// Session event "ide.selection_changed". A validated selection from the live IDE, or an explicit clear.
    pub struct IdeSelectionChangedData {
        /// Selection path, text, and source range, or null when the selection is cleared.
        "selection" => pub selection: Option<IdeSelection>,
    }

    /// The endpoints of an IDE file reference.
    pub struct IdeRange {
        /// End position.
        "end" => pub end: IdePosition,
        /// Start position.
        "start" => pub start: IdePosition,
    }

    /// A validated IDE request to attach a file or selected text.
    pub struct IdeFileReference {
        /// Document path on the runtime host.
        "filePath" => pub file_path: String,
        /// Document URL supplied by the IDE.
        "fileUrl" => pub file_url: String,
        /// Selected text, or null for a whole file.
        "selectedText" => pub selected_text: Option<String>,
        /// Selected range, or null for a whole file.
        "selection" => pub selection: Option<IdeRange>,
    }

    /// Session event "ide.add_file_reference". An IDE request to attach a file or selection to the composer.
    pub struct IdeAddFileReferenceData {
        /// Validated file reference or selected range.
        "reference" => pub reference: IdeFileReference,
    }

    /// Session event "ide.elicitation_complete". An IDE elicitation completion notification.
    pub struct IdeElicitationCompleteData {
        /// Elicitation identifier returned by the IDE.
        "elicitationId" => pub elicitation_id: String,
    }

    /// Session event "session.journal_link". Links a standalone replay head to its complete preceding numbered journal archive.
    pub struct SessionJournalLinkData {
        /// Numbered predecessor filename in the same session directory.
        "previousFile" => pub previous_file: String,
        /// Session owning this journal chain.
        "sessionId" => pub session_id: SessionId,
        /// Journal checkpoint format version.
        "version" => pub version: i64,
    }

    /// Working directory and git context at session start
    pub struct WorkingDirectoryContext {
        /// Base commit of current git branch at session start time
        "baseCommit" if is_none => pub base_commit: Option<String>,
        /// Current git branch name
        "branch" if is_none => pub branch: Option<String>,
        /// Current working directory path
        "cwd" => pub cwd: String,
        /// Root directory of the git repository, resolved via git rev-parse
        "gitRoot" if is_none => pub git_root: Option<String>,
        /// Head commit of current git branch at session start time
        "headCommit" if is_none => pub head_commit: Option<String>,
        /// Hosting platform type of the repository (github or ado)
        "hostType" if is_none => pub host_type: Option<WorkingDirectoryContextHostType>,
        /// Set on the immediate preliminary event of a working-directory change, before the git context is resolved. A settled follow-up event (enriched with git context, or cwd-only for a non-repository) is always emitted afterward, so observers may defer to it. Absent on standalone/final events (e.g. relay context changes).
        "pendingGitContext" if is_none => pub pending_git_context: Option<bool>,
        /// Repository identifier derived from the git remote URL ("owner/name" for GitHub, "org/project/repo" for Azure DevOps)
        "repository" if is_none => pub repository: Option<String>,
        /// Raw host string from the git remote URL (e.g. "github.com", "mycompany.ghe.com", "dev.azure.com")
        "repositoryHost" if is_none => pub repository_host: Option<String>,
    }

    /// Per-session configuration for the built-in GitHub MCP server
    pub struct GitHubMcpToolConfig {
        /// Additional GitHub MCP tools requested by the session
        "additionalTools" if is_none => pub additional_tools: Option<Vec<String>>,
        /// Additional GitHub MCP toolsets requested by the session
        "additionalToolsets" if is_none => pub additional_toolsets: Option<Vec<String>>,
        /// Whether to use the read-write endpoint and request all toolsets
        "enableAllTools" if is_none => pub enable_all_tools: Option<bool>,
        /// Whether to request the GitHub MCP insiders build
        "enableInsidersMode" if is_none => pub enable_insiders_mode: Option<bool>,
    }
}

experimental_wire! { wire_struct;
    /// Service tier preference for the session's model requests. The preference persists across model switches and resume. `flex` applies only to requests whose resolved model advertises it in `supportedServiceTiers`; other requests use the standard tier and the session emits a `service_tier_unsupported` warning when the effective tier changes. Auxiliary requests such as compaction and title generation always use the standard tier.
    pub struct ServiceTierOptions {
        /// Tier to retry a request on when flex capacity stays unavailable past `timeoutSeconds`. Only `default` is accepted. The runtime retries just that request on the standard tier, emits an ephemeral `session.info` with `infoType: "service_tier_fallback"` in root sessions, and continues the run; the preference stays `flex`, so later requests use flex again. When omitted, the request fails with a `capacity` error instead. Ignored for the standard tier.
        "fallbackTier" if is_none => pub fallback_tier: Option<ServiceTier>,
        /// Requested service tier. `default` turns flex processing off.
        "tier" => pub tier: ServiceTier,
        /// Maximum time, in seconds, a request may keep retrying while flex capacity is unavailable, measured from the first refusal and including the refused requests as well as the waits between them; it restarts after any other outcome. Defaults to 300 when omitted. Ignored for the standard tier. A flex turn can run far longer than the 60-second default `sendAndWait` timeout; that timeout only stops waiting and does not abort the turn, so pass a longer timeout or listen for `session.idle`.
        "timeoutSeconds" if is_none => pub timeout_seconds: Option<i64>,
    }
}

wire_struct! {
    /// Optional session limits.
    pub struct SessionLimitsConfig {
        /// Maximum AI Credits allowed across the session's current accounting window. When setting a limit, the value must be at least 30 and greater than the AI Credits the session has already used.
        "maxAiCredits" if is_none => pub max_ai_credits: Option<f64>,
    }

    /// Session event "session.start". Session initialization metadata including context and configuration
    pub struct SessionStartData {
        /// Whether the session was already in use by another client at start time
        "alreadyInUse" if is_none => pub already_in_use: Option<bool>,
        /// Auto routing preference selected at session creation time
        "autoTier" if is_none => pub auto_tier: Option<AutoTier>,
        /// True when autoTier is a managed-policy default. Omitted for user-authored and legacy values.
        "autoTierManaged" if is_none => pub auto_tier_managed: Option<bool>,
        /// Working directory and git context at session start
        "context" if is_none => pub context: Option<WorkingDirectoryContext>,
        /// Context tier selected at session creation time for models with tiered context pricing; null when no tier is selected (e.g., non-tiered model)
        "contextTier" if is_none => pub context_tier: Option<ContextTier>,
        /// True when contextTier is a managed-policy default. Omitted for user-authored and legacy values.
        "contextTierManaged" if is_none => pub context_tier_managed: Option<bool>,
        /// Version string of the Copilot application
        "copilotVersion" => pub copilot_version: String,
        /// When set, identifies a parent session whose context this session continues — e.g., a detached headless rem-agent run launched on the parent's interactive shutdown. Telemetry from this session is reported under the parent's session_id.
        "detachedFromSpawningParentSessionId" if is_none => pub detached_from_spawning_parent_session_id: Option<String>,
        /// Per-session GitHub MCP override persisted for cold resume
        "githubMcpToolConfig" if is_none => pub github_mcp_tool_config: Option<GitHubMcpToolConfig>,
        /// Default maximum logical model turns per request.
        "maxToolTurns" if is_none => pub max_tool_turns: Option<i64>,
        /// Identifier of the software producing the events (e.g., "copilot-agent")
        "producer" => pub producer: String,
        /// Provider of selectedModel at creation time, when explicitly selected.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Credential-free effective model routing policy restored on cold resume.
        "providerRouting" if is_none => pub provider_routing: Option<serde_json::Value>,
        /// Reasoning effort level used for model calls, if applicable (e.g. "none", "low", "medium", "high", "xhigh", "max")
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// True when the reasoning effort is a managed-policy default bound to reasoningEffortModel. Omitted for agent-authored, user-authored, independent, and legacy effort.
        "reasoningEffortManaged" if is_none => pub reasoning_effort_managed: Option<bool>,
        /// Model that owns effort embedded in an authored model selection. Omitted for independent reasoning-effort overrides and legacy events.
        "reasoningEffortModel" if is_none => pub reasoning_effort_model: Option<String>,
        /// Reasoning summary mode used for model calls, if applicable (e.g. "none", "concise", "detailed")
        "reasoningSummary" if is_none => pub reasoning_summary: Option<ReasoningSummary>,
        /// Whether this session supports remote steering via GitHub
        "remoteSteerable" if is_none => pub remote_steerable: Option<bool>,
        /// Model selected at session creation time, if any
        "selectedModel" if is_none => pub selected_model: Option<String>,
        /// Service tier preference selected at session creation time. Omitted when no preference is set.
        #[doc = experimental_type_docs!()]
        "serviceTier" if is_none => pub service_tier: Option<ServiceTierOptions>,
        /// Unique identifier for the session
        "sessionId" => pub session_id: SessionId,
        /// Session limits configured at session creation time, if any
        "sessionLimits" if is_none => pub session_limits: Option<SessionLimitsConfig>,
        /// ISO 8601 timestamp when the session was created
        "startTime" => pub start_time: String,
        /// Output verbosity level used for model calls, if applicable (e.g. "low", "medium", "high")
        "verbosity" if is_none => pub verbosity: Option<Verbosity>,
        /// Schema version number for the session event format
        "version" => pub version: i64,
    }

    /// Session event "session.resume". Session resume metadata including current context and event count
    pub struct SessionResumeData {
        /// Whether the session was already in use by another client at resume time
        "alreadyInUse" if is_none => pub already_in_use: Option<bool>,
        /// Auto routing preference active at resume time
        "autoTier" if is_none => pub auto_tier: Option<AutoTier>,
        /// True when autoTier is a managed-policy default. Omitted for user-authored and legacy values.
        "autoTierManaged" if is_none => pub auto_tier_managed: Option<bool>,
        /// Updated working directory and git context at resume time
        "context" if is_none => pub context: Option<WorkingDirectoryContext>,
        /// Context tier currently selected at resume time; null when no tier is active
        "contextTier" if is_none => pub context_tier: Option<ContextTier>,
        /// True when contextTier is a managed-policy default. Omitted for user-authored and legacy values.
        "contextTierManaged" if is_none => pub context_tier_managed: Option<bool>,
        /// When true, tool calls and permission requests left in flight by the previous session lifetime remain pending after resume and the agentic loop awaits their results. User sends are queued behind the pending work until all such requests reach a terminal state. When false or omitted, pending work is normally marked as interrupted unless the resume passively joined live work owned by another client; sessionWasActive distinguishes that case.
        "continuePendingWork" if is_none => pub continue_pending_work: Option<bool>,
        /// Total number of persisted events in the session at the time of resume
        "eventCount" => pub event_count: i64,
        /// On-disk byte size of the session's persisted events.jsonl file at resume time; omitted when the file does not exist or cannot be stat'd
        "eventsFileSizeBytes" if is_none => pub events_file_size_bytes: Option<i64>,
        /// Default maximum logical model turns per request, when changed on resume.
        "maxToolTurns" if is_none => pub max_tool_turns: Option<i64>,
        /// Provider of selectedModel at resume time, when explicitly selected.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Credential-free effective model routing policy restored on cold resume.
        "providerRouting" if is_none => pub provider_routing: Option<serde_json::Value>,
        /// Reasoning effort level used for model calls, if applicable (e.g. "none", "low", "medium", "high", "xhigh", "max")
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// True when the reasoning effort is a managed-policy default bound to reasoningEffortModel. Omitted for agent-authored, user-authored, independent, and legacy effort.
        "reasoningEffortManaged" if is_none => pub reasoning_effort_managed: Option<bool>,
        /// Model that owns effort embedded in an authored model selection. Omitted for independent reasoning-effort overrides and legacy events.
        "reasoningEffortModel" if is_none => pub reasoning_effort_model: Option<String>,
        /// Reasoning summary mode used for model calls, if applicable (e.g. "none", "concise", "detailed")
        "reasoningSummary" if is_none => pub reasoning_summary: Option<ReasoningSummary>,
        /// Whether this session supports remote steering via GitHub
        "remoteSteerable" if is_none => pub remote_steerable: Option<bool>,
        /// Whether this resume kept the reasoning that Copilot's Responses API produced on earlier assistant messages in the history it replays. Replaying this event later reapplies the same choice, so the history is rebuilt as it was sent. Omitted for a resume that joined live work, and by resumes recorded before this field existed, which removed that reasoning.
        "responsesReasoningKept" if is_none => pub responses_reasoning_kept: Option<bool>,
        /// True when the COPILOT_STRIP_REASONING_ON_RESUME environment override, rather than the runtime's default for this session, decided responsesReasoningKept. Omitted otherwise.
        "responsesReasoningOverridden" if is_none => pub responses_reasoning_overridden: Option<bool>,
        /// ISO 8601 timestamp when the session was resumed
        "resumeTime" => pub resume_time: String,
        /// Model currently selected at resume time
        "selectedModel" if is_none => pub selected_model: Option<String>,
        /// Service tier preference in effect at resume time. Omitted when no preference is set or in older session histories.
        #[doc = experimental_type_docs!()]
        "serviceTier" if is_none => pub service_tier: Option<ServiceTierOptions>,
        /// Session limits currently configured at resume time; null when no limits are active
        "sessionLimits" if is_none => pub session_limits: Option<SessionLimitsConfig>,
        /// True when this resume passively joined a session that already had live work running in the runtime - an agent turn, a native queue run, a queued resume continuation, or an in-flight send (for example, an extension joining a session another client was actively driving). False (or omitted) when the session had no live work or when the resume explicitly abandoned pending work, including cold resumes and suspended sessions that remain resident in memory.
        "sessionWasActive" if is_none => pub session_was_active: Option<bool>,
        /// Output verbosity level used for model calls, if applicable (e.g. "low", "medium", "high")
        "verbosity" if is_none => pub verbosity: Option<Verbosity>,
    }

    /// Session event "session.remote_steerable_changed". Notifies that the session's remote steering capability has changed
    pub struct SessionRemoteSteerableChangedData {
        /// Whether this session now supports remote steering via GitHub
        "remoteSteerable" => pub remote_steerable: bool,
    }

    /// Session event "session.error". Session error details for timeline display. Request-correlated completion RPC failures carry the terminal error's same fields in their error data, with stack and completionEventId. errorCode is an optional runtime or Copilot API classification, not a closed enum; clients must tolerate unknown values. CAPI HTTP 429 normalizes missing or unknown codes to rate_limited, while HTTP 402 forwards upstream codes or omits an absent code. Direct BYOK provider codes use the separate providerErrorCode field. A code alone does not define remediation or retry policy.
    pub struct SessionErrorData {
        /// Typed DLP block, set only when providerErrorCode is a known DLP code. Classified from the exact code, never from the message or HTTP status. Other provider codes remain in providerErrorCode.
        "dlpBlock" if is_none => pub dlp_block: Option<DlpBlockKind>,
        /// Only set on `errorType: "rate_limit"`. When `true`, the runtime will follow this error with an `auto_mode_switch.requested` event (or silently switch if `continueOnAutoMode` is enabled). UI clients can use this flag to suppress duplicate rendering of the rate-limit error when they show their own auto-mode-switch prompt.
        "eligibleForAutoSwitch" if is_none => pub eligible_for_auto_switch: Option<bool>,
        /// Optional fine-grained runtime or Copilot API classification; an extensible string, not a closed enum. May be absent; clients must tolerate unknown values. Runtime-local codes include `ai_credit_soft_cap_exhausted` (`errorType: "session_limits"`) and `no_account` (`errorType: "authentication"`): the session has no account, or no credential resolves for its account, so no request was sent. Session RPC rejections for the same state carry `no_account` in their error data. Policy codes include `misalignment_policy_violation` and `cyber_policy`. `flex_capacity_unavailable` (`errorType: "capacity"`) means the flex service tier had no capacity within the session's wait budget; the service-tier preference is unchanged. CAPI rate limits normalize missing or unknown codes to `rate_limited`; recognized codes also include `user_model_rate_limited`, `user_global_rate_limited`, `user_weekly_rate_limited`, and `integration_rate_limited`. HTTP 402 quota failures forward upstream codes, including unknown values, or omit the field if no code is available. Other terminal CAPI query failures expose only reviewed codes. Direct BYOK provider codes use providerErrorCode instead. A code alone does not define remediation or retry policy.
        "errorCode" if is_none => pub error_code: Option<String>,
        /// Category of error (e.g., "authentication", "authorization", "policy", "quota", "rate_limit", "capacity", "context_limit", "query")
        "errorType" => pub error_type: String,
        /// Human-readable error message
        "message" => pub message: String,
        /// Original root user-message ID of the failed request, including failures before user.message is emitted. Absent for session-wide errors or legacy hosts.
        "originatingMessageId" if is_none => pub originating_message_id: Option<String>,
        /// GitHub request tracing ID (x-github-request-id header) for correlating with server-side logs
        "providerCallId" if is_none => pub provider_call_id: Option<String>,
        /// Exact error code from the model endpoint's structured error envelope (Copilot API, BYOK, or another provider), preserved verbatim when available; unset otherwise. Unlike errorCode, this is not a runtime or Copilot API classification and does not imply a remediation or retry policy.
        "providerErrorCode" if is_none => pub provider_error_code: Option<String>,
        /// Sanitized provider-defined error parameter preserved from a structured upstream error envelope, when available.
        "providerErrorParam" if is_none => pub provider_error_param: Option<String>,
        /// Provider-defined error type preserved from a structured upstream error envelope, when available (for example, `invalid_request_error`).
        "providerErrorType" if is_none => pub provider_error_type: Option<String>,
        /// What the user must do to recover, when the runtime knows of an action. The `message` never names a client affordance, so a client that offers one — a slash command, a settings pane, a link — renders it from this value.
        "remediation" if is_none => pub remediation: Option<RemediationAction>,
        /// Seconds the provider suggested waiting before retrying, when it supplied one. Set on `errorCode: "flex_capacity_unavailable"` when the flex service tier had no capacity within the wait budget.
        "retryAfterSeconds" if is_none => pub retry_after_seconds: Option<f64>,
        /// Copilot service request ID (x-copilot-service-request-id header) for CAPI log correlation
        "serviceRequestId" if is_none => pub service_request_id: Option<String>,
        /// Error stack trace, when available
        "stack" if is_none => pub stack: Option<String>,
        /// HTTP status code from the upstream request, if applicable
        "statusCode" if is_none => pub status_code: Option<i32>,
        /// Identifier of the agent-loop turn whose model call failed, matching that turn's assistant.turn_start turnId within the request named by originatingMessageId. Absent when the failure happened outside a model turn.
        "turnId" if is_none => pub turn_id: Option<String>,
        /// Optional URL associated with this error that the user can open in a browser
        "url" if is_none => pub url: Option<String>,
    }

    /// Session event "session.idle". Payload indicating the session is idle with no background agents or attached shell commands in flight
    pub struct SessionIdleData {
        /// True when the preceding agentic loop was cancelled via abort signal
        "aborted" if is_none => pub aborted: Option<bool>,
        /// The session mode the agent was operating in when it went idle, when the mode is known. Lets turn-scoped consumers distinguish an autopilot continuation boundary (where the agent keeps working after this idle) from a genuine turn completion.
        "mode" if is_none => pub mode: Option<SessionMode>,
    }

    /// Session event "session.autopilot_stopped". The runtime has stopped continuing one Autopilot request. Attached background work may remain active; this is not session-wide idle.
    pub struct SessionAutopilotStoppedData {
        /// The terminal policy reason, such as task_complete, aborted, error, or background_timeout.
        "reason" => pub reason: String,
        /// Original root user message ID for this request, absent when no root request is available.
        "requestId" if is_none => pub request_id: Option<RequestId>,
    }

    /// Session event "session.title_changed". Session title change payload containing the new display title
    pub struct SessionTitleChangedData {
        /// The new display title for the session
        "title" => pub title: String,
    }

    /// Session event "session.schedule_created". Scheduled prompt registered via /every or /after
    pub struct SessionScheduleCreatedData {
        /// Absolute fire time (epoch milliseconds) for a one-shot calendar schedule
        "at" if is_none => pub at: Option<i64>,
        /// 5-field cron expression for a recurring calendar schedule, evaluated in `tz`
        "cron" if is_none => pub cron: Option<String>,
        /// Optional user-facing label shown in the timeline instead of the actual prompt (e.g. `/skill-name args` when the prompt is a skill invocation expansion)
        "displayPrompt" if is_none => pub display_prompt: Option<String>,
        /// Sequential id assigned to the scheduled prompt within the session
        "id" => pub id: i64,
        /// Interval between ticks in milliseconds (relative-interval schedules)
        "intervalMs" if is_none => pub interval_ms: Option<i64>,
        /// Who created the schedule (`user` or `model`). Persisted so a resumed session keeps gating non-user schedules from firing skills that opted out of model invocation. Absent on entries created before this field existed; a missing origin fails closed (treated the same as a non-user origin), so such a schedule may not resolve a `disable-model-invocation` skill.
        "origin" if is_none => pub origin: Option<ScheduleOrigin>,
        /// Prompt text that gets enqueued on every tick
        "prompt" => pub prompt: String,
        /// Whether the schedule re-arms after each tick (`/every`) or fires once (`/after`)
        "recurring" if is_none => pub recurring: Option<bool>,
        /// True for a self-paced (`dynamic`) schedule: no fixed cadence; the model arms each next run via the `manage_schedule` `wakeup` action. `nextRunAt` is model-controlled rather than auto-computed.
        "selfPaced" if is_none => pub self_paced: Option<bool>,
        /// IANA timezone the `cron` expression is evaluated in
        "tz" if is_none => pub tz: Option<String>,
    }

    /// Session event "session.schedule_cancelled". Scheduled prompt cancelled from the schedule manager dialog
    pub struct SessionScheduleCancelledData {
        /// Id of the scheduled prompt that was cancelled
        "id" => pub id: i64,
    }

    /// Session event "session.schedule_rearmed". Self-paced schedule re-armed for its next run
    pub struct SessionScheduleRearmedData {
        /// Id of the self-paced schedule that was re-armed
        "id" => pub id: i64,
        /// Absolute time (epoch milliseconds) the model armed the next run to fire
        "nextRunAt" => pub next_run_at: i64,
    }

    /// Session event "session.autopilot_objective_changed". Autopilot objective state file operation details indicating what changed
    pub struct SessionAutopilotObjectiveChangedData {
        /// Current autopilot objective id, if one exists
        "id" if is_none => pub id: Option<i64>,
        /// The type of operation performed on the autopilot objective state file
        "operation" => pub operation: AutopilotObjectiveChangedOperation,
        /// Current autopilot objective status, if one exists
        "status" if is_none => pub status: Option<AutopilotObjectiveChangedStatus>,
    }

    /// Original request-level and effective conversation reasoning effort for a provider history boundary; the historical type name is retained for compatibility
    pub struct ResponsesReasoning {
        /// Effective effort selected before this message, independent of the response-level reasoning field
        "effort" => pub effort: String,
        /// Original request-level effort, retained while replaying this conversation prefix
        "initialEffort" => pub initial_effort: String,
        /// Provider model whose reasoning settings this boundary records
        "model" => pub model: String,
    }

    /// Session event "session.info". Informational message for timeline display with categorization
    pub struct SessionInfoData {
        /// Effective helper follow-up after validation, either `continue` or `revise`.
        #[doc(hidden)]
        "fusionNextDecision" if is_none => pub(crate) fusion_next_decision: Option<String>,
        /// Root tool call admitted to the FusionNext helper, not a parallel request that was refused.
        #[doc(hidden)]
        "fusionNextToolCallId" if is_none => pub(crate) fusion_next_tool_call_id: Option<String>,
        /// Category of informational message (e.g., "notification", "timing", "context_window", "mcp", "snapshot", "configuration", "authentication", "model")
        "infoType" => pub info_type: String,
        /// Human-readable informational message for display in the timeline
        "message" => pub message: String,
        /// Credential-free provider routing policy applied at this configuration boundary.
        #[doc(hidden)]
        "providerRouting" if is_none => pub(crate) provider_routing: Option<serde_json::Value>,
        /// Opaque item identities removed from future reasoning replay at this boundary.
        #[doc(hidden)]
        "reasoningReplayRemovals" if is_none => pub(crate) reasoning_replay_removals: Option<Vec<String>>,
        /// Reasoning configuration consumed at this conversation boundary. Present on reasoning_effort updates; preserves the original request baseline and applied effort without creating a user message.
        #[doc(hidden)]
        "responsesReasoning" if is_none => pub(crate) responses_reasoning: Option<ResponsesReasoning>,
        /// Optional actionable tip displayed with this message
        "tip" if is_none => pub tip: Option<String>,
        /// Optional URL associated with this message that the user can open in a browser
        "url" if is_none => pub url: Option<String>,
    }

    pub struct IndexedSearchDataStatus {
        /// Indexed-search event variant discriminator.
        "kind" => pub kind: IndexedSearchDataStatusKind,
        /// Current indexed-search state for this session activation.
        "state" => pub state: IndexedSearchState,
    }

    pub struct IndexedSearchDataStartup {
        /// Why indexed search was disabled, when applicable.
        "disabledReason" if is_none => pub disabled_reason: Option<IndexedSearchDisabledReason>,
        /// Whether the repository meets the automatic indexing file-count threshold, when known.
        "eligible" if is_none => pub eligible: Option<bool>,
        /// Startup failure details. May contain sensitive user data; restricted telemetry only.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// Number of text files counted in the repository.
        "fileCount" if is_none => pub file_count: Option<f64>,
        /// Whether indexed search was explicitly enabled through the environment.
        "forcedByEnv" => pub forced_by_env: bool,
        /// Indexed-search event variant discriminator.
        "kind" => pub kind: IndexedSearchDataStartupKind,
        /// Outcome of this startup attempt.
        "outcome" => pub outcome: IndexedSearchOutcome,
        /// Wall-clock duration of startup in milliseconds.
        "startupDurationMs" => pub startup_duration_ms: f64,
        /// Whether waiting for index readiness was requested, including skipped attempts.
        "warmStart" => pub warm_start: bool,
    }

    pub struct IndexedSearchDataServerError {
        /// Server failure details. May contain sensitive user data; restricted telemetry only.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// Category of the server failure.
        "errorType" => pub error_type: IndexedSearchErrorType,
        /// Process exit code, when available.
        "exitCode" if is_none => pub exit_code: Option<f64>,
        /// Indexed-search event variant discriminator.
        "kind" => pub kind: IndexedSearchDataServerErrorKind,
    }

    pub struct IndexedSearchDataIncremental {
        /// Number of added files.
        "addedFileCount" if is_none => pub added_file_count: Option<f64>,
        /// Number of modified files.
        "changedFileCount" if is_none => pub changed_file_count: Option<f64>,
        /// Number of deleted files.
        "deletedFileCount" if is_none => pub deleted_file_count: Option<f64>,
        /// Indexed-search event variant discriminator.
        "kind" => pub kind: IndexedSearchDataIncrementalKind,
        /// Phase of the incremental index update.
        "phase" => pub phase: IndexedSearchIncrementalPhase,
        /// Total number of detected changes.
        "totalChangeCount" if is_none => pub total_change_count: Option<f64>,
        /// Total incremental indexing duration in milliseconds.
        "totalDurationMs" if is_none => pub total_duration_ms: Option<f64>,
        /// Index update duration in milliseconds.
        "updateDurationMs" if is_none => pub update_duration_ms: Option<f64>,
        /// Workspace scan duration in milliseconds.
        "walkDurationMs" if is_none => pub walk_duration_ms: Option<f64>,
    }

    /// Session event "session.warning". Warning message for timeline display with categorization
    pub struct SessionWarningData {
        /// Human-readable warning message for display in the timeline
        "message" => pub message: String,
        /// Logical ID returned by session.send for the request this warning concerns. Set for policy-blocked prompts, which do not emit a user.message event.
        "originatingMessageId" if is_none => pub originating_message_id: Option<String>,
        /// What the user must do to recover, when the runtime knows of an action. The `message` never names a client affordance, so a client that offers one — a slash command, a settings pane, a link — renders it from this value.
        "remediation" if is_none => pub remediation: Option<RemediationAction>,
        /// Optional URL associated with this warning that the user can open in a browser
        "url" if is_none => pub url: Option<String>,
        /// Category of warning (e.g., "subscription", "policy", "mcp")
        "warningType" => pub warning_type: String,
    }

    /// Session event "session.model_change". Model change details including previous and new model identifiers
    pub struct SessionModelChangeData {
        /// Committed Auto preference after the model configuration change, when applicable.
        "autoTier" if is_none => pub auto_tier: Option<AutoTier>,
        /// True when autoTier is a managed-policy default. Omitted for user-authored and legacy values.
        "autoTierManaged" if is_none => pub auto_tier_managed: Option<bool>,
        /// Reason the change happened, when not user-initiated. `"rate_limit_auto_switch"` for changes triggered by the auto-mode-switch rate-limit recovery path, `"auto_mode_recovery"` when a prepared Auto route commits and a recovered inference is allowed to proceed before provider dispatch, or `"refusal_fallback"` when the active model declined a request (content refusal) and the runtime switched to the configured refusal-fallback model. UI clients can use this to render contextual copy.
        "cause" if is_none => pub cause: Option<String>,
        /// Context tier after the model change; null explicitly clears a previously selected tier
        "contextTier" if is_none => pub context_tier: Option<ContextTier>,
        /// True when contextTier is a managed-policy default. Omitted for user-authored and legacy values.
        "contextTierManaged" if is_none => pub context_tier_managed: Option<bool>,
        /// Newly selected model identifier
        "newModel" => pub new_model: String,
        /// Previously committed Auto preference, when one was explicitly selected.
        "previousAutoTier" if is_none => pub previous_auto_tier: Option<AutoTier>,
        /// Model that was previously selected, if any
        "previousModel" if is_none => pub previous_model: Option<String>,
        /// Provider of previousModel, when known. A provider-only change is a model selection change even when the model identifiers are equal.
        "previousProviderId" if is_none => pub previous_provider_id: Option<String>,
        /// Reasoning effort level before the model change, if applicable
        "previousReasoningEffort" if is_none => pub previous_reasoning_effort: Option<String>,
        /// Reasoning summary mode before the model change, if applicable
        "previousReasoningSummary" if is_none => pub previous_reasoning_summary: Option<ReasoningSummary>,
        /// Output verbosity level before the model change, if applicable
        "previousVerbosity" if is_none => pub previous_verbosity: Option<Verbosity>,
        /// Provider selected for newModel. Omitted for legacy or unattributed selections; never inferred from a later selection.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Credential-free provider routing policy and selected-model registration.
        "providerRouting" if is_none => pub provider_routing: Option<serde_json::Value>,
        /// Reasoning effort level after the model change, if applicable
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// True when the reasoning effort is a managed-policy default bound to reasoningEffortModel. Omitted for agent-authored, user-authored, independent, and legacy effort.
        "reasoningEffortManaged" if is_none => pub reasoning_effort_managed: Option<bool>,
        /// Model that owns effort embedded in an authored model selection. Omitted for independent reasoning-effort overrides and legacy events.
        "reasoningEffortModel" if is_none => pub reasoning_effort_model: Option<String>,
        /// True when prior reasoning is incompatible with the selected provider routing even though model and provider identifiers are unchanged. Omitted for compatible or legacy selections.
        "reasoningInvalidated" if is_none => pub reasoning_invalidated: Option<bool>,
        /// Reasoning summary mode after the model change, if applicable
        "reasoningSummary" if is_none => pub reasoning_summary: Option<ReasoningSummary>,
        /// Service tier preference after the model configuration change. Omitted when the session has no preference or in older session histories.
        #[doc = experimental_type_docs!()]
        "serviceTier" if is_none => pub service_tier: Option<ServiceTierOptions>,
        /// Origin of the effective model change, when known.
        "source" if is_none => pub source: Option<ModelChangeSource>,
        /// Output verbosity level after the model change, if applicable
        "verbosity" if is_none => pub verbosity: Option<Verbosity>,
    }
}

experimental_wire! { wire_struct;
    /// Session event "session.service_tier_changed". The session service-tier preference changed. This durable event restores the preference on resume.
    pub struct SessionServiceTierChangedData {
        /// The new service-tier preference.
        "serviceTier" => pub service_tier: ServiceTierOptions,
    }
}

wire_struct! {
    /// Session event "session.model_deselected". The model the user had explicitly selected is no longer available, because the host that published it withdrew it, so the session no longer has an explicit selection. The next turn resolves a default as though the user had never chosen a model. Clients should stop presenting the previous model as selected. This event is durable because resume rebuilds the selected model from the event log; without it a resumed session would restore a model its provider no longer serves. Reasoning effort, verbosity, and other session-level preferences are deliberately unchanged, because they belong to the session rather than to the model.
    pub struct SessionModelDeselectedData {
        /// Model that was selected before the host withdrew it.
        "previousModel" => pub previous_model: String,
        /// Low-cardinality reason the selection was cleared.
        "reason" => pub reason: ModelDeselectedReason,
    }
}

experimental_wire! { wire_struct;
    /// Session event "session.auto_tier_recommendation". Live-only Auto preference recommendation from Copilot API after a successful Auto model call.
    pub struct SessionAutoTierRecommendationData {
        /// Recommended Auto preference.
        "recommendedAutoTier" => pub recommended_auto_tier: RecommendedAutoTier,
    }

    /// Session event "session.feedback_nudge". Live-only suggestion that the host invite the user to share the session as feedback, emitted at most once per session when online-eval signals show the user is clearly frustrated. The runtime also caps it per user across sessions and hosts (once every 30 days, 7 for staff), so hosts can show it as received.
    pub struct SessionFeedbackNudgeData {
        /// User aborts after the first frustrated message.
        "abortCount" => pub abort_count: i64,
        /// Failed or abandoned task outcomes after the first frustrated message.
        "failedTaskCount" => pub failed_task_count: i64,
        /// User messages the sentiment judge classified as frustrated with high confidence.
        "frustratedMessageCount" => pub frustrated_message_count: i64,
        /// User-initiated model switches after the first frustrated message.
        "modelSwitchCount" => pub model_switch_count: i64,
    }

    /// Session event "session.fusion_feedback_requested". Live-only invitation to rate Fusion, not evidence that a client displayed it.
    pub struct SessionFusionFeedbackRequestedData {
        /// Auto tier after the change, when known.
        "autoTier" if is_none => pub auto_tier: Option<String>,
        /// Model-change event that prompted the request; absent when a tier selection prompted it
        /// before the next prompt applied that tier.
        "modelChangeEventId" if is_none => pub model_change_event_id: Option<String>,
        /// Selected model after the change, when known.
        "newModel" if is_none => pub new_model: Option<String>,
        /// Auto tier before the change, when known.
        "previousAutoTier" if is_none => pub previous_auto_tier: Option<String>,
        /// User-initiated change that prompted this request.
        "reason" => pub reason: FusionFeedbackReason,
        /// Runtime-owned request identity, scoped to this session activation.
        "requestId" => pub request_id: RequestId,
        /// Concrete model resolved for the change, when known.
        "resolvedModel" if is_none => pub resolved_model: Option<String>,
    }

    /// Session event "session.fusion_feedback_completed". Live-only accepted rating with the original request's authoritative context.
    pub struct SessionFusionFeedbackCompletedData {
        /// Auto tier after the change, when known.
        "autoTier" if is_none => pub auto_tier: Option<String>,
        /// Model-change event that prompted the request; absent when a tier selection prompted it
        /// before the next prompt applied that tier.
        "modelChangeEventId" if is_none => pub model_change_event_id: Option<String>,
        /// Selected model after the change, when known.
        "newModel" if is_none => pub new_model: Option<String>,
        /// Auto tier before the change, when known.
        "previousAutoTier" if is_none => pub previous_auto_tier: Option<String>,
        /// User-initiated change that prompted this request.
        "reason" => pub reason: FusionFeedbackReason,
        /// Runtime-owned request identity, scoped to this session activation.
        "requestId" => pub request_id: RequestId,
        /// Concrete model resolved for the change, when known.
        "resolvedModel" if is_none => pub resolved_model: Option<String>,
        /// Rating accepted exactly once for this request; written detail is a separate event.
        "response" => pub response: FusionFeedbackResponse,
    }

    /// Session event "session.fusion_feedback_detail_submitted". Live-only written detail for an accepted negative rating; never persisted or replayed.
    pub struct SessionFusionFeedbackDetailSubmittedData {
        /// Auto tier after the change, when known.
        "autoTier" if is_none => pub auto_tier: Option<String>,
        /// User-authored detail, permitted only in restricted telemetry properties.
        "detail" => pub detail: String,
        /// Model-change event that prompted the request; absent when a tier selection prompted it
        /// before the next prompt applied that tier.
        "modelChangeEventId" if is_none => pub model_change_event_id: Option<String>,
        /// Selected model after the change, when known.
        "newModel" if is_none => pub new_model: Option<String>,
        /// Auto tier before the change, when known.
        "previousAutoTier" if is_none => pub previous_auto_tier: Option<String>,
        /// User-initiated change that prompted this request.
        "reason" => pub reason: FusionFeedbackReason,
        /// Runtime-owned request identity, scoped to this session activation.
        "requestId" => pub request_id: RequestId,
        /// Concrete model resolved for the change, when known.
        "resolvedModel" if is_none => pub resolved_model: Option<String>,
    }
}

wire_struct! {
    /// Session event "session.auto_tier_switch_failed". A transient Auto preference failure emitted when the runtime cannot mint or accept a usable model and token pair. The previously effective preference remains active, so SDK clients can surface a non-blocking failure without changing their committed-tier state. This event is ephemeral and is not persisted or replayed on resume.
    pub struct SessionAutoTierSwitchFailedData {
        /// Auto preference that remains effective after the failed request.
        "effectiveAutoTier" if is_none => pub effective_auto_tier: Option<AutoTier>,
        /// Low-cardinality failure outcome reported by Auto resolution.
        "reason" => pub reason: AutoTierSwitchFailureReason,
        /// Auto preference that failed to activate, or null when returning to provider-default routing failed.
        "requestedAutoTier" => pub requested_auto_tier: Option<AutoTier>,
    }

    /// Session event "session.mode_changed". Agent mode change details including previous and new modes
    pub struct SessionModeChangedData {
        /// The session mode the agent is operating in
        "newMode" => pub new_mode: SessionMode,
        /// The session mode the agent is operating in
        "previousMode" => pub previous_mode: SessionMode,
    }

    /// Session event "session.mode_notice_delivered". Records that a mode transition notice reached the model so cache-stable mode tools can remain offered across resume.
    pub struct SessionModeNoticeDeliveredData {
        /// Model-visible transition notice persisted for a mid-turn delivery
        "content" if is_none => pub content: Option<String>,
        /// Whether the model-visible transition notice was persisted separately as an instruction.update event
        "instructionUpdatePersisted" if is_none => pub instruction_update_persisted: Option<bool>,
        /// Mode established by the delivered transition notice
        "mode" => pub mode: SessionMode,
    }

    /// Session event "session.session_limits_changed". Session limits update details. Null clears the limits.
    pub struct SessionSessionLimitsChangedData {
        /// Current session limits, or null when no limits are active
        "sessionLimits" => pub session_limits: Option<SessionLimitsConfig>,
    }
}

experimental_wire! { wire_struct;
    /// Session event "session.permissions_changed". Permission-mode transition details.
    pub struct SessionPermissionsChangedData {
        /// Explicit LLM judge model override used by assisted mode; omitted when the provider default applies
        #[doc = experimental_type_docs!()]
        "assistedApprovalModel" if is_none => pub assisted_approval_model: Option<String>,
        /// Permission mode after the change
        #[doc = experimental_type_docs!()]
        "mode" if is_none => pub mode: Option<PermissionMode>,
        /// Permission mode before the change
        #[doc = experimental_type_docs!()]
        "previousMode" if is_none => pub previous_mode: Option<PermissionMode>,
    }
}

wire_struct! {
    /// Session event "session.plan_changed". Plan file operation details indicating what changed
    pub struct SessionPlanChangedData {
        /// The type of operation performed on the plan file
        "operation" => pub operation: PlanChangedOperation,
    }
}

/// Session event "session.todos_changed". Signal-only event: the agent's todos or todo_deps table was written to. No payload — clients should call session.plan.readSqlTodosWithDependencies() to fetch the current state. Events arrive in order; clients can debounce on arrival if needed.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionTodosChangedData {}

wire_struct! {
    /// Session event "session.workspace_file_changed". Workspace file change details including path and operation type
    pub struct SessionWorkspaceFileChangedData {
        /// Whether the file was newly created or updated
        "operation" => pub operation: WorkspaceFileChangedOperation,
        /// Relative path within the session workspace files directory
        "path" => pub path: String,
    }

    /// Repository context for the handed-off session
    pub struct HandoffRepository {
        /// Git branch name, if applicable
        "branch" if is_none => pub branch: Option<String>,
        /// Repository name
        "name" => pub name: String,
        /// Repository owner (user or organization)
        "owner" => pub owner: String,
    }

    /// Session event "session.handoff". Session handoff metadata including source, context, and repository information
    pub struct SessionHandoffData {
        /// Additional context information for the handoff
        "context" if is_none => pub context: Option<String>,
        /// ISO 8601 timestamp when the handoff occurred
        "handoffTime" => pub handoff_time: String,
        /// GitHub host URL for the source session (e.g., https://github.com or https://tenant.ghe.com)
        "host" if is_none => pub host: Option<String>,
        /// Session ID of the remote session being handed off
        "remoteSessionId" if is_none => pub remote_session_id: Option<SessionId>,
        /// Repository context for the handed-off session
        "repository" if is_none => pub repository: Option<HandoffRepository>,
        /// Origin type of the session being handed off
        "sourceType" => pub source_type: HandoffSourceType,
        /// Summary of the work done in the source session
        "summary" if is_none => pub summary: Option<String>,
    }

    /// Session event "session.truncation". Conversation truncation statistics including token counts and removed content metrics
    pub struct SessionTruncationData {
        /// Identifier of the automatic compaction applied just before this truncation, when one was
        "compactionAttemptId" if is_none => pub compaction_attempt_id: Option<String>,
        /// Number of messages removed by truncation
        "messagesRemovedDuringTruncation" => pub messages_removed_during_truncation: i64,
        /// Identifier of the component that performed truncation (e.g., "BasicTruncator")
        "performedBy" => pub performed_by: String,
        /// Number of conversation messages after truncation
        "postTruncationMessagesLength" => pub post_truncation_messages_length: i64,
        /// Total tokens in conversation messages after truncation
        "postTruncationTokensInMessages" => pub post_truncation_tokens_in_messages: i64,
        /// Number of conversation messages before truncation
        "preTruncationMessagesLength" => pub pre_truncation_messages_length: i64,
        /// Total tokens in conversation messages before truncation
        "preTruncationTokensInMessages" => pub pre_truncation_tokens_in_messages: i64,
        /// Maximum token count for the model's context window
        "tokenLimit" => pub token_limit: i64,
        /// Number of tokens removed by truncation
        "tokensRemovedDuringTruncation" => pub tokens_removed_during_truncation: i64,
    }

    /// Session event "session.snapshot_rewind". Session rewind details including target event and count of removed events
    pub struct SessionSnapshotRewindData {
        /// The removed events, starting with `upToEventId`. Later events not listed were kept, such as a background agent's events that interleaved with a withdrawn turn
        "eventIds" if is_none => pub event_ids: Option<Vec<String>>,
        /// Number of events that were removed by the rewind
        "eventsRemoved" => pub events_removed: i64,
        /// First removed event. Without `eventIds`, it and every event after it were removed
        "upToEventId" => pub up_to_event_id: String,
    }

    /// Request count and cost metrics for this model
    pub struct UsageMetricsModelMetricRequests {
        /// User-initiated premium request cost (with multiplier applied)
        "cost" => pub cost: f64,
        /// Number of API requests made with this model
        "count" => pub count: i64,
    }

    /// Per-model token-detail entry containing the accumulated token count for one token type.
    pub struct UsageMetricsModelMetricTokenDetail {
        /// Accumulated token count for this token type
        "tokenCount" => pub token_count: i64,
    }

    /// Token usage metrics for this model
    pub struct UsageMetricsModelMetricUsage {
        /// Total input tokens read from prompt cache; included in inputTokens
        "cacheReadTokens" => pub cache_read_tokens: i64,
        /// Total input tokens written to prompt cache; included in inputTokens
        "cacheWriteTokens" => pub cache_write_tokens: i64,
        /// Total input tokens consumed, including cache-read and cache-write tokens
        "inputTokens" => pub input_tokens: i64,
        /// Total output tokens produced
        "outputTokens" => pub output_tokens: i64,
        /// Total output tokens used for reasoning
        "reasoningTokens" if is_none => pub reasoning_tokens: Option<i64>,
    }

    /// Per-model usage metrics, including request counts/costs, token usage, nano-AI units, and per-token-type details.
    pub struct UsageMetricsModelMetric {
        /// Completeness of this model's reported AI-credit subtotal. Explicitly reported zero is complete, not unavailable.
        "aiCreditsStatus" if is_none => pub ai_credits_status: Option<AiCreditsStatus>,
        /// Latest known prompt-cache expiration for this model. A timestamp in the past indicates that the observed cache has expired.
        "cacheExpiresAt" if is_none => pub cache_expires_at: Option<String>,
        /// Request count and cost metrics for this model
        "requests" => pub requests: UsageMetricsModelMetricRequests,
        /// Token count details per type
        "tokenDetails" if is_none => pub token_details: Option<HashMap<String, UsageMetricsModelMetricTokenDetail>>,
        /// Accumulated nano-AI units cost for this model
        "totalNanoAiu" if is_none => pub total_nano_aiu: Option<f64>,
        /// Token usage metrics for this model
        "usage" => pub usage: UsageMetricsModelMetricUsage,
    }

    /// Usage summed across invocations of one configured agent.
    pub struct UsageMetricsAgentMetric {
        /// Legacy invocation label. Omitted from name-aggregated metrics because task descriptions differ between invocations.
        "agentDisplayName" if is_none => pub agent_display_name: Option<String>,
        /// Configured agent name with plugin namespace separators normalized from `/` to `:`, when this is a subagent
        "agentName" if is_none => pub agent_name: Option<String>,
        /// Number of distinct subagent starts in this aggregate. Omitted for main and in legacy instance-keyed metrics.
        "invocationCount" if is_none => pub invocation_count: Option<i64>,
        /// Per-model usage for this agent, keyed by model identifier
        "modelMetrics" => pub model_metrics: HashMap<String, UsageMetricsModelMetric>,
        /// Time spent in model API calls by this agent, in milliseconds
        "totalApiDurationMs" => pub total_api_duration_ms: i64,
        /// Accumulated nano-AI units cost for this agent
        "totalNanoAiu" => pub total_nano_aiu: f64,
    }

    /// Aggregated code change metrics
    pub struct UsageMetricsCodeChanges {
        /// Distinct file paths modified during the session
        "filesModified" => pub files_modified: Vec<String>,
        /// Number of distinct files modified
        "filesModifiedCount" => pub files_modified_count: i64,
        /// Total lines of code added
        "linesAdded" => pub lines_added: i64,
        /// Total lines of code removed
        "linesRemoved" => pub lines_removed: i64,
    }
}

experimental_wire! { wire_struct;
    /// A neutral reference to the model provider that produced a model: an opaque id, a human-readable label, and the provider kind. Carried on each enumerated Model so consumers can group by provider without reaching into a provider-shaped internal type.
    pub struct ModelProviderRef {
        /// Opaque, stable id of the provider that produced this model. Matches the enumerated `ModelProviderDescriptor.id`.
        "id" => pub id: String,
        /// The provider kind.
        "kind" => pub kind: ModelProviderKind,
        /// Human-readable provider label, owned by the runtime so every consumer renders identical text.
        "label" => pub label: String,
    }
}

wire_struct! {
    /// Usage for one recorded provider and model, without merging identical model IDs across providers.
    pub struct UsageMetricsProviderModelMetric {
        /// Request, token, and cost totals for this provider/model.
        "metrics" => pub metrics: UsageMetricsModelMetric,
        /// Model display name captured at call time, when known.
        "modelDisplayName" if is_none => pub model_display_name: Option<String>,
        /// Model identity, or null for legacy aggregate-only usage.
        "modelId" => pub model_id: Option<String>,
        /// Provider identity and product label captured when the call was dispatched; null when unknown.
        "provider" => pub provider: Option<ModelProviderRef>,
    }

    /// Session-wide token-detail entry containing the accumulated token count for one token type.
    pub struct UsageMetricsTokenDetail {
        /// Accumulated token count for this token type
        "tokenCount" => pub token_count: i64,
    }

    /// Accumulated session usage metrics, including premium request cost, token counts, model breakdown, and code-change totals.
    pub struct UsageGetMetricsResult {
        /// Usage summed by configured agent name, not invocation ID. Plugin namespace separators `/` normalize to `:` before key escaping; `plugin/helper` uses `plugin:helper`. Reserved keys are `main` for the main conversation and `unknown` for unnamed subagents. After normalization, names equal to either reserved key or beginning with `agent:` are prefixed with `agent:`.
        "agentMetrics" if is_none => pub agent_metrics: Option<HashMap<String, UsageMetricsAgentMetric>>,
        /// Completeness of totalNanoAiu. Numeric totals remain the reported subtotal; zero is not a claim of free usage when unavailable.
        "aiCreditsStatus" if is_none => pub ai_credits_status: Option<AiCreditsStatus>,
        /// Aggregated code change metrics
        "codeChanges" => pub code_changes: UsageMetricsCodeChanges,
        /// Currently active model identifier
        "currentModel" if is_none => pub current_model: Option<String>,
        /// Input tokens from the most recent main-agent API call
        "lastCallInputTokens" => pub last_call_input_tokens: i64,
        /// Output tokens from the most recent main-agent API call
        "lastCallOutputTokens" => pub last_call_output_tokens: i64,
        /// Per-model token and request metrics, keyed by model identifier
        "modelMetrics" => pub model_metrics: HashMap<String, UsageMetricsModelMetric>,
        /// Provider-attributed model metrics, ordered by first observed provider and model.
        /// Null attribution preserves historical usage whose provider or model was not recorded.
        "providerModelMetrics" if is_none => pub provider_model_metrics: Option<Vec<UsageMetricsProviderModelMetric>>,
        /// ISO 8601 timestamp when the session started
        "sessionStartTime" => pub session_start_time: String,
        /// Session-wide per-token-type accumulated token counts
        "tokenDetails" if is_none => pub token_details: Option<HashMap<String, UsageMetricsTokenDetail>>,
        /// Total time spent in model API calls (milliseconds)
        "totalApiDurationMs" => pub total_api_duration_ms: i64,
        /// Session-wide accumulated nano-AI units cost
        "totalNanoAiu" if is_none => pub total_nano_aiu: Option<f64>,
        /// Total user-initiated premium request cost across all models (may be fractional due to multipliers)
        "totalPremiumRequestCost" => pub total_premium_request_cost: f64,
        /// Raw count of user-initiated API requests
        "totalUserRequests" => pub total_user_requests: i64,
    }

    /// Request count and cost metrics
    pub struct ShutdownModelMetricRequests {
        /// Cumulative cost multiplier for requests to this model
        #[doc = experimental_type_docs!()]
        "cost" if is_none => pub cost: Option<f64>,
        /// Total number of API requests made to this model
        #[doc = experimental_type_docs!()]
        "count" if is_none => pub count: Option<i64>,
    }

    /// A token-type entry in a shutdown model metric, storing the accumulated token count.
    pub struct ShutdownModelMetricTokenDetail {
        /// Accumulated token count for this token type
        "tokenCount" => pub token_count: i64,
    }

    /// Token usage breakdown
    pub struct ShutdownModelMetricUsage {
        /// Total tokens read from prompt cache across all requests
        "cacheReadTokens" => pub cache_read_tokens: i64,
        /// Total tokens written to prompt cache across all requests
        "cacheWriteTokens" => pub cache_write_tokens: i64,
        /// Total input tokens consumed across all requests to this model
        "inputTokens" => pub input_tokens: i64,
        /// Total output tokens produced across all requests to this model
        "outputTokens" => pub output_tokens: i64,
        /// Total reasoning tokens produced across all requests to this model
        "reasoningTokens" if is_none => pub reasoning_tokens: Option<i64>,
    }

    /// Per-model shutdown metrics with request counts, token usage, nano-AI units, and token details.
    pub struct ShutdownModelMetric {
        /// Request count and cost metrics
        "requests" => pub requests: ShutdownModelMetricRequests,
        /// Token count details per type
        "tokenDetails" if is_none => pub token_details: Option<HashMap<String, ShutdownModelMetricTokenDetail>>,
        /// Accumulated nano-AI units cost for this model
        #[doc = experimental_type_docs!()]
        "totalNanoAiu" if is_none => pub total_nano_aiu: Option<f64>,
        /// Token usage breakdown
        "usage" => pub usage: ShutdownModelMetricUsage,
    }

    /// Usage summed across invocations of one configured agent at session shutdown.
    pub struct ShutdownAgentMetric {
        /// Legacy invocation label. Omitted from name-aggregated metrics because task descriptions differ between invocations.
        "agentDisplayName" if is_none => pub agent_display_name: Option<String>,
        /// Configured agent name with plugin namespace separators normalized from `/` to `:`, when this is a subagent
        "agentName" if is_none => pub agent_name: Option<String>,
        /// Number of distinct subagent starts in this aggregate. Omitted for main and in legacy instance-keyed metrics.
        "invocationCount" if is_none => pub invocation_count: Option<i64>,
        /// Per-model usage for this agent, keyed by model identifier
        "modelMetrics" => pub model_metrics: HashMap<String, ShutdownModelMetric>,
        /// Time spent in model API calls by this agent, in milliseconds
        "totalApiDurationMs" => pub total_api_duration_ms: i64,
        /// Accumulated nano-AI units cost for this agent
        "totalNanoAiu" => pub total_nano_aiu: f64,
    }

    /// Aggregate code change metrics for the session
    pub struct ShutdownCodeChanges {
        /// List of file paths that were modified during the session
        "filesModified" => pub files_modified: Vec<String>,
        /// Total number of lines added during the session
        "linesAdded" => pub lines_added: i64,
        /// Total number of lines removed during the session
        "linesRemoved" => pub lines_removed: i64,
    }

    /// A session-wide shutdown token-type entry storing the accumulated token count.
    pub struct ShutdownTokenDetail {
        /// Accumulated token count for this token type
        "tokenCount" => pub token_count: i64,
    }

    /// Session event "session.shutdown". Session termination metrics including usage statistics, code changes, and shutdown reason
    pub struct SessionShutdownData {
        /// Complete accounting state captured atomically with receipt watermarks.
        #[doc(hidden)]
        "accountingSnapshot" if is_none => pub(crate) accounting_snapshot: Option<UsageGetMetricsResult>,
        /// Name-keyed launch counts kept outside the strict legacy accounting-snapshot DTO.
        #[doc(hidden)]
        "agentInvocationCounts" if is_none => pub(crate) agent_invocation_counts: Option<HashMap<String, i64>>,
        /// Usage summed by configured agent name, not invocation ID. Plugin namespace separators `/` normalize to `:` before key escaping; `plugin/helper` uses `plugin:helper`. Reserved keys are `main` for the main conversation and `unknown` for unnamed subagents. After normalization, names equal to either reserved key or beginning with `agent:` are prefixed with `agent:`.
        "agentMetrics" if is_none => pub agent_metrics: Option<HashMap<String, ShutdownAgentMetric>>,
        /// Aggregate code change metrics for the session
        "codeChanges" => pub code_changes: ShutdownCodeChanges,
        /// Non-system message token count at shutdown
        "conversationTokens" if is_none => pub conversation_tokens: Option<i64>,
        /// Model that was selected at the time of shutdown
        "currentModel" if is_none => pub current_model: Option<String>,
        /// Total tokens in context window at shutdown
        "currentTokens" if is_none => pub current_tokens: Option<i64>,
        /// Error description when shutdownType is "error"
        "errorReason" if is_none => pub error_reason: Option<String>,
        /// On-disk byte size of the session's persisted events.jsonl file at shutdown time; omitted when the file does not exist or cannot be stat'd
        "eventsFileSizeBytes" if is_none => pub events_file_size_bytes: Option<i64>,
        /// Per-model usage breakdown, keyed by model identifier
        "modelMetrics" => pub model_metrics: HashMap<String, ShutdownModelMetric>,
        /// Provider/model accounting preserved for replay without consulting current provider selection.
        "providerModelMetrics" if is_none => pub provider_model_metrics: Option<Vec<UsageMetricsProviderModelMetric>>,
        /// Unix timestamp (milliseconds) when the session started
        "sessionStartTime" => pub session_start_time: i64,
        /// Whether the session ended normally ("routine") or due to a crash/fatal error ("error")
        "shutdownType" => pub shutdown_type: ShutdownType,
        /// System message token count at shutdown
        "systemTokens" if is_none => pub system_tokens: Option<i64>,
        /// Session-wide per-token-type accumulated token counts
        "tokenDetails" if is_none => pub token_details: Option<HashMap<String, ShutdownTokenDetail>>,
        /// Tool definitions token count at shutdown
        "toolDefinitionsTokens" if is_none => pub tool_definitions_tokens: Option<i64>,
        /// Runtime tool-operation identities already included in the final accounting snapshot.
        #[doc(hidden)]
        "toolUsageRequestIds" if is_none => pub(crate) tool_usage_request_ids: Option<Vec<String>>,
        /// Cumulative time spent in API calls during the session, in milliseconds
        "totalApiDurationMs" => pub total_api_duration_ms: i64,
        /// Session-wide accumulated nano-AI units cost
        #[doc = experimental_type_docs!()]
        "totalNanoAiu" if is_none => pub total_nano_aiu: Option<f64>,
        /// Total number of premium API requests used during the session
        #[doc(hidden)]
        "totalPremiumRequests" if is_none => pub(crate) total_premium_requests: Option<f64>,
        /// Per-source accounting sequence watermarks subsuming preceding usage receipts.
        "usageAccountingWatermarks" if is_none => pub usage_accounting_watermarks: Option<HashMap<String, i64>>,
    }

    /// Internal prompt-cache expiration state for one model
    pub(crate) struct UsageCheckpointModelCacheState {
        /// Latest known prompt-cache expiration
        "cacheExpiresAt" => pub cache_expires_at: String,
        /// Retained cache lifetime in seconds, used to refresh expiration after a cache read
        #[doc(hidden)]
        "cacheTtlSeconds" => pub(crate) cache_ttl_seconds: i64,
        /// Model identifier associated with this cache state
        "modelId" => pub model_id: String,
    }

    /// Session event "session.usage_checkpoint". Durable session usage checkpoint for reconstructing aggregate accounting on resume
    pub struct SessionUsageCheckpointData {
        /// Complete accounting state captured atomically with the receipt watermarks.
        #[doc(hidden)]
        "accountingSnapshot" if is_none => pub(crate) accounting_snapshot: Option<UsageGetMetricsResult>,
        /// Name-keyed launch counts kept outside the strict legacy accounting-snapshot DTO.
        #[doc(hidden)]
        "agentInvocationCounts" if is_none => pub(crate) agent_invocation_counts: Option<HashMap<String, i64>>,
        /// Internal per-model prompt-cache state used to restore expiration tracking on resume
        #[doc(hidden)]
        "modelCacheState" if is_none => pub(crate) model_cache_state: Option<Vec<UsageCheckpointModelCacheState>>,
        /// Internal per-conversation prompt-cache-break detector baselines restored on resume
        #[doc(hidden)]
        "promptCacheBreakState" if is_none => pub(crate) prompt_cache_break_state: Option<Vec<serde_json::Value>>,
        /// Provider/model accounting snapshot that subsumes preceding usage receipts.
        "providerModelMetrics" if is_none => pub provider_model_metrics: Option<Vec<UsageMetricsProviderModelMetric>>,
        /// Runtime tool-operation identities already included in this checkpoint. Prevents duplicate charges when an operation is delivered again with a newer sequence.
        #[doc(hidden)]
        "toolUsageRequestIds" if is_none => pub(crate) tool_usage_request_ids: Option<Vec<String>>,
        /// Session-wide accumulated nano-AI units cost at checkpoint time
        "totalNanoAiu" => pub total_nano_aiu: f64,
        /// Total number of premium API requests used at checkpoint time
        #[doc(hidden)]
        "totalPremiumRequests" if is_none => pub(crate) total_premium_requests: Option<f64>,
        /// Highest accounted sequence per source session; no per-call deduplication history is retained.
        "usageAccountingWatermarks" if is_none => pub usage_accounting_watermarks: Option<HashMap<String, i64>>,
    }
}

experimental_wire! { wire_struct;
    /// Why the provider could not determine a sensitivity label.
    pub struct SensitivityLabelFailure {
        /// Provider-defined failure category.
        "category" => pub category: String,
        /// Whether the provider reported that retrying the request may determine a label.
        "retryable" => pub retryable: bool,
        /// Status code the provider reported for the failure, when present.
        "status" if is_none => pub status: Option<i32>,
    }

    /// A Microsoft Purview sensitivity label, as applied to a model request or reported by a tool result or extension attachment.
    pub struct SensitivityLabel {
        /// Display color of the label, when the provider supplied one.
        "color" if is_none => pub color: Option<String>,
        /// Label identifier, a lowercase hyphenated GUID.
        "id" => pub id: String,
        /// Whether the label encrypts content, when the provider stated it explicitly. Absent means unknown.
        "isEncrypted" if is_none => pub is_encrypted: Option<bool>,
        /// Display name of the label.
        "name" => pub name: String,
        /// Tooltip text describing the label, when the provider supplied one.
        "tooltip" if is_none => pub tooltip: Option<String>,
    }

    /// Session event "session.sensitivity_label_observation". A provider-reported sensitivity label observation for one model request. Each observation describes only its own request; it neither sets nor clears a session-level label.
    pub struct SessionSensitivityLabelObservationData {
        /// Why the label could not be determined. Present only when `outcome` is `indeterminate` and the provider described the failure.
        "failure" if is_none => pub failure: Option<SensitivityLabelFailure>,
        /// Identifier of the user interaction that owns the model request, matching assistant.turn_start.interactionId when available.
        "interactionId" if is_none => pub interaction_id: Option<String>,
        /// The inherited label. Present only when `outcome` is `inherited`.
        "label" if is_none => pub label: Option<SensitivityLabel>,
        /// How the provider resolved the label for this request.
        "outcome" => pub outcome: SensitivityLabelOutcome,
        /// Provider that served the model request.
        "provider" => pub provider: ModelProviderRef,
        /// Provider request identifier of the response that carried the observation, when known.
        "requestId" if is_none => pub request_id: Option<RequestId>,
        /// Agent-loop iteration within the interaction that issued the model request.
        "turnId" => pub turn_id: String,
    }
}

wire_struct! {
    /// Session event "session.context_changed". Updated working directory and git context after the change
    pub struct SessionContextChangedData {
        /// Base commit of current git branch at session start time
        "baseCommit" if is_none => pub base_commit: Option<String>,
        /// Current git branch name
        "branch" if is_none => pub branch: Option<String>,
        /// Current working directory path
        "cwd" => pub cwd: String,
        /// Root directory of the git repository, resolved via git rev-parse
        "gitRoot" if is_none => pub git_root: Option<String>,
        /// Head commit of current git branch at session start time
        "headCommit" if is_none => pub head_commit: Option<String>,
        /// Hosting platform type of the repository (github or ado)
        "hostType" if is_none => pub host_type: Option<WorkingDirectoryContextHostType>,
        /// Set on the immediate preliminary event of a working-directory change, before the git context is resolved. A settled follow-up event (enriched with git context, or cwd-only for a non-repository) is always emitted afterward, so observers may defer to it. Absent on standalone/final events (e.g. relay context changes).
        "pendingGitContext" if is_none => pub pending_git_context: Option<bool>,
        /// Repository identifier derived from the git remote URL ("owner/name" for GitHub, "org/project/repo" for Azure DevOps)
        "repository" if is_none => pub repository: Option<String>,
        /// Raw host string from the git remote URL (e.g. "github.com", "mycompany.ghe.com", "dev.azure.com")
        "repositoryHost" if is_none => pub repository_host: Option<String>,
    }

    /// Session event "session.usage_info". Current context window usage statistics including token and message counts
    pub struct SessionUsageInfoData {
        /// Token count from non-system messages (user, assistant, tool)
        "conversationTokens" if is_none => pub conversation_tokens: Option<i64>,
        /// Current number of tokens in the context window
        "currentTokens" => pub current_tokens: i64,
        /// Whether this is the first usage_info event emitted in this session
        "isInitial" if is_none => pub is_initial: Option<bool>,
        /// Current number of messages in the conversation
        "messagesLength" => pub messages_length: i64,
        /// Token count from system message(s)
        "systemTokens" if is_none => pub system_tokens: Option<i64>,
        /// Maximum token count for the model's context window
        "tokenLimit" => pub token_limit: i64,
        /// Token count from tool definitions
        "toolDefinitionsTokens" if is_none => pub tool_definitions_tokens: Option<i64>,
    }

    /// Session event "session.context_cleared". Context-cleared details emitted when the conversation is cleared (the session.history.clearContext RPC, or the runtime starting a fresh context window)
    pub struct SessionContextClearedData {
        /// Optional initial message set after clearing
        "initialMessage" if is_none => pub initial_message: Option<String>,
        /// Number of conversation messages that were cleared
        "messagesCleared" => pub messages_cleared: i64,
    }

    /// Session event "session.compaction_start". Context window breakdown at the start of LLM-powered conversation compaction
    pub struct SessionCompactionStartData {
        /// Identifier shared with the matching compaction completion event
        "compactionAttemptId" if is_none => pub compaction_attempt_id: Option<String>,
        /// Token count from non-system messages (user, assistant, tool) at compaction start
        "conversationTokens" if is_none => pub conversation_tokens: Option<i64>,
        /// Total context tokens (system + conversation + tool definitions) at compaction start, when known
        "currentTokens" if is_none => pub current_tokens: Option<i64>,
        /// How the compaction ran relative to the conversation: "background" (alongside the turn), "turn_blocking" (the turn waited for it), "pre_prompt" (a non-interactive run waited before recording its prompt), or "direct" (an explicit compaction request). Open set; readers must tolerate other values.
        #[doc(hidden)]
        "execution" if is_none => pub(crate) execution: Option<String>,
        /// Whether the conversation was sent to the compaction model as a single transcript message, because the provider rejected a request for carrying too many messages. Omitted when the input kept its messages.
        #[doc(hidden)]
        "inputCollapsed" if is_none => pub(crate) input_collapsed: Option<bool>,
        /// Model identifier used for compaction, when known
        "model" if is_none => pub model: Option<String>,
        /// For a context_limit_retry compaction, the client's estimate of the prompt tokens in the rejected request that forced it, when known
        #[doc(hidden)]
        "rejectedRequestTokens" if is_none => pub(crate) rejected_request_tokens: Option<i64>,
        /// For a context_limit_retry compaction, how the provider rejected the request that forced it: "payload_too_large" (HTTP 413), "context_window_exceeded" (a context-limit error message) or "message_count_exceeded" (too many messages). Open set; readers must tolerate other values.
        #[doc(hidden)]
        "rejectionKind" if is_none => pub(crate) rejection_kind: Option<String>,
        /// Number of trailing conversation messages (the turn's not-yet-answered input) kept verbatim after the summary instead of being compacted. Omitted when every message at compaction start is summarized.
        #[doc(hidden)]
        "retainedInputMessages" if is_none => pub(crate) retained_input_messages: Option<i64>,
        /// Destination model for a model-switch compaction when it differs from the compacting model; for a HydraFusion turn, the routed root model
        "switchTargetModel" if is_none => pub switch_target_model: Option<String>,
        /// Token count from system message(s) at compaction start
        "systemTokens" if is_none => pub system_tokens: Option<i64>,
        /// Destination prompt-token budget when it differs from the effective compaction token limit
        "targetPromptTokenLimit" if is_none => pub target_prompt_token_limit: Option<i64>,
        /// Model context window token limit the compaction is targeting, when known
        "tokenLimit" if is_none => pub token_limit: Option<i64>,
        /// Token count from tool definitions at compaction start
        "toolDefinitionsTokens" if is_none => pub tool_definitions_tokens: Option<i64>,
        /// What initiated this compaction, when known
        "trigger" if is_none => pub trigger: Option<CompactionTrigger>,
    }

    /// Session event "session.compaction_summarized". A background compaction's summarizer settled; its summary is not applied to the conversation yet. The matching session.compaction_complete follows once it is applied (or discarded) and remains authoritative.
    pub struct SessionCompactionSummarizedData {
        /// Always true: the settled outcome still awaits being applied, which session.compaction_complete reports
        "applyPending" => pub apply_pending: bool,
        /// Identifier shared with the matching compaction start and completion events
        "compactionAttemptId" => pub compaction_attempt_id: String,
        /// Error message if the summarizer failed
        "error" if is_none => pub error: Option<String>,
        /// How the compaction ran relative to the conversation, as on the start event ("background"). Open set; readers must tolerate other values.
        "execution" => pub execution: String,
        /// Bounded reason for a failed summarizer, using the same values as the completion event's failureReason. Unknown future values are preserved.
        "failureReason" if is_none => pub failure_reason: Option<String>,
        /// How the summarizer settled: "succeeded", "failed", or "cancelled". Open set; readers must tolerate other values.
        "outcome" => pub outcome: String,
        /// Whether the summarizer produced a summary that can be applied
        "success" => pub success: bool,
    }

    /// End-to-end timing of a compaction attempt and the configuration it ran under, measured from the start of the compaction to its terminal event.
    pub(crate) struct CompactionCompleteAttemptMetrics {
        /// Estimated input tokens evaluated by the final summarizer pre-dispatch admission check. Absent when no admission check ran.
        #[doc(hidden)]
        "admissionInputTokens" if is_none => pub(crate) admission_input_tokens: Option<f64>,
        /// Input token limit enforced by the final summarizer pre-dispatch admission check. Absent when no admission check ran.
        #[doc(hidden)]
        "admissionLimitTokens" if is_none => pub(crate) admission_limit_tokens: Option<f64>,
        /// Output tokens reserved by the final summarizer pre-dispatch admission check. Absent when unavailable.
        #[doc(hidden)]
        "admissionOutputReserveTokens" if is_none => pub(crate) admission_output_reserve_tokens: Option<f64>,
        /// Time from the decision of the compaction's outcome to this event, in milliseconds. Absent when no outcome was decided.
        #[doc(hidden)]
        "applyDelayMs" if is_none => pub(crate) apply_delay_ms: Option<i64>,
        /// Time a turn, or a prompt-mode run's prompt, spent blocked waiting for this compaction, in milliseconds. Absent for compactions that block nothing.
        #[doc(hidden)]
        "blockingWaitMs" if is_none => pub(crate) blocking_wait_ms: Option<i64>,
        /// Summarizer requests cancelled while in flight, one per model call cancellation reported for this compaction. Not counted in failedRequestCount. Absent when none was cancelled.
        #[doc(hidden)]
        "cancelledRequestCount" if is_none => pub(crate) cancelled_request_count: Option<i64>,
        /// Bounded outcome of the capacity catalog refresh: "not_applicable", "not_needed", "succeeded", "failed" or "capacity_unavailable".
        #[doc(hidden)]
        "capacityRefreshOutcome" if is_none => pub(crate) capacity_refresh_outcome: Option<String>,
        /// How the summarizer's context capacity was established: "authoritative" or "threshold_inferred".
        #[doc(hidden)]
        "capacitySource" if is_none => pub(crate) capacity_source: Option<String>,
        /// Older tool outputs replaced with a placeholder in a summarizer retry after a context-limit rejection. Absent unless any were.
        #[doc(hidden)]
        "contextLimitOmittedToolOutputs" if is_none => pub(crate) context_limit_omitted_tool_outputs: Option<i64>,
        /// Times a summarizer request rejected for exceeding the context limit was retried with a smaller history. Absent when none was.
        #[doc(hidden)]
        "contextLimitShrinkCount" if is_none => pub(crate) context_limit_shrink_count: Option<i64>,
        /// The deadline limit that ended the compaction, in milliseconds. Absent unless a deadline fired.
        #[doc(hidden)]
        "deadlineLimitMs" if is_none => pub(crate) deadline_limit_ms: Option<i64>,
        /// How long after its limit the deadline was observed to fire, in milliseconds. Absent unless a deadline fired.
        #[doc(hidden)]
        "deadlineOvershootMs" if is_none => pub(crate) deadline_overshoot_ms: Option<i64>,
        /// Deadline policy bounding the summarizer: "progress_aware". Events from older runtimes may report "fixed"
        #[doc(hidden)]
        "deadlinePolicy" if is_none => pub(crate) deadline_policy: Option<String>,
        /// Time a background compaction's summarizer was held for the turn's in-flight request to start responding before it was sent, in milliseconds. The compaction's deadline starts when the summarizer is sent. Absent when the summarizer was not held.
        #[doc(hidden)]
        "dispatchWaitMs" if is_none => pub(crate) dispatch_wait_ms: Option<i64>,
        /// Time from the start of the compaction to this event, in milliseconds, whatever the outcome
        #[doc(hidden)]
        "durationMs" => pub(crate) duration_ms: i64,
        /// Summarizer requests that failed with a provider or transport error. Absent when none failed.
        #[doc(hidden)]
        "failedRequestCount" if is_none => pub(crate) failed_request_count: Option<i64>,
        /// Sum of the sampled input token estimates of the summarizer requests that failed, whose usage the provider never reported. Absent when none failed.
        #[doc(hidden)]
        "failedRequestInputTokensEstimate" if is_none => pub(crate) failed_request_input_tokens_estimate: Option<i64>,
        /// Step whose failure ended the compaction before or after its summarizer request: "session_read", "auth_hydration", "model_resolution", "context_breakdown", "token_limit", "start_publication", "pre_compact_hook", "output_hydration", "auth_missing", "agent_context_missing", "summarizer_setup", "summarizer_admission", "summary_parse", "plan_read", "history_write", "background_apply" or "checkpoint_boundary". Absent when the summarizer request itself failed, or nothing failed.
        #[doc(hidden)]
        "failureOperation" if is_none => pub(crate) failure_operation: Option<String>,
        /// Conservative context limit inferred from current history and the automatic compaction threshold. Absent unless capacitySource is "threshold_inferred".
        #[doc(hidden)]
        "inferredContextLimitTokens" if is_none => pub(crate) inferred_context_limit_tokens: Option<f64>,
        /// Retry-After of the latest failed summarizer request, in milliseconds. Absent when that request sent none.
        #[doc(hidden)]
        "lastRetryAfterMs" if is_none => pub(crate) last_retry_after_ms: Option<i64>,
        /// Output token limit of the latest summarizer request. Absent when no request was sent.
        #[doc(hidden)]
        "maxOutputTokens" if is_none => pub(crate) max_output_tokens: Option<f64>,
        /// Reasoning effort the summarizer would have used before any compaction-specific reduction
        #[doc(hidden)]
        "requestedReasoningEffort" if is_none => pub(crate) requested_reasoning_effort: Option<String>,
        /// Total time from a failed summarizer request settling to the next one starting, which includes the retry backoff, in milliseconds. Absent when no request was retried.
        #[doc(hidden)]
        "retryWaitMs" if is_none => pub(crate) retry_wait_ms: Option<i64>,
        /// Historical attachments removed from the summarizer input when it was shrunk. Absent unless the input was shrunk.
        #[doc(hidden)]
        "shrinkRemovedAttachments" if is_none => pub(crate) shrink_removed_attachments: Option<i64>,
        /// Historical reasoning items stripped from the summarizer input when it was shrunk. Absent unless the input was shrunk.
        #[doc(hidden)]
        "shrinkStrippedReasoning" if is_none => pub(crate) shrink_stripped_reasoning: Option<i64>,
        /// Reasoning effort the summarizer requests were sent with
        #[doc(hidden)]
        "summarizerReasoningEffort" if is_none => pub(crate) summarizer_reasoning_effort: Option<String>,
        /// Bounded stage of a failed local summarizer setup. Absent for other compaction outcomes.
        #[doc(hidden)]
        "summarizerSetupStage" if is_none => pub(crate) summarizer_setup_stage: Option<String>,
        /// Estimated time the machine spent suspended or asleep during the compaction, in milliseconds
        #[doc(hidden)]
        "suspendedMs" if is_none => pub(crate) suspended_ms: Option<i64>,
        /// Context utilization threshold, as a fraction of the token limit, whose crossing started this compaction. Absent for compactions not started by a threshold.
        #[doc(hidden)]
        "triggerThreshold" if is_none => pub(crate) trigger_threshold: Option<f64>,
    }

    /// Token usage detail for a single billing category
    pub struct CompactionCompleteCompactionTokensUsedCopilotUsageTokenDetail {
        /// Number of tokens in this billing batch
        "batchSize" => pub batch_size: i64,
        /// Cost per batch of tokens
        "costPerBatch" => pub cost_per_batch: i64,
        /// Model responsible for this billing entry
        "model" if is_none => pub model: Option<String>,
        /// Total token count for this entry
        "tokenCount" => pub token_count: i64,
        /// Token category (e.g., "input", "output")
        "tokenType" => pub token_type: String,
    }

    /// Per-request cost and usage data from the CAPI copilot_usage response field
    pub(crate) struct CompactionCompleteCompactionTokensUsedCopilotUsage {
        /// Default billing model for token details that do not identify their own model
        #[doc(hidden)]
        "model" if is_none => pub(crate) model: Option<String>,
        /// Itemized token usage breakdown
        #[doc(hidden)]
        "tokenDetails" if is_none => pub(crate) token_details: Option<Vec<CompactionCompleteCompactionTokensUsedCopilotUsageTokenDetail>>,
        /// Total cost in nano-AI units for this request
        "totalNanoAiu" => pub total_nano_aiu: f64,
    }

    /// Token usage breakdown for the compaction LLM call (aligned with assistant.usage format)
    pub struct CompactionCompleteCompactionTokensUsed {
        /// Whether the compaction's credit amount was reported for all, some, or none of its calls.
        "aiCreditsStatus" if is_none => pub ai_credits_status: Option<AiCreditsStatus>,
        /// Cached input tokens reused in the compaction LLM call
        "cacheReadTokens" if is_none => pub cache_read_tokens: Option<i64>,
        /// Tokens written to prompt cache in the compaction LLM call
        "cacheWriteTokens" if is_none => pub cache_write_tokens: Option<i64>,
        /// Per-request cost and usage data from the CAPI copilot_usage response field
        #[doc(hidden)]
        "copilotUsage" if is_none => pub(crate) copilot_usage: Option<CompactionCompleteCompactionTokensUsedCopilotUsage>,
        /// Duration of the compaction LLM call in milliseconds
        "duration" if is_none => pub duration: Option<i64>,
        /// Input tokens consumed by the compaction LLM call
        "inputTokens" if is_none => pub input_tokens: Option<i64>,
        /// Model identifier used for the compaction LLM call
        "model" if is_none => pub model: Option<String>,
        /// Model display name captured for the compaction call.
        "modelDisplayName" if is_none => pub model_display_name: Option<String>,
        /// Output tokens produced by the compaction LLM call
        "outputTokens" if is_none => pub output_tokens: Option<i64>,
        /// Provider captured for the compaction call; absent when attribution is unknown.
        "provider" if is_none => pub provider: Option<ModelProviderRef>,
        /// Number of model requests represented by this aggregated compaction usage
        "requestCount" if is_none => pub request_count: Option<i64>,
    }

    /// Evidence about the summarizer's latest model call when a compaction failed. Every value is a string so that new values stay readable by older runtimes.
    pub(crate) struct CompactionCompleteFailureDiagnostics {
        /// Finish reason of the summarizer's latest successful response, such as stop, length, or content_filter
        #[doc(hidden)]
        "finishReason" if is_none => pub(crate) finish_reason: Option<String>,
        /// Failure reason of the summarizer's latest failed model call, kept when a later attempt or the compaction deadline ended the compaction. Uses the failureReason values.
        #[doc(hidden)]
        "lastAttemptFailureReason" if is_none => pub(crate) last_attempt_failure_reason: Option<String>,
        /// Provider error code or type, refined to a bounded rejection category when the code is opaque
        #[doc(hidden)]
        "providerErrorCode" if is_none => pub(crate) provider_error_code: Option<String>,
        /// Bounded kind of that call's transport failure, such as dns, tls, proxy, connection_refused, connection_reset, connect_timeout, or timeout
        #[doc(hidden)]
        "transportErrorKind" if is_none => pub(crate) transport_error_kind: Option<String>,
    }
}

experimental_wire! { wire_struct;
    /// Experimental attribution linking an ordinary event to the HydraFusion turn, phase, and concrete source that produced it.
    pub struct FusionAttribution {
        /// Idempotency identifier for the authoritative commit, when the event belongs to the selected output.
        "commitId" if is_none => pub commit_id: Option<String>,
        /// Conversation scope in which the concrete phase executed.
        "conversationScope" if is_none => pub conversation_scope: Option<String>,
        /// Stable identifier for the HydraFusion turn that produced the event.
        "fusionId" => pub fusion_id: String,
        /// Whether this model request consumed a user steering message rather than only internal Fusion work.
        "hasUserSteering" if is_none => pub has_user_steering: Option<bool>,
        /// ISO 8601 time the event happened, when HydraFusion held it back and published it later. The envelope `timestamp` is when it was published.
        "occurredAt" if is_none => pub occurred_at: Option<String>,
        /// HydraFusion orchestration pattern selected for the turn.
        "pattern" => pub pattern: String,
        /// Identifier of the concrete phase that produced the event.
        "phaseId" if is_none => pub phase_id: Option<String>,
        /// Kind of concrete phase that produced the event.
        "phaseKind" if is_none => pub phase_kind: Option<String>,
        /// HydraFusion routing policy used for the turn.
        "policy" => pub policy: String,
        /// Semantic role assigned to the concrete phase.
        "role" if is_none => pub role: Option<String>,
        /// Concrete model that produced the attributed event.
        "sourceModel" if is_none => pub source_model: Option<String>,
        /// Phase whose output supplied the authoritative content, when different from the executing phase.
        "sourcePhaseId" if is_none => pub source_phase_id: Option<String>,
        /// Synthetic HydraFusion model selected for the session.
        "syntheticModel" => pub synthetic_model: String,
        /// Agent loop turn within the phase that produced a provisional streamed event (`assistant.message_start`, `assistant.message_delta`, `assistant.reasoning_delta`, `assistant.tool_call_delta`), matching the `turnId` of its completed `assistant.message` or `assistant.reasoning`. Each phase runs its own loop, so turn IDs repeat across phases: scope it by `fusionId` and `phaseId`. Absent on other events, which carry their own `turnId`.
        "turnId" if is_none => pub turn_id: Option<String>,
    }
}

wire_struct! {
    /// How far the compaction's summarizer model calls had progressed when the compaction's outcome was decided. Stream statistics describe the latest model request; durationMs and attemptCount cover every request.
    pub(crate) struct CompactionCompleteSummarizerProgress {
        /// Characters of reply text the latest request streamed, counted as received, so it measures output even when the request was cut off before reporting usage. Tool-call arguments and reasoning are not counted. Absent when no request was dispatched.
        #[doc(hidden)]
        "answerChars" if is_none => pub(crate) answer_chars: Option<i64>,
        /// Time since the latest request was dispatched, whether or not it had finished, in milliseconds. Absent when no request was dispatched.
        #[doc(hidden)]
        "attemptAgeMs" if is_none => pub(crate) attempt_age_ms: Option<i64>,
        /// Number of summarizer model requests dispatched, including retries
        #[doc(hidden)]
        "attemptCount" => pub(crate) attempt_count: i64,
        /// Whether the latest request had already returned a response or an error. False when it was still in flight, such as when the compaction deadline cut it off; absent when no request was dispatched.
        #[doc(hidden)]
        "attemptSettled" if is_none => pub(crate) attempt_settled: Option<bool>,
        /// Time from the start of the compaction to the decision of its outcome, in milliseconds
        #[doc(hidden)]
        "durationMs" => pub(crate) duration_ms: i64,
        /// Time since the latest request's last stream event, or since its dispatch if none arrived, in milliseconds. Absent when no request was dispatched.
        #[doc(hidden)]
        "idleMs" if is_none => pub(crate) idle_ms: Option<i64>,
        /// Whether historical attachments and reasoning were dropped from the compaction's input because the session's previous compaction ran out of time.
        #[doc(hidden)]
        "inputShrunk" if is_none => pub(crate) input_shrunk: Option<bool>,
        /// Sampled estimate of the input tokens the latest request sent, taken at dispatch, so it is known even when the request was cut off before reporting usage. Absent when no request was dispatched.
        #[doc(hidden)]
        "inputTokensEstimate" if is_none => pub(crate) input_tokens_estimate: Option<i64>,
        /// Longest gap between two consecutive outputs of the latest request after its first reply text or tool-call output, in milliseconds. Excludes the still-open gap reported as sinceLastOutputMs; absent without such a gap.
        #[doc(hidden)]
        "maxOutputGapAfterAnswerMs" if is_none => pub(crate) max_output_gap_after_answer_ms: Option<i64>,
        /// Longest gap between two consecutive outputs of the latest request up to its first reply text or tool-call output, including the gap that ends there, in milliseconds. Excludes the still-open gap reported as sinceLastOutputMs; absent without such a gap.
        #[doc(hidden)]
        "maxOutputGapBeforeAnswerMs" if is_none => pub(crate) max_output_gap_before_answer_ms: Option<i64>,
        /// Longest gap between two consecutive stream events of the latest request, in milliseconds. Excludes the still-open gap reported as idleMs; absent with fewer than two events.
        #[doc(hidden)]
        "maxStreamEventGapMs" if is_none => pub(crate) max_stream_event_gap_ms: Option<i64>,
        /// Stream events of the latest request that carried observable output
        #[doc(hidden)]
        "outputEventCount" => pub(crate) output_event_count: i64,
        /// Characters of reasoning text, summarized or raw, the latest request streamed, counted as received. Encrypted reasoning is not counted. Absent when no request was dispatched.
        #[doc(hidden)]
        "reasoningChars" if is_none => pub(crate) reasoning_chars: Option<i64>,
        /// Time since the latest request's last observable output, in milliseconds. Unlike idleMs, keepalive deltas do not reset it. Absent when no output arrived.
        #[doc(hidden)]
        "sinceLastOutputMs" if is_none => pub(crate) since_last_output_ms: Option<i64>,
        /// Token-bearing stream events the latest request received, keepalive deltas included
        #[doc(hidden)]
        "streamEventCount" => pub(crate) stream_event_count: i64,
        /// Time from dispatching the latest request to its first reply text or tool-call output, in milliseconds. Reasoning does not count. Absent when no such output arrived.
        #[doc(hidden)]
        "timeToFirstAnswerOutputMs" if is_none => pub(crate) time_to_first_answer_output_ms: Option<i64>,
        /// Time from dispatching the latest request to its first observable text, reasoning, or tool-call output, in milliseconds. Absent when no output arrived.
        #[doc(hidden)]
        "timeToFirstOutputMs" if is_none => pub(crate) time_to_first_output_ms: Option<i64>,
        /// Time from dispatching the latest request to its first token-bearing stream event, in milliseconds. Absent when no stream event arrived.
        #[doc(hidden)]
        "timeToFirstTokenMs" if is_none => pub(crate) time_to_first_token_ms: Option<i64>,
    }
}

/// Session event "session.compaction_complete". Conversation compaction results including success status, metrics, and optional error details
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionCompactionCompleteData {
    /// Authoritative active-workflow reminder appended to the compacted context
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) active_workflow_summary: Option<String>,
    /// How long the compaction attempt took end to end, how long it blocked the user, and the configuration it ran under
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) attempt_metrics: Option<Box<CompactionCompleteAttemptMetrics>>,
    /// Canonical model identifier used for model-specific behavior when replaying compaction
    #[serde(skip_serializing_if = "Option::is_none")]
    pub behavior_model_id: Option<String>,
    /// Checkpoint snapshot number created for recovery
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checkpoint_number: Option<i64>,
    /// File path where the checkpoint was stored
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checkpoint_path: Option<String>,
    /// Client-generated request ID (X-Request-Id header) the runtime sent with the latest compaction LLM request. Present even when the request failed before any response arrived.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) client_request_id: Option<String>,
    /// Identifier shared with the matching compaction start event
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compaction_attempt_id: Option<String>,
    /// Token usage breakdown for the compaction LLM call (aligned with assistant.usage format)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compaction_tokens_used: Option<CompactionCompleteCompactionTokensUsed>,
    /// Token count from non-system messages (user, assistant, tool) after compaction
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversation_tokens: Option<i64>,
    /// User-supplied focus instructions provided to a manual `/compact` invocation. Omitted for automatic compaction and for manual compaction with no focus text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_instructions: Option<String>,
    /// Error message if compaction failed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// How the compaction ran relative to the conversation: "background" (alongside the turn), "turn_blocking" (the turn waited for it), "pre_prompt" (a non-interactive run waited before recording its prompt), or "direct" (an explicit compaction request). Open set; readers must tolerate other values.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) execution: Option<String>,
    /// Evidence about the summarizer's latest model call for a failed compaction, so a failure its reason alone does not explain can be diagnosed
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) failure_diagnostics: Option<CompactionCompleteFailureDiagnostics>,
    /// Bounded reason for a typed failed outcome. Unknown future values are preserved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_reason: Option<String>,
    /// Experimental HydraFusion attribution for a compaction a HydraFusion turn ran before its first phase.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fusion: Option<FusionAttribution>,
    /// Model identifier at admission when routing later changed to the reported compaction model
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initial_model: Option<String>,
    /// Number of messages removed during compaction
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messages_removed: Option<i64>,
    /// Model identifier used for compaction when provider usage does not already supply it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Typed terminal outcome for this observed compaction completion. Unknown future values are preserved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    /// Bounded reason for an expected non-application outcome such as cancellation or no applicable history. Unknown future values are preserved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome_reason: Option<String>,
    /// Total tokens in conversation after compaction
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_compaction_tokens: Option<i64>,
    /// Number of messages before compaction
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pre_compaction_messages_length: Option<i64>,
    /// Total tokens in conversation before compaction
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pre_compaction_tokens: Option<i64>,
    /// Reasoning effort level the compaction summarizer request used, if applicable (e.g. "none", "low", "medium", "high", "xhigh", "max")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    /// Reasoning in the retained tail was generated against the replaced prefix.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) reasoning_pruned: Option<bool>,
    /// GitHub request tracing ID (x-github-request-id header) for the compaction LLM call
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<RequestId>,
    /// Reasoning baseline on the replacement summary, preserved when replay skips the compacted history
    #[serde(skip_serializing_if = "Option::is_none")]
    pub responses_reasoning: Option<ResponsesReasoning>,
    /// Copilot service request ID (x-copilot-service-request-id header) for the compaction LLM call
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_request_id: Option<String>,
    /// For failed compaction only: the HTTP status code of the compaction LLM call failure, when it carried one. Absent for successful compaction and for failures without an HTTP status (e.g. an empty model response or a transport error).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_code: Option<i64>,
    /// Whether compaction completed successfully
    pub success: bool,
    /// How far the summarizer model calls had progressed when the outcome was decided, so a stalled summarizer can be told from a slow one
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) summarizer_progress: Option<CompactionCompleteSummarizerProgress>,
    /// LLM-generated summary of the compacted conversation history
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary_content: Option<String>,
    /// Destination model for a model-switch compaction when it differs from the compacting model; for a HydraFusion turn, the routed root model
    #[serde(skip_serializing_if = "Option::is_none")]
    pub switch_target_model: Option<String>,
    /// Token count from system message(s) after compaction
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_tokens: Option<i64>,
    /// Destination prompt-token budget when it differs from the effective compaction token limit
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_prompt_token_limit: Option<i64>,
    /// Open accounting-basis identifier for trustworthy paired pre/post token measurements. The current runtime emits local_full_context_estimate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_accounting_basis: Option<String>,
    /// Model context window token limit the compaction was targeting, when known
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_limit: Option<i64>,
    /// Number of tokens removed during compaction
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tokens_removed: Option<i64>,
    /// Token count from tool definitions after compaction
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_definitions_tokens: Option<i64>,
    /// What initiated this compaction, when known
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger: Option<CompactionTrigger>,
}

experimental_wire! { wire_struct;
    /// Privacy-safe reference to a permission-protected action that remains blocked for the current Autopilot epoch
    pub struct BlockedPermissionAction {
        /// Permission-recovery episode that owns this blocked action
        "episodeId" => pub episode_id: String,
        /// Controlled permission request kind for the blocked action
        "permissionKind" => pub permission_kind: String,
        /// Recovery transition that made the action binding for the epoch
        "recoveryReason" => pub recovery_reason: PermissionRecoveryReason,
        /// Tool call that produced the final blocked permission request. Consumers can join this identifier to labeled permission and tool events for user-facing details.
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }
}

wire_struct! {
    pub struct PermissionRecoveryAttempt {
        /// Unique identifier for this attempt record
        "attemptId" => pub attempt_id: String,
        /// How the runtime handled this attempt
        "disposition" => pub disposition: PermissionRecoveryAttemptDisposition,
        /// One-based position of this attempt in the episode
        "ordinal" => pub ordinal: i64,
        /// Controlled permission request kind, such as shell, path, URL, or tool
        "permissionKind" => pub permission_kind: String,
        /// Controlled reason for the attempt disposition
        "reason" => pub reason: PermissionRecoveryAttemptReason,
        /// Relationship between this attempt and earlier attempts in the episode
        "relation" => pub relation: PermissionRecoveryAttemptRelation,
        /// SHA-256 fingerprint of normalized request data; raw permission arguments are not included
        "requestFingerprint" => pub request_fingerprint: String,
        /// Whether this deferral happened because the automatic permission review ended without a verdict (timeout, empty or unparseable reply). Such a deferral assesses nothing: it does not make a later identical request a repeated attempt or count toward the attempt limit. Older runtimes ignore it.
        "reviewIncomplete" if is_none => pub review_incomplete: Option<bool>,
        /// Tool-call identifier associated with this attempt, when available
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }
}

experimental_wire! { wire_struct;
    /// Replay-safe epoch counters for Autopilot Assisted Permissions recovery
    pub struct PermissionRecoveryRunState {
        /// Number of blocked recovery episodes since the latest successful permitted effectful tool call
        "consecutiveBlockedEpisodes" => pub consecutive_blocked_episodes: i64,
        /// Whether the claimed epoch terminal is an authoritative permission-recovery block that remains latched until the next genuine root user message
        "permissionRecoveryTerminalClaimed" if is_none => pub permission_recovery_terminal_claimed: Option<bool>,
        /// Bounded oldest-to-newest rolling window of qualifying outcomes ('d' for a denial disposition, 'p' for a successful permitted effectful tool call) used by the run-wide denial-rate breaker
        "recentOutcomes" if is_none => pub recent_outcomes: Option<String>,
        /// Whether a permission-recovery terminal completion has already been claimed for the epoch
        "terminalOutcomeClaimed" => pub terminal_outcome_claimed: bool,
        /// Total deferred, denied, or blocked attempt transitions in the current genuine-user-message epoch
        "totalDenialDispositions" => pub total_denial_dispositions: i64,
    }
}

wire_struct! {
    /// Authoritative snapshot of an Autopilot permission-recovery episode
    pub struct PermissionRecoveryData {
        /// Ordered privacy-safe record of permission attempts and the successful alternative, when any
        "attempts" => pub attempts: Vec<PermissionRecoveryAttempt>,
        /// Stable identifier shared by every transition in this recovery episode
        "episodeId" => pub episode_id: String,
        /// Maximum number of distinct autonomous permission attempts allowed before escalation
        "maxAttempts" => pub max_attempts: i64,
        /// Policy selected from the current client's response capability; mode or client changes may update it during recovery
        "onBlocked" => pub on_blocked: PermissionRecoveryOnBlocked,
        /// Subagent identifier that owns this recovery episode when the request was delegated through a parent permission service
        "ownerAgentId" if is_none => pub owner_agent_id: Option<String>,
        /// Root or child execution-session identifier that owns this recovery episode; omitted for legacy snapshots
        "ownerSessionId" if is_none => pub owner_session_id: Option<String>,
        /// Controlled reason for the latest episode transition
        "reason" => pub reason: PermissionRecoveryReason,
        /// Optional replay checkpoint for the epoch-scoped permission-recovery breaker. New runtimes persist it on state-changing recovery snapshots; older runtimes ignore it.
        "runState" if is_none => pub run_state: Option<PermissionRecoveryRunState>,
        /// Current lifecycle state of the recovery episode
        "status" => pub status: PermissionRecoveryStatus,
    }
}

experimental_wire! { wire_struct;
    /// Structured reason that the task cannot continue without intervention
    pub struct TaskBlocker {
        /// Category of intervention that blocked the task
        "kind" => pub kind: TaskBlockerKind,
        /// Permission-recovery episode that produced this blocker
        "permissionRecovery" => pub permission_recovery: PermissionRecoveryData,
        /// Controlled reason for the current blocked state
        "reason" => pub reason: TaskBlockerReason,
        /// Whether a later user response or steering message can resume the task
        "resumable" => pub resumable: bool,
    }
}

wire_struct! {
    /// Session event "session.task_complete". Task completion notification with summary from the agent
    pub struct SessionTaskCompleteData {
        /// Permission-protected actions that remained blocked for this genuine-user-message epoch. Present on successful completion when the objective was completed without them and on blocked completion when one or more were required.
        "blockedActions" if is_none => pub blocked_actions: Option<Vec<BlockedPermissionAction>>,
        /// Structured blocker details when outcome is blocked
        "blocker" if is_none => pub blocker: Option<TaskBlocker>,
        /// Active autopilot objective ID evaluated by the completion reviewer
        "objectiveId" if is_none => pub objective_id: Option<i64>,
        /// Semantic completion decision. Absent on legacy events and invalid tool calls
        "outcome" if is_none => pub outcome: Option<TaskCompletionOutcome>,
        /// Label-safe runtime rationale for the completion decision (e.g. a cancellation or pause/resume downgrade), when one applies. Reviewer-authored rationale is intentionally omitted here because this event has no IFC label channel; the reviewer's findings remain available through its own labeled sub-agent events
        "reason" if is_none => pub reason: Option<String>,
        /// Whether the task was accepted as complete. False when validation failed or completion was rejected or blocked by the reviewer
        "success" if is_none => pub success: Option<bool>,
        /// Summary of the completed task, provided by the agent
        "summary" if is_none => pub summary: Option<String>,
    }

    /// Inclusive durable event range summarized by a completion receipt.
    pub struct CompletionReceiptEventRange {
        /// Identifier of the assistant turn-end event that ends the covered exchange. Always equals the receipt's sourceEventId, so either field is a valid join key.
        "endEventId" => pub end_event_id: String,
        /// Identifier of the user message that starts the covered exchange.
        "startEventId" => pub start_event_id: String,
    }

    /// Final structured tool completion in the covered event range.
    pub struct CompletionReceiptFinalTool {
        /// Process exit code from a structured shell result, when available.
        "exitCode" if is_none => pub exit_code: Option<i64>,
        /// Structured success or failure status from the tool completion event.
        "status" => pub status: CompletionReceiptToolStatus,
        /// Unique identifier of the completed tool call.
        "toolCallId" => pub tool_call_id: String,
        /// Tool name from the matching tool execution start event, when available.
        "toolName" if is_none => pub tool_name: Option<String>,
    }
}

experimental_wire! { wire_struct;
    /// Session event "session.completion_receipt". Behavior-neutral record of structured runtime facts present when an agent completion decision is accepted.
    pub struct SessionCompletionReceiptData {
        /// One-based accepted completion receipt ordinal in the durable session history.
        "attempt" => pub attempt: i64,
        /// Inclusive durable event range summarized by this receipt.
        "eventRange" => pub event_range: CompletionReceiptEventRange,
        /// Number of failed structured tool completions in the covered range.
        "failedToolCount" => pub failed_tool_count: i64,
        /// Final structured tool completion in the covered range, when one exists.
        "finalTool" if is_none => pub final_tool: Option<CompletionReceiptFinalTool>,
        /// Version of the completion receipt payload.
        "schemaVersion" => pub schema_version: i64,
        /// Identifier of the assistant turn-end event that supplied the accepted completion boundary. This is the receipt's idempotency key, and always equals eventRange.endEventId.
        "sourceEventId" => pub source_event_id: String,
        /// Runtime reason the completion decision was accepted.
        "stopReason" => pub stop_reason: CompletionReceiptStopReason,
        /// Number of successful structured tool completions in the covered range.
        "successfulToolCount" => pub successful_tool_count: i64,
    }

    /// Session event "session.fusion_route_started". Experimental transient signal that HydraFusion routing has started for an eligible turn.
    pub struct SessionFusionRouteStartedData {
        /// Identifier for this routing attempt before a durable Fusion turn exists.
        "attemptId" => pub attempt_id: String,
        /// HydraFusion routing policy requested for the turn.
        "policy" if is_none => pub policy: Option<String>,
        /// Synthetic HydraFusion model selected for the session.
        "syntheticModel" if is_none => pub synthetic_model: Option<String>,
        /// Kind of turn being routed.
        "turnKind" => pub turn_kind: FusionTurnKind,
    }

    /// Session event "session.fusion_route_failed". Experimental durable HydraFusion routing failure and the deterministic concrete fallback selected for the turn.
    pub struct SessionFusionRouteFailedData {
        /// Identifier of the routing attempt that failed.
        "attemptId" => pub attempt_id: String,
        /// Provider or validation error detail, when available.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// Concrete model selected as the deterministic fallback.
        "fallbackModel" => pub fallback_model: String,
        /// Identifier of the HydraFusion turn whose routing failed; its fallback phase runs under the same id. Absent on events written before it was recorded.
        "fusionId" if is_none => pub fusion_id: Option<String>,
        /// HydraFusion routing policy requested for the turn.
        "policy" => pub policy: String,
        /// Stable machine-readable reason for the routing failure.
        "reason" => pub reason: String,
        /// Elapsed routing time in milliseconds before the failure.
        "routingLatencyMs" if is_none => pub routing_latency_ms: Option<f64>,
        /// Synthetic HydraFusion model selected for the session.
        "syntheticModel" => pub synthetic_model: String,
    }

    pub struct FusionCritic {
        /// Concrete model selected for this critic.
        #[doc = experimental_type_docs!()]
        "model" => pub model: String,
        /// Unique execution phase identifier for this critic.
        #[doc = experimental_type_docs!()]
        "phaseId" => pub phase_id: String,
        /// Explicit reasoning effort selected for this critic, if supplied.
        #[doc = experimental_type_docs!()]
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
    }

    /// A planned step in a multi-model Fusion escalation target.
    pub struct EscalationTargetStep {
        /// Concrete model ID assigned to this step.
        "modelId" => pub model_id: String,
        /// Planned reasoning effort for this step, when applicable.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// Role of this step within the Fusion escalation plan (e.g. `generation`, `judge`, `repair`, `critic`).
        "role" => pub role: String,
    }

    /// Validated model or Fusion workflow plan that escalation targets.
    pub struct EscalationTarget {
        /// Concrete primary model ID for the escalated target.
        "modelId" => pub model_id: String,
        /// Fusion orchestration pattern planned for escalation (e.g. `cascade` or `solo`), omitted for single-model Auto escalation.
        "pattern" if is_none => pub pattern: Option<String>,
        /// Planned reasoning effort for the escalated target model, when applicable.
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// Ordered list of planned steps for a Fusion escalation target (describing planned roles, models, and efforts, not a guarantee every step ran), omitted for single-model Auto escalation.
        "steps" if is_none => pub steps: Option<Vec<EscalationTargetStep>>,
    }

    /// Whether the user can escalate the current Auto or Fusion turn to a stronger pre-minted model or plan.
    pub struct EscalationAvailability {
        /// Whether escalation is available for this turn.
        "available" => pub available: bool,
        /// Validated escalation target that will run when available.
        "target" if is_none => pub target: Option<EscalationTarget>,
        /// Machine-readable reason why escalation is unavailable (e.g. `already_at_ceiling`, `non_solo_pattern`, `uncarded_model`, `no_eligible_target`).
        "unavailableReason" if is_none => pub unavailable_reason: Option<String>,
    }

    /// Durable server recommendation for subsequent HydraFusion turns.
    pub struct FusionFollowUpRecommendation {
        /// Recommended routing action for the next compaction turn.
        "compactionTurn" => pub compaction_turn: FusionFollowUpAction,
        /// Recommended routing action for the next user-message turn.
        "userTurn" => pub user_turn: FusionFollowUpAction,
    }

    /// Presentation-neutral phase planned for a HydraFusion turn.
    pub struct FusionPhasePlanStep {
        /// Whether the phase executes only when an earlier phase requests it.
        "conditional" => pub conditional: bool,
        /// Kind of phase that may execute.
        "kind" => pub kind: FusionPhaseKind,
        /// Semantic role assigned to the phase.
        "role" => pub role: String,
        /// Conversation scope in which the phase executes.
        "scope" => pub scope: FusionConversationScope,
    }

    /// Validated HydraFusion routing capability scores.
    pub struct FusionScores {
        /// Code-generation capability score returned by the authenticated router.
        "codeGen" => pub code_gen: f64,
        /// Debugging capability score returned by the authenticated router.
        "debugging" => pub debugging: f64,
        /// Reasoning capability score returned by the authenticated router.
        "reasoning" => pub reasoning: f64,
        /// Tool-use capability score returned by the authenticated router.
        "toolUse" => pub tool_use: f64,
    }
}

/// Session event "session.fusion_resolved". Experimental durable validated HydraFusion route and turn policy. An empty phase plan with pattern single runs an ordinary streaming turn, without phase or commit events.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionFusionResolvedData {
    /// Version of the validated HydraFusion event contract.
    pub contract_version: i64,
    /// Planned Critique phase identities, including independent critics with repeated model IDs. May be absent in older events; consumers then use secondaryModel for the legacy critic.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub critics: Option<Vec<FusionCritic>>,
    /// Pre-minted escalation availability metadata for this Fusion turn, when supplied by CAPI.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub escalation: Option<EscalationAvailability>,
    /// Concrete model used when the planned primary model cannot execute.
    pub fallback_model: String,
    /// Router recommendation controlling reuse or rerouting on later turns.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow_up: Option<FusionFollowUpRecommendation>,
    /// Concrete model recommended for eligible follow-up turns.
    pub follow_up_model: String,
    /// Stable identifier for the resolved HydraFusion turn.
    pub fusion_id: String,
    /// Short human-readable summary of the selected workflow, suitable for immediate client display after routing. May be absent in older durable events; omit the explanation or derive one from pattern and phasePlan. Display text, not a stable machine-readable value.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// Concrete model selected for Cascade escalation-gate calls, when required.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub judge_model: Option<String>,
    /// Version of the executable model universe used for selection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_universe_version: Option<String>,
    /// Validated orchestration pattern selected for the turn.
    pub pattern: FusionPattern,
    /// Presentation-neutral phase plan for workflow progress. An empty plan with pattern single runs an ordinary streaming turn, without phase or commit events.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phase_plan: Option<Vec<FusionPhasePlanStep>>,
    /// Version of the validated execution-plan format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan_version: Option<String>,
    /// HydraFusion routing policy used to resolve the plan.
    pub policy: String,
    /// Version of the local routing policy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_version: Option<String>,
    /// Concrete model selected for the primary solver phase.
    pub primary_model: String,
    /// Reasoning effort the route planned for the primary solver phase, before it is normalized to a level the model supports. Absent when the route planned none.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_reasoning_effort: Option<String>,
    /// Concrete model selected for Cascade repair, when required.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repair_model: Option<String>,
    /// Router A/B/C arm CAPI reported routing the plan with: control (CAPI prod routing), decisions (the Decisions router) or rl (the RL router). Absent when CAPI did not report a known arm, for a route not planned by CAPI, and in older events.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub router_arm: Option<String>,
    /// Router implementation that supplied the plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route_source: Option<String>,
    /// Elapsed time in milliseconds required to resolve and validate the route.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub routing_latency_ms: Option<f64>,
    /// Identifier of the local policy rule that matched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_id: Option<String>,
    /// Zero-based index of the local policy rule that matched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_index: Option<i64>,
    /// Human-readable name of the local policy rule that matched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_name: Option<String>,
    /// Validated capability scores used to select the route.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scores: Option<FusionScores>,
    /// Concrete model selected for Critique review, or the legacy Cascade judge/repair model when role-specific fields are absent.
    pub secondary_model: Option<String>,
    /// Identifier of the server policy rule whose workflow the plan's steps describe, when CAPI's sticky root routing replaced the workflow of `ruleId`'s rule to keep the previous turn's root model. Absent when no substitution occurred.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_rule_id: Option<String>,
    /// Synthetic HydraFusion model selected for the session.
    pub synthetic_model: String,
    /// Identifier of the session turn associated with the route.
    pub turn_id: String,
}

/// Session event "session.fusion_completed". Experimental durable aggregate outcome of a HydraFusion turn. Phase-free Single reports completed, degraded, failed, or cancelled; staged patterns emit this event only on successful or degraded completion.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionFusionCompletedData {
    /// True when the committed first pass ended with background work outstanding, so that work's completion notifications continue the conversation; absent otherwise.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub awaiting_background_work: Option<bool>,
    /// Total cached input tokens reported by the turn.
    pub cached_tokens: i64,
    /// Total tokens written to prompt cache by the turn.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_write_tokens: Option<i64>,
    /// Idempotency identifier for completion; a phase-free Single has no commit replay.
    pub commit_id: String,
    /// Reason the turn used a degraded route, when applicable.
    pub degraded_reason: Option<String>,
    /// Total elapsed execution time for the HydraFusion turn in milliseconds.
    pub duration_ms: f64,
    /// Error reported by a failed ordinary Single turn, when available.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    /// Failure category of an ordinary Single turn, which has no phase failure record.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_reason: Option<String>,
    /// Concrete model that supplied the authoritative final content.
    pub final_source_model: Option<String>,
    /// Phase whose output supplied the final content, or null for a phase-free Single.
    pub final_source_phase_id: Option<String>,
    /// Concrete model recommended for eligible follow-up turns.
    pub follow_up_model: String,
    /// Stable identifier for the completed HydraFusion turn.
    pub fusion_id: String,
    /// Total input tokens consumed by the turn.
    pub input_tokens: i64,
    /// Stable aggregate outcome. Phase-free Single reports completed, degraded, failed, or cancelled; staged patterns emit this event only on successful or degraded completion.
    pub outcome: String,
    /// Total output tokens produced by the turn.
    pub output_tokens: i64,
    /// HydraFusion orchestration pattern executed for the turn.
    pub pattern: FusionPattern,
    /// Number of concrete phases attempted by the turn.
    pub phase_count: i64,
    /// Planned reasoning effort of an ordinary Single turn, which has no phase record.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    /// Total concrete model requests made by the turn.
    pub request_count: i64,
    /// Why the committed first pass was not reviewed, when the turn skipped its judge or critic: user_halted, awaiting_background_work, selection_changed or read_only_first_pass; absent when the turn ran its review or had none to run.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_skipped_reason: Option<String>,
    /// Synthetic HydraFusion model selected for the session.
    pub synthetic_model: String,
    /// Total normalized AI-unit cost reported by the turn, in nano-AIU.
    pub total_nano_aiu: f64,
    /// Identifier of the session turn associated with the completion.
    pub turn_id: String,
}

wire_struct! {
    /// Session event "session.permission_recovery". Authoritative snapshot of an Autopilot permission-recovery episode
    pub struct SessionPermissionRecoveryData {
        /// Ordered privacy-safe record of permission attempts and the successful alternative, when any
        "attempts" => pub attempts: Vec<PermissionRecoveryAttempt>,
        /// Stable identifier shared by every transition in this recovery episode
        "episodeId" => pub episode_id: String,
        /// Maximum number of distinct autonomous permission attempts allowed before escalation
        "maxAttempts" => pub max_attempts: i64,
        /// Policy selected from the current client's response capability; mode or client changes may update it during recovery
        "onBlocked" => pub on_blocked: PermissionRecoveryOnBlocked,
        /// Subagent identifier that owns this recovery episode when the request was delegated through a parent permission service
        "ownerAgentId" if is_none => pub owner_agent_id: Option<String>,
        /// Root or child execution-session identifier that owns this recovery episode; omitted for legacy snapshots
        "ownerSessionId" if is_none => pub owner_session_id: Option<String>,
        /// Controlled reason for the latest episode transition
        "reason" => pub reason: PermissionRecoveryReason,
        /// Optional replay checkpoint for the epoch-scoped permission-recovery breaker. New runtimes persist it on state-changing recovery snapshots; older runtimes ignore it.
        "runState" if is_none => pub run_state: Option<PermissionRecoveryRunState>,
        /// Current lifecycle state of the recovery episode
        "status" => pub status: PermissionRecoveryStatus,
    }

    /// A stored instruction supplied by the owning host. It is not a user message or fixed session policy.
    pub struct HostInstructionData {
        /// Instruction text, as supplied by the host.
        "content" => pub content: String,
        /// Identifier returned by `session.sendMessages`.
        "messageId" => pub message_id: String,
        /// Model-facing role of the instruction.
        "role" => pub role: HostInstructionRole,
    }

    /// Original request-level and effective output format for a provider history boundary, in the session.send responseFormat shape; an absent format is plain text
    pub struct ResponsesTextFormat {
        /// Effective output format selected before this message, independent of the request-level format
        "format" if is_none => pub format: Option<serde_json::Value>,
        /// Original request-level output format, retained while replaying this conversation prefix
        "initialFormat" if is_none => pub initial_format: Option<serde_json::Value>,
    }

    /// Session event "user.message". Payload of `user.message` with displayed and model-transformed content, attachments, source/delivery metadata, actor attribution, mode, and telemetry IDs.
    pub struct UserMessageData {
        /// GitHub login attributed by the host to the multiplayer participant who sent this message. Absent when the host did not provide participant attribution.
        "actorLogin" if is_none => pub actor_login: Option<String>,
        /// True when the host marked this message as written by an agent, not the user, such as the kickoff of a session another agent created. Automatic permission decisions never treat it as the user's own words. Compaction gives the user's own messages priority over it, unless it is the conversation's first message. Absent in other messages and in older events.
        #[doc(hidden)]
        "agentAuthored" if is_none => pub agent_authored: Option<bool>,
        /// The agent mode that was active when this message was sent
        "agentMode" if is_none => pub agent_mode: Option<UserMessageAgentMode>,
        /// Files, selections, or GitHub references attached to the message
        "attachments" if is_none => pub attachments: Option<Vec<serde_json::Value>>,
        /// IDs of accepted assistant messages that caused this delivered inter-agent prompt, referring to assistant.message.data.messageId across the agent tree. Captured when sending and retained through queued or immediate delivery. An empty list means no model-produced dependency; absence means provenance is unavailable.
        "causalDependencies" if is_none => pub causal_dependencies: Option<Vec<String>>,
        /// Opaque clientTurnId the caller supplied on the send that delivered this message, echoed when the message is consumed, whether it started a turn, drained from the queue or was consumed as steering. Absent when that send supplied none.
        "clientTurnId" if is_none => pub client_turn_id: Option<String>,
        /// The user's message text as displayed in the timeline
        "content" => pub content: String,
        /// How this message was delivered to the agentic loop relative to loop state (idle-start vs. steering/queued while busy). The timing axis; combine with `source` (origin) for the full picture. Used for telemetry attribution.
        "delivery" if is_none => pub delivery: Option<UserMessageDelivery>,
        /// Whether the submitted prompt or attachments contain a task, before adding generated context such as timestamps; independent of timeline display text. Absent in older events.
        "hasSubmittedTask" if is_none => pub has_submitted_task: Option<bool>,
        /// Ordered host instructions delivered immediately after this message.
        "hostInstructionsAfter" if is_none => pub host_instructions_after: Option<Vec<HostInstructionData>>,
        /// Ordered host instructions delivered immediately before this message.
        "hostInstructionsBefore" if is_none => pub host_instructions_before: Option<Vec<HostInstructionData>>,
        /// CAPI interaction ID for correlating this user message with its turn
        "interactionId" if is_none => pub interaction_id: Option<String>,
        /// True when this user message was auto-injected by autopilot's continuation loop rather than typed by the user; used to distinguish autopilot-driven turns in telemetry.
        "isAutopilotContinuation" if is_none => pub is_autopilot_continuation: Option<bool>,
        /// Stable identity of the logical user message, matching the ID returned by send and retained by pending queue snapshots
        "messageId" if is_none => pub message_id: Option<String>,
        /// Path-backed native document attachments that stayed on the tagged_files path flow because native upload could not read them or would exceed the request size limit
        "nativeDocumentPathFallbackPaths" if is_none => pub native_document_path_fallback_paths: Option<Vec<String>>,
        /// Parent agent task ID for background telemetry correlated to this user turn
        "parentAgentTaskId" if is_none => pub parent_agent_task_id: Option<String>,
        /// Provider reasoning settings anchored before this model-facing message for cache-stable replay; the historical responsesReasoning name is retained for compatibility
        "responsesReasoning" if is_none => pub responses_reasoning: Option<ResponsesReasoning>,
        /// Provider output format anchored before this model-facing message for cache-stable replay
        "responsesTextFormat" if is_none => pub responses_text_format: Option<ResponsesTextFormat>,
        /// Origin of this message, used for timeline filtering and attribution (e.g., `skill-pdf` for hidden skill injection or `agent-<agent-id>` for an inter-agent prompt)
        "source" if is_none => pub source: Option<String>,
        /// Normalized document MIME types that were sent natively instead of through tagged_files XML
        "supportedNativeDocumentMimeTypes" if is_none => pub supported_native_document_mime_types: Option<Vec<String>>,
        /// Transformed version of the message sent to the model, with XML wrapping, timestamps, and other augmentations for prompt caching
        "transformedContent" if is_none => pub transformed_content: Option<String>,
        /// The agent-loop turn ID that consumed this message; absent when no agent-loop turn consumed it
        "turnId" if is_none => pub turn_id: Option<String>,
    }
}

/// Session event "pending_messages.modified". Empty payload; the event signals that the pending message queue has changed
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingMessagesModifiedData {}

wire_struct! {
    pub struct ToolTurnBudget {
        /// Maximum logical model turns allowed for this request.
        "limit" => pub limit: i64,
        /// Logical model turns already admitted for this request.
        "used" => pub used: i64,
    }

    /// Session event "assistant.turn_start". Turn initialization metadata including identifier and interaction tracking
    pub struct AssistantTurnStartData {
        /// Agent mode whose tools this turn's run was offered. Absent on historical events and sub-agent turns.
        "agentMode" if is_none => pub agent_mode: Option<SessionMode>,
        /// CAPI interaction ID for correlating this turn with upstream telemetry
        "interactionId" if is_none => pub interaction_id: Option<String>,
        /// Model identifier used for this turn, when known
        "model" if is_none => pub model: Option<String>,
        /// Parent task tool call ID when this turn belongs to a sub-agent
        "parentToolCallId" if is_none => pub parent_tool_call_id: Option<String>,
        /// Maximum and consumed logical model turns for the active request.
        #[doc(hidden)]
        "toolTurnBudget" if is_none => pub tool_turn_budget: Option<ToolTurnBudget>,
        /// Identifier for this turn within the agentic loop, typically a stringified turn number
        "turnId" => pub turn_id: String,
    }

    /// Session event "assistant.turn_retry". Metadata for an additional model inference attempt within an existing assistant turn
    pub struct AssistantTurnRetryData {
        /// Model identifier used for this retry, when known
        "model" if is_none => pub model: Option<String>,
        /// Provider or runtime classification that caused the retry, when known
        "reason" if is_none => pub reason: Option<String>,
        /// Identifier of the turn whose model inference is being retried
        "turnId" => pub turn_id: String,
    }

    /// Session event "assistant.service_tier_wait". An ephemeral wait before retrying a model request after a service-tier capacity refusal. This event is experimental and is not persisted.
    pub struct AssistantServiceTierWaitData {
        /// One-based number of this capacity wait within the model request
        "attempt" => pub attempt: i64,
        /// Message ids of output from the refused attempt that clients should discard
        "discardedMessageIds" if is_none => pub discarded_message_ids: Option<Vec<String>>,
        /// Reasoning ids from the refused attempt that clients should discard
        "discardedReasoningIds" if is_none => pub discarded_reasoning_ids: Option<Vec<String>>,
        /// Model identifier used for the refused request
        "model" if is_none => pub model: Option<String>,
        /// Seconds of the service-tier wait budget left after this wait
        "remainingBudgetSeconds" => pub remaining_budget_seconds: f64,
        /// Seconds the runtime waits before retrying
        "retryAfterSeconds" => pub retry_after_seconds: f64,
        /// Service tier the runtime will retry
        "serviceTier" => pub service_tier: String,
        /// Identifier of the turn whose model request is waiting
        "turnId" => pub turn_id: String,
    }

    /// Session event "agent.interrupted". Metadata for work the user interrupted while the agent was running
    pub struct AgentInterruptedData {
        /// What the agent was doing when the user interrupted it
        "activity" => pub activity: AgentInterruptedActivity,
        /// For an interrupted model call: the provider endpoint the request targeted
        "apiEndpoint" if is_none => pub api_endpoint: Option<String>,
        /// For an interrupted model call: whether the user interrupted before any token arrived or while the response was streaming
        "cancelPhase" if is_none => pub cancel_phase: Option<AgentInterruptedCancelPhase>,
        /// How long the interrupted work had been running, in milliseconds
        "elapsedMs" => pub elapsed_ms: f64,
        /// For an interrupted background-agent batch: how many background sub-agents the stop swept. Counts accepted cancellations, so an agent cancelled as a cascade of its interrupted parent is covered by that parent rather than counted again.
        "interruptedAgentCount" if is_none => pub interrupted_agent_count: Option<i64>,
        /// For an interrupted model call: the model the request targeted
        "model" if is_none => pub model: Option<String>,
        /// For a mid-stream interrupt: the observed time to first observable output, in milliseconds. Deliberately distinct from the `ttftMs` reported on a successful model call, which measures time to first stream event.
        "outputTtftMs" if is_none => pub output_ttft_ms: Option<f64>,
        /// For an interrupted model call: the reasoning effort the request asked for
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// Subset of `toolNames` whose tool metadata marks the tool name as safe to record unhashed in telemetry.
        "safeToolNames" if is_none => pub safe_tool_names: Option<Vec<String>>,
        /// Tool call identifiers that were still running
        "toolCallIds" if is_none => pub tool_call_ids: Option<Vec<String>>,
        /// Names of the tools that were still running. More than one when the model requested a parallel fan-out.
        "toolNames" if is_none => pub tool_names: Option<Vec<String>>,
        /// For an interrupted model call: the transport the request used
        "transport" if is_none => pub transport: Option<ModelCallFailureTransport>,
        /// Zero-based agentic-loop iteration the interrupt landed in
        "turn" => pub turn: i64,
    }

    /// Session event "assistant.intent". Agent intent description for current activity or plan
    pub struct AssistantIntentData {
        /// Short description of what the agent is currently doing or planning to do
        "intent" => pub intent: String,
    }
}

experimental_wire! { wire_struct;
    /// Session event "assistant.fusion_phase_started". Experimental transient HydraFusion phase/model/role signal.
    pub struct AssistantFusionPhaseStartedData {
        /// Conversation scope in which the phase executes.
        "conversationScope" => pub conversation_scope: FusionConversationScope,
        /// Identifier of the HydraFusion turn containing the phase.
        "fusionId" => pub fusion_id: String,
        /// Concrete model executing the phase.
        "model" => pub model: String,
        /// HydraFusion orchestration pattern containing the phase.
        "pattern" => pub pattern: FusionPattern,
        /// Stable identifier for the concrete phase.
        "phaseId" => pub phase_id: String,
        /// Kind of phase being executed.
        "phaseKind" => pub phase_kind: FusionPhaseKind,
        /// Explicit reasoning effort selected for this phase, if supplied.
        #[doc = experimental_type_docs!()]
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// Semantic role assigned to the phase.
        "role" => pub role: String,
    }

    /// Session event "assistant.fusion_phase_activity". Experimental content-safe activity signal for a running HydraFusion phase.
    pub struct AssistantFusionPhaseActivityData {
        /// Kind of real activity observed.
        "activity" => pub activity: FusionPhaseActivityKind,
        /// Conversation scope in which the phase executes.
        "conversationScope" => pub conversation_scope: FusionConversationScope,
        /// Identifier of the HydraFusion turn containing the phase.
        "fusionId" => pub fusion_id: String,
        /// HydraFusion orchestration pattern containing the phase.
        "pattern" => pub pattern: FusionPattern,
        /// Stable identifier for the concrete phase.
        "phaseId" => pub phase_id: String,
        /// Kind of phase currently executing.
        "phaseKind" => pub phase_kind: FusionPhaseKind,
        /// Semantic role assigned to the phase.
        "role" => pub role: String,
        /// Opaque hashed correlation token for matching tool-started and tool-completed activity within this Fusion activity stream. It is not the tool call identifier exposed by tool lifecycle events.
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
        /// Cumulative private response bytes observed for this model call. The event never includes response text.
        "totalResponseSizeBytes" if is_none => pub total_response_size_bytes: Option<i64>,
    }

    /// Internal durable terminal request staged by a HydraFusion phase until an idempotent final commit selects it.
    pub(crate) struct FusionStagedTerminal {
        "arguments" => pub arguments: String,
        "assistantMessage" => pub assistant_message: serde_json::Value,
        "phaseId" => pub phase_id: String,
        "toolCallId" => pub tool_call_id: String,
        "toolName" => pub tool_name: String,
    }

    /// Aggregate concrete-model usage for one HydraFusion phase.
    pub struct FusionPhaseUsage {
        /// Total cached input tokens reported for the phase.
        "cachedTokens" => pub cached_tokens: i64,
        /// Total tokens written to prompt cache during the phase.
        "cacheWriteTokens" if is_none => pub cache_write_tokens: Option<i64>,
        /// Total input tokens consumed by the phase.
        "inputTokens" => pub input_tokens: i64,
        /// Total output tokens produced by the phase.
        "outputTokens" => pub output_tokens: i64,
        /// Number of concrete model requests made by the phase.
        "requestCount" => pub request_count: i64,
        /// Total normalized AI-unit cost reported for the phase, in nano-AIU.
        "totalNanoAiu" => pub total_nano_aiu: f64,
    }

    /// Session event "assistant.fusion_phase_completed". Experimental durable HydraFusion phase output and lossless replay checkpoint.
    pub struct AssistantFusionPhaseCompletedData {
        /// Provider-normalized textual output produced by the phase.
        "content" => pub content: String,
        /// Conversation scope in which the phase executed.
        "conversationScope" => pub conversation_scope: FusionConversationScope,
        /// Elapsed execution time for the phase in milliseconds.
        "durationMs" => pub duration_ms: f64,
        /// True when a first pass (Cascade primary or Critique draft) ended with background work outstanding, whether or not the turn then committed it without review; absent otherwise.
        #[doc = experimental_type_docs!()]
        "endedWithBackgroundWork" if is_none => pub ended_with_background_work: Option<bool>,
        /// Identifier of the HydraFusion turn containing the phase.
        "fusionId" => pub fusion_id: String,
        /// Concrete model that executed the phase.
        "model" => pub model: String,
        /// Stable identifier for the completed phase.
        "phaseId" => pub phase_id: String,
        /// Kind of phase that completed.
        "phaseKind" => pub phase_kind: FusionPhaseKind,
        /// Exact provider-normalized message used to reconstruct canonical model history.
        #[doc(hidden)]
        "projectionMessage" if is_none => pub(crate) projection_message: Option<serde_json::Value>,
        /// Projection action for the exact internal message.
        #[doc(hidden)]
        "projectionMode" if is_none => pub(crate) projection_mode: Option<FusionProjectionMode>,
        /// True when every tool a first pass (Cascade primary or Critique draft) called was read-only, whether or not the turn then committed it without review; absent otherwise.
        #[doc = experimental_type_docs!()]
        "readOnly" if is_none => pub read_only: Option<bool>,
        /// Explicit reasoning effort selected for this phase, if supplied.
        #[doc = experimental_type_docs!()]
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// Semantic role assigned to the completed phase.
        "role" => pub role: String,
        /// Terminal request held outside canonical state until selected by the final commit.
        #[doc(hidden)]
        "stagedTerminal" if is_none => pub(crate) staged_terminal: Option<FusionStagedTerminal>,
        /// Durable outcome status of the phase.
        "status" => pub status: FusionPhaseStatus,
        /// Aggregate concrete-model usage consumed by the phase.
        "usage" => pub usage: FusionPhaseUsage,
        /// Structured judge or critic verdict, when the phase produces one.
        "verdict" => pub verdict: Option<String>,
    }

    /// Session event "assistant.fusion_phase_failed". Experimental durable typed HydraFusion phase failure and degradation transition.
    pub struct AssistantFusionPhaseFailedData {
        /// Conversation scope in which the phase executed.
        "conversationScope" => pub conversation_scope: FusionConversationScope,
        /// Identifier of the fallback phase used to continue the turn after degradation.
        "degradedToPhaseId" if is_none => pub degraded_to_phase_id: Option<String>,
        /// Elapsed execution time before the phase failed, in milliseconds.
        "durationMs" => pub duration_ms: f64,
        /// Provider or execution error detail, when available.
        "errorMessage" if is_none => pub error_message: Option<String>,
        /// Identifier of the HydraFusion turn containing the phase.
        "fusionId" => pub fusion_id: String,
        /// Concrete model that attempted the phase.
        "model" => pub model: String,
        /// Stable identifier for the failed phase.
        "phaseId" => pub phase_id: String,
        /// Kind of phase that failed.
        "phaseKind" => pub phase_kind: FusionPhaseKind,
        /// Stable machine-readable reason for the phase failure.
        "reason" => pub reason: String,
        /// Explicit reasoning effort selected for this phase, if supplied.
        #[doc = experimental_type_docs!()]
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
        /// Semantic role assigned to the failed phase.
        "role" => pub role: String,
        /// Durable outcome status of the phase.
        "status" => pub status: FusionPhaseStatus,
        /// Aggregate concrete-model usage consumed before the failure.
        "usage" => pub usage: FusionPhaseUsage,
    }
}

wire_struct! {
    /// Session event "assistant.server_tool_progress". Live progress signal for a provider-hosted server tool (e.g. hosted web search) while it runs, before the finalized serverTools envelope lands on the terminal assistant.message
    pub struct AssistantServerToolProgressData {
        /// Kind of hosted server tool that is running. Only `web_search` is emitted today.
        "kind" => pub kind: String,
        /// Position of the hosted tool call in the response output. Stable across the call's lifecycle events (unlike the provider's per-event item id, which CAPI rotates), so the host keys the live in-progress row on it.
        "outputIndex" => pub output_index: i64,
        /// Lifecycle status of the hosted call: `in_progress`, `searching`, or `completed`.
        "status" => pub status: String,
    }

    /// Session event "assistant.reasoning". Assistant reasoning content for timeline display with complete thinking text
    pub struct AssistantReasoningData {
        /// Provider's completion / response identifier of the model call that produced this reasoning, matching the apiCallId of that call's assistant.message
        "apiCallId" if is_none => pub api_call_id: Option<String>,
        /// The complete extended thinking text from the model
        "content" => pub content: String,
        /// Experimental HydraFusion phase attribution. Present without a `commitId` while a staged root phase streams provisional output that the orchestrator may still discard.
        #[doc = experimental_type_docs!()]
        "fusion" if is_none => pub fusion: Option<FusionAttribution>,
        /// Whether the model call that produced this reasoning used a user-managed provider or an on-device model
        "isByok" if is_none => pub is_byok: Option<bool>,
        /// Model that produced this reasoning, if known
        "model" if is_none => pub model: Option<String>,
        /// Unique identifier for this reasoning block
        "reasoningId" => pub reasoning_id: String,
        /// Per-request treatment/eligibility signal returned by the Copilot API in the `X-GitHub-Copilot-Request-TE` response header for the associated model call; `false` when the header was absent or unparseable.
        "rte" if is_none => pub rte: Option<bool>,
        /// Identifier for the agent loop turn that produced this reasoning, matching the corresponding assistant.turn_start event
        "turnId" if is_none => pub turn_id: Option<String>,
    }

    /// Session event "assistant.reasoning_delta". Streaming reasoning delta for incremental extended thinking updates
    pub struct AssistantReasoningDeltaData {
        /// Incremental text chunk to append to the reasoning content
        "deltaContent" => pub delta_content: String,
        /// Experimental HydraFusion phase attribution. Present without a `commitId` while a staged root phase streams provisional output that the orchestrator may still discard.
        #[doc = experimental_type_docs!()]
        "fusion" if is_none => pub fusion: Option<FusionAttribution>,
        /// Reasoning block ID this delta belongs to, matching the corresponding assistant.reasoning event
        "reasoningId" => pub reasoning_id: String,
    }

    /// Session event "assistant.tool_call_delta". Streaming tool-call input delta for incremental tool-call updates
    pub struct AssistantToolCallDeltaData {
        /// Experimental HydraFusion phase attribution. Present without a `commitId` while a staged root phase streams provisional output that the orchestrator may still discard.
        #[doc = experimental_type_docs!()]
        "fusion" if is_none => pub fusion: Option<FusionAttribution>,
        /// Raw provider tool input fragment to append for this tool call. Function/tool-use providers stream serialized JSON argument text (so newlines inside JSON string values may appear as escaped `\n` until the accumulated JSON is parsed); custom tool calls stream raw custom input.
        "inputDelta" => pub input_delta: String,
        /// Tool call ID this delta belongs to, matching the corresponding assistant.message tool request
        "toolCallId" => pub tool_call_id: String,
        /// Name of the tool being invoked, when known from the stream
        "toolName" if is_none => pub tool_name: Option<String>,
        /// Tool call type, when known from the stream
        "toolType" if is_none => pub tool_type: Option<AssistantMessageToolRequestType>,
    }

    /// Session event "assistant.streaming_delta". Streaming response progress with cumulative byte count
    pub struct AssistantStreamingDeltaData {
        /// Cumulative total bytes received from the streaming response so far
        "totalResponseSizeBytes" => pub total_response_size_bytes: i64,
    }
}

experimental_wire! { wire_struct;
    /// A source that backs one or more cited spans in the assistant's response.
    pub struct CitationSource {
        /// Stable, turn-scoped identifier for this source, referenced by CitationReference.sourceId.
        "id" => pub id: String,
        /// File path relative to the agent's workspace root, when the source is a file.
        "path" if is_none => pub path: Option<String>,
        /// The system that produced this citation.
        "provider" => pub provider: CitationProvider,
        /// Human-readable title of the source.
        "title" if is_none => pub title: Option<String>,
        /// URL of the source, when it is a web resource.
        "url" if is_none => pub url: Option<String>,
    }

    /// A single citation occurrence linking a span of generated text to a supporting source.
    pub struct CitationReference {
        /// The exact text from the source that supports the cited span, when provided by the model.
        "citedText" if is_none => pub cited_text: Option<String>,
        /// Location within the source that supports the cited span, when the provider reports one.
        "location" if is_none => pub location: Option<serde_json::Value>,
        /// Provider-native citation correlation data (e.g. Anthropic search_result_index / document_index), passed through opaquely for debugging and forward compatibility.
        "providerMetadata" if is_none => pub provider_metadata: Option<serde_json::Value>,
        /// Identifier of the CitationSource this reference points to (CitationSource.id).
        "sourceId" => pub source_id: String,
    }

    /// A contiguous span of generated assistant text and the source references that support it.
    pub struct CitationSpan {
        /// End offset of the cited span within the final assistant message content (UTF-16 code units, zero-based, exclusive).
        "endIndex" => pub end_index: i64,
        /// The sources that support this span of generated text.
        "references" => pub references: Vec<CitationReference>,
        /// Start offset of the cited span within the final assistant message content (UTF-16 code units, zero-based, inclusive).
        "startIndex" => pub start_index: i64,
    }

    /// Provider-agnostic citations linking spans of the assistant's response to their supporting sources.
    pub struct Citations {
        /// Deduplicated set of sources referenced by the citation spans.
        "sources" => pub sources: Vec<CitationSource>,
        /// Spans of generated text annotated with the sources that support them.
        "spans" => pub spans: Vec<CitationSpan>,
    }

    /// Neutral provider-tagged reasoning content blocks preserved verbatim for round-tripping
    pub struct AssistantMessageReasoningBlocks {
        /// Provider-native reasoning items or content blocks preserved verbatim, in order. A single response can carry several, and provider signatures or identifiers may depend on their exact content and ordering.
        "blocks" if is_none => pub blocks: Option<Vec<serde_json::Value>>,
        /// Anthropic Messages assistant block ordering preserved when the legacy reasoning-only representation cannot reproduce it exactly. Thinking and text blocks remain verbatim; tool-use entries retain identity and a payload fingerprint when later signed reasoning depends on them, and are hydrated from the message's tool requests during replay.
        "orderedBlocks" if is_none => pub ordered_blocks: Option<Vec<serde_json::Value>>,
        /// Model provider that produced these reasoning blocks.
        "provider" => pub provider: String,
    }

    /// Neutral provider-tagged server-side tool-use payload (tool search, advisor) for verbatim round-tripping
    pub struct AssistantMessageServerTools {
        /// Advisor model identifier associated with the server-tool payload.
        "advisorModel" if is_none => pub advisor_model: Option<String>,
        /// Provider function-call namespaces keyed by function-call identifier.
        "functionCallNamespaces" if is_none => pub function_call_namespaces: Option<HashMap<String, String>>,
        /// Provider-native server-tool call and output items preserved verbatim for replay.
        "items" if is_none => pub items: Option<Vec<serde_json::Value>>,
        /// Model provider that produced this server-tool payload.
        "provider" => pub provider: String,
        /// Raw provider content blocks retained for verbatim round-tripping.
        "rawContentBlocks" if is_none => pub raw_content_blocks: Option<Vec<serde_json::Value>>,
    }
}

wire_struct! {
    /// Hosted program that requested this client tool call
    pub struct AssistantMessageToolRequestCaller {
        /// Provider-assigned identifier for the hosted caller.
        "callerId" => pub caller_id: String,
        /// Kind of hosted caller that requested the client tool call.
        "type" => pub r#type: AssistantMessageToolRequestCallerType,
    }

    /// A tool invocation request from the assistant
    pub struct AssistantMessageToolRequest {
        /// Arguments to pass to the tool, format depends on the tool
        "arguments" if is_none => pub arguments: Option<serde_json::Value>,
        /// Hosted program that requested this client tool call
        "caller" if is_none => pub caller: Option<AssistantMessageToolRequestCaller>,
        /// Resolved intention summary describing what this specific call does
        "intentionSummary" if is_none => pub intention_summary: Option<String>,
        /// Explicitly configured MCP server display name.
        "mcpServerDisplayName" if is_none => pub mcp_server_display_name: Option<String>,
        /// Configured key of the MCP server hosting this tool. Legacy events may contain the display name instead.
        "mcpServerName" if is_none => pub mcp_server_name: Option<String>,
        /// Original tool name on the MCP server, when the tool is an MCP tool
        "mcpToolName" if is_none => pub mcp_tool_name: Option<String>,
        /// Name of the tool being invoked
        "name" => pub name: String,
        /// Unique identifier for this tool call
        "toolCallId" => pub tool_call_id: String,
        /// Human-readable display title for the tool
        "toolTitle" if is_none => pub tool_title: Option<String>,
        /// Tool call type: "function" for standard tool calls, "custom" for grammar-based tool calls. Defaults to "function" when absent.
        "type" if is_none => pub r#type: Option<AssistantMessageToolRequestType>,
    }

    /// Session event "assistant.message". Assistant response containing text content, optional tool requests, and interaction metadata
    pub struct AssistantMessageData {
        /// Provider's completion / response identifier; shared across all chunks of a single API call. Used to group multi-chunk assistant utterances.
        "apiCallId" if is_none => pub api_call_id: Option<String>,
        /// Total messages the model call's response was split into, one per reasoning boundary. Absent for a single-message response; the last chunk is the one where chunkIndex is chunkCount - 1.
        "chunkCount" if is_none => pub chunk_count: Option<i64>,
        /// Zero-based position of this message within its model call's response. Absent when the response was not split into chunks.
        "chunkIndex" if is_none => pub chunk_index: Option<i64>,
        /// Provider-agnostic citations linking spans of this message's content to the sources that support them. Experimental; only populated when citation emission is enabled.
        #[doc = experimental_type_docs!()]
        "citations" if is_none => pub citations: Option<Citations>,
        /// Client-minted request id (x-request-id header) echoed by the server. Distinct from requestId (x-github-request-id) and serviceRequestId (x-copilot-service-request-id).
        "clientRequestId" if is_none => pub client_request_id: Option<String>,
        /// The assistant's text response content
        "content" => pub content: String,
        /// No longer emitted. For OpenAI Responses, read encrypted_content from the reasoning items in reasoningBlocks.blocks instead. Older events may still contain this field.
        #[doc(hidden)]
        #[deprecated]
        "encryptedContent" if is_none => pub encrypted_content: Option<String>,
        /// Experimental HydraFusion source attribution for this ordinary authoritative assistant message.
        #[doc = experimental_type_docs!()]
        "fusion" if is_none => pub fusion: Option<FusionAttribution>,
        /// CAPI interaction ID for correlating this message with upstream telemetry
        "interactionId" if is_none => pub interaction_id: Option<String>,
        /// Unique identifier for this assistant message
        "messageId" => pub message_id: String,
        /// Model that produced this assistant message, if known
        "model" if is_none => pub model: Option<String>,
        /// Logical ID of the primary user message that initiated this run, matching the messageId returned by session.send (or the last messageId of session.sendMessages). Stable across model/tool iterations, steering messages, and stop-hook corrections. Subagent runs use their own initiating message ID, not the parent's. Absent for runs without an associated initiating message, such as empty batches.
        "originatingMessageId" if is_none => pub originating_message_id: Option<String>,
        /// Output tokens this message adds to replayed context, for token accounting: the API response's completion_tokens, shared across the response's message chunks. Use assistant.usage for billed usage.
        "outputTokens" if is_none => pub output_tokens: Option<i64>,
        /// Generation phase for phased-output models (e.g., thinking vs. response phases)
        "phase" if is_none => pub phase: Option<String>,
        /// Opaque origin provider identity captured at dispatch. Only an exact match with the target provider permits replay of reasoningOpaque, encryptedContent, reasoningBlocks, serverTools, and provider response/item identifiers. Matching model ids or wire protocols is insufficient. Omitted for legacy or unattributed messages; the runtime excludes unproven opaque state when projecting to a known provider. Text content and client tool requests/results remain portable semantic history.
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Neutral provider-tagged reasoning content blocks preserved verbatim for round-tripping. `reasoningText` and `reasoningOpaque` are a lossy derived view of these blocks, retained for display.
        "reasoningBlocks" if is_none => pub reasoning_blocks: Option<AssistantMessageReasoningBlocks>,
        /// Opaque/encrypted extended thinking data from Anthropic models. Session-bound and stripped on resume.
        "reasoningOpaque" if is_none => pub reasoning_opaque: Option<String>,
        /// Readable reasoning text from the model's extended thinking
        "reasoningText" if is_none => pub reasoning_text: Option<String>,
        /// OpenAI-compatible wire field the provider used for reasoning (e.g. reasoning_content/reasoning). Populated only when non-canonical, so the dialect round-trips across turns.
        "reasoningWireField" if is_none => pub reasoning_wire_field: Option<String>,
        /// GitHub request tracing ID (x-github-request-id header) for correlating with server-side logs
        "requestId" if is_none => pub request_id: Option<RequestId>,
        /// Per-request treatment/eligibility signal returned by the Copilot API in the `X-GitHub-Copilot-Request-TE` response header for the associated model call; `false` when the header was absent or unparseable.
        "rte" if is_none => pub rte: Option<bool>,
        /// Neutral provider-tagged server-side tool-use payload (tool search, advisor) for verbatim round-tripping
        "serverTools" if is_none => pub server_tools: Option<AssistantMessageServerTools>,
        /// Copilot service request ID (x-copilot-service-request-id header) for CAPI log correlation
        "serviceRequestId" if is_none => pub service_request_id: Option<String>,
        /// Tool invocations requested by the assistant in this message
        "toolRequests" if is_none => pub tool_requests: Option<Vec<AssistantMessageToolRequest>>,
        /// Identifier for the agent loop turn that produced this message, matching the corresponding assistant.turn_start event
        "turnId" if is_none => pub turn_id: Option<String>,
    }

    /// Session event "assistant.message_start". Streaming assistant message start metadata
    pub struct AssistantMessageStartData {
        /// Experimental HydraFusion phase attribution. Present without a `commitId` while a staged root phase streams provisional output that the orchestrator may still discard.
        #[doc = experimental_type_docs!()]
        "fusion" if is_none => pub fusion: Option<FusionAttribution>,
        /// Message ID this start event belongs to, matching subsequent deltas and assistant.message
        "messageId" => pub message_id: String,
        /// Generation phase this message belongs to for phased-output models
        "phase" if is_none => pub phase: Option<String>,
    }

    /// Session event "assistant.message_delta". Streaming assistant message delta for incremental response updates
    pub struct AssistantMessageDeltaData {
        /// Incremental text chunk to append to the message content
        "deltaContent" => pub delta_content: String,
        /// Experimental HydraFusion phase attribution. Present without a `commitId` while a staged root phase streams provisional output that the orchestrator may still discard.
        #[doc = experimental_type_docs!()]
        "fusion" if is_none => pub fusion: Option<FusionAttribution>,
        /// Message ID this delta belongs to, matching the corresponding assistant.message event
        "messageId" => pub message_id: String,
    }

    /// Session event "assistant.turn_end". Turn completion metadata including the turn identifier
    pub struct AssistantTurnEndData {
        /// Model identifier used for this turn, when known
        "model" if is_none => pub model: Option<String>,
        /// Parent task tool call ID when this turn belongs to a sub-agent
        "parentToolCallId" if is_none => pub parent_tool_call_id: Option<String>,
        /// Identifier of the turn that has ended, matching the corresponding assistant.turn_start event
        "turnId" => pub turn_id: String,
    }

    /// Session event "assistant.idle". Payload emitted whenever the main agent's processing loop goes idle, including while related background work (running agents or in-flight attached shell commands) is still pending and the session-level idle event is therefore deferred
    pub struct AssistantIdleData {
        /// True when the preceding agentic loop was cancelled via abort signal
        "aborted" if is_none => pub aborted: Option<bool>,
    }

    /// Ordered accounting identity assigned under the source session's emission lock.
    pub struct UsageAccountingIdentity {
        /// Monotonically increasing sequence within the source session.
        "sequence" => pub sequence: i64,
        /// Session that assigned this accounting sequence.
        "sourceSessionId" => pub source_session_id: String,
        /// Existing API call identifier, or a runtime-generated identity when none was supplied.
        "usageId" => pub usage_id: String,
    }

    /// Token usage detail for a single billing category
    pub struct AssistantUsageCopilotUsageTokenDetail {
        /// Number of tokens in this billing batch
        "batchSize" => pub batch_size: i64,
        /// Cost per batch of tokens
        "costPerBatch" => pub cost_per_batch: i64,
        /// Model responsible for this billing entry
        "model" if is_none => pub model: Option<String>,
        /// Total token count for this entry
        "tokenCount" => pub token_count: i64,
        /// Token category (e.g., "input", "output")
        "tokenType" => pub token_type: String,
    }

    /// Per-request cost and usage data from the CAPI copilot_usage response field
    pub struct AssistantUsageCopilotUsage {
        /// Default billing model for token details that do not identify their own model
        "model" if is_none => pub model: Option<String>,
        /// Itemized token usage breakdown
        #[doc(hidden)]
        "tokenDetails" if is_none => pub(crate) token_details: Option<Vec<AssistantUsageCopilotUsageTokenDetail>>,
        /// Total cost in nano-AI units for this request
        "totalNanoAiu" => pub total_nano_aiu: f64,
    }

    /// GitHub Copilot budget, usage, and reset information for one quota.
    pub struct CopilotQuotaSnapshot {
        /// Entitled quantity in this quota's units.
        "entitlementRequests" => pub entitlement_requests: f64,
        /// Whether the provider reports available quota.
        "hasQuota" if is_none => pub has_quota: Option<bool>,
        /// Whether the entitlement is unlimited.
        "isUnlimitedEntitlement" => pub is_unlimited_entitlement: bool,
        /// Additional usage in this quota's units.
        "overage" => pub overage: f64,
        /// Whether additional usage is allowed after quota exhaustion.
        "overageAllowedWithExhaustedQuota" => pub overage_allowed_with_exhausted_quota: bool,
        /// Additional-usage budget cap, when provided.
        "overageEntitlement" if is_none => pub overage_entitlement: Option<f64>,
        /// Percentage of the entitlement remaining.
        "remainingPercentage" => pub remaining_percentage: f64,
        /// Quota reset time in milliseconds since the Unix epoch, when known.
        "resetDateEpochMs" if is_none => pub reset_date_epoch_ms: Option<f64>,
        /// Whether the reset time is estimated.
        "resetDateEstimated" if is_none => pub reset_date_estimated: Option<bool>,
        /// Whether this quota uses token-based billing.
        "tokenBasedBilling" if is_none => pub token_based_billing: Option<bool>,
        /// Whether usage is allowed after quota exhaustion.
        "usageAllowedWithExhaustedQuota" => pub usage_allowed_with_exhausted_quota: bool,
        /// Consumed quantity in this quota's units.
        "usedRequests" => pub used_requests: f64,
    }

    /// GitHub Copilot budgets and usage limits.
    pub struct QuotaDetailsCopilot {
        /// Provider reporting the account quota.
        "provider" => pub provider: QuotaDetailsCopilotProvider,
        /// Current budgets keyed by quota identifier.
        "snapshots" => pub snapshots: HashMap<String, CopilotQuotaSnapshot>,
    }
}

/// Microsoft 365 Copilot enterprise quota and monthly AI credit usage. Omitted or null quantities are unknown.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct M365QuotaSnapshot {
    /// Access decision, for example allowed, denied or not_required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_state: Option<String>,
    /// Remaining AI credits, including shared limits. -1 means no applicable cap limits the balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(
        default,
        deserialize_with = "M365QuotaSnapshot::deserialize_present_nullable"
    )]
    pub available_quantity: Option<Option<i64>>,
    /// Capacity decision, for example available, exhausted or not_applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capacity_state: Option<String>,
    /// Month-to-date consumption, not the difference between entitlement and balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consumed_quantity: Option<f64>,
    /// Monthly AI credit entitlement. -1 means the entitlement is uncapped.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(
        default,
        deserialize_with = "M365QuotaSnapshot::deserialize_present_nullable"
    )]
    pub entitled_quantity: Option<Option<i64>>,
    /// Whether the quota check passed, independently of the numeric balance.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(
        default,
        deserialize_with = "M365QuotaSnapshot::deserialize_present_nullable"
    )]
    pub has_quota: Option<Option<bool>>,
    /// Explanation of the service decision.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(
        default,
        deserialize_with = "M365QuotaSnapshot::deserialize_present_nullable"
    )]
    pub reason: Option<Option<String>>,
    /// Metered service, for example CopilotCode.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(
        default,
        deserialize_with = "M365QuotaSnapshot::deserialize_present_nullable"
    )]
    pub service: Option<Option<String>>,
    /// Quota source reported by Microsoft 365.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(
        default,
        deserialize_with = "M365QuotaSnapshot::deserialize_present_nullable"
    )]
    pub source: Option<Option<String>>,
    /// Start of the UTC monthly reporting period, in ISO 8601 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_cycle_start: Option<String>,
    /// Time Microsoft 365 queried consumption, in ISO 8601 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_queried_at: Option<String>,
    /// End of the reporting period in ISO 8601 format, not a guaranteed balance reset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_reset_on: Option<String>,
    /// Scope of consumption, for example user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_scope: Option<String>,
    /// Availability of usage reporting, for example available, no_policy or unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_state: Option<String>,
    /// Unit of consumedQuantity, for example ai_credits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_unit: Option<String>,
}

impl M365QuotaSnapshot {
    fn deserialize_present_nullable<'de, D, T>(
        deserializer: D,
    ) -> Result<Option<Option<T>>, D::Error>
    where
        D: serde::Deserializer<'de>,
        T: Deserialize<'de>,
    {
        Option::<T>::deserialize(deserializer).map(Some)
    }
}

wire_struct! {
    /// Microsoft 365 Copilot AI credits.
    pub struct QuotaDetailsM365 {
        /// Service error code or reason the quota snapshot could not be retrieved.
        "acquisitionError" if is_none => pub acquisition_error: Option<String>,
        /// Outcome of the last quota endpoint request, independent of the service's access decision.
        "acquisitionStatus" if is_none => pub acquisition_status: Option<M365QuotaAcquisitionStatus>,
        /// Last inference admission header. Usage predates the request and no balance is reported.
        "admission" if is_none => pub admission: Option<M365QuotaSnapshot>,
        /// HTTP status of the quota endpoint response.
        "httpStatus" if is_none => pub http_status: Option<i64>,
        /// Provider reporting the account quota.
        "provider" => pub provider: QuotaDetailsM365Provider,
        /// Identifier of the Microsoft 365 model provider for this account.
        "providerId" => pub provider_id: String,
        /// Enterprise snapshot from the quota endpoint, when available.
        "snapshot" if is_none => pub snapshot: Option<M365QuotaSnapshot>,
    }

    /// One provider-reported allowance, independent of whether the service permits access.
    pub struct QuotaMeter {
        /// Provider quota identifier, for example premium_interactions.
        "id" => pub id: String,
        /// Percentage remaining, or null if unknown or unlimited.
        "percentRemaining" => pub percent_remaining: Option<f64>,
        /// Reset time in ISO 8601 format, when reported.
        "resetsAt" if is_none => pub resets_at: Option<String>,
        /// Whether the configured entitlement is uncapped. Shared limits may still constrain the balance.
        "unlimited" => pub unlimited: bool,
        /// Display label for the window, such as "Weekly" or "Monthly".
        "windowDisplayName" if is_none => pub window_display_name: Option<String>,
        /// Length of the quota window as an ISO 8601 duration, such as P1W or P1M. Does not imply a reset time.
        "windowDuration" if is_none => pub window_duration: Option<String>,
    }

    /// Current account quota, including the latest available readings from the provider.
    pub struct Quota {
        /// Provider-specific information, omitted when no readings are available.
        "details" if is_none => pub details: Option<QuotaDetails>,
        /// Known allowances. An empty list does not imply exhaustion.
        "meters" => pub meters: Vec<QuotaMeter>,
    }

    /// Internal per-quota snapshot for assistant usage, including entitlement, consumed requests, overage, reset date, and remaining quota.
    pub(crate) struct AssistantUsageQuotaSnapshot {
        /// Total requests allowed by the entitlement
        #[doc(hidden)]
        "entitlementRequests" => pub(crate) entitlement_requests: i64,
        /// Whether the user currently has quota available for use
        #[doc(hidden)]
        "hasQuota" if is_none => pub(crate) has_quota: Option<bool>,
        /// Whether the user has an unlimited usage entitlement
        #[doc(hidden)]
        "isUnlimitedEntitlement" => pub(crate) is_unlimited_entitlement: bool,
        /// Number of additional usage requests made this period
        #[doc(hidden)]
        "overage" => pub(crate) overage: f64,
        /// Whether additional usage is allowed when quota is exhausted
        #[doc(hidden)]
        "overageAllowedWithExhaustedQuota" => pub(crate) overage_allowed_with_exhausted_quota: bool,
        /// Pay-as-you-go additional-usage budget cap in AI credits (1 credit = $0.01); present only when CAPI emits a finite value
        #[doc(hidden)]
        "overageEntitlement" if is_none => pub(crate) overage_entitlement: Option<f64>,
        /// Percentage of quota remaining (0 to 100)
        #[doc(hidden)]
        "remainingPercentage" => pub(crate) remaining_percentage: f64,
        /// Date when the quota resets
        #[doc(hidden)]
        "resetDate" if is_none => pub(crate) reset_date: Option<String>,
        /// Whether this snapshot uses token-based billing (AI-credits allocation)
        #[doc(hidden)]
        "tokenBasedBilling" if is_none => pub(crate) token_based_billing: Option<bool>,
        /// Whether usage is still permitted after quota exhaustion
        #[doc(hidden)]
        "usageAllowedWithExhaustedQuota" => pub(crate) usage_allowed_with_exhausted_quota: bool,
        /// Number of requests already consumed
        #[doc(hidden)]
        "usedRequests" => pub(crate) used_requests: i64,
    }
}

/// Session event "assistant.usage". LLM API call usage metrics including tokens, costs, quotas, and billing information
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantUsageData {
    /// Number of accepted speculative prediction tokens
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accepted_prediction_tokens: Option<i64>,
    /// Runtime-owned identity shared with the durable accounting receipt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accounting: Option<UsageAccountingIdentity>,
    /// Availability of this call's reported AI-credit amount. Missing billing is unavailable, not a zero charge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_credits_status: Option<AiCreditsStatus>,
    /// Completion ID from the model provider (e.g., chatcmpl-abc123)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_call_id: Option<String>,
    /// API endpoint used for this model call, matching CAPI supported_endpoints vocabulary
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_endpoint: Option<AssistantUsageApiEndpoint>,
    /// Number of tools available to the model for this call
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) available_tool_count: Option<i64>,
    /// Where the bring-your-own-key model runs and who manages it: "local_managed" (on the device, managed by Copilot), "local_user" (on the device, managed by the user), or "remote_user" (off the device, managed by the user). Absent for Copilot-served models.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub byok_kind: Option<String>,
    /// Whether the provider reported prompt-cache usage details for this call
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) cache_details_reported: Option<bool>,
    /// Updated prompt-cache expiration for this model call. Present only when the call establishes or refreshes known cache state.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_expires_at: Option<String>,
    /// Request-scoped prompt-cache policy lifetime in seconds; the shortest lifetime for mixed known policies. Does not establish or refresh cache state. Omitted when the policy is unknown.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) cache_policy_ttl_seconds: Option<i64>,
    /// Number of input tokens read from prompt cache; included in inputTokens
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_read_tokens: Option<i64>,
    /// Effective prompt-cache lifetime in seconds for this call
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) cache_ttl_seconds: Option<i64>,
    /// Number of input tokens written to prompt cache; included in inputTokens
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_write_tokens: Option<i64>,
    /// Whether the model response was blocked or truncated by content filtering (finish_reason === 'content_filter'). For Anthropic models this corresponds to a 'refusal' stop reason.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_filter_triggered: Option<bool>,
    /// Per-request cost and usage data from the CAPI copilot_usage response field
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copilot_usage: Option<AssistantUsageCopilotUsage>,
    /// Model multiplier cost for billing purposes
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    /// Free-form custom tool calls in the request history before request shaping, counted apart from named function calls
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) custom_tool_call_count: Option<i64>,
    /// Duration of the API call in milliseconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<i64>,
    /// Finish reason reported by the model for this API call (e.g. "stop", "length", "tool_calls", "content_filter"). Normalized to OpenAI vocabulary; for Anthropic models a "refusal" stop reason maps to "content_filter".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finish_reason: Option<String>,
    /// How the prompt-cache frontier was determined for this call
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) frontier_source: Option<String>,
    /// Experimental HydraFusion attribution for this concrete model call's usage.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fusion: Option<FusionAttribution>,
    /// Whether this dispatched request selected the managed inference gateway. Absent for older producers or when no request was dispatched; not proof of gateway receipt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inference_gateway: Option<bool>,
    /// What initiated this API call: "user" for a request that carries a user prompt, "agent" for an agent-driven request such as the follow-up after a tool result, or the delegating caller (e.g., "sub-agent", "mcp-sampling")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initiator: Option<String>,
    /// Total input tokens consumed, including cache-read and cache-write tokens
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_tokens: Option<i64>,
    /// No longer emitted. Older events may still contain this internal correlation identifier for the qualifying instruction-update delivery consumed by this model request.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) instruction_update_delivery_id: Option<String>,
    /// No longer emitted. Older events may still contain this event identifier of the latest canonical instruction update included in this model request.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) instruction_update_latest_event_id: Option<String>,
    /// Coarse classification of the interaction that produced this call, mirroring the session's per-request agent context (e.g. `conversation-agent`, `conversation-subagent`, `conversation-sampling`, `conversation-background`, `conversation-compaction`, `conversation-user`). Non-billing; lets consumers attribute a model call to a call class (e.g. sub-agent/sidekick) independently of the billing initiator. Absent when the runtime did not classify the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interaction_type: Option<String>,
    /// Average inter-token latency in milliseconds. Only available for streaming requests
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inter_token_latency_ms: Option<f64>,
    /// Whether Auto mode was selected for this model call
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_auto: Option<bool>,
    /// Whether this model call used a bring-your-own-key provider
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_byok: Option<bool>,
    /// Requested maximum output tokens used for this model call
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<i64>,
    /// Effective maximum prompt-token limit used for this model call
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_prompt_tokens: Option<i64>,
    /// Model identifier used for this API call
    pub model: String,
    /// Model display name captured for this call, not derived from the current selection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_display_name: Option<String>,
    /// Fixed-set provider family serving the bring-your-own-key model (for example "openai", "anthropic", "azure_openai", "ollama", "llama_cpp", or "other"). Never the caller-supplied provider name. Absent for Copilot-served models.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_provider: Option<String>,
    /// Number of tool calls returned by the model
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) num_tool_calls: Option<i64>,
    /// Tool calls in the request history before request shaping that no later tool result answers
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) orphan_tool_call_count: Option<i64>,
    /// Number of output tokens produced
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_tokens: Option<i64>,
    /// Time to first observable model output in milliseconds. Includes text, reasoning, and tool-call output; only available for streaming requests that produce observable output.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_ttft_ms: Option<f64>,
    /// Bucket of AI credits the session had billed before this call, for the adaptive Anthropic prompt-cache policy. Omitted when the policy does not choose the call's TTL.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) prompt_cache_credits_bucket: Option<String>,
    /// Why the adaptive Anthropic prompt-cache policy chose this call's TTL: warmup, l1_first, l1_lapsed, l1_hot, g_guard, or ineligible. Omitted when the policy does not choose the call's TTL.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) prompt_cache_ttl_reason: Option<String>,
    /// Provider identity and product label captured by the actual call's dispatch path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<ModelProviderRef>,
    /// GitHub request tracing ID (x-github-request-id header) for server-side log correlation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_call_id: Option<String>,
    /// Fixed-set configured provider type of the bring-your-own-key model: "openai", "azure", "anthropic", "google", "local_model" (a user-configured local model), "winml" (a Copilot-managed Windows ML model), or "other". Never the caller-supplied provider name. Absent for Copilot-served models.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) provider_type: Option<String>,
    /// Updated account quota after merging this response's quota information. Omitted when the response reports no quota.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quota: Option<Quota>,
    /// Deprecated: use quota.meters for allowances or quota.details.snapshots for GitHub Copilot budgets. This map contains only this response's Copilot snapshots.
    #[doc(hidden)]
    #[deprecated(
        note = "use quota.meters for allowances or quota.details.snapshots for GitHub Copilot budgets. This map contains only this response's Copilot snapshots."
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) quota_snapshots: Option<HashMap<String, AssistantUsageQuotaSnapshot>>,
    /// Reasoning effort level used for model calls, if applicable (e.g. "none", "low", "medium", "high", "xhigh", "max")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    /// Reasoning summary mode used for this model call, if applicable
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_summary: Option<ReasoningSummary>,
    /// Number of output tokens used for reasoning (e.g., chain-of-thought)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_tokens: Option<i64>,
    /// Internal recovery that absorbed this attempt; the dispatcher hid its outcome and continued. Values: refusal_fallback, fallback_credit_rejected, replay_sanitation, stale_reconnect, lost_turn_retry, connection_limit_reconnect, previous_response_retry, replay_sanitation_retry, single_lane_reconnect, http_fallback, fork_lane_fallback, prefix_mismatch_behavior_retry, input_file_reconnect
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovered_by: Option<Box<String>>,
    /// Internal recovery the returned outcome went through, so a result reached only on a degraded path stays visible. Same values as recoveredBy
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery_path: Option<Box<String>>,
    /// Number of rejected speculative prediction tokens
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rejected_prediction_tokens: Option<i64>,
    /// Serialized (uncompressed) byte length of the request body, before any Content-Encoding. A content-free size signal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body_bytes: Option<i64>,
    /// Uncompressed fallback that produced this outcome; absent when the body was sent with the requested encoding
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body_compression_fallback: Option<ModelCallRequestBodyCompressionFallback>,
    /// Content-Encoding the request asked for before the uncompressed fallback; present only with requestBodyCompressionFallback
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body_compression_fallback_from: Option<ModelCallRequestBodyEncoding>,
    /// HTTP status that rejected the compressed body before the uncompressed resend; present only when requestBodyCompressionFallback is retried
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body_compression_rejected_status: Option<i32>,
    /// Content-Encoding applied to the request body of the attempt that produced this outcome; identity when uncompressed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body_encoding: Option<ModelCallRequestBodyEncoding>,
    /// Byte length of the request body actually sent on the wire for the attempt that produced this outcome, after any Content-Encoding. Equals requestBodyBytes when the body was not compressed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body_wire_bytes: Option<i64>,
    /// Model identifier returned by the provider, absent when the response does not identify it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_model: Option<String>,
    /// Auto tier the Auto router routed this call on: the requested tier, or the default it applied when none was requested. Absent for non-Auto calls and when the router did not report one.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) routed_auto_tier: Option<String>,
    /// Per-request treatment/eligibility signal returned by the Copilot API in the `X-GitHub-Copilot-Request-TE` response header for the associated model call; `false` when the header was absent or unparseable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rte: Option<bool>,
    /// Copilot service request ID (x-copilot-service-request-id header) for CAPI log correlation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_request_id: Option<String>,
    /// Number of prior thinking blocks the provider dropped while transforming the request
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) thinking_dropped_blocks: Option<i64>,
    /// Recognized provider-reported reasons for dropped thinking blocks, in response order
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) thinking_dropped_reasons: Option<Vec<String>>,
    /// Time to first token in milliseconds. Only available for streaming requests
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_to_first_token_ms: Option<f64>,
    /// Tool-call counts keyed by tool name
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tool_counts: Option<HashMap<String, i64>>,
    /// Number of tokens used by tool definitions for this call
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tool_token_count: Option<i64>,
    /// Transport used for this model call (http or websocket)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport: Option<AssistantUsageTransport>,
    /// Tool results in the request history before request shaping that answer no earlier unanswered tool call
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) unmatched_tool_result_count: Option<i64>,
    /// Milliseconds spent on the WebSocket attempt before falling back to HTTP
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_fallback_after_ms: Option<i64>,
    /// WebSocket close code received before the HTTP fallback
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_fallback_close_code: Option<i32>,
    /// Normalized cause of the WebSocket failure that triggered the HTTP fallback; absent when no fallback occurred or the cause is unknown
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_fallback_error_kind: Option<ModelCallWebSocketFallbackErrorKind>,
    /// Why the call was carried by the HTTP fallback of a WebSocket-capable dispatcher; absent when no fallback occurred
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_fallback_reason: Option<ModelCallWebSocketFallbackReason>,
    /// Whether a WebSocket reconnect was attempted before falling back to HTTP
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_fallback_reconnect_attempted: Option<bool>,
    /// Whether the HTTP fallback started during this model call, rather than being inherited from an earlier call
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_fallback_started_this_call: Option<bool>,
    /// HTTP status of the WebSocket upgrade rejection or WebSocket API error that triggered the HTTP fallback
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_fallback_status_code: Option<i32>,
}

/// Session event "prompt_cache_break". A detected loss of a previously cached prompt prefix
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptCacheBreakData {
    /// Request state whose cached prefix fell short
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) after_request: Option<serde_json::Value>,
    /// Name of the sub-agent whose conversation broke, stamped by the parent bridge
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) agent_name: Option<String>,
    /// Request state that established the prior cache frontier
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) before_request: Option<serde_json::Value>,
    /// Names of the cache-configuration fields that changed
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) cache_config_changed_fields: Option<Vec<String>>,
    /// All reasons that contributed to the cache break, ordered by precedence
    pub contributing_reasons: Vec<String>,
    /// Tokens the provider re-processed that the previous request had cached and this request still sent: the frontier capped at this prompt, less the tokens that survived
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) excess_tokens: Option<i64>,
    /// Prior cached prompt frontier in tokens
    pub frontier_tokens: i64,
    /// Model that held the prior cache frontier, when the call changed models
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) model_from: Option<String>,
    /// Model this call targeted, when the call changed models
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) model_to: Option<String>,
    /// The highest-precedence reason for the cache break
    pub primary_reason: String,
    /// Fraction of the prior cache frontier that survived
    pub retention_ratio: f64,
    /// Field groups of the first rewritten message that changed: role, content, tool_calls, reasoning, or other
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) rewrite_changed_fields: Option<Vec<String>>,
    /// Whether the surviving cached tokens reach at least half of rewriteTokenOffset; false means the cache was lost before the rewrite point
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) rewrite_explains_shortfall: Option<bool>,
    /// Whether rewriteMessageIndex is the exact first rewritten message rather than an upper bound
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) rewrite_index_exact: Option<bool>,
    /// Every conversation message before this index is unchanged; equals rewriteMessageIndex when the rewrite position is exact
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) rewrite_index_lower_bound: Option<i64>,
    /// Whether the rewrite inserted a message in front of the previous one rather than editing it
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) rewrite_is_insertion: Option<bool>,
    /// Index of the first conversation message whose content changed
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) rewrite_message_index: Option<i64>,
    /// Part kinds of the first rewritten message, for example text, image, or tool_call
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) rewrite_part_kinds: Option<Vec<String>>,
    /// Part kinds the first rewritten message had in the previous request
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) rewrite_previous_part_kinds: Option<Vec<String>>,
    /// Role of the first rewritten message, when its position is exact
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) rewrite_role: Option<String>,
    /// Shape of the history rewrite, for example whether the history grew or shrank
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) rewrite_shape: Option<String>,
    /// Subsystems that announced a history rewrite before this call, for example compaction or truncation
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) rewrite_source: Option<Vec<String>>,
    /// Estimated prompt tokens before the earliest possible rewrite position
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) rewrite_token_offset: Option<i64>,
    /// Cached prefix tokens lost since the prior call
    pub shortfall_tokens: i64,
    /// Number of cached prefix tokens that survived
    pub survived_tokens: i64,
    /// Names of the system-prompt segments whose content changed
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) system_segments_changed: Option<Vec<String>>,
    /// Telemetry-safe names of tools added since the prior call
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tools_added: Option<Vec<String>>,
    /// Raw names of tools added since the prior call, restricted because a tool name can be user-authored
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tools_added_raw: Option<Vec<String>>,
    /// Telemetry-safe names of tools whose definition changed since the prior call
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tools_redefined: Option<Vec<String>>,
    /// Changed definition parts of redefined tools, as `tool:part` entries; property-level parts only for telemetry-safe tools, whose other names are hashed
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tools_redefined_parts: Option<Vec<String>>,
    /// Raw names of tools redefined since the prior call, restricted because a tool name can be user-authored
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tools_redefined_raw: Option<Vec<String>>,
    /// Telemetry-safe names of tools removed since the prior call
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tools_removed: Option<Vec<String>>,
    /// Raw names of tools removed since the prior call, restricted because a tool name can be user-authored
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tools_removed_raw: Option<Vec<String>>,
    /// Whether the tool list kept its members but changed their order
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tools_reordered: Option<bool>,
}

wire_struct! {
    /// Content-free structural summary of the failing request for diagnosing malformed 4xx calls
    pub struct ModelCallFailureRequestFingerprint {
        /// Free-form custom tool calls in the request history before request shaping, counted apart from named function calls (rejected by strict providers)
        "customToolCallCount" if is_none => pub custom_tool_call_count: Option<i64>,
        /// Summed byte length of opaque or encrypted reasoning payloads
        "encryptedContentBytes" if is_none => pub encrypted_content_bytes: Option<i64>,
        /// Summed byte length of inline image payloads (data URLs and base64 sources)
        "imageBytes" if is_none => pub image_bytes: Option<i64>,
        /// Total number of image content parts
        "imagePartCount" => pub image_part_count: i64,
        /// Image parts whose media type cannot be determined (rejected by strict providers)
        "imagePartsMissingMediaType" => pub image_parts_missing_media_type: i64,
        /// Role of the final message in the request
        "lastMessageRole" if is_none => pub last_message_role: Option<String>,
        /// Total number of messages in the request
        "messageCount" => pub message_count: i64,
        /// Tool calls whose name is missing or empty (rejected by strict providers)
        "namelessToolCallCount" => pub nameless_tool_call_count: i64,
        /// Tool calls in the request history before request shaping that no later tool result message answers
        "orphanToolCallCount" if is_none => pub orphan_tool_call_count: Option<i64>,
        /// Number of messages carrying opaque or encrypted reasoning
        "reasoningItemCount" if is_none => pub reasoning_item_count: Option<i64>,
        /// Total number of tool calls across assistant messages
        "toolCallCount" => pub tool_call_count: i64,
        /// Number of "tool" result messages in the request
        "toolResultMessageCount" => pub tool_result_message_count: i64,
        /// Tool result messages in the request history before request shaping that answer no earlier unanswered tool call
        "unmatchedToolResultCount" if is_none => pub unmatched_tool_result_count: Option<i64>,
    }
}

/// Session event "model.call_failure". Failed LLM API call metadata for telemetry
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelCallFailureData {
    /// Completion ID from the model provider (e.g., chatcmpl-abc123)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_call_id: Option<String>,
    /// API endpoint used for this model call, matching CAPI supported_endpoints vocabulary
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_endpoint: Option<AssistantUsageApiEndpoint>,
    /// For HTTP 400 failures only: whether the response carried a structured CAPI error envelope (structured_error, a deterministic validation failure) or no error body (bodyless, the transient gateway/proxy signature). Absent for non-400 failures.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bad_request_kind: Option<ModelCallFailureBadRequestKind>,
    /// Where the bring-your-own-key model for the failed call runs and who manages it: "local_managed" (on the device, managed by Copilot), "local_user" (on the device, managed by the user), or "remote_user" (off the device, managed by the user). Absent for Copilot-served models.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub byok_kind: Option<String>,
    /// Duration of the failed API call in milliseconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<i64>,
    /// The `code` from the CAPI error envelope of an HTTP failure of any status (e.g. 'model_max_prompt_tokens_exceeded' on a 400, 'model_overloaded' on a 5xx) identifying which upstream failure occurred. Raw server-controlled string, emitted only through restricted telemetry. Absent when the response carried no error envelope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    /// Raw provider/runtime error message for restricted telemetry
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    /// The `type` from the CAPI error envelope of an HTTP failure of any status (e.g. 'websocket_error'), a coarser companion to errorCode for envelopes that carry no code. Raw server-controlled string, emitted only through restricted telemetry. Absent when the response carried no error envelope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_type: Option<String>,
    /// Whether the failure originated from an API response or the request transport
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_kind: Option<ModelCallFailureKind>,
    /// Experimental HydraFusion attribution for this failed concrete model call.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fusion: Option<FusionAttribution>,
    /// Why a chat-completions stream that the server ended could not be assembled into a response, as a fixed snake_case reason such as `missing_finish_reason`, `missing_tool_call_id` or `no_chunks`; absent for other failures. New reasons may be added
    #[serde(skip_serializing_if = "Option::is_none")]
    pub incomplete_stream_reason: Option<String>,
    /// Whether this failed dispatched request selected the managed inference gateway. Absent for older producers or when no request was dispatched; not proof of gateway receipt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inference_gateway: Option<bool>,
    /// What initiated this failed API call, when reported (e.g., "sub-agent", "mcp-sampling"); absent for main-loop failures, whether user- or agent-initiated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub initiator: Option<String>,
    /// No longer emitted. Older events may still contain this internal correlation identifier for the qualifying instruction-update delivery consumed by this failed model request.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) instruction_update_delivery_id: Option<String>,
    /// No longer emitted. Older events may still contain this event identifier of the latest canonical instruction update included in this failed model request.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) instruction_update_latest_event_id: Option<String>,
    /// Authoritative interaction classification for the failed call, matching `assistant.usage.interactionType` (for example `conversation-agent`, `conversation-subagent`, or `conversation-sampling`). Absent when the producer cannot classify the interaction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interaction_type: Option<String>,
    /// Whether the session selected Auto mode for the failed call
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_auto: Option<bool>,
    /// Whether the failed call used a bring-your-own-key provider
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_byok: Option<bool>,
    /// Effective maximum output-token limit for the failed call
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<i64>,
    /// Effective maximum prompt-token limit for the failed call
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_prompt_tokens: Option<i64>,
    /// Model identifier used for the failed API call
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Fixed-set provider family serving the bring-your-own-key model for the failed call (for example "openai", "anthropic", "azure_openai", "ollama", "llama_cpp", or "other"). Never the caller-supplied provider name. Absent for Copilot-served models.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_provider: Option<String>,
    /// Parent task tool call ID when this failed model call belongs to a sub-agent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_tool_call_id: Option<String>,
    /// Bounded product-state failure classified before telemetry projection.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) product_state_error: Option<ModelCallProductStateError>,
    /// GitHub request tracing ID (x-github-request-id header) for server-side log correlation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_call_id: Option<String>,
    /// Fixed-set configured provider type of the bring-your-own-key model for the failed call: "openai", "azure", "anthropic", "google", "local_model" (a user-configured local model), "winml" (a Copilot-managed Windows ML model), or "other". Never the caller-supplied provider name. Absent for Copilot-served models.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) provider_type: Option<String>,
    /// Updated account quota after merging this failed response's quota information. Omitted when the response reports no quota.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quota: Option<Quota>,
    /// Deprecated: use quota.meters for allowances or quota.details.snapshots for GitHub Copilot budgets. This map contains only this response's Copilot snapshots.
    #[doc(hidden)]
    #[deprecated(
        note = "use quota.meters for allowances or quota.details.snapshots for GitHub Copilot budgets. This map contains only this response's Copilot snapshots."
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) quota_snapshots: Option<HashMap<String, AssistantUsageQuotaSnapshot>>,
    /// Reasoning effort level used for the failed model call, if applicable
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    /// Internal recovery that absorbed this attempt; the dispatcher hid its outcome and continued. Values: refusal_fallback, fallback_credit_rejected, replay_sanitation, stale_reconnect, lost_turn_retry, connection_limit_reconnect, previous_response_retry, replay_sanitation_retry, single_lane_reconnect, http_fallback, fork_lane_fallback, prefix_mismatch_behavior_retry, input_file_reconnect
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovered_by: Option<String>,
    /// Internal recovery the returned outcome went through, so a result reached only on a degraded path stays visible. Same values as recoveredBy
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery_path: Option<String>,
    /// Serialized (uncompressed) byte length of the failed request body, before any Content-Encoding. A content-free size signal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body_bytes: Option<i64>,
    /// Uncompressed fallback that produced this outcome; absent when the body was sent with the requested encoding
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body_compression_fallback: Option<ModelCallRequestBodyCompressionFallback>,
    /// Content-Encoding the request asked for before the uncompressed fallback; present only with requestBodyCompressionFallback
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body_compression_fallback_from: Option<ModelCallRequestBodyEncoding>,
    /// HTTP status that rejected the compressed body before the uncompressed resend; present only when requestBodyCompressionFallback is retried
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body_compression_rejected_status: Option<i32>,
    /// Content-Encoding applied to the failed request body; identity when uncompressed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body_encoding: Option<ModelCallRequestBodyEncoding>,
    /// Byte length of the failed request body actually sent on the wire, after any Content-Encoding. Equals requestBodyBytes when the body was not compressed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body_wire_bytes: Option<i64>,
    /// Content-free structural summary of the failing request. Contains only counts and shape flags (no prompt content), so it is safe for unrestricted telemetry. Populated only for client-error (4xx) failures.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_fingerprint: Option<ModelCallFailureRequestFingerprint>,
    /// Whether the runtime received this transport failure's response identifiers directly from GitHub, without a caller-supplied request handler.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) response_ids_from_git_hub: Option<bool>,
    /// Zero-based orchestrator retry index of the failed attempt
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_attempt: Option<i64>,
    /// Per-request treatment/eligibility signal returned by the Copilot API in the `X-GitHub-Copilot-Request-TE` response header for the associated model call; `false` when the header was absent or unparseable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rte: Option<bool>,
    /// Runtime-generated outgoing first-party request identifier for transport-failure telemetry. Never a configured client value or a response-header value.
    #[doc(hidden)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) runtime_request_id: Option<String>,
    /// Copilot service request ID (x-copilot-service-request-id header) for CAPI log correlation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_request_id: Option<String>,
    /// Where the failed model call originated
    pub source: ModelCallFailureSource,
    /// HTTP status code from the failed request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_code: Option<i32>,
    /// Whether the incomplete stream ended with the `[DONE]` sentinel; present only with incompleteStreamReason
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_done_received: Option<bool>,
    /// Transport used for the failed model call (http or websocket)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport: Option<ModelCallFailureTransport>,
    /// Whether the existing transport classifier identifies connection establishment as the failure stage. Absent for API failures and older runtimes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport_connect_stage: Option<bool>,
    /// Content-free cause of this attempt's transport failure, such as timeout, dns, tls, connection_reset, or unknown. Absent for API failures and older runtimes. New cause labels can be added.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport_error_kind: Option<String>,
    /// Component that failed, reported as a fixed diagnostic label. Absent for API failures and older runtimes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport_error_origin: Option<String>,
    /// Operation that failed on this attempt: connect, send, read, or unknown. Not the user's turn phase or an earlier fallback's operation. Absent for API failures and older runtimes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport_error_phase: Option<String>,
    /// Typed transport failure class: configuration, connection, timeout, or incomplete_stream. Absent for API failures and older runtimes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport_failure_class: Option<String>,
    /// Runtime operation that failed, reported as a fixed diagnostic label. fetch_start includes waiting for response headers and does not imply a TCP connect failure. Absent for API failures and older runtimes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport_failure_operation: Option<String>,
    /// Bounded reason derived from a typed native HTTP error on this attempt. Absent for API failures, WebSocket attempts, and failures without a typed native HTTP cause.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport_http_error_reason: Option<String>,
    /// Allowlisted network error code recognized on this attempt. Absent when no code is recognized or for older runtimes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport_network_error_code: Option<String>,
    /// Content-free origin of a Messages HTTP protocol failure, such as event_accumulation, stream_finalization, response_body_missing, response_json_invalid, or unknown. Absent for unrelated failures and older runtimes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transport_protocol_reason: Option<String>,
    /// Recovery action taken for this failed physical WebSocket attempt, such as stale_reconnect, lost_turn_retry, http_fallback, or returned. Absent for non-WebSocket calls, HTTP fallbacks, attempts without a WebSocket attempt record, and older runtimes. New disposition labels can be added.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_attempt_disposition: Option<String>,
    /// Whether this failed physical WebSocket attempt reused an existing connection. Absent for non-WebSocket calls, HTTP fallbacks, attempts without a WebSocket attempt record, and older runtimes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_connection_reused: Option<bool>,
    /// Milliseconds spent on the WebSocket attempt before falling back to HTTP
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_fallback_after_ms: Option<i64>,
    /// WebSocket close code received before the HTTP fallback
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_fallback_close_code: Option<i32>,
    /// Normalized cause of the WebSocket failure that triggered the HTTP fallback; absent when no fallback occurred or the cause is unknown
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_fallback_error_kind: Option<ModelCallWebSocketFallbackErrorKind>,
    /// Why the failed call was carried by the HTTP fallback of a WebSocket-capable dispatcher; absent when no fallback occurred
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_fallback_reason: Option<ModelCallWebSocketFallbackReason>,
    /// Whether a WebSocket reconnect was attempted before falling back to HTTP
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_fallback_reconnect_attempted: Option<bool>,
    /// Whether the HTTP fallback started during this model call, rather than being inherited from an earlier call
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_fallback_started_this_call: Option<bool>,
    /// HTTP status of the WebSocket upgrade rejection or WebSocket API error that triggered the HTTP fallback
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_fallback_status_code: Option<i32>,
    /// Whether the provider sent a response.created frame before this physical WebSocket attempt failed. Absent for non-WebSocket calls, HTTP fallbacks, attempts without a WebSocket attempt record, and older runtimes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_saw_response_created: Option<bool>,
    /// Whether any response chunk had already been forwarded to the consumer before this physical WebSocket attempt failed. Absent for non-WebSocket calls, HTTP fallbacks, attempts without a WebSocket attempt record, and older runtimes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub websocket_streamed_to_consumer: Option<bool>,
}

wire_struct! {
    /// Session event "model.call_final_result". Internal telemetry result for one logical model operation after all orchestrator-owned retries settle
    pub struct ModelCallFinalResultData {
        /// Whether the final attempt used a bring-your-own-key provider
        "isByok" if is_none => pub is_byok: Option<bool>,
        /// Model identifier used by the final attempt
        "model" => pub model: String,
        /// Bounded result of the final attempt
        "result" => pub result: ModelCallFinalResult,
    }

    /// Session event "model.call_finished". Final lifecycle outcome for one logical model dispatch. A logical dispatch may include internal reconnect or fallback work, so event count is not provider HTTP-request count.
    pub struct ModelCallFinishedData {
        /// Whether an accepted successful response requested the exact name and command semantics of a built-in file edit tool, including an external tool explicitly replacing that built-in name. Absent when the logical dispatch did not produce an accepted response.
        "containsBuiltInFileEditRequest" if is_none => pub contains_built_in_file_edit_request: Option<bool>,
        /// Monotonic elapsed time spent in the logical model dispatch, including any internal transport reconnect or fallback and excluding orchestrator retry backoff, tool execution, confirmations, and post-response processing
        "dispatchDurationMs" => pub dispatch_duration_ms: f64,
        /// Version of the built-in file-edit semantic classifier used for this event
        "editClassifierVersion" => pub edit_classifier_version: i64,
        /// Identifier of the user interaction that owns the model dispatch, matching assistant.turn_start.interactionId when available
        "interactionId" if is_none => pub interaction_id: Option<String>,
        /// Final outcome after post-response acceptance processing
        "outcome" => pub outcome: ModelCallFinishedOutcome,
        /// Agent-loop iteration within the interaction that initiated the model dispatch
        "turnId" => pub turn_id: String,
    }

    /// Session event "model.call_start". Model API dispatch metadata for internal telemetry
    pub struct ModelCallStartData {
        /// Experimental HydraFusion attribution for this concrete model call.
        #[doc = experimental_type_docs!()]
        "fusion" if is_none => pub fusion: Option<FusionAttribution>,
        /// Model identifier used for this API call, when known
        "model" if is_none => pub model: Option<String>,
        /// Parent task tool call ID when this model call belongs to a sub-agent
        "parentToolCallId" if is_none => pub parent_tool_call_id: Option<String>,
        /// Previous response or interaction identifier included in the model request, when present
        #[doc(hidden)]
        "previousResponseId" if is_none => pub(crate) previous_response_id: Option<String>,
        /// Identifier of the assistant turn that initiated the model call
        "turnId" => pub turn_id: String,
    }

    /// Session event "abort". Turn abort information including the reason for termination
    pub struct AbortData {
        /// The originating message ID when the runtime can identify the submission being cancelled. Session-wide aborts and older runtimes may omit it.
        "originatingMessageId" if is_none => pub originating_message_id: Option<String>,
        /// Finite reason code describing why the current turn was aborted
        "reason" => pub reason: AbortReason,
    }

    /// Session event "tool.user_requested". User-initiated tool invocation request with tool name and arguments
    pub struct ToolUserRequestedData {
        /// Arguments for the tool invocation
        "arguments" if is_none => pub arguments: Option<serde_json::Value>,
        /// Unique identifier for this tool call
        "toolCallId" => pub tool_call_id: String,
        /// Name of the tool the user wants to invoke
        "toolName" => pub tool_name: String,
    }

    /// Shell-aware path hints for a shell tool's command, captured at start time so consumers can snapshot a file's pre-image before the tool runs.
    pub struct ToolExecutionStartShellToolInfo {
        /// The command with a redundant leading `cd` into the working directory removed, present only when there was one to remove. Computed with the same routine the shell driver applies before spawning, so a surface that renders this shows the text that actually runs. Consumers that display it should keep the original tool arguments available on demand.
        #[doc = experimental_type_docs!()]
        "displayCommand" if is_none => pub display_command: Option<String>,
        /// Whether the command includes a file write redirection (e.g., > or >>).
        "hasWriteFileRedirection" => pub has_write_file_redirection: bool,
        /// File paths the command may read or write, derived from the command at start time. Produced by the same shell-aware extractor as PermissionRequestShell.possiblePaths, so it is present even when the command is auto-approved and no permission request fires.
        "possiblePaths" => pub possible_paths: Vec<String>,
    }

    /// MCP Apps tool `_meta.ui` resource URI and visibility captured on `tool.execution_start`.
    pub struct ToolExecutionStartToolDescriptionMetaUI {
        /// URI of the UI resource
        "resourceUri" if is_none => pub resource_uri: Option<String>,
        /// Who can access this tool
        "visibility" if is_none => pub visibility: Option<Vec<ToolExecutionStartToolDescriptionMetaUIVisibility>>,
    }

    /// MCP Apps metadata for UI resource association
    pub struct ToolExecutionStartToolDescriptionMeta {
        /// MCP Apps tool `_meta.ui` resource URI and visibility captured on `tool.execution_start`.
        "ui" if is_none => pub ui: Option<ToolExecutionStartToolDescriptionMetaUI>,
    }

    /// Tool definition metadata, present for MCP tools with MCP Apps support
    pub struct ToolExecutionStartToolDescription {
        /// MCP Apps metadata for UI resource association
        "_meta" if is_none => pub meta: Option<ToolExecutionStartToolDescriptionMeta>,
        /// Tool description
        "description" if is_none => pub description: Option<String>,
        /// Tool name
        "name" => pub name: String,
    }

    /// Session event "tool.execution_start". Tool execution startup details including MCP server information when applicable
    pub struct ToolExecutionStartData {
        /// Arguments passed to the tool
        "arguments" if is_none => pub arguments: Option<serde_json::Value>,
        /// When true, the tool output should be displayed expanded (verbatim) in the CLI timeline
        "displayVerbatim" if is_none => pub display_verbatim: Option<bool>,
        /// Experimental HydraFusion attribution for this tool execution.
        #[doc = experimental_type_docs!()]
        "fusion" if is_none => pub fusion: Option<FusionAttribution>,
        /// Configured MCP server key, retained for compatibility. New events write the same value as mcpServerName; on legacy events this field distinguishes the configured key from the display name in mcpServerName. Unrestricted provenance telemetry hashes this key to join with mcp_server_setup.
        "mcpConfigServerName" if is_none => pub mcp_config_server_name: Option<String>,
        /// Where the MCP server's configuration came from (`user`, `workspace`, `plugin`, or `builtin`), when the tool is an MCP tool and the server is configured
        "mcpConfigSource" if is_none => pub mcp_config_source: Option<McpServerSource>,
        /// Explicitly configured MCP server display name.
        "mcpServerDisplayName" if is_none => pub mcp_server_display_name: Option<String>,
        /// Configured key of the MCP server hosting this tool. Legacy events may contain the display name instead; prefer mcpConfigServerName for their identity when available.
        "mcpServerName" if is_none => pub mcp_server_name: Option<String>,
        /// Original tool name on the MCP server, when the tool is an MCP tool
        "mcpToolName" if is_none => pub mcp_tool_name: Option<String>,
        /// Transport the MCP server hosting this tool is connected over, when the tool is an MCP tool and the server is configured
        "mcpTransport" if is_none => pub mcp_transport: Option<McpServerTransport>,
        /// Model identifier that generated this tool call
        "model" if is_none => pub model: Option<String>,
        /// Whether the selected tool descriptor explicitly classifies this call as read-only.
        "readOnly" if is_none => pub read_only: Option<bool>,
        /// Per-request treatment/eligibility signal returned by the Copilot API in the `X-GitHub-Copilot-Request-TE` response header for the associated model call; `false` when the header was absent or unparseable.
        "rte" if is_none => pub rte: Option<bool>,
        /// Shell-tool path hints derived from the command at start time for shell tools (bash/powershell/local_shell). Produced by the same shell-aware extractor as PermissionRequestShell.possiblePaths, so it is present even when the command is auto-approved and no permission request fires. Absent for non-shell tools.
        "shellToolInfo" if is_none => pub shell_tool_info: Option<ToolExecutionStartShellToolInfo>,
        /// Unique identifier for this tool call
        "toolCallId" => pub tool_call_id: String,
        /// Tool definition metadata, present for MCP tools with MCP Apps support
        "toolDescription" if is_none => pub tool_description: Option<ToolExecutionStartToolDescription>,
        /// Name of the tool being executed
        "toolName" => pub tool_name: String,
        /// Human-readable display title for the tool, when the selected tool descriptor has a non-empty title.
        "toolTitle" if is_none => pub tool_title: Option<String>,
        /// Identifier for the agent loop turn this tool was invoked in, matching the corresponding assistant.turn_start event
        "turnId" if is_none => pub turn_id: Option<String>,
    }

    /// Session event "tool.shell_output". Live, append-only shell output. Not persisted or replayed to late subscribers. Text is decoded and redacted per chunk; chunks need not contain complete lines.
    pub struct ToolShellOutputData {
        /// Experimental HydraFusion attribution of the staged phase whose tool call produced this output. Absent outside a staged phase.
        #[doc = experimental_type_docs!()]
        "fusion" if is_none => pub fusion: Option<FusionAttribution>,
        /// Zero-based publication sequence across all output streams for this tool call. Not a byte offset or an OS write-order guarantee.
        "sequence" => pub sequence: i64,
        /// Output source. Omission means stdout. Terminal output has no separate stdout/stderr attribution.
        "stream" if is_none => pub stream: Option<ToolShellOutputStream>,
        /// New output to append, without synthetic shell-result markers or stream-switch separators
        "text" => pub text: String,
        /// Tool call ID that owns this shell output
        "toolCallId" => pub tool_call_id: String,
    }

    /// Session event "tool.execution_progress". Tool execution progress notification with status message
    pub struct ToolExecutionProgressData {
        /// Human-readable progress status message (e.g., from an MCP server)
        "progressMessage" => pub progress_message: String,
        /// Client-only structured progress metadata. Not model-facing tool output.
        #[doc = experimental_type_docs!()]
        "structuredContent" if is_none => pub structured_content: Option<serde_json::Value>,
        /// Tool call ID this progress notification belongs to
        "toolCallId" => pub tool_call_id: String,
    }

    /// Error details when the tool execution failed
    pub struct ToolExecutionCompleteError {
        /// Machine-readable error code
        "code" if is_none => pub code: Option<String>,
        /// Human-readable error message
        "message" => pub message: String,
        /// What the user must do to recover, when the runtime knows of an action. Set on sandbox policy denials, where `message` names the rule that blocked the call but never the client affordance that relaxes it.
        "remediation" if is_none => pub remediation: Option<RemediationAction>,
    }
}

experimental_wire! { wire_struct;
    /// A file mutation that was actually committed by a built-in file editing tool.
    pub struct ToolExecutionCompleteFileEdit {
        /// Kind of mutation committed at this path.
        "kind" => pub kind: ToolExecutionCompleteFileEditKind,
        /// Absolute path in the session filesystem namespace.
        "path" => pub path: String,
    }
}

wire_struct! {
    /// Binary result returned by a tool for the model
    pub struct PersistedBinaryImage {
        /// Base64-encoded binary data
        "data" => pub data: String,
        /// Human-readable description of the binary data
        "description" if is_none => pub description: Option<String>,
        /// Optional metadata from the producing tool.
        "metadata" if is_none => pub metadata: Option<HashMap<String, serde_json::Value>>,
        /// MIME type of the binary data
        "mimeType" => pub mime_type: String,
        /// Binary result type discriminator. Use "image" for images and "resource" for other binary data.
        "type" => pub r#type: PersistedBinaryImageType,
    }
}

experimental_wire! { wire_struct;
    /// A binary result whose data was omitted from persistence due to the inline size limit
    pub struct OmittedBinaryResult {
        /// Decoded byte length of the omitted binary data
        "byteLength" => pub byte_length: i64,
        /// Human-readable description of the binary data
        "description" if is_none => pub description: Option<String>,
        /// Optional metadata from the producing tool.
        "metadata" if is_none => pub metadata: Option<HashMap<String, serde_json::Value>>,
        /// MIME type of the omitted binary data
        "mimeType" => pub mime_type: String,
        /// Why the binary data is absent: it exceeded the inline size limit, or its asset was unavailable
        "omittedReason" => pub omitted_reason: OmittedBinaryOmittedReason,
        /// Binary result type discriminator. Use "image" for images and "resource" for other binary data.
        "type" => pub r#type: OmittedBinaryType,
    }

    /// A reference to binary data persisted once on a session.binary_asset event and shared by id
    pub struct BinaryAssetReference {
        /// Content-addressed id of the session.binary_asset event that holds this binary's bytes (e.g. "sha256:...").
        "assetId" => pub asset_id: String,
        /// Decoded byte length of the referenced binary data
        "byteLength" => pub byte_length: i64,
        /// Human-readable description of the binary data
        "description" if is_none => pub description: Option<String>,
        /// Optional metadata from the producing tool.
        "metadata" if is_none => pub metadata: Option<HashMap<String, serde_json::Value>>,
        /// MIME type of the referenced binary data
        "mimeType" => pub mime_type: String,
        /// Binary result type discriminator. Use "image" for images and "resource" for other binary data.
        "type" => pub r#type: BinaryAssetReferenceType,
    }

    /// A source supplied by a tool that should be made available to the model as citable content.
    pub struct CitableSource {
        /// The source text made available to the model as citable content.
        "content" => pub content: String,
        /// Stable identifier for this source within the tool result. Used for deduplication and may be used by future provider integrations to correlate response citations back to the originating source.
        "id" => pub id: String,
        /// File path relative to the agent's workspace root, when the source is a file.
        "path" if is_none => pub path: Option<String>,
        /// Human-readable title of the source.
        "title" if is_none => pub title: Option<String>,
        /// URL of the source, when it is a web resource.
        "url" if is_none => pub url: Option<String>,
    }
}

wire_struct! {
    /// Plain text content block
    pub struct ToolExecutionCompleteContentText {
        /// The text content
        "text" => pub text: String,
        /// Content block type discriminator
        "type" => pub r#type: ToolExecutionCompleteContentTextType,
    }

    /// Shell command exit metadata with optional output preview
    pub struct ToolExecutionCompleteContentShellExit {
        /// Working directory where the shell command was executed
        "cwd" if is_none => pub cwd: Option<String>,
        /// Exit code from the completed shell command
        "exitCode" => pub exit_code: i64,
        /// Path reported in the shell session's filesystem namespace when shell output exceeded the configured large-output threshold.
        "outputFilePath" if is_none => pub output_file_path: Option<String>,
        /// Output associated with this shell command, if available. May be partial, truncated, or a preview; not guaranteed to be full output.
        "outputPreview" if is_none => pub output_preview: Option<String>,
        /// Whether outputPreview is known to be incomplete or truncated
        "outputTruncated" if is_none => pub output_truncated: Option<bool>,
        /// Shell id, as assigned by Copilot runtime
        "shellId" => pub shell_id: String,
        /// Content block type discriminator
        "type" => pub r#type: ToolExecutionCompleteContentShellExitType,
    }

    /// Image content block with base64-encoded data
    pub struct ToolExecutionCompleteContentImage {
        /// Base64-encoded image data
        "data" => pub data: String,
        /// MIME type of the image (e.g., image/png, image/jpeg)
        "mimeType" => pub mime_type: String,
        /// Content block type discriminator
        "type" => pub r#type: ToolExecutionCompleteContentImageType,
    }

    /// Audio content block with base64-encoded data
    pub struct ToolExecutionCompleteContentAudio {
        /// Base64-encoded audio data
        "data" => pub data: String,
        /// MIME type of the audio (e.g., audio/wav, audio/mpeg)
        "mimeType" => pub mime_type: String,
        /// Content block type discriminator
        "type" => pub r#type: ToolExecutionCompleteContentAudioType,
    }

    /// Icon image for a resource
    pub struct ToolExecutionCompleteContentResourceLinkIcon {
        /// MIME type of the icon image
        "mimeType" if is_none => pub mime_type: Option<String>,
        /// Available icon sizes (e.g., ['16x16', '32x32'])
        "sizes" if is_none => pub sizes: Option<Vec<String>>,
        /// URL or path to the icon image
        "src" => pub src: String,
        /// Theme variant this icon is intended for
        "theme" if is_none => pub theme: Option<ToolExecutionCompleteContentResourceLinkIconTheme>,
    }

    /// Resource link content block referencing an external resource
    pub struct ToolExecutionCompleteContentResourceLink {
        /// Human-readable description of the resource
        "description" if is_none => pub description: Option<String>,
        /// Icons associated with this resource
        "icons" if is_none => pub icons: Option<Vec<ToolExecutionCompleteContentResourceLinkIcon>>,
        /// MIME type of the resource content
        "mimeType" if is_none => pub mime_type: Option<String>,
        /// Resource name identifier
        "name" => pub name: String,
        /// Size of the resource in bytes
        "size" if is_none => pub size: Option<i64>,
        /// Human-readable display title for the resource
        "title" if is_none => pub title: Option<String>,
        /// Content block type discriminator
        "type" => pub r#type: ToolExecutionCompleteContentResourceLinkType,
        /// URI identifying the resource
        "uri" => pub uri: String,
    }

    /// Embedded text resource contents identified by a URI, with an optional MIME type and a text payload.
    pub struct EmbeddedTextResourceContents {
        /// MIME type of the text content
        "mimeType" if is_none => pub mime_type: Option<String>,
        /// Text content of the resource
        "text" => pub text: String,
        /// URI identifying the resource
        "uri" => pub uri: String,
    }

    /// Embedded binary resource contents identified by a URI, with an optional MIME type and a base64-encoded blob.
    pub struct EmbeddedBlobResourceContents {
        /// Base64-encoded binary content of the resource
        "blob" => pub blob: String,
        /// MIME type of the blob content
        "mimeType" if is_none => pub mime_type: Option<String>,
        /// URI identifying the resource
        "uri" => pub uri: String,
    }
}

/// Embedded resource content block with inline text or binary data
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolExecutionCompleteContentResource {
    /// The embedded resource contents, either text or base64-encoded binary
    pub resource: ToolExecutionCompleteContentResourceDetails,
    /// Content block type discriminator
    pub r#type: ToolExecutionCompleteContentResourceType,
}

wire_struct! {
    /// CSP domain allowlists for an MCP Apps UI resource, including connect, resource, frame, and base URI domains.
    pub struct ToolExecutionCompleteUIResourceMetaUICsp {
        /// Domains the UI resource may use as document base URIs.
        "baseUriDomains" if is_none => pub base_uri_domains: Option<Vec<String>>,
        /// Domains the UI resource may connect to.
        "connectDomains" if is_none => pub connect_domains: Option<Vec<String>>,
        /// Domains the UI resource may embed as nested frames.
        "frameDomains" if is_none => pub frame_domains: Option<Vec<String>>,
        /// Domains from which the UI resource may load scripts, styles, images, and other resources.
        "resourceDomains" if is_none => pub resource_domains: Option<Vec<String>>,
    }
}

/// Marker object for camera permission on an MCP Apps UI resource.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolExecutionCompleteUIResourceMetaUIPermissionsCamera {}

/// Marker object for clipboard-write permission on an MCP Apps UI resource.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolExecutionCompleteUIResourceMetaUIPermissionsClipboardWrite {}

/// Marker object for geolocation permission on an MCP Apps UI resource.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolExecutionCompleteUIResourceMetaUIPermissionsGeolocation {}

/// Marker object for microphone permission on an MCP Apps UI resource.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolExecutionCompleteUIResourceMetaUIPermissionsMicrophone {}

wire_struct! {
    /// Browser permission metadata for an MCP Apps UI resource, including camera, microphone, geolocation, and clipboard-write.
    pub struct ToolExecutionCompleteUIResourceMetaUIPermissions {
        /// Marker object for camera permission on an MCP Apps UI resource.
        "camera" if is_none => pub camera: Option<ToolExecutionCompleteUIResourceMetaUIPermissionsCamera>,
        /// Marker object for clipboard-write permission on an MCP Apps UI resource.
        "clipboardWrite" if is_none => pub clipboard_write: Option<ToolExecutionCompleteUIResourceMetaUIPermissionsClipboardWrite>,
        /// Marker object for geolocation permission on an MCP Apps UI resource.
        "geolocation" if is_none => pub geolocation: Option<ToolExecutionCompleteUIResourceMetaUIPermissionsGeolocation>,
        /// Marker object for microphone permission on an MCP Apps UI resource.
        "microphone" if is_none => pub microphone: Option<ToolExecutionCompleteUIResourceMetaUIPermissionsMicrophone>,
    }

    /// MCP Apps UI resource metadata for a completed tool result, including CSP, permissions, domain, and border preference.
    pub struct ToolExecutionCompleteUIResourceMetaUI {
        /// CSP domain allowlists for an MCP Apps UI resource, including connect, resource, frame, and base URI domains.
        "csp" if is_none => pub csp: Option<ToolExecutionCompleteUIResourceMetaUICsp>,
        /// Optional dedicated origin for the rendered MCP Apps UI resource.
        "domain" if is_none => pub domain: Option<String>,
        /// Browser permission metadata for an MCP Apps UI resource, including camera, microphone, geolocation, and clipboard-write.
        "permissions" if is_none => pub permissions: Option<ToolExecutionCompleteUIResourceMetaUIPermissions>,
        /// Whether the host should render a border around the MCP Apps UI resource.
        "prefersBorder" if is_none => pub prefers_border: Option<bool>,
    }

    /// Resource-level UI metadata (CSP, permissions, visual preferences)
    pub struct ToolExecutionCompleteUIResourceMeta {
        /// MCP Apps UI resource metadata for a completed tool result, including CSP, permissions, domain, and border preference.
        "ui" if is_none => pub ui: Option<ToolExecutionCompleteUIResourceMetaUI>,
    }

    /// MCP Apps UI resource content for rendering in a sandboxed iframe
    pub struct ToolExecutionCompleteUIResource {
        /// Resource-level UI metadata (CSP, permissions, visual preferences)
        "_meta" if is_none => pub meta: Option<ToolExecutionCompleteUIResourceMeta>,
        /// Base64-encoded HTML content
        "blob" if is_none => pub blob: Option<String>,
        /// MIME type of the content
        "mimeType" => pub mime_type: String,
        /// HTML content as a string
        "text" if is_none => pub text: Option<String>,
        /// The ui:// URI of the resource
        "uri" => pub uri: String,
    }
}

/// Tool execution result on success
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolExecutionCompleteResult {
    /// Model-facing binary results (base64 inline or size-omitted markers) sent to the LLM for this tool call
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binary_results_for_llm: Option<Vec<PersistedBinaryResult>>,
    /// Provider-neutral source material this tool makes available to the model as citable content. Persisted so it survives session resume. Experimental.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub citable_sources: Option<Vec<CitableSource>>,
    /// Concise tool result text sent to the LLM for chat completion, potentially truncated for token efficiency
    pub content: String,
    /// Structured content blocks (text, images, audio, resources) returned by the tool in their native format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contents: Option<Vec<ToolExecutionCompleteContent>>,
    /// Detailed tool result for UI/timeline display, preserving complete content such as diffs for most tools. Successful skill invocations intentionally use the concise model-facing content here; the authoritative skill body is carried by the corresponding skill invocation event. Falls back to content when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detailed_content: Option<String>,
    /// FIDES IFC label projected from tool ingress metadata (MCP `CallToolResult._meta` or synthesized built-in ingress labels) — persisted as `{ ifc: ... }` (only the `ifc` key, not the whole `_meta`). Persisted so the FIDES IFC label survives session resume: the engine rehydrates accumulated taint by replaying these on load. Populated for ingress sources when FIDES IFC is on. Experimental.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_meta: Option<serde_json::Value>,
    /// MCP `CallToolResult._meta` returned verbatim by an MCP Apps tool, for delivery to the app UI only; never sent to the model. Experimental.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_result_meta: Option<HashMap<String, serde_json::Value>>,
    /// Sensitivity label the tool reported for its result, for display only; never sent to the model. Absent when the tool reported no label. Experimental.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sensitivity_label: Option<SensitivityLabel>,
    /// Structured content (arbitrary JSON) returned verbatim by the MCP tool
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default, deserialize_with = "crate::jsonrpc::present_json_field")]
    pub structured_content: Option<serde_json::Value>,
    /// Tool names discovered by client-side tool search, preserved so replay restores the original tool-reference content. References do not grant execution permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_references: Option<Vec<String>>,
    /// MCP Apps UI resource content for rendering in a sandboxed iframe
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ui_resource: Option<ToolExecutionCompleteUIResource>,
}

experimental_wire! { wire_struct;
    /// Experimental. What this tool call reported to the session's sandbox decision stream, counted when each decision was handed to the emitter. A missing count means zero. Carries no command, path, resource or identifier.
    pub struct ToolExecutionCompleteSandboxEnforcement {
        /// Sandbox decisions this call produced, whether or not their delivery then succeeded. A consumer that received fewer `sandbox.decision` events for this call lost the difference. Zero when the call reported nothing, which includes tools that have no sandbox enforcement point.
        "decisionCount" => pub decision_count: i64,
        /// Accesses an enforcement point refused.
        "deniedCount" if is_none => pub denied_count: Option<i64>,
        /// Processes started under an enforcing sandbox.
        "engagedCount" if is_none => pub engaged_count: Option<i64>,
        /// Sandboxed launches that failed before the process started.
        "failedCount" if is_none => pub failed_count: Option<i64>,
        /// Processes started with no sandbox governing them.
        "inactiveCount" if is_none => pub inactive_count: Option<i64>,
        /// Whether the runtime saw every sandboxed process this call started finish and checked its result for sandbox denials. False when the call returned while a sandboxed process kept running in the background, or ended before its result was checked, so a denial was not reported. Absent when the call started no sandboxed process.
        "outcomeObserved" if is_none => pub outcome_observed: Option<bool>,
        /// Sandboxed processes started in record-and-allow mode, which keeps the network policy but does not enforce the filesystem policy.
        "permissiveCount" if is_none => pub permissive_count: Option<i64>,
    }

    /// Experimental shell completion facts retained independently of the full tool result.
    pub struct ToolExecutionCompleteShellExecution {
        /// Process exit code reported by the shell driver.
        "exitCode" => pub exit_code: i64,
    }
}

wire_struct! {
    /// MCP Apps tool `_meta.ui` resource URI and visibility captured on `tool.execution_complete`.
    pub struct ToolExecutionCompleteToolDescriptionMetaUI {
        /// URI of the UI resource
        "resourceUri" if is_none => pub resource_uri: Option<String>,
        /// Who can access this tool
        "visibility" if is_none => pub visibility: Option<Vec<ToolExecutionCompleteToolDescriptionMetaUIVisibility>>,
    }

    /// MCP Apps metadata for UI resource association
    pub struct ToolExecutionCompleteToolDescriptionMeta {
        /// MCP Apps tool `_meta.ui` resource URI and visibility captured on `tool.execution_complete`.
        "ui" if is_none => pub ui: Option<ToolExecutionCompleteToolDescriptionMetaUI>,
    }

    /// Tool definition metadata, present for MCP tools with MCP Apps support
    pub struct ToolExecutionCompleteToolDescription {
        /// MCP Apps metadata for UI resource association
        "_meta" if is_none => pub meta: Option<ToolExecutionCompleteToolDescriptionMeta>,
        /// Tool description
        "description" if is_none => pub description: Option<String>,
        /// Tool name
        "name" => pub name: String,
    }

    /// Provider-reported image and text token counts, which are subsets of the corresponding total rather than additional tokens.
    pub struct ToolExecutionUsageTokenDetails {
        /// Image tokens included in the corresponding input or output total.
        "imageTokens" => pub image_tokens: i64,
        /// Text tokens included in the corresponding input or output total.
        "textTokens" => pub text_tokens: i64,
    }
}

experimental_wire! { wire_struct;
    /// Authoritative usage reported by a separately metered runtime-owned tool operation. May be present on a failed tool when the service reported usage before local result processing failed. Missing token counts or billing mean unavailable, not zero.
    pub struct ToolExecutionUsage {
        /// Runtime-owned accounting order, preserved across session checkpoints and replay.
        "accounting" if is_none => pub accounting: Option<UsageAccountingIdentity>,
        /// Server-reported charge. Divide totalNanoAiu by 1,000,000,000 for AI credits; do not calculate customer cost from token prices.
        "copilotUsage" if is_none => pub copilot_usage: Option<AssistantUsageCopilotUsage>,
        /// Total provider-reported input tokens across all modalities.
        "inputTokens" if is_none => pub input_tokens: Option<i64>,
        /// Optional input modality breakdown; these counts are already included in inputTokens.
        "inputTokensDetails" if is_none => pub input_tokens_details: Option<ToolExecutionUsageTokenDetails>,
        /// Requested model for the tool operation, independent of the conversation model. Not a provider-confirmed serving model.
        "model" => pub model: String,
        /// Total provider-reported output tokens across all modalities.
        "outputTokens" if is_none => pub output_tokens: Option<i64>,
        /// Optional output modality breakdown; these counts are already included in outputTokens.
        "outputTokensDetails" if is_none => pub output_tokens_details: Option<ToolExecutionUsageTokenDetails>,
        /// Provider responsible for the tool operation, captured independently of the conversation provider.
        "provider" if is_none => pub provider: Option<ModelProviderRef>,
        /// Account quota snapshots, not per-operation cost deltas.
        #[doc(hidden)]
        "quotaSnapshots" if is_none => pub(crate) quota_snapshots: Option<HashMap<String, serde_json::Value>>,
        /// Runtime-generated identifier for this metered operation. Deduplicates repeated delivery or replay; not an upstream billing identifier.
        "requestId" => pub request_id: RequestId,
        /// Provider-reported sum of input and output tokens.
        "totalTokens" if is_none => pub total_tokens: Option<i64>,
    }
}

/// Session event "tool.execution_complete". Tool execution completion results including success status, detailed output, and error information
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolExecutionCompleteData {
    /// IDs of accepted assistant messages whose output this tool result consumed, referring to assistant.message.data.messageId across the agent tree. Captured from the returned snapshot, including partial agent reads. An empty list means no model-produced dependency; absence means provenance is unavailable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub causal_dependencies: Option<Vec<String>>,
    /// Error details when the tool execution failed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ToolExecutionCompleteError>,
    /// Experimental. File mutations actually committed by a built-in file editing tool, in execution order. Present on successful edits and on partial failures when earlier mutations were committed. Paths are absolute in the session filesystem namespace.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_edits: Option<Vec<ToolExecutionCompleteFileEdit>>,
    /// Experimental HydraFusion attribution for this tool completion.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fusion: Option<FusionAttribution>,
    /// CAPI interaction ID for correlating this tool execution with upstream telemetry
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interaction_id: Option<String>,
    /// Whether this tool call was explicitly requested by the user rather than the assistant
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_user_requested: Option<bool>,
    /// FIDES IFC label projected from tool ingress metadata (MCP `CallToolResult._meta` or synthesized built-in ingress labels). Persisted as `{ ifc: ... }` so the label survives session resume, including model-visible failure results. Experimental.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_meta: Option<serde_json::Value>,
    /// Model identifier that generated this tool call
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Tool execution result on success
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<ToolExecutionCompleteResult>,
    /// Per-request treatment/eligibility signal returned by the Copilot API in the `X-GitHub-Copilot-Request-TE` response header for the associated model call; `false` when the header was absent or unparseable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rte: Option<bool>,
    /// Whether sandboxing was enabled for the session when this tool call completed. Describes the session, not this call: it does not mean the call ran in a sandbox. See `sandboxEnforcement` for what the call reported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sandboxed: Option<bool>,
    /// Experimental. What this tool call reported to the sandbox decision stream. Present on live completions whenever the session's sandbox was enabled or the call reported a decision; absent when nothing observed the call, such as a completion recovered on resume.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sandbox_enforcement: Option<ToolExecutionCompleteSandboxEnforcement>,
    /// Experimental shell completion facts captured before the persisted result contents are stripped.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shell_execution: Option<ToolExecutionCompleteShellExecution>,
    /// Whether the tool execution completed successfully
    pub success: bool,
    /// Unique identifier for the completed tool call
    pub tool_call_id: String,
    /// Tool definition metadata, present for MCP tools with MCP Apps support
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_description: Option<ToolExecutionCompleteToolDescription>,
    /// Tool-specific telemetry data (e.g., CodeQL check counts, grep match counts)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_telemetry: Option<HashMap<String, serde_json::Value>>,
    /// Provider-reported usage of a separately metered runtime-owned tool operation, independent of the conversation model. Present on success or failure when usage is known. Experimental.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_usage: Option<Box<ToolExecutionUsage>>,
    /// Identifier for the agent loop turn this tool was invoked in, matching the corresponding assistant.turn_start event
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_id: Option<String>,
}

wire_struct! {
    /// Session event "tool_search.activated". Persisted generic client-side tool activations restored when a session resumes.
    pub struct ToolSearchActivatedData {
        /// Tool-search strategy that activated the definitions.
        "strategy" => pub strategy: String,
        /// Names of tool definitions activated by this search invocation.
        "toolNames" => pub tool_names: Vec<String>,
    }

    /// Session event "skill.invoked". Skill invocation details including content, allowed tools, and plugin metadata
    pub struct SkillInvokedData {
        /// Tool names that should be auto-approved when this skill is active
        "allowedTools" if is_none => pub allowed_tools: Option<Vec<String>>,
        /// Exact invocation arguments when recorded, retained separately from the reusable skill body
        "arguments" if is_none => pub arguments: Option<String>,
        /// Full content of the skill file, injected into the conversation for the model
        "content" => pub content: String,
        /// Description of the skill from its SKILL.md frontmatter
        "description" if is_none => pub description: Option<String>,
        /// Whether model invocation is disabled for this skill
        "disableModelInvocation" if is_none => pub disable_model_invocation: Option<bool>,
        /// Projected chat-message count when the skill was invoked. New writers persist this so replay does not need to reconstruct superseded history; readers derive it for legacy events when absent.
        "invokedAtTurn" if is_none => pub invoked_at_turn: Option<i64>,
        /// MCP resource metadata associated with the verified skill content.
        "mcpMeta" if is_none => pub mcp_meta: Option<serde_json::Value>,
        /// Held MCP skill origin and manifest. Remote execution restrictions survive replay while this provenance remains in the session.
        "mcpOrigin" if is_none => pub mcp_origin: Option<serde_json::Value>,
        /// Model identifier active when the skill was invoked, when known
        "model" if is_none => pub model: Option<String>,
        /// Name of the invoked skill
        "name" => pub name: String,
        /// File path to the SKILL.md definition, or an empty string for an SDK-provided skill without a filesystem identity
        "path" => pub path: String,
        /// Name of the plugin this skill originated from, when applicable
        "pluginName" if is_none => pub plugin_name: Option<String>,
        /// Version of the plugin this skill originated from, when applicable
        "pluginVersion" if is_none => pub plugin_version: Option<String>,
        /// Source identifier for where the skill was discovered. Known values include: project (workspace skill), inherited (parent-directory skill), personal-copilot (~/.copilot/skills), personal-agents (~/.agents/skills), custom (configured directory), plugin (installed plugin), builtin (bundled runtime skill), remote (org/enterprise skill), and sdk (SDK-provided skill)
        "source" if is_none => pub source: Option<String>,
        /// What triggered the skill invocation: `user-invoked` (explicit user action, such as via a slash command or UI affordance), `agent-invoked` (agent requested the skill), or `context-load` (loaded as part of another context, such as preloading skills configured on a custom agent or subagent)
        "trigger" if is_none => pub trigger: Option<SkillInvokedTrigger>,
    }

    /// Session event "skill.invoked_ref". Internal durable skill invocation receipt whose content resolves from an earlier inline skill event in the same session.
    pub struct SkillInvokedRefData {
        /// Tool names that should be auto-approved when this skill is active
        "allowedTools" if is_none => pub allowed_tools: Option<Vec<String>>,
        /// Exact invocation arguments preserved from this invocation's inline event data, not from the referenced reusable body
        "arguments" if is_none => pub arguments: Option<String>,
        /// Content identifier of an earlier inline skill event in this session, in the prefixed form `sha256:<lowercase hex digest>` over the UTF-8 bytes of that event's `content`
        "contentId" => pub content_id: String,
        /// UTF-16 code unit length of the referenced skill content. Derived from the referenced body and validated against it when the reference is expanded; a reference whose length disagrees with the body it names is rejected instead of expanded
        "contentLength" => pub content_length: i64,
        /// Description of the skill from its SKILL.md frontmatter
        "description" if is_none => pub description: Option<String>,
        /// Whether model invocation is disabled for this skill
        "disableModelInvocation" if is_none => pub disable_model_invocation: Option<bool>,
        /// Projected chat-message count when the skill was invoked. Preserved from the inline event data when the authored body is deduplicated.
        "invokedAtTurn" if is_none => pub invoked_at_turn: Option<i64>,
        /// MCP resource metadata preserved from the inline invocation.
        "mcpMeta" if is_none => pub mcp_meta: Option<serde_json::Value>,
        /// Held MCP skill origin and manifest, preserved from the inline invocation.
        "mcpOrigin" if is_none => pub mcp_origin: Option<serde_json::Value>,
        /// Model identifier active when the skill was invoked, when known
        "model" if is_none => pub model: Option<String>,
        /// Name of the invoked skill
        "name" => pub name: String,
        /// File path to the SKILL.md definition, or an empty string for an SDK-provided skill without a filesystem identity
        "path" => pub path: String,
        /// Name of the plugin this skill originated from, when applicable
        "pluginName" if is_none => pub plugin_name: Option<String>,
        /// Version of the plugin this skill originated from, when applicable
        "pluginVersion" if is_none => pub plugin_version: Option<String>,
        /// Source identifier for where the skill was discovered
        "source" if is_none => pub source: Option<String>,
        /// What triggered the skill invocation
        "trigger" if is_none => pub trigger: Option<SkillInvokedTrigger>,
    }

    /// Session event "skill.context_delivered". Exact skill context delivered to the model during a tool phase. This is not a user submission or another skill invocation.
    pub struct SkillContextDeliveredData {
        /// Exact model-facing skill wrapper, including its invocation-time file context
        "content" => pub content: String,
        /// Interaction that delivered this context, when known
        "interactionId" if is_none => pub interaction_id: Option<String>,
        /// Unmodified injection provenance, in the form skill-`<invocation-name>`
        "source" => pub source: String,
    }

    /// Session event "skill.context_delivered_ref". Internal durable receipt that reconstructs exact model-visible skill context from earlier session content.
    pub struct SkillContextDeliveredRefData {
        /// Content identifier of an earlier inline skill event in this session, in the prefixed form `sha256:<lowercase hex digest>` over the UTF-8 bytes of that event's `content`
        "contentId" => pub content_id: String,
        /// Interaction that delivered this context, when known
        "interactionId" if is_none => pub interaction_id: Option<String>,
        /// Exact text preceding the referenced content in the delivered wrapper
        "prefix" if is_none => pub prefix: Option<String>,
        /// Unmodified injection provenance, in the form skill-`<invocation-name>`
        "source" => pub source: String,
        /// Exact text following the referenced content in the delivered wrapper
        "suffix" if is_none => pub suffix: Option<String>,
    }

    /// Effective sandbox filesystem rules, in policy order. Only populated when content capture is enabled, since these are real host paths.
    pub struct SandboxFilesystemPolicyDetails {
        /// Paths the sandboxed process may not access at all
        "deniedPaths" => pub denied_paths: Vec<String>,
        /// Paths the sandboxed process may read but not write
        "readonlyPaths" => pub readonly_paths: Vec<String>,
        /// Paths the sandboxed process may read and write
        "readwritePaths" => pub readwrite_paths: Vec<String>,
    }

    pub struct SandboxDecisionDataPolicyResolved {
        /// Whether the current working directory was granted automatically
        "addCurrentWorkingDirectory" => pub add_current_working_directory: bool,
        /// Whether callers may opt an individual command out of the sandbox
        "allowBypass" => pub allow_bypass: bool,
        /// Whether the sandboxed process may reach loopback and private-range addresses
        "allowLocalNetwork" => pub allow_local_network: bool,
        /// Whether the sandboxed process may open outbound network connections
        "allowOutbound" => pub allow_outbound: bool,
        /// Whether the system temporary directory is granted read-write automatically. False when the host set `allowTempStorage` to false. Omitted by runtimes that predate the option, which always grant it. The resolved path appears in `effectiveFilesystemPolicy.readwritePaths` when content capture is enabled.
        "allowTempStorage" if is_none => pub allow_temp_storage: Option<bool>,
        /// Process-containment implementation backing the sandbox
        "backend" => pub backend: SandboxBackend,
        /// Enforcement mechanism this decision describes
        "control" => pub control: SandboxControl,
        /// Why enforcement is weaker than configured, when it is
        "degradationReason" if is_none => pub degradation_reason: Option<SandboxDegradationReason>,
        /// Number of denied path rules in the effective policy
        "deniedPathsCount" => pub denied_paths_count: i64,
        /// Effective filesystem rules. Populated only when content capture is enabled; the counts above are always present.
        "effectiveFilesystemPolicy" if is_none => pub effective_filesystem_policy: Option<SandboxFilesystemPolicyDetails>,
        /// Runtime subsystem that applied the policy
        "enforcementPoint" => pub enforcement_point: SandboxEnforcementPoint,
        /// Whether the sandbox policy permits GitHub CLI credentials inside the sandbox. A policy capability, not proof that a credential was injected into this spawn: injection is per-command
        "ghAuth" => pub gh_auth: bool,
        /// Whether the sandbox policy permits git credentials inside the sandbox. A policy capability, not proof that a credential was injected into this spawn: injection is per-command
        "gitAuth" => pub git_auth: bool,
        /// Whether the macOS keychain was reachable from inside the sandbox. Always false on other platforms.
        "keychainAccess" => pub keychain_access: bool,
        /// Sandbox decision variant discriminator.
        "kind" => pub kind: SandboxDecisionDataPolicyResolvedKind,
        /// Controls whose value the enterprise-managed policy decided, as opposed to the user's own setting. Omitted when no control was managed.
        "managedControls" if is_none => pub managed_controls: Option<Vec<SandboxManagedControl>>,
        /// Whether the resolved policy is fully active or degraded
        "outcome" => pub outcome: SandboxOutcome,
        /// Host platform the sandbox is running on
        "platform" => pub platform: SandboxPlatform,
        /// Whether the policy came from built-in defaults or user configuration
        "policySource" => pub policy_source: SandboxPolicySource,
        /// Whether outbound traffic is unproxied, routed through a loopback proxy, or routed through an external proxy
        "proxyMode" => pub proxy_mode: SandboxProxyMode,
        /// Number of read-only path rules in the effective policy
        "readonlyPathsCount" => pub readonly_paths_count: i64,
        /// Number of read-write path rules in the effective policy
        "readwritePathsCount" => pub readwrite_paths_count: i64,
        /// Internal tool-call ID, used only to correlate the decision with its owning span. Omitted when the decision is not attributable to a tool call.
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    pub struct SandboxDecisionDataSpawnCompleted {
        /// Process-containment implementation backing the sandbox
        "backend" => pub backend: SandboxBackend,
        /// Enforcement mechanism this decision describes
        "control" => pub control: SandboxControl,
        /// Why enforcement is weaker than configured, when it is
        "degradationReason" if is_none => pub degradation_reason: Option<SandboxDegradationReason>,
        /// Wall-clock time spent spawning the sandboxed process, in milliseconds
        "durationMs" => pub duration_ms: f64,
        /// Runtime subsystem that applied the policy
        "enforcementPoint" => pub enforcement_point: SandboxEnforcementPoint,
        /// Sandbox decision variant discriminator.
        "kind" => pub kind: SandboxDecisionDataSpawnCompletedKind,
        /// Whether the sandboxed process launched under the named backend. Not the exit status of the command that ran inside it.
        "outcome" => pub outcome: SandboxOutcome,
        /// Host platform the sandbox is running on
        "platform" => pub platform: SandboxPlatform,
        /// Internal tool-call ID, used only to correlate the decision with its owning span. Omitted when the decision is not attributable to a tool call.
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    pub struct SandboxDecisionDataEnforcementState {
        /// Runtime observation backing the state. Omitted for `inactive`, which has nothing to attest.
        "attestation" if is_none => pub attestation: Option<SandboxAttestation>,
        /// Containment backend that engaged. `unsupported` for any state other than `engaged`, since no backend is known to have run.
        "backend" => pub backend: SandboxBackend,
        /// Command the enforcement governed. Populated only when content capture is enabled, and only for shell commands; MCP, LSP, and search command lines are runtime plumbing.
        "command" if is_none => pub command: Option<String>,
        /// Enforcement mechanism this decision describes
        "control" => pub control: SandboxControl,
        /// Runtime subsystem whose enforcement this describes
        "enforcementPoint" => pub enforcement_point: SandboxEnforcementPoint,
        /// Sandbox decision variant discriminator.
        "kind" => pub kind: SandboxDecisionDataEnforcementStateKind,
        /// Observed enforcement state: `engaged`, `inactive`, or `failed`. Derived from runtime evidence, never from the configured posture or the compile-time target platform.
        "outcome" => pub outcome: SandboxOutcome,
        /// Host platform the sandbox is running on
        "platform" => pub platform: SandboxPlatform,
        /// Internal tool-call ID, used only to correlate the decision with its owning span. Omitted when the decision is not attributable to a tool call.
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// An enforcement check refused a specific access. Emitted per refusal with no deduplication, including when policy permits the caller to bypass the denial. Carries no backend: the built-in checks that produce this run in-process against the effective policy.
    pub struct SandboxDecisionDataAccessDenied {
        /// Runtime observation backing the denial.
        "attestation" => pub attestation: SandboxAttestation,
        /// Command whose execution the denial arose from. Populated only when content capture is enabled.
        "command" if is_none => pub command: Option<String>,
        /// How strong the evidence behind this denial is. Lets an analysis separate denials the sandbox recorded from ones inferred from output text, which otherwise look identical.
        "confidence" if is_none => pub confidence: Option<SandboxDenialConfidence>,
        /// Sandbox control the denial belongs to. Follows from `denialClass`.
        "control" => pub control: SandboxControl,
        /// Bounded class of the refused access.
        "denialClass" => pub denial_class: SandboxDenialClass,
        /// Resource the check refused, when identified and content capture is enabled.
        "deniedResource" if is_none => pub denied_resource: Option<String>,
        /// Runtime subsystem that performed the check
        "enforcementPoint" => pub enforcement_point: SandboxEnforcementPoint,
        /// Sandbox decision variant discriminator.
        "kind" => pub kind: SandboxDecisionDataAccessDeniedKind,
        /// Always `denied`.
        "outcome" => pub outcome: SandboxOutcome,
        /// Host operating-system family
        "platform" => pub platform: SandboxPlatform,
        /// Executable image associated with the captured denial, normalized to a basename. Populated only when content capture is enabled.
        "processName" if is_none => pub process_name: Option<String>,
        /// Tool call the denial belongs to, for span correlation only. Never exported as a telemetry attribute or metric dimension.
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// Permissive learning mode (record and allow) recorded an access that the enforced policy would have refused, and allowed it. Emitted once per distinct recorded access of a record-and-allow run, bounded per command. The only per-access record of such a run: nothing was refused, so no `access_denied` is raised for it.
    pub struct SandboxDecisionDataAccessRecorded {
        /// Command that made the access. Populated only when content capture is enabled.
        "command" if is_none => pub command: Option<String>,
        /// Sandbox control the access belongs to. Follows from `denialClass`.
        "control" => pub control: SandboxControl,
        /// Bounded class of the access the enforced policy would have refused.
        "denialClass" => pub denial_class: SandboxDenialClass,
        /// Resource the enforced policy would have refused. Populated only when content capture is enabled.
        "deniedResource" if is_none => pub denied_resource: Option<String>,
        /// Runtime subsystem that ran the command
        "enforcementPoint" => pub enforcement_point: SandboxEnforcementPoint,
        /// Sandbox decision variant discriminator.
        "kind" => pub kind: SandboxDecisionDataAccessRecordedKind,
        /// Always `allowed`.
        "outcome" => pub outcome: SandboxOutcome,
        /// Why the run recorded and allowed instead of enforcing.
        "permissiveSource" => pub permissive_source: SandboxPermissiveSource,
        /// Host operating-system family
        "platform" => pub platform: SandboxPlatform,
        /// Tool call the access belongs to, for span correlation only. Never exported as a telemetry attribute or metric dimension.
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// A request to run outside the process sandbox was resolved. This is what makes an `inactive` `enforcement_state` readable: without it, a command that ran unsandboxed because a person approved a bypass looks identical to one that ran unsandboxed because the session never had a sandbox. Reported only when a sandbox was in force, since bypassing a disabled sandbox bypasses nothing. Carries neither backend nor attestation: the verdict comes from the runtime's own permission flow or the local escalation prompt, not from a containment backend and not from the built-in policy check, so `source` is what records where it came from.
    pub struct SandboxDecisionDataBypassDecided {
        /// Command the verdict governs. Populated only when content capture is enabled.
        "command" if is_none => pub command: Option<String>,
        /// How strong the evidence behind `denialClass` was. Present exactly when `denialClass` is, so a verdict that relaxed the sandbox on a guess is distinguishable from one that relaxed it on a recorded refusal. Named to match `access_denied`, which reports the same pair.
        "confidence" if is_none => pub confidence: Option<SandboxDenialConfidence>,
        /// Always `bypass`.
        "control" => pub control: SandboxControl,
        /// Bounded class of the access whose refusal raised this escalation. Omitted for a pre-execution bypass, such as a detached command that cannot be sandboxed and therefore resolves no denial.
        "denialClass" if is_none => pub denial_class: Option<SandboxDenialClass>,
        /// Resource whose refusal raised this escalation. Populated only when content capture is enabled.
        "deniedResource" if is_none => pub denied_resource: Option<String>,
        /// Runtime subsystem the bypass applies to
        "enforcementPoint" => pub enforcement_point: SandboxEnforcementPoint,
        /// Sandbox decision variant discriminator.
        "kind" => pub kind: SandboxDecisionDataBypassDecidedKind,
        /// Whether the bypass was granted: `approved` or `declined`. `declined` also covers the cases where nobody answered, since the sandboxed denial stands either way.
        "outcome" => pub outcome: SandboxOutcome,
        /// Host operating-system family
        "platform" => pub platform: SandboxPlatform,
        /// Executable image associated with the denial that raised this escalation, normalized to a basename. Populated only when content capture is enabled.
        "processName" if is_none => pub process_name: Option<String>,
        /// Where the request originated. Orthogonal to `outcome`.
        "source" => pub source: SandboxBypassSource,
        /// Tool call the decision belongs to, for span correlation only. Never exported as a telemetry attribute or metric dimension.
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// A permissive retry was resolved. Distinct from `bypass_decided` because this rung never requests a run outside the process sandbox: it relaxes the process container for one run while the sandbox, and with it the network policy, stays attached. Reported for both outcomes, so an escalation the user declined still leaves evidence that the runtime asked and that the sandboxed denial stood.
    pub struct SandboxDecisionDataPermissiveRetryDecided {
        /// Command the verdict governs. Populated only when content capture is enabled.
        "command" if is_none => pub command: Option<String>,
        /// How strong the evidence behind `denialClass` was. Present exactly when `denialClass` is.
        "confidence" if is_none => pub confidence: Option<SandboxDenialConfidence>,
        /// Always `process`: the process container is what this rung relaxes, and the network control is deliberately untouched.
        "control" => pub control: SandboxControl,
        /// Bounded class of the access whose refusal raised this escalation.
        "denialClass" if is_none => pub denial_class: Option<SandboxDenialClass>,
        /// Resource whose refusal raised this escalation. Populated only when content capture is enabled.
        "deniedResource" if is_none => pub denied_resource: Option<String>,
        /// Runtime subsystem the retry applies to
        "enforcementPoint" => pub enforcement_point: SandboxEnforcementPoint,
        /// Sandbox decision variant discriminator.
        "kind" => pub kind: SandboxDecisionDataPermissiveRetryDecidedKind,
        /// Whether the permissive retry was granted: `approved` or `declined`. `declined` also covers the cases where nobody answered, since the sandboxed denial stands either way.
        "outcome" => pub outcome: SandboxOutcome,
        /// Host operating-system family
        "platform" => pub platform: SandboxPlatform,
        /// Executable image associated with the denial that raised this escalation, normalized to a basename. Populated only when content capture is enabled.
        "processName" if is_none => pub process_name: Option<String>,
        /// Where the request originated. Orthogonal to `outcome`.
        "source" => pub source: SandboxBypassSource,
        /// Tool call the decision belongs to, for span correlation only. Never exported as a telemetry attribute or metric dimension.
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// An approved permissive retry finished. `succeeded` means the retry exited successfully without another correlated sandbox denial; `failed` means it failed or remained blocked and may therefore be followed by a full bypass.
    pub struct SandboxDecisionDataPermissiveRetryCompleted {
        /// Command the retry executed. Populated only when content capture is enabled.
        "command" if is_none => pub command: Option<String>,
        /// How strong the evidence behind `denialClass` was.
        "confidence" if is_none => pub confidence: Option<SandboxDenialConfidence>,
        /// Always `process`: the retry changes process-container enforcement while leaving network policy attached.
        "control" => pub control: SandboxControl,
        /// Bounded class of the access whose refusal raised the permissive retry.
        "denialClass" if is_none => pub denial_class: Option<SandboxDenialClass>,
        /// Resource whose refusal raised the retry. Populated only when content capture is enabled.
        "deniedResource" if is_none => pub denied_resource: Option<String>,
        /// Runtime subsystem that ran the retry
        "enforcementPoint" => pub enforcement_point: SandboxEnforcementPoint,
        /// Sandbox decision variant discriminator.
        "kind" => pub kind: SandboxDecisionDataPermissiveRetryCompletedKind,
        /// Whether the permissive retry completed successfully: `succeeded` or `failed`.
        "outcome" => pub outcome: SandboxOutcome,
        /// Host operating-system family
        "platform" => pub platform: SandboxPlatform,
        /// Executable image associated with the denial that raised the retry, normalized to a basename. Populated only when content capture is enabled.
        "processName" if is_none => pub process_name: Option<String>,
        /// Tool call the completion belongs to, for span correlation only. Never exported as a telemetry attribute or metric dimension.
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// Session event "subagent.started". Sub-agent startup details including parent tool call and agent information
    pub struct SubagentStartedData {
        /// Description of what the sub-agent does
        "agentDescription" => pub agent_description: String,
        /// Human-readable display name of the sub-agent
        "agentDisplayName" => pub agent_display_name: String,
        /// Internal name of the sub-agent
        "agentName" => pub agent_name: String,
        /// Type of the sub-agent selected at spawn time.
        "agentType" if is_none => pub agent_type: Option<String>,
        /// Whether the sub-agent runs synchronously or in the background.
        "executionMode" if is_none => pub execution_mode: Option<String>,
        /// Interaction ID inherited from the user action that started this sub-agent
        "interactionId" if is_none => pub interaction_id: Option<String>,
        /// Model the sub-agent will run with, when known at start.
        "model" if is_none => pub model: Option<String>,
        /// Authority or runtime mechanism responsible for sub-agent model selection, when known at start.
        "modelSelectionSource" if is_none => pub model_selection_source: Option<SubagentModelSelectionSource>,
        /// Task-registry ID of the spawning sub-agent. Absent when the root session spawned this child.
        "parentId" if is_none => pub parent_id: Option<String>,
        /// Whether a later session resume may continue this sub-agent if its session ends before it does.
        "resumable" if is_none => pub resumable: Option<bool>,
        /// Where the model input for this sub-agent came from. Present when the task planner resolved the launch (the task tool and workflow agents); absent for sub-agents created through other runtime paths.
        "taskModelSource" if is_none => pub task_model_source: Option<SubagentTaskModelSource>,
        /// Tool call ID of the parent tool invocation that spawned this sub-agent
        "toolCallId" => pub tool_call_id: String,
        /// Root id of the workflow run that spawned this sub-agent, when it was spawned by one.
        "workflowRunId" if is_none => pub workflow_run_id: Option<String>,
    }

    /// Session event "subagent.configured". Resolved runtime configuration for a configured sub-agent
    pub struct SubagentConfiguredData {
        /// Resolved context tier, when configured for the model
        "contextTier" if is_none => pub context_tier: Option<String>,
        /// Resolved model the sub-agent will run with
        "model" => pub model: String,
        /// Whether the sub-agent accepts follow-up turns
        "multiTurn" => pub multi_turn: bool,
        /// Resolved reasoning effort, when configured for the model
        "reasoningEffort" if is_none => pub reasoning_effort: Option<String>,
    }

    /// Session event "subagent.completed". Sub-agent completion details for successful execution
    pub struct SubagentCompletedData {
        /// Human-readable display name of the sub-agent
        "agentDisplayName" => pub agent_display_name: String,
        /// Internal name of the sub-agent
        "agentName" => pub agent_name: String,
        /// Whether the sub-agent was torn down by cancellation - its own abort, or an ancestor being killed - instead of finishing its work. Cancellation is not a failure, so the run still reports completion; this distinguishes a torn-down sub-agent from one that ran to the end.
        "cancelled" if is_none => pub cancelled: Option<bool>,
        /// Whether the first model actually dispatched matched the user's configured preference
        "configuredModelMatchesActual" if is_none => pub configured_model_matches_actual: Option<bool>,
        /// Concrete model the user configured for this sub-agent via `/subagents`, when present
        "configuredModelPreference" if is_none => pub configured_model_preference: Option<String>,
        /// Wall-clock duration of the sub-agent execution in milliseconds
        "durationMs" if is_none => pub duration_ms: Option<i64>,
        /// Whether the explicit task-call model matched the user's configured preference
        "explicitModelMatchesPreference" if is_none => pub explicit_model_matches_preference: Option<bool>,
        /// Explicit model supplied by the parent agent on the task call, when present
        "explicitModelOverride" if is_none => pub explicit_model_override: Option<String>,
        /// First model for which the sub-agent started an inference request, when one was dispatched
        "firstDispatchedModel" if is_none => pub first_dispatched_model: Option<String>,
        /// Interaction ID of the user action that produced this sub-agent turn
        "interactionId" if is_none => pub interaction_id: Option<String>,
        /// Model used by the sub-agent
        "model" if is_none => pub model: Option<String>,
        /// Why an explicit task-call model did not become the effective model
        "modelOverrideReason" if is_none => pub model_override_reason: Option<String>,
        /// Authority or runtime mechanism responsible for sub-agent model selection
        "modelSelectionSource" if is_none => pub model_selection_source: Option<SubagentModelSelectionSource>,
        /// Tool call ID of the parent tool invocation that spawned this sub-agent
        "toolCallId" => pub tool_call_id: String,
        /// Total tokens (input + output) consumed by the sub-agent
        "totalTokens" if is_none => pub total_tokens: Option<i64>,
        /// Total number of tool calls made by the sub-agent
        "totalToolCalls" if is_none => pub total_tool_calls: Option<i64>,
    }

    /// Session event "subagent.failed". Sub-agent failure details including error message and agent information
    pub struct SubagentFailedData {
        /// Human-readable display name of the sub-agent
        "agentDisplayName" => pub agent_display_name: String,
        /// Internal name of the sub-agent
        "agentName" => pub agent_name: String,
        /// Whether the first model actually dispatched matched the user's configured preference
        "configuredModelMatchesActual" if is_none => pub configured_model_matches_actual: Option<bool>,
        /// Concrete model the user configured for this sub-agent via `/subagents`, when present
        "configuredModelPreference" if is_none => pub configured_model_preference: Option<String>,
        /// Wall-clock duration of the sub-agent execution in milliseconds
        "durationMs" if is_none => pub duration_ms: Option<i64>,
        /// Error message describing why the sub-agent failed
        "error" => pub error: String,
        /// Whether the explicit task-call model matched the user's configured preference
        "explicitModelMatchesPreference" if is_none => pub explicit_model_matches_preference: Option<bool>,
        /// Explicit model supplied by the parent agent on the task call, when present
        "explicitModelOverride" if is_none => pub explicit_model_override: Option<String>,
        /// First model for which the sub-agent started an inference request, when one was dispatched
        "firstDispatchedModel" if is_none => pub first_dispatched_model: Option<String>,
        /// Interaction ID of the user action that produced this sub-agent turn
        "interactionId" if is_none => pub interaction_id: Option<String>,
        /// Model selected for the sub-agent, when known
        "model" if is_none => pub model: Option<String>,
        /// Why an explicit task-call model did not become the effective model
        "modelOverrideReason" if is_none => pub model_override_reason: Option<String>,
        /// Authority or runtime mechanism responsible for sub-agent model selection
        "modelSelectionSource" if is_none => pub model_selection_source: Option<SubagentModelSelectionSource>,
        /// Tool call ID of the parent tool invocation that spawned this sub-agent
        "toolCallId" => pub tool_call_id: String,
        /// Total tokens (input + output) consumed before the sub-agent failed
        "totalTokens" if is_none => pub total_tokens: Option<i64>,
        /// Total number of tool calls made before the sub-agent failed
        "totalToolCalls" if is_none => pub total_tool_calls: Option<i64>,
    }

    /// Session event "subagent.selected". Custom agent selection details including name and available tools
    pub struct SubagentSelectedData {
        /// Human-readable display name of the selected custom agent
        "agentDisplayName" => pub agent_display_name: String,
        /// Internal name of the selected custom agent
        "agentName" => pub agent_name: String,
        /// List of tool names available to this agent, or null for all tools
        "tools" => pub tools: Option<Vec<String>>,
    }
}

/// Session event "subagent.deselected". Empty payload; the event signals that the custom agent was deselected, returning to the default agent
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubagentDeselectedData {}

wire_struct! {
    /// Session event "hook.start". Hook invocation start details including type and input data
    pub struct HookStartData {
        /// Unique identifier for this hook invocation
        "hookInvocationId" => pub hook_invocation_id: String,
        /// Type of hook being invoked (e.g., "preToolUse", "postToolUse", "sessionStart")
        "hookType" => pub hook_type: String,
        /// Input data passed to the hook. For postToolUse hooks the retained copy served by session.eventLog.read (and by a resumed session) drops the tool result's inline `contents`/`uiResource`/`skillInvocation` and replaces duplicated text result fields with a `[copilot:elided ...]` marker; the live subscription stream still delivers the full value. Canonical tool output remains in the adjacent tool.execution_complete event, while an invoked skill's authoritative body remains in its skill invocation event.
        "input" if is_none => pub input: Option<serde_json::Value>,
        /// Tool call ID of the parent tool invocation when this event originates from a sub-agent
        "parentToolCallId" if is_none => pub parent_tool_call_id: Option<String>,
    }

    /// Error details when the hook failed
    pub struct HookEndError {
        /// Human-readable error message
        "message" => pub message: String,
        /// Source label of the hook that errored (e.g. the plugin it was loaded from), when known
        "source" if is_none => pub source: Option<String>,
        /// Error stack trace, when available
        "stack" if is_none => pub stack: Option<String>,
    }

    /// Session event "hook.end". Hook invocation completion details including output, success status, and error information
    pub struct HookEndData {
        /// Error details when the hook failed
        "error" if is_none => pub error: Option<HookEndError>,
        /// Identifier matching the corresponding hook.start event
        "hookInvocationId" => pub hook_invocation_id: String,
        /// Type of hook that was invoked (e.g., "preToolUse", "postToolUse", "sessionStart")
        "hookType" => pub hook_type: String,
        /// Output data produced by the hook. Durable and resumed postToolUse receipts may omit messages owned by a successful skill invocation and replace an unchanged skill sessionLog copy with an elision marker; hook-modified or re-sourced values are preserved, and the authoritative body remains in the skill invocation event.
        "output" if is_none => pub output: Option<serde_json::Value>,
        /// Tool call ID of the parent tool invocation when this event originates from a sub-agent
        "parentToolCallId" if is_none => pub parent_tool_call_id: Option<String>,
        /// Whether the hook completed successfully
        "success" => pub success: bool,
    }

    /// Session event "hook.progress". Ephemeral progress update from a running hook process
    pub struct HookProgressData {
        /// Human-readable progress message from the hook process
        "message" => pub message: String,
        /// When true, this status message replaces the previous temporary one instead of accumulating
        "temporary" if is_none => pub temporary: Option<bool>,
    }

    /// Session event "session.binary_asset". Canonical bytes for a content-addressed binary asset shared by reference across events
    pub struct SessionBinaryAssetData {
        /// Content-addressed id for this binary asset (e.g. "sha256:...").
        "assetId" => pub asset_id: String,
        /// Decoded byte length of the binary asset
        "byteLength" => pub byte_length: i64,
        /// Base64-encoded binary data
        "data" => pub data: String,
        /// Human-readable description of the binary data
        "description" if is_none => pub description: Option<String>,
        /// Optional metadata from the producing tool.
        "metadata" if is_none => pub metadata: Option<HashMap<String, serde_json::Value>>,
        /// MIME type of the binary asset
        "mimeType" => pub mime_type: String,
        /// Binary asset type discriminator. Use "image" for images and "resource" otherwise.
        "type" => pub r#type: BinaryAssetType,
    }

    /// One persisted structured system-message block and its cache intent
    pub struct SystemMessageContentBlock {
        /// Explicit prompt-cache intent. True places a breakpoint after this block, false suppresses one, and absence preserves the provider's legacy default.
        "cacheBreakpoint" if is_none => pub cache_breakpoint: Option<bool>,
        /// Text content for this system-message block.
        "content" => pub content: String,
        /// Diagnostic classification indicating whether the block is stable across equivalent sessions.
        "isStatic" if is_none => pub is_static: Option<bool>,
    }

    /// Metadata about the prompt template and its construction
    pub struct SystemMessageMetadata {
        /// Version identifier of the prompt template or structured prompt layout used
        "promptVersion" if is_none => pub prompt_version: Option<String>,
        /// Template variables used when constructing the prompt
        "variables" if is_none => pub variables: Option<HashMap<String, serde_json::Value>>,
    }

    /// Session event "system.message". System/developer instruction content with role and optional template metadata
    pub struct SystemMessageData {
        /// The system or developer prompt text sent as model input
        "content" => pub content: String,
        /// Optional ordered structured blocks corresponding to content, retained for prompt-cache layout restoration.
        "contentBlocks" if is_none => pub content_blocks: Option<Vec<SystemMessageContentBlock>>,
        /// Logical interaction identifier for the model run receiving this prompt
        "interactionId" if is_none => pub interaction_id: Option<String>,
        /// Metadata about the prompt template and its construction
        "metadata" if is_none => pub metadata: Option<SystemMessageMetadata>,
        /// Optional name identifier for the message source
        "name" if is_none => pub name: Option<String>,
        /// Message role: "system" for system prompts, "developer" for developer-injected instructions
        "role" => pub role: SystemMessageRole,
    }

    /// Session event "instruction.update". An authoritative developer-instruction update. Event order defines instruction order. Persistent updates are durable and restore across replay, resume, rewind, fork, and compaction; turn-scoped updates must be emitted with ephemeral=true and are never restored.
    pub struct InstructionUpdateData {
        /// Authority responsible for the update.
        "authority" => pub authority: InstructionUpdateAuthority,
        /// Earliest legal insertion boundary.
        "boundary" => pub boundary: InstructionUpdateBoundary,
        /// Authoritative instruction text. Empty or whitespace-only content is rejected.
        "content" => pub content: String,
        /// Deterministic behavior when the active provider cannot represent the update.
        "fallback" => pub fallback: InstructionUpdateFallback,
        /// Whether the update persists beyond the current turn.
        "lifetime" => pub lifetime: InstructionUpdateLifetime,
        /// Optional stable source name for diagnostics and future host-authored updates.
        "name" if is_none => pub name: Option<String>,
        /// No longer emitted. Older events may still record whether this update was recorded after the conversation's initial user message.
        #[doc(hidden)]
        "postInitial" if is_none => pub(crate) post_initial: Option<bool>,
    }

    /// Session event "system.notification". System-generated notification for runtime events like background task completion
    pub struct SystemNotificationData {
        /// IDs of accepted assistant messages whose output this notification consumed, referring to assistant.message.data.messageId across the agent tree. Captured from the delivered snapshot, not the sender's later state. An empty list means no model-produced dependency; absence means provenance is unavailable.
        "causalDependencies" if is_none => pub causal_dependencies: Option<Vec<String>>,
        /// The notification text, typically wrapped in `<system_notification>` XML tags
        "content" => pub content: String,
        /// Structured metadata identifying what triggered this notification
        "kind" => pub kind: serde_json::Value,
        /// Provider reasoning settings anchored before this model-facing message for cache-stable replay; the historical responsesReasoning name is retained for compatibility
        "responsesReasoning" if is_none => pub responses_reasoning: Option<ResponsesReasoning>,
        /// Provider output format anchored before this model-facing message for cache-stable replay
        "responsesTextFormat" if is_none => pub responses_text_format: Option<ResponsesTextFormat>,
    }

    /// Runtime-computed approval policy for a permission request, stating which non-human approval paths policy permits. When both fields are false, a human decision is required.
    pub struct PermissionApprovalPolicy {
        /// Whether the host may approve this request by accepting the Assisted Permissions recommendation (one-shot, attributed to `assisted_approval`) without asking a human. True only when Assisted Permissions recommended `approve` and policy permits Assisted settlement.
        "canAcceptAssistedApproval" => pub can_accept_assisted_approval: bool,
        /// Whether the host may approve this request using its own non-human host policy without asking a human. False when enterprise managed policy or sandbox-bypass escalation forbids host auto-approval.
        "hostAutoApprovalAllowed" => pub host_auto_approval_allowed: bool,
    }
}

experimental_wire! { wire_struct;
    /// No trusted Assisted Permissions assessment is available, including for historical events.
    pub struct AssistedApprovalAssessmentUnavailable {
        /// Assisted Permissions assessment outcome discriminator.
        "status" => pub status: AssistedApprovalAssessmentUnavailableStatus,
    }

    /// The request did not reach the Assisted Permissions judge.
    pub struct AssistedApprovalAssessmentNotRun {
        /// Machine-readable reason. Current runtimes emit `inactive` or `not-reached`; consumers must tolerate future strings.
        "reason" => pub reason: String,
        /// Assisted Permissions assessment outcome discriminator.
        "status" => pub status: AssistedApprovalAssessmentNotRunStatus,
    }

    /// A deterministic runtime or policy gate prevented automatic approval without consulting the judge.
    pub struct AssistedApprovalAssessmentExcluded {
        /// Machine-readable exclusion reason. Current runtimes emit `managed-approval-required`, `sandbox-bypass`, `extension-permission-access`, `action-too-long`, `credential-minting`, `credential-exposure`, `authorization-history-incomplete`, `path-not-authorized`, `content-excluded`, or `unrepresentable-path`; consumers must tolerate future strings.
        "reason" => pub reason: String,
        /// Assisted Permissions assessment outcome discriminator.
        "status" => pub status: AssistedApprovalAssessmentExcludedStatus,
    }

    /// The Assisted Permissions judge returned a usable verdict.
    pub struct AssistedApprovalAssessmentCompleted {
        /// Judge-authored human-readable rationale. A bare ALLOW or DENY verdict legitimately leaves this absent.
        "rationale" if is_none => pub rationale: Option<String>,
        /// Judge verdict for this request.
        "recommendation" => pub recommendation: AssistedApprovalCompletedRecommendation,
        /// Assisted Permissions assessment outcome discriminator.
        "status" => pub status: AssistedApprovalAssessmentCompletedStatus,
    }

    /// The judge path produced no usable verdict.
    pub struct AssistedApprovalAssessmentFailed {
        /// Runtime-authored explanation of the failure when the runtime knows more than `reason`, such as the model error the judge call returned or how to make a judge model available. Absent when `reason` says everything known.
        "message" if is_none => pub message: Option<String>,
        /// Machine-readable failure reason. Current runtimes emit `timeout`, `abort`, `empty_response`, `model_error`, `parse_error`, or `context_too_large`; consumers must tolerate future strings.
        "reason" => pub reason: String,
        /// Assisted Permissions assessment outcome discriminator.
        "status" => pub status: AssistedApprovalAssessmentFailedStatus,
    }
}

wire_struct! {
    /// A parsed command identifier in a shell permission request, including whether it is read-only.
    pub struct PermissionRequestShellCommand {
        /// Command identifier (e.g., executable name)
        "identifier" => pub identifier: String,
        /// Whether this command is read-only (no side effects)
        "readOnly" => pub read_only: bool,
    }

    /// A parsed shell command segment used for argument-aware managed policy matching.
    pub struct PermissionRequestShellCommandSegment {
        /// Full text of this command segment, including arguments
        "fullCommandText" => pub full_command_text: String,
        /// Command identifier (e.g., executable name)
        "identifier" => pub identifier: String,
    }

    /// A URL that may be accessed by a command in a shell permission request.
    pub struct PermissionRequestShellPossibleUrl {
        /// URL that may be accessed by the command
        "url" => pub url: String,
    }
}

experimental_wire! { wire_struct;
    /// A sandbox filesystem policy edit that would let a blocked operation run inside the sandbox instead of outside it. Offered only on a sandbox escalation request whose denial adding this path lifts, and only when managed policy permits the grant. A host accepts it with session.sandbox.grantPathForRequest, which adds the path to the session's sandbox policy and re-runs the operation sandboxed. A host that persists sandbox settings must save the optional policy spelling when present; otherwise it must escape every literal `$` in the concrete path as `$$` before saving that path.
    pub struct PermissionSandboxPathGrant {
        /// Which access the grant confers, and so which policy list the path is added to
        "access" => pub access: PermissionSandboxPathGrantAccess,
        /// The path the sandbox refused, present only when it differs from path. That happens when a write under a read-only folder moves the folder to the read-write paths, when a path that does not exist yet is granted through its nearest existing folder, because the OS sandbox cannot grant a path before it exists, and when either is spelled through a symlink, because a grant covers its path as written, so path is then the resolved location. Hosts should then name path in the offer, since the denial names this one.
        "deniedPath" if is_none => pub denied_path: Option<String>,
        /// Absolute path to add to the sandbox filesystem policy
        "path" => pub path: String,
        /// Policy spelling to persist for the grant. This can differ from path when a managed allowlist names the same location through an environment expression. Hosts that persist sandbox settings must save this value when present. When it is absent, they must escape every literal `$` in path as `$$` before saving path so the policy grammar does not interpret it as an environment reference.
        "persistedPath" if is_none => pub persisted_path: Option<String>,
        /// readonlyPaths entries the grant removes, exactly as written in the policy, because a read-only entry for the same location would otherwise keep the path read-only. A host that persists the path must remove these entries from its stored readonlyPaths too.
        "removedReadonlyPaths" if is_none => pub removed_readonly_paths: Option<Vec<String>>,
        /// True when the blocked operation is a shell command that is not proven read-only, so re-running it after the grant could repeat steps it already completed. Hosts can then also offer to accept the grant without re-running, with session.sandbox.grantPathWithoutRerunForRequest. Absent when re-running is safe or the operation is not a shell command.
        "rerunMayRepeatSideEffects" if is_none => pub rerun_may_repeat_side_effects: Option<bool>,
    }
}

/// Shell command permission request
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRequestShell {
    /// Whether the UI can offer session-wide approval for this command pattern
    pub can_offer_session_approval: bool,
    /// Parsed command identifiers found in the command text
    pub commands: Vec<PermissionRequestShellCommand>,
    /// Parsed command segments, including arguments, used for managed policy matching
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_segments: Option<Vec<PermissionRequestShellCommandSegment>>,
    /// The complete shell command text to be executed
    pub full_command_text: String,
    /// Whether the command includes a file write redirection (e.g., > or >>)
    pub has_write_file_redirection: bool,
    /// Human-readable description of what the command intends to do
    pub intention: String,
    /// Permission kind discriminator
    pub kind: PermissionRequestShellKind,
    /// Whether managed policy requires a human response and forbids host auto-approval
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_approval_required: Option<bool>,
    /// File paths that may be read or written by the command
    pub possible_paths: Vec<String>,
    /// URLs that may be accessed by the command
    pub possible_urls: Vec<PermissionRequestShellPossibleUrl>,
    /// True when the runtime would have run the request without asking because the only work still needing approval is read-only. The full command can also do things existing approvals already cover, such as running an approved command, which may have side effects, so this does not mean the whole command is side-effect-free. The runtime asks the permission handler instead so the host can apply its own policy, for example approving without a prompt. Such a request has canOfferSessionApproval false, and the runtime treats a session, location or permanent approval of it as approve-once. Unlike the per-command readOnly in commands, this is the runtime's verdict for the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_only: Option<bool>,
    /// True when the tool is asking to run this command outside the sandbox, either because the command detaches and cannot be sandboxed at all, or because a sandboxed run looked blocked (host opted in via sandbox.allowBypass). The model cannot ask for this; only the tool raises it. This is a request, not a grant: the command runs unsandboxed only if the user approves this permission request. Hosts should highlight the elevated risk in the approval UI.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_sandbox_bypass: Option<bool>,
    /// What the tool tells the user about the bypass on offer: which policy rule blocked the call, or why it cannot be sandboxed. Only meaningful when requestSandboxBypass is true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_sandbox_bypass_reason: Option<String>,
    /// True when the requested escalation is a permissive retry rather than a full bypass: the command re-runs inside the sandbox with its file and process restrictions recording instead of blocking, while the network policy stays enforced. Always accompanied by requestSandboxBypass, so hosts that do not recognize this field still treat the request as the escalation it is. Hosts that do recognize it must not describe the command as running outside the sandbox, which would overstate the privilege being granted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_sandbox_permissive: Option<bool>,
    /// Runtime-resolved canonical object each possiblePaths entry names, keyed by the requested spelling, used for authorization identity checks. Internal and experimental; clients should continue to display possiblePaths.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_paths: Option<HashMap<String, String>>,
    /// Runtime-resolved canonical working directory the command runs in, used for authorization identity checks. Internal and experimental; clients should not display it.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_working_directory: Option<String>,
    /// Sandbox policy edit that would let the command run inside the sandbox. Only present when requestSandboxBypass is true.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sandbox_path_grant: Option<PermissionSandboxPathGrant>,
    /// Tool call ID that triggered this permission request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    /// Optional warning message about risks of running this command
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

wire_struct! {
    /// A named, complete UTF-8 text snapshot for a pending file operation.
    pub struct PermissionWriteFileContent {
        /// Complete file contents, including an empty string for an empty file.
        "content" => pub content: String,
        /// Absolute path in the session filesystem namespace.
        "path" => pub path: String,
    }

    /// Complete text snapshots for one proposed file change. At least one side is present. Different before and after paths describe a move.
    pub struct PermissionWriteFileEdit {
        /// Complete file content the operation plans to write. Absent only when the file is being deleted.
        "after" if is_none => pub after: Option<PermissionWriteFileContent>,
        /// File content read while planning the operation. Absent only when the file is being created.
        "before" if is_none => pub before: Option<PermissionWriteFileContent>,
    }

    /// File write permission request
    pub struct PermissionRequestWrite {
        /// Whether the UI can offer session-wide approval for file write operations
        "canOfferSessionApproval" => pub can_offer_session_approval: bool,
        /// Unified diff showing the proposed changes
        "diff" => pub diff: String,
        /// Complete before/after text previews captured while planning this request. Omitted when a complete preview is unavailable, including pre-read sandbox requests and non-UTF-8 files. Missing sides mean creation or deletion, not unavailable content.
        "fileEdits" if is_none => pub file_edits: Option<Vec<PermissionWriteFileEdit>>,
        /// Path of the file being written to
        "fileName" => pub file_name: String,
        /// Human-readable description of the intended file change
        "intention" => pub intention: String,
        /// Permission kind discriminator
        "kind" => pub kind: PermissionRequestWriteKind,
        /// Whether managed policy requires a human response and forbids host auto-approval
        "managedApprovalRequired" if is_none => pub managed_approval_required: Option<bool>,
        /// Complete new file contents for newly created files
        "newFileContents" if is_none => pub new_file_contents: Option<String>,
        /// True when a built-in file tool (apply_patch / str_replace_editor) asked to write a path the sandbox filesystem policy would block, and the host opted in via sandbox.allowBypass. This is a request, not a grant: the write happens unsandboxed only if the user approves this permission request. Hosts should highlight the elevated risk in the approval UI.
        "requestSandboxBypass" if is_none => pub request_sandbox_bypass: Option<bool>,
        /// Justification for the sandbox-bypass request. Only meaningful when requestSandboxBypass is true.
        "requestSandboxBypassReason" if is_none => pub request_sandbox_bypass_reason: Option<String>,
        /// Runtime-resolved canonical path used for authorization identity checks. Internal and experimental; clients should continue to display fileName.
        #[doc = experimental_type_docs!()]
        "resolvedPath" if is_none => pub resolved_path: Option<String>,
        /// Sandbox policy edit that would let the write run inside the sandbox. Only present when requestSandboxBypass is true.
        #[doc = experimental_type_docs!()]
        "sandboxPathGrant" if is_none => pub sandbox_path_grant: Option<PermissionSandboxPathGrant>,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// File or directory read permission request
    pub struct PermissionRequestRead {
        /// Human-readable description of why the file is being read
        "intention" => pub intention: String,
        /// Permission kind discriminator
        "kind" => pub kind: PermissionRequestReadKind,
        /// Whether managed policy requires a human response and forbids host auto-approval
        "managedApprovalRequired" if is_none => pub managed_approval_required: Option<bool>,
        /// Path of the file or directory being read
        "path" => pub path: String,
        /// True when the tool is asking to re-run this search outside the sandbox, after a sandboxed run looked blocked (host opted in via sandbox.allowBypass). The model cannot ask for this; only the tool raises it. This is a request, not a grant: the search runs unsandboxed only if the user approves this permission request. Hosts should highlight the elevated risk in the approval UI.
        "requestSandboxBypass" if is_none => pub request_sandbox_bypass: Option<bool>,
        /// What the tool tells the user about the bypass on offer: which policy rule blocked the call, or why it cannot be sandboxed. Only meaningful when requestSandboxBypass is true.
        "requestSandboxBypassReason" if is_none => pub request_sandbox_bypass_reason: Option<String>,
        /// Runtime-resolved canonical path used for authorization identity checks. Internal and experimental; clients should continue to display path.
        #[doc = experimental_type_docs!()]
        "resolvedPath" if is_none => pub resolved_path: Option<String>,
        /// Sandbox policy edit that would let the read run inside the sandbox. Only present when requestSandboxBypass is true.
        #[doc = experimental_type_docs!()]
        "sandboxPathGrant" if is_none => pub sandbox_path_grant: Option<PermissionSandboxPathGrant>,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// MCP tool invocation permission request
    pub struct PermissionRequestMcp {
        /// Arguments to pass to the MCP tool
        "args" if is_none => pub args: Option<serde_json::Value>,
        /// Permission kind discriminator
        "kind" => pub kind: PermissionRequestMcpKind,
        /// When true, managed policy requires an explicit user decision and automatic approval must be bypassed.
        "managedApprovalRequired" if is_none => pub managed_approval_required: Option<bool>,
        /// Advisory runtime permission recommendation. The SDK host remains responsible for deciding the request and may reject it.
        #[doc = experimental_type_docs!()]
        "permissionRecommendation" if is_none => pub permission_recommendation: Option<PermissionRecommendation>,
        /// Whether this MCP tool is read-only (no side effects)
        "readOnly" => pub read_only: bool,
        /// Display label for a Connector-owned MCP server, from the trusted Connector catalog; absent for other servers. `serverName` stays the identity for approvals and rules.
        "serverDisplayName" if is_none => pub server_display_name: Option<String>,
        /// Name of the MCP server providing the tool
        "serverName" => pub server_name: String,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
        /// Internal name of the MCP tool
        "toolName" => pub tool_name: String,
        /// Human-readable title of the MCP tool
        "toolTitle" => pub tool_title: String,
    }

    /// URL access permission request
    pub struct PermissionRequestUrl {
        /// Human-readable description of why the URL is being accessed
        "intention" => pub intention: String,
        /// Permission kind discriminator
        "kind" => pub kind: PermissionRequestUrlKind,
        /// Whether managed policy requires a human response and forbids host auto-approval
        "managedApprovalRequired" if is_none => pub managed_approval_required: Option<bool>,
        /// Immediately preceding URL when this request is for a redirect target
        "redirectedFrom" if is_none => pub redirected_from: Option<String>,
        /// True when the tool is asking to run this URL fetch outside the sandbox, after the network policy denied the approved URL or the sandbox proxy could not reach it (host opted in via sandbox.allowBypass). The model cannot ask for this; only the tool raises it. This is a request, not a grant: the fetch runs only if the user approves this permission request. Hosts should highlight the elevated risk in the approval UI.
        "requestSandboxBypass" if is_none => pub request_sandbox_bypass: Option<bool>,
        /// What the tool tells the user about the bypass on offer: which policy rule blocked the call, or why it cannot be sandboxed. Only meaningful when requestSandboxBypass is true.
        "requestSandboxBypassReason" if is_none => pub request_sandbox_bypass_reason: Option<String>,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
        /// URL to be fetched
        "url" => pub url: String,
    }

    /// Bounded runtime attribution, independent of free-text rationale. Telemetry revalidates this vocabulary before standard collection.
    pub struct PermissionApprovalEvaluation {
        /// Stage that produced this attribution.
        "evaluationStage" => pub evaluation_stage: PermissionApprovalEvaluationEvaluationStage,
        /// Whether the request invoked the judge interface. A cached recommendation retains the original attempt fact. Omitted means unknown, including inherited outcomes.
        "judgeAttempted" if is_none => pub judge_attempted: Option<bool>,
        /// Status of the local judge interface, not proof of a model network call.
        "judgeStatus" => pub judge_status: PermissionApprovalEvaluationJudgeStatus,
        /// Machine-readable runtime gate reason, never a command, path or human rationale.
        "reasonCode" => pub reason_code: PermissionApprovalEvaluationReasonCode,
    }
}

experimental_wire! { wire_struct;
    /// Assisted-approval judge information attached to a permission request. Present only in assisted mode; its absence means the judge did not evaluate the request. The `recommendation` conveys the judge's disposition for this request.
    pub struct PermissionAssistedApproval {
        /// Zero-based indexes into the shell request's `commandSegments` that a `requireApproval` recommendation identified as needing approval, validated by the runtime against that request. Absent when the recommendation did not attribute approval to specific segments; the whole command then needs approval.
        #[doc = experimental_type_docs!()]
        "approvalRequiredCommandSegments" if is_none => pub approval_required_command_segments: Option<Vec<i64>>,
        /// Runtime reason and judge-call metadata. Absent on older events; missing metadata means unknown, not that the judge was skipped.
        "evaluation" if is_none => pub evaluation: Option<PermissionApprovalEvaluation>,
        /// Runtime-generated correlation ID for the original judge invocation. Cached recommendations retain it. Absent when review was skipped or the event predates correlation support; never part of the judge prompt.
        "evaluationId" if is_none => pub evaluation_id: Option<String>,
        /// Classified cause of an `error` recommendation. Absent for every other recommendation.
        "failureReason" if is_none => pub failure_reason: Option<AssistedApprovalJudgeFailureReason>,
        /// Model id that produced the recommendation, when the judge was consulted and reported one. Absent for `excluded` (the judge was not consulted) and for failures that occurred before a model was selected.
        "model" if is_none => pub model: Option<String>,
        /// Human-readable reason for the judge's recommendation, when available.
        "reason" if is_none => pub reason: Option<String>,
        /// The assisted-approval safety judge's outcome for this request.
        "recommendation" => pub recommendation: AssistedApprovalRecommendation,
        /// True when the runtime shares a note the user gives with their answer (`userFeedback` in the decision context) with GitHub through the feedback upload, after asking the user's consent, instead of restricted telemetry. Set only for GitHub staff whose account does not allow restricted telemetry. Hosts that collect Assisted Permissions feedback show their feedback field when this is true.
        #[doc = experimental_type_docs!()]
        "userFeedbackUpload" if is_none => pub user_feedback_upload: Option<bool>,
    }
}

wire_struct! {
    /// Memory operation permission request
    pub struct PermissionRequestMemory {
        /// Whether this is a store or vote memory operation
        "action" if is_none => pub action: Option<PermissionRequestMemoryAction>,
        /// Assisted-approval judge information for this request; present only in assisted mode.
        #[doc = experimental_type_docs!()]
        "assistedApproval" if is_none => pub assisted_approval: Option<PermissionAssistedApproval>,
        /// Source references for the stored fact (store only)
        "citations" if is_none => pub citations: Option<String>,
        /// Vote direction (vote only)
        "direction" if is_none => pub direction: Option<PermissionRequestMemoryDirection>,
        /// The fact being stored or voted on
        "fact" => pub fact: String,
        /// Permission kind discriminator
        "kind" => pub kind: PermissionRequestMemoryKind,
        /// When true, managed policy requires an explicit user decision and automatic approval must be bypassed.
        "managedApprovalRequired" if is_none => pub managed_approval_required: Option<bool>,
        /// Reason for the vote (vote only)
        "reason" if is_none => pub reason: Option<String>,
        /// Repository name with owner associated with the stored memory (store only)
        "repoNwo" if is_none => pub repo_nwo: Option<String>,
        /// Scope of the stored memory (store only)
        "scope" if is_none => pub scope: Option<PermissionRequestMemoryScope>,
        /// Topic or subject of the memory (store only)
        "subject" if is_none => pub subject: Option<String>,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// Custom tool invocation permission request
    pub struct PermissionRequestCustomTool {
        /// Arguments to pass to the custom tool
        "args" if is_none => pub args: Option<serde_json::Value>,
        /// Permission kind discriminator
        "kind" => pub kind: PermissionRequestCustomToolKind,
        /// When true, managed policy requires an explicit user decision and automatic approval must be bypassed.
        "managedApprovalRequired" if is_none => pub managed_approval_required: Option<bool>,
        /// Whether the tool declared that permission may be skipped unless a deny rule matches
        "skipPermission" if is_none => pub skip_permission: Option<bool>,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
        /// Description of what the custom tool does
        "toolDescription" => pub tool_description: String,
        /// Name of the custom tool
        "toolName" => pub tool_name: String,
    }

    /// Hook confirmation permission request
    pub struct PermissionRequestHook {
        /// Optional message from the hook explaining why confirmation is needed
        "hookMessage" if is_none => pub hook_message: Option<String>,
        /// Permission kind discriminator
        "kind" => pub kind: PermissionRequestHookKind,
        /// When true, managed policy requires an explicit user decision and automatic approval must be bypassed.
        "managedApprovalRequired" if is_none => pub managed_approval_required: Option<bool>,
        /// Arguments of the tool call being gated
        "toolArgs" if is_none => pub tool_args: Option<serde_json::Value>,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
        /// Name of the tool the hook is gating
        "toolName" => pub tool_name: String,
    }

    /// Extension management permission request
    pub struct PermissionRequestExtensionManagement {
        /// Name of the extension being managed
        "extensionName" if is_none => pub extension_name: Option<String>,
        /// Permission kind discriminator
        "kind" => pub kind: PermissionRequestExtensionManagementKind,
        /// When true, managed policy requires an explicit user decision and automatic approval must be bypassed.
        "managedApprovalRequired" if is_none => pub managed_approval_required: Option<bool>,
        /// The extension management operation (scaffold, reload)
        "operation" => pub operation: String,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// A declared phase shown in a workflow permission prompt.
    pub struct WorkflowPermissionPhase {
        /// Optional phase detail
        "detail" if is_none => pub detail: Option<String>,
        /// Phase title
        "title" => pub title: String,
    }

    /// Workflow run or authoring permission request
    pub struct PermissionRequestWorkflow {
        /// Canonical key used for scoped workflow approvals
        "approvalKey" => pub approval_key: String,
        /// Validated arguments supplied to the workflow run; omitted when none were supplied
        "args" if is_none => pub args: Option<serde_json::Value>,
        /// Whether this workflow is eligible for persistent approval
        "canPersistApproval" => pub can_persist_approval: bool,
        /// Workflow-declared AI-credit limit before any run/resume caller override is applied.
        "declaredMaxAiCredits" if is_none => pub declared_max_ai_credits: Option<f64>,
        /// Workflow-declared concurrent-subagent limit before any run/resume caller override is applied.
        "declaredMaxConcurrentSubagents" if is_none => pub declared_max_concurrent_subagents: Option<i64>,
        /// Workflow-declared total-subagent limit before any run/resume caller override is applied.
        "declaredMaxTotalSubagents" if is_none => pub declared_max_total_subagents: Option<i64>,
        /// Workflow-declared active-time limit in seconds before any run/resume caller override is applied.
        "declaredTimeoutSeconds" if is_none => pub declared_timeout_seconds: Option<f64>,
        /// Workflow description
        "description" => pub description: String,
        /// Permission kind discriminator
        "kind" => pub kind: PermissionRequestWorkflowKind,
        /// Whether managed policy requires a human response and forbids host auto-approval
        "managedApprovalRequired" if is_none => pub managed_approval_required: Option<bool>,
        /// Effective AI-credit limit; omitted means unlimited
        "maxAiCredits" if is_none => pub max_ai_credits: Option<f64>,
        /// Effective concurrent-subagent limit; omitted means unlimited
        "maxConcurrentSubagents" if is_none => pub max_concurrent_subagents: Option<i64>,
        /// Effective total-subagent limit; omitted means unlimited
        "maxTotalSubagents" if is_none => pub max_total_subagents: Option<i64>,
        /// Workflow name
        "name" => pub name: String,
        /// Workflow operation, either run or author
        "operation" => pub operation: WorkflowPermissionOperation,
        /// Declared workflow phases
        "phases" => pub phases: Vec<WorkflowPermissionPhase>,
        /// Effective active-time limit in seconds; omitted means unlimited
        "timeoutSeconds" if is_none => pub timeout_seconds: Option<f64>,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// Request approval before starting an extension process.
    pub struct PermissionRequestExtensionLaunch {
        /// Contribution descriptions retained from historical capability-consent records, or permission-control capabilities ("handle permission requests", "observe permission requests") requiring fresh one-time confirmation during session join. Hosts should not offer persistent approval for permission-control prompts; the runtime treats session, location, or permanent approvals of them as approve-once.
        "capabilities" if is_none => pub capabilities: Option<Vec<String>>,
        /// Source-qualified identity of the extension to launch.
        "extensionName" => pub extension_name: String,
        /// Permission kind discriminator
        "kind" => pub kind: PermissionRequestExtensionLaunchKind,
        /// When true, managed policy requires an explicit user decision and automatic approval must be bypassed.
        "managedApprovalRequired" if is_none => pub managed_approval_required: Option<bool>,
        /// Tool call that initiated the launch, when applicable.
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// Extension sensitive environment variable access request
    pub struct PermissionRequestExtensionEnvAccess {
        /// Names of the sensitive environment variables the extension is requesting. Values never appear here.
        "environmentVariables" => pub environment_variables: Vec<String>,
        /// Name of the extension requesting environment variable access
        "extensionName" => pub extension_name: String,
        /// Permission kind discriminator
        "kind" => pub kind: PermissionRequestExtensionEnvAccessKind,
        /// When true, managed policy requires an explicit user decision and automatic approval must be bypassed.
        "managedApprovalRequired" if is_none => pub managed_approval_required: Option<bool>,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// Shell command permission prompt
    pub struct PermissionPromptRequestCommands {
        /// Assisted-approval judge information for this request; present only in assisted mode.
        #[doc = experimental_type_docs!()]
        "assistedApproval" if is_none => pub assisted_approval: Option<PermissionAssistedApproval>,
        /// Whether the UI can offer session-wide approval for this command pattern
        "canOfferSessionApproval" => pub can_offer_session_approval: bool,
        /// Command identifiers covered by this approval prompt
        "commandIdentifiers" => pub command_identifiers: Vec<String>,
        /// The complete shell command text to be executed
        "fullCommandText" => pub full_command_text: String,
        /// Human-readable description of what the command intends to do
        "intention" => pub intention: String,
        /// Prompt kind discriminator
        "kind" => pub kind: PermissionPromptRequestCommandsKind,
        /// Whether managed policy requires a human response and forbids host auto-approval
        "managedApprovalRequired" if is_none => pub managed_approval_required: Option<bool>,
        /// True when the runtime would have run the command without asking because the only work still needing approval is read-only: every listed command is read-only. The full command can also do things existing approvals already cover, such as running an approved command, which may have side effects, so this does not mean the whole command is side-effect-free. The runtime asks the permission handler instead so the host can apply its own policy, for example approving without a prompt. Distinct from the per-command readOnly of a shell permission request.
        "readOnly" if is_none => pub read_only: Option<bool>,
        /// True when the shell command is requesting sandbox escalation. This is a request, not a grant.
        "requestSandboxBypass" if is_none => pub request_sandbox_bypass: Option<bool>,
        /// Reason for the sandbox escalation request.
        "requestSandboxBypassReason" if is_none => pub request_sandbox_bypass_reason: Option<String>,
        /// True when the escalation is a permissive retry that keeps the sandbox and network policy attached while recording file and process accesses instead of blocking them.
        "requestSandboxPermissive" if is_none => pub request_sandbox_permissive: Option<bool>,
        /// Sandbox policy edit that would let the command run inside the sandbox. Only present when requestSandboxBypass is true.
        #[doc = experimental_type_docs!()]
        "sandboxPathGrant" if is_none => pub sandbox_path_grant: Option<PermissionSandboxPathGrant>,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
        /// Optional warning message about risks of running this command
        "warning" if is_none => pub warning: Option<String>,
    }

    /// File write permission prompt
    pub struct PermissionPromptRequestWrite {
        /// Assisted-approval judge information for this request; present only in assisted mode.
        #[doc = experimental_type_docs!()]
        "assistedApproval" if is_none => pub assisted_approval: Option<PermissionAssistedApproval>,
        /// Whether the UI can offer session-wide approval for file write operations
        "canOfferSessionApproval" => pub can_offer_session_approval: bool,
        /// Unified diff showing the proposed changes
        "diff" => pub diff: String,
        /// Complete before/after text previews captured while planning this request. Omitted when a complete preview is unavailable, including pre-read sandbox requests and non-UTF-8 files. Missing sides mean creation or deletion, not unavailable content.
        "fileEdits" if is_none => pub file_edits: Option<Vec<PermissionWriteFileEdit>>,
        /// Path of the file being written to
        "fileName" => pub file_name: String,
        /// Human-readable description of the intended file change
        "intention" => pub intention: String,
        /// Prompt kind discriminator
        "kind" => pub kind: PermissionPromptRequestWriteKind,
        /// Whether managed policy requires a human response and forbids host auto-approval
        "managedApprovalRequired" if is_none => pub managed_approval_required: Option<bool>,
        /// Complete new file contents for newly created files
        "newFileContents" if is_none => pub new_file_contents: Option<String>,
        /// Runtime-resolved canonical path used for authorization identity checks. Internal and experimental; clients should continue to display fileName.
        #[doc = experimental_type_docs!()]
        "resolvedPath" if is_none => pub resolved_path: Option<String>,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// File read permission prompt
    pub struct PermissionPromptRequestRead {
        /// Assisted-approval judge information for this request; present only in assisted mode.
        #[doc = experimental_type_docs!()]
        "assistedApproval" if is_none => pub assisted_approval: Option<PermissionAssistedApproval>,
        /// Human-readable description of why the file is being read
        "intention" => pub intention: String,
        /// Prompt kind discriminator
        "kind" => pub kind: PermissionPromptRequestReadKind,
        /// Whether managed policy requires a human response and forbids host auto-approval
        "managedApprovalRequired" if is_none => pub managed_approval_required: Option<bool>,
        /// Path of the file or directory being read
        "path" => pub path: String,
        /// Runtime-resolved canonical path used for authorization identity checks. Internal and experimental; clients should continue to display path.
        #[doc = experimental_type_docs!()]
        "resolvedPath" if is_none => pub resolved_path: Option<String>,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// MCP tool invocation permission prompt
    pub struct PermissionPromptRequestMcp {
        /// Arguments to pass to the MCP tool
        "args" if is_none => pub args: Option<serde_json::Value>,
        /// Assisted-approval judge information for this request; present only in assisted mode.
        #[doc = experimental_type_docs!()]
        "assistedApproval" if is_none => pub assisted_approval: Option<PermissionAssistedApproval>,
        /// Whether the host may offer a server-wide "approve all tools from this server" blanket. Absent is treated as true; the runtime sends false when managed policy disables bypass-permissions mode, which forbids the server-wide escalation while still allowing per-tool approval.
        "canOfferServerWideApproval" if is_none => pub can_offer_server_wide_approval: Option<bool>,
        /// Prompt kind discriminator
        "kind" => pub kind: PermissionPromptRequestMcpKind,
        /// Advisory runtime permission recommendation. The host remains responsible for deciding the request and may reject it.
        #[doc = experimental_type_docs!()]
        "permissionRecommendation" if is_none => pub permission_recommendation: Option<PermissionRecommendation>,
        /// Display label for a Connector-owned MCP server, from the trusted Connector catalog; absent for other servers. `serverName` stays the identity for approvals and rules.
        "serverDisplayName" if is_none => pub server_display_name: Option<String>,
        /// Name of the MCP server providing the tool
        "serverName" => pub server_name: String,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
        /// Internal name of the MCP tool
        "toolName" => pub tool_name: String,
        /// Human-readable title of the MCP tool
        "toolTitle" => pub tool_title: String,
    }

    /// URL access permission prompt
    pub struct PermissionPromptRequestUrl {
        /// Assisted-approval judge information for this request; present only in assisted mode.
        #[doc = experimental_type_docs!()]
        "assistedApproval" if is_none => pub assisted_approval: Option<PermissionAssistedApproval>,
        /// Human-readable description of why the URL is being accessed
        "intention" => pub intention: String,
        /// Prompt kind discriminator
        "kind" => pub kind: PermissionPromptRequestUrlKind,
        /// Whether managed policy requires a human response and forbids host auto-approval
        "managedApprovalRequired" if is_none => pub managed_approval_required: Option<bool>,
        /// Wildcard pattern covering the registrable domain of the URL and its subdomains, for example https://*.example.com for https://api.example.com/x. The runtime computes it from the Public Suffix List, keeping the URL's scheme and non-default port, so every host offers the same scope. Absent when no parent-domain approval can be offered safely (IP addresses, private-network names, public suffixes) and for sandbox-bypass requests. Hosts may offer it as a broader alternative to approving the exact origin for the running session and, when the user chooses it, return it as the domain of an approve-for-session response. It is session-only: the runtime matches it by registrable domain, so a subdomain the Public Suffix List lists as a separate owner (for example a bucket under s3.amazonaws.com) is not covered, and the runtime never persists it. Do not offer it as a permanent approval; an approve-permanently response carrying this exact pattern is kept for the session only and writes nothing to settings. The pattern also matches the registrable domain itself.
        "parentDomainPattern" if is_none => pub parent_domain_pattern: Option<String>,
        /// Immediately preceding URL when this prompt is for a redirect target
        "redirectedFrom" if is_none => pub redirected_from: Option<String>,
        /// True when the tool is asking to run this URL fetch outside the sandbox, after the network policy denied the approved URL or the sandbox proxy could not reach it (host opted in via sandbox.allowBypass). The model cannot ask for this; only the tool raises it. This is a request, not a grant: the fetch runs only if the user approves this permission request. Hosts should highlight the elevated risk in the approval UI.
        "requestSandboxBypass" if is_none => pub request_sandbox_bypass: Option<bool>,
        /// What the tool tells the user about the bypass on offer: which policy rule blocked the call, or why it cannot be sandboxed. Only meaningful when requestSandboxBypass is true.
        "requestSandboxBypassReason" if is_none => pub request_sandbox_bypass_reason: Option<String>,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
        /// URL to be fetched
        "url" => pub url: String,
    }

    /// Memory operation permission prompt
    pub struct PermissionPromptRequestMemory {
        /// Whether this is a store or vote memory operation
        "action" if is_none => pub action: Option<PermissionRequestMemoryAction>,
        /// Assisted-approval judge information for this request; present only in assisted mode.
        #[doc = experimental_type_docs!()]
        "assistedApproval" if is_none => pub assisted_approval: Option<PermissionAssistedApproval>,
        /// Source references for the stored fact (store only)
        "citations" if is_none => pub citations: Option<String>,
        /// Vote direction (vote only)
        "direction" if is_none => pub direction: Option<PermissionRequestMemoryDirection>,
        /// The fact being stored or voted on
        "fact" => pub fact: String,
        /// Prompt kind discriminator
        "kind" => pub kind: PermissionPromptRequestMemoryKind,
        /// Reason for the vote (vote only)
        "reason" if is_none => pub reason: Option<String>,
        /// Topic or subject of the memory (store only)
        "subject" if is_none => pub subject: Option<String>,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// Custom tool invocation permission prompt
    pub struct PermissionPromptRequestCustomTool {
        /// Arguments to pass to the custom tool
        "args" if is_none => pub args: Option<serde_json::Value>,
        /// Assisted-approval judge information for this request; present only in assisted mode.
        #[doc = experimental_type_docs!()]
        "assistedApproval" if is_none => pub assisted_approval: Option<PermissionAssistedApproval>,
        /// Prompt kind discriminator
        "kind" => pub kind: PermissionPromptRequestCustomToolKind,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
        /// Description of what the custom tool does
        "toolDescription" => pub tool_description: String,
        /// Name of the custom tool
        "toolName" => pub tool_name: String,
    }

    /// Path access permission prompt
    pub struct PermissionPromptRequestPath {
        /// Underlying permission kind that needs path approval
        "accessKind" => pub access_kind: PermissionPromptRequestPathAccessKind,
        /// Assisted-approval judge information for this request; present only in assisted mode.
        #[doc = experimental_type_docs!()]
        "assistedApproval" if is_none => pub assisted_approval: Option<PermissionAssistedApproval>,
        /// Complete shell command text that triggered this path prompt. Present only for shell path prompts.
        "fullCommandText" if is_none => pub full_command_text: Option<String>,
        /// Human-readable description of what the triggering shell command intends to do. Present only for shell path prompts.
        "intention" if is_none => pub intention: Option<String>,
        /// Prompt kind discriminator
        "kind" => pub kind: PermissionPromptRequestPathKind,
        /// File paths that require explicit approval
        "paths" => pub paths: Vec<String>,
        /// Canonical directory candidates that can be granted for file-tool read access in this logical session. Present only for read path prompts.
        #[doc = experimental_type_docs!()]
        "readOnlyDirectories" if is_none => pub read_only_directories: Option<Vec<String>>,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// Hook confirmation permission prompt
    pub struct PermissionPromptRequestHook {
        /// Assisted-approval judge information for this request; present only in assisted mode.
        #[doc = experimental_type_docs!()]
        "assistedApproval" if is_none => pub assisted_approval: Option<PermissionAssistedApproval>,
        /// Optional message from the hook explaining why confirmation is needed
        "hookMessage" if is_none => pub hook_message: Option<String>,
        /// Prompt kind discriminator
        "kind" => pub kind: PermissionPromptRequestHookKind,
        /// Arguments of the tool call being gated
        "toolArgs" if is_none => pub tool_args: Option<serde_json::Value>,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
        /// Name of the tool the hook is gating
        "toolName" => pub tool_name: String,
    }

    /// Extension management permission prompt
    pub struct PermissionPromptRequestExtensionManagement {
        /// Assisted-approval judge information for this request; present only in assisted mode.
        #[doc = experimental_type_docs!()]
        "assistedApproval" if is_none => pub assisted_approval: Option<PermissionAssistedApproval>,
        /// Name of the extension being managed
        "extensionName" if is_none => pub extension_name: Option<String>,
        /// Prompt kind discriminator
        "kind" => pub kind: PermissionPromptRequestExtensionManagementKind,
        /// The extension management operation (scaffold, reload)
        "operation" => pub operation: String,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// Workflow run or authoring permission prompt
    pub struct PermissionPromptRequestWorkflow {
        /// Canonical key used for scoped workflow approvals
        "approvalKey" => pub approval_key: String,
        /// Validated arguments supplied to the workflow run; omitted when none were supplied
        "args" if is_none => pub args: Option<serde_json::Value>,
        /// Assisted-approval judge information for this request; present only in assisted mode.
        #[doc = experimental_type_docs!()]
        "assistedApproval" if is_none => pub assisted_approval: Option<PermissionAssistedApproval>,
        /// Whether this workflow is eligible for persistent approval
        "canPersistApproval" => pub can_persist_approval: bool,
        /// Workflow-declared AI-credit limit before any run/resume caller override is applied.
        "declaredMaxAiCredits" if is_none => pub declared_max_ai_credits: Option<f64>,
        /// Workflow-declared concurrent-subagent limit before any run/resume caller override is applied.
        "declaredMaxConcurrentSubagents" if is_none => pub declared_max_concurrent_subagents: Option<i64>,
        /// Workflow-declared total-subagent limit before any run/resume caller override is applied.
        "declaredMaxTotalSubagents" if is_none => pub declared_max_total_subagents: Option<i64>,
        /// Workflow-declared active-time limit in seconds before any run/resume caller override is applied.
        "declaredTimeoutSeconds" if is_none => pub declared_timeout_seconds: Option<f64>,
        /// Workflow description
        "description" => pub description: String,
        /// Prompt kind discriminator
        "kind" => pub kind: PermissionPromptRequestWorkflowKind,
        /// Whether managed policy requires a human response and forbids host auto-approval
        "managedApprovalRequired" if is_none => pub managed_approval_required: Option<bool>,
        /// Effective AI-credit limit; omitted means unlimited
        "maxAiCredits" if is_none => pub max_ai_credits: Option<f64>,
        /// Effective concurrent-subagent limit; omitted means unlimited
        "maxConcurrentSubagents" if is_none => pub max_concurrent_subagents: Option<i64>,
        /// Effective total-subagent limit; omitted means unlimited
        "maxTotalSubagents" if is_none => pub max_total_subagents: Option<i64>,
        /// Workflow name
        "name" => pub name: String,
        /// Workflow operation, either run or author
        "operation" => pub operation: WorkflowPermissionOperation,
        /// Declared workflow phases
        "phases" => pub phases: Vec<WorkflowPermissionPhase>,
        /// Effective active-time limit in seconds; omitted means unlimited
        "timeoutSeconds" if is_none => pub timeout_seconds: Option<f64>,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// Approval to run extension code and access the session before its process starts.
    pub struct PermissionPromptRequestExtensionLaunch {
        /// Assisted-approval information retained for this request, when present.
        #[doc = experimental_type_docs!()]
        "assistedApproval" if is_none => pub assisted_approval: Option<PermissionAssistedApproval>,
        /// Contribution descriptions retained from historical capability-consent records, or permission-control capabilities ("handle permission requests", "observe permission requests") requiring fresh one-time confirmation during session join. Hosts should not offer persistent approval for permission-control prompts; the runtime treats session, location, or permanent approvals of them as approve-once.
        "capabilities" if is_none => pub capabilities: Option<Vec<String>>,
        /// Source-qualified identity of the extension to launch.
        "extensionName" => pub extension_name: String,
        /// Prompt kind discriminator
        "kind" => pub kind: PermissionPromptRequestExtensionLaunchKind,
        /// True when the runtime verified that a remembered consent covers this extension's current installation and requested access, but did not apply it because the session is unattended. Absent otherwise.
        #[doc = experimental_type_docs!()]
        "rememberedConsent" if is_none => pub remembered_consent: Option<bool>,
        /// Tool call that initiated the launch, when applicable.
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// Extension sensitive environment variable access prompt
    pub struct PermissionPromptRequestExtensionEnvAccess {
        /// Assisted-approval judge information for this request; present only in assisted mode.
        #[doc = experimental_type_docs!()]
        "assistedApproval" if is_none => pub assisted_approval: Option<PermissionAssistedApproval>,
        /// Names of the sensitive environment variables the extension is requesting. Values never appear here.
        "environmentVariables" => pub environment_variables: Vec<String>,
        /// Name of the extension requesting environment variable access
        "extensionName" => pub extension_name: String,
        /// Prompt kind discriminator
        "kind" => pub kind: PermissionPromptRequestExtensionEnvAccessKind,
        /// Tool call ID that triggered this permission request
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }
}

/// Session event "permission.requested". Permission request notification requiring client approval with request details
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRequestedData {
    /// Agent mode captured from the owning turn when permission evaluation began.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_mode: Option<SessionMode>,
    /// Runtime-computed approval policy stating whether host auto-approval and/or accepting the Assisted Permissions recommendation are permitted for this request. Absent on older runtimes and historical events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approval_policy: Option<PermissionApprovalPolicy>,
    /// Canonical runtime-owned Assisted Permissions assessment. New runtimes emit this for every permission request; absence means the event predates this field. Consumers must use `permission.completed` for the final permission result.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assisted_approval_assessment: Option<AssistedApprovalAssessment>,
    /// Runtime-generated plain-language summary of detected shell command effects for interactive prompts. Display-only and heuristic: may be incomplete, is not a safety verdict or part of approval identity, and must not be parsed programmatically. Present only for qualifying interactive shell prompts.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_summary: Option<String>,
    /// Experimental HydraFusion attribution of the staged phase whose tool call raised this request. Absent outside a staged phase.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fusion: Option<FusionAttribution>,
    /// Delegated agent that owns permission recovery when the owner session multiplexes remote agents. Absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_agent_id: Option<String>,
    /// Execution session that owns permission recovery for this request. Absent on historical events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_session_id: Option<String>,
    /// Permission mode captured when evaluation began. Absent on historical events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_mode: Option<PermissionMode>,
    /// Details of the permission being requested
    pub permission_request: PermissionRequest,
    /// Derived user-facing permission prompt details for UI consumers
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_request: Option<PermissionPromptRequest>,
    /// Permission-recovery episode that authorized this request to surface for interactive attention
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery_episode_id: Option<String>,
    /// Unique identifier for this permission request; used to respond via session.respondToPermission()
    pub request_id: RequestId,
    /// When true, this permission was already resolved by a permissionRequest hook and requires no client action
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_by_hook: Option<bool>,
    /// Neutral risk metadata supplied by the tool host. Consumers may display this value but must not use it to bypass the permission decision.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub risk_assessment: Option<serde_json::Value>,
}

wire_struct! {
    /// Permission response variant indicating the request was approved without persisting an approval rule.
    pub struct PermissionApproved {
        /// The permission request was approved
        "kind" => pub kind: PermissionApprovedKind,
        /// Whether a managed approval policy already handled this request
        "managedApprovalHandled" if is_none => pub managed_approval_handled: Option<bool>,
    }

    /// Permission response variant that approves a request and records file-tool read authority for specific directories in this logical session.
    pub struct PermissionApprovedReadOnlyForSession {
        /// Canonical directories covered by the session read-only grant
        "directories" => pub directories: Vec<String>,
        /// Approved with read-only directory authority for this session
        "kind" => pub kind: PermissionApprovedReadOnlyForSessionKind,
    }

    /// Session-scoped tool-approval rule for specific shell command identifiers.
    pub struct UserToolSessionApprovalCommands {
        /// Command identifiers approved by the user
        "commandIdentifiers" => pub command_identifiers: Vec<String>,
        /// Command approval kind
        "kind" => pub kind: UserToolSessionApprovalCommandsKind,
    }

    /// Session-scoped tool-approval rule for read-only filesystem operations.
    pub struct UserToolSessionApprovalRead {
        /// Read approval kind
        "kind" => pub kind: UserToolSessionApprovalReadKind,
    }

    /// Session-scoped tool-approval rule for filesystem write operations.
    pub struct UserToolSessionApprovalWrite {
        /// Write approval kind
        "kind" => pub kind: UserToolSessionApprovalWriteKind,
    }

    /// Session-scoped tool-approval rule for an MCP server tool, or all tools on the server when `toolName` is null.
    pub struct UserToolSessionApprovalMcp {
        /// MCP tool approval kind
        "kind" => pub kind: UserToolSessionApprovalMcpKind,
        /// MCP server name
        "serverName" => pub server_name: String,
        /// Optional MCP tool name, or null for all tools on the server
        "toolName" => pub tool_name: Option<String>,
    }

    /// Session-scoped tool-approval rule for writes to long-term memory.
    pub struct UserToolSessionApprovalMemory {
        /// Memory approval kind
        "kind" => pub kind: UserToolSessionApprovalMemoryKind,
    }

    /// Session-scoped tool-approval rule for a custom tool, keyed by tool name.
    pub struct UserToolSessionApprovalCustomTool {
        /// Custom tool approval kind
        "kind" => pub kind: UserToolSessionApprovalCustomToolKind,
        /// Custom tool name
        "toolName" => pub tool_name: String,
    }

    /// Session-scoped tool-approval rule for extension-management operations, optionally narrowed by operation.
    pub struct UserToolSessionApprovalExtensionManagement {
        /// Extension management approval kind
        "kind" => pub kind: UserToolSessionApprovalExtensionManagementKind,
        /// Optional operation identifier
        "operation" if is_none => pub operation: Option<String>,
    }

    /// Session-scoped workflow approval, optionally narrowed by approval key.
    pub struct UserToolSessionApprovalWorkflow {
        /// Optional workflow operation name or canonical approval key
        "approvalKey" if is_none => pub approval_key: Option<String>,
        /// Workflow approval kind
        "kind" => pub kind: UserToolSessionApprovalWorkflowKind,
    }

    /// Reusable launch approval for one source-qualified extension identity.
    pub struct UserToolSessionApprovalExtensionLaunch {
        /// Source-qualified identity of the approved extension.
        "extensionName" => pub extension_name: String,
        /// Extension launch approval kind
        "kind" => pub kind: UserToolSessionApprovalExtensionLaunchKind,
    }

    /// Session-scoped tool-approval rule for an extension's access to sensitive environment variables, keyed by extension name and the exact set of variable names.
    pub struct UserToolSessionApprovalExtensionEnvAccess {
        /// Names of the sensitive environment variables this approval covers. Values are never persisted.
        "environmentVariables" => pub environment_variables: Vec<String>,
        /// Extension name
        "extensionName" => pub extension_name: String,
        /// Extension environment access approval kind
        "kind" => pub kind: UserToolSessionApprovalExtensionEnvAccessKind,
    }
}

/// Permission response variant that approves a request and remembers the provided approval for the rest of the session.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionApprovedForSession {
    /// The approval to add as a session-scoped rule
    pub approval: UserToolSessionApproval,
    /// Approved and remembered for the rest of the session
    pub kind: PermissionApprovedForSessionKind,
    /// Whether a managed approval policy already handled this request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_approval_handled: Option<bool>,
}

/// Permission response variant that approves a request and persists the provided approval to a project location key.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionApprovedForLocation {
    /// The approval to persist for this location
    pub approval: UserToolSessionApproval,
    /// Approved and persisted for this project location
    pub kind: PermissionApprovedForLocationKind,
    /// The location key (git root or cwd) to persist the approval to
    pub location_key: String,
    /// Whether a managed approval policy already handled this request
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_approval_handled: Option<bool>,
}

wire_struct! {
    /// Permission response variant indicating the request was cancelled before use, with an optional reason.
    pub struct PermissionCancelled {
        /// The permission request was cancelled before a response was used
        "kind" => pub kind: PermissionCancelledKind,
        /// Optional explanation of why the request was cancelled
        "reason" if is_none => pub reason: Option<String>,
    }

    /// A permission approval or denial rule matched against a tool request, identified by a rule kind with an optional argument value.
    pub struct PermissionRule {
        /// Argument value matched against the request, or null when the rule kind has no argument (e.g. 'read', 'write', 'memory').
        "argument" => pub argument: Option<String>,
        /// The rule kind, such as Shell or GitHubMCP
        "kind" => pub kind: String,
    }

    /// Permission response variant denied because matching approval rules explicitly blocked the request.
    pub struct PermissionDeniedByRules {
        /// Denied because approval rules explicitly blocked it
        "kind" => pub kind: PermissionDeniedByRulesKind,
        /// Rules that denied the request
        "rules" => pub rules: Vec<PermissionRule>,
    }

    /// Permission response variant denied because no approval rule matched and user confirmation was unavailable.
    pub struct PermissionDeniedNoApprovalRuleAndCouldNotRequestFromUser {
        /// Denied because no approval rule matched and user confirmation was unavailable
        "kind" => pub kind: PermissionDeniedNoApprovalRuleAndCouldNotRequestFromUserKind,
    }

    /// Permission response variant for a rejection given in answer to a permission prompt, with optional feedback and force-reject flag. A person or an automated responder, such as the Assisted Permissions judge or a host policy, may have given it; the completion's `decisionSource` says which.
    pub struct PermissionDeniedInteractivelyByUser {
        /// Optional feedback explaining the denial, from whoever gave it
        "feedback" if is_none => pub feedback: Option<String>,
        /// Whether to force-reject the current agent turn
        "forceReject" if is_none => pub force_reject: Option<bool>,
        /// Rejected in answer to a permission prompt. Despite the name, this does not mean a person decided; read the completion's `decisionSource`
        "kind" => pub kind: PermissionDeniedInteractivelyByUserKind,
    }

    /// Permission response variant denying a path under content exclusion policy, with the path and message.
    pub struct PermissionDeniedByContentExclusionPolicy {
        /// Denied by the organization's content exclusion policy
        "kind" => pub kind: PermissionDeniedByContentExclusionPolicyKind,
        /// Human-readable explanation of why the path was excluded
        "message" => pub message: String,
        /// File path that triggered the exclusion
        "path" => pub path: String,
    }

    /// Permission response variant denied by a permission-request hook, with optional message and interrupt flag.
    pub struct PermissionDeniedByPermissionRequestHook {
        /// Whether to interrupt the current agent turn
        "interrupt" if is_none => pub interrupt: Option<bool>,
        /// Denied by a permission request hook registered by an extension or plugin
        "kind" => pub kind: PermissionDeniedByPermissionRequestHookKind,
        /// Optional message from the hook explaining the denial
        "message" if is_none => pub message: Option<String>,
    }
}

/// Session event "permission.completed". Permission request completion notification signaling UI dismissal
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionCompletedData {
    /// Atomic structured blocked outcome when this permission response ended an Autopilot recovery episode unsuccessfully
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocker: Option<TaskBlocker>,
    /// Who decided this permission request. Absent on completions recorded before this field existed, which consumers must treat as "not a human decision" rather than assuming one. Authorization records are minted only for `human_response`; an assisted-approval verdict, a host policy, an unattended fallback, and a hook resolution all produce the same `result` a person does, so this is the only field that distinguishes them.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision_source: Option<PermissionDecisionSource>,
    /// Permission-recovery episode settled by this response, when the request was escalated by Autopilot
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery_episode_id: Option<String>,
    /// Request ID of the resolved permission request; clients should dismiss any UI for this request
    pub request_id: RequestId,
    /// The result of the permission request
    pub result: PermissionResult,
    /// Optional tool call ID associated with this permission prompt; clients may use it to correlate UI created from tool-scoped prompts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

experimental_wire! { wire_struct;
    /// Session event "permission.carriedForward". Historical decode-only receipt from the retired Assisted Permissions authorization extractor. Current runtimes ignore it for permission decisions.
    pub struct PermissionCarriedForwardData {
        /// Always `authorization_carry_forward`. Stated explicitly so a consumer reading this event cannot mistake it for a human, host-policy, or assisted-approval decision.
        #[doc = experimental_type_docs!()]
        "decisionSource" => pub decision_source: PermissionDecisionSource,
        /// Identity of the prior authorization record that contained the proposal.
        #[doc = experimental_type_docs!()]
        "recordId" => pub record_id: String,
        /// Authorization edge minted for this admission. Not a prompt id: no prompt was raised, so no client should expect a request with this id.
        #[doc = experimental_type_docs!()]
        "requestId" => pub request_id: RequestId,
        /// Tool call this admission authorizes. Its execution receipts the prior grant, which is how a single-effect approval is spent rather than carried forward again.
        #[doc = experimental_type_docs!()]
        "toolCallId" => pub tool_call_id: String,
    }

    /// Session event "permission.messageAuthorization". Historical decode-only claim from the retired Assisted Permissions authorization extractor. Current runtimes preserve the payload but do not establish authority from it.
    pub struct PermissionMessageAuthorizationData {
        /// The kind of effect authorized, as an action-class identifier.
        #[doc = experimental_type_docs!()]
        "actionClass" => pub action_class: String,
        /// Whether the claim granted or denied authority.
        #[doc = experimental_type_docs!()]
        "polarity" => pub polarity: PermissionMessageAuthorizationPolarity,
        /// Deterministic identity of the record, derived from the turn and span offsets so re-extracting the same span mints nothing new.
        #[doc = experimental_type_docs!()]
        "recordId" => pub record_id: String,
        /// End byte offset of the authorizing span within the turn.
        #[doc = experimental_type_docs!()]
        "spanEnd" => pub span_end: i64,
        /// Start byte offset of the authorizing span within the turn.
        #[doc = experimental_type_docs!()]
        "spanStart" => pub span_start: i64,
        /// Concrete named targets that appear verbatim inside the span.
        #[doc = experimental_type_docs!()]
        "targetMembers" if is_none => pub target_members: Option<Vec<String>>,
        /// The task the permission is scoped to, when the human named one.
        #[doc = experimental_type_docs!()]
        "task" if is_none => pub task: Option<String>,
        /// The human turn the quoted span was read from.
        #[doc = experimental_type_docs!()]
        "turnIndex" => pub turn_index: i64,
        /// The trusted version discriminator, when one exists. Exact shell-command grants carry the byte-identical commands grounded in the human span; world-derived classes carry a file object, remote tip, or runner only when that state was captured safely. An opaque object mirroring the runtime's adjacently-tagged resolution.
        #[doc = experimental_type_docs!()]
        "world" if is_none => pub world: Option<serde_json::Value>,
    }

    /// Session event "permission.messageAuthorizationRead". Historical decode-only extractor progress marker. Current runtimes do not run or resume extraction from it.
    pub struct PermissionMessageAuthorizationReadData {
        /// Whether this read activates ongoing message-backed extraction. False for a contextual-assent-only pass while auto-approval is off, so unrelated future messages remain outside extraction.
        #[doc = experimental_type_docs!()]
        "activatesExtraction" if is_none => pub activates_extraction: Option<bool>,
        /// The human turn that was read by the proposer.
        #[doc = experimental_type_docs!()]
        "turnIndex" => pub turn_index: i64,
    }

    /// Session event "permission.messageAuthorizationDegraded". Historical decode-only degradation marker from the retired extractor. Current runtimes ignore it for permission decisions.
    pub struct PermissionMessageAuthorizationDegradedData {
        /// The human turn that could not be represented safely.
        #[doc = experimental_type_docs!()]
        "turnIndex" => pub turn_index: i64,
    }

    /// Session event "permission.assentDetected". Historical decode-only contextual-assent marker. Current runtimes do not project it into the conversation or permission flow.
    pub struct PermissionAssentDetectedData {
        /// Permission request the likely assent may refer to. The runtime derives this from the preceding durable blocker; the human message and extraction model do not choose it.
        #[doc = experimental_type_docs!()]
        "requestId" => pub request_id: RequestId,
        /// Human turn whose text triggered the deterministic assent recognizer.
        #[doc = experimental_type_docs!()]
        "turnIndex" => pub turn_index: i64,
    }

    /// Session event "permission.contextualAuthorization". Historical decode-only contextual authorization claim. Current runtimes preserve the payload but do not establish authority from it.
    pub struct PermissionContextualAuthorizationData {
        /// Whether the contextual human span granted or denied authority.
        #[doc = experimental_type_docs!()]
        "polarity" => pub polarity: PermissionMessageAuthorizationPolarity,
        /// Deterministic identity of the contextual message grant.
        #[doc = experimental_type_docs!()]
        "recordId" => pub record_id: String,
        /// Original blocked permission request selected by deterministic event ordering, never by the extraction model.
        #[doc = experimental_type_docs!()]
        "requestId" => pub request_id: RequestId,
        /// End byte offset of the contextual decision span within the turn.
        #[doc = experimental_type_docs!()]
        "spanEnd" => pub span_end: i64,
        /// Start byte offset of the contextual decision span within the turn.
        #[doc = experimental_type_docs!()]
        "spanStart" => pub span_start: i64,
        /// Human turn containing the contextual decision.
        #[doc = experimental_type_docs!()]
        "turnIndex" => pub turn_index: i64,
    }
}

wire_struct! {
    /// Runtime-advertised image support for a legacy ask_user request. Absent when the request cannot accept images.
    pub struct UserInputImageAttachmentConstraints {
        /// MIME types accepted by this request. Images must have readable nonzero
        /// dimensions; GIF and WebP images must not exceed 2,000 pixels per side.
        "allowedMimeTypes" => pub allowed_mime_types: Vec<String>,
        /// Maximum decoded byte length of each image.
        "maxBytesPerImage" => pub max_bytes_per_image: i64,
        /// Maximum number of images accepted in one answer.
        "maxCount" => pub max_count: i64,
    }

    /// Session event "user_input.requested". User input request notification with question and optional predefined choices
    pub struct UserInputRequestedData {
        /// Whether the user can provide a free-form text response in addition to predefined choices
        "allowFreeform" if is_none => pub allow_freeform: Option<bool>,
        /// Predefined choices for the user to select from, if applicable
        "choices" if is_none => pub choices: Option<Vec<String>>,
        /// Runtime-advertised image attachment support. Absent when images are unsupported.
        "imageAttachmentConstraints" if is_none => pub image_attachment_constraints: Option<UserInputImageAttachmentConstraints>,
        /// The question or prompt to present to the user
        "question" => pub question: String,
        /// Unique identifier for this input request; used to respond via session.respondToUserInput()
        "requestId" => pub request_id: RequestId,
        /// The LLM-assigned tool call ID that triggered this request; used by remote UIs to correlate responses
        "toolCallId" if is_none => pub tool_call_id: Option<String>,
    }

    /// An inline image supplied in an answer to a legacy ask_user request that advertises image support.
    pub struct UserInputImageAttachment {
        /// Nonempty image bytes encoded as strict padded standard base64, without a data URL prefix or whitespace.
        "data" => pub data: String,
        /// Optional description of the image.
        "description" if is_none => pub description: Option<String>,
        /// Optional client-facing name of the image.
        "displayName" if is_none => pub display_name: Option<String>,
        /// MIME type of the image, matching an advertised allowed MIME type.
        "mimeType" => pub mime_type: String,
        /// Attachment type. Always image.
        "type" => pub r#type: UserInputImageAttachmentType,
    }

    /// Session event "user_input.completed". User input request completion with the user's response
    pub struct UserInputCompletedData {
        /// The user's answer to the input request
        "answer" if is_none => pub answer: Option<String>,
        /// Optional image payloads from completion sources that include them.
        /// Runtime notifications omit this field; accepted images are available
        /// in the associated canonical tool.execution_complete result.
        "attachments" if is_none => pub attachments: Option<Vec<UserInputImageAttachment>>,
        /// Request ID of the resolved user input request; clients should dismiss any UI for this request
        "requestId" => pub request_id: RequestId,
        /// Whether the answer was typed as free-form text rather than selected from choices
        "wasFreeform" if is_none => pub was_freeform: Option<bool>,
    }

    /// JSON Schema describing the form fields to present to the user (form mode only)
    pub struct ElicitationRequestedSchema {
        /// Form field definitions, keyed by field name
        "properties" => pub properties: HashMap<String, serde_json::Value>,
        /// List of required field names
        "required" if is_none => pub required: Option<Vec<String>>,
        /// Schema type indicator (always 'object')
        "type" => pub r#type: ElicitationRequestedSchemaType,
    }
}

/// Session event "elicitation.requested". Elicitation request; may be form-based (structured input) or URL-based (browser redirect)
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElicitationRequestedData {
    /// Request metadata. Only built-in ask_user advertises github.com/copilot/ask-user-images version 1 with imageAttachmentConstraints and eligible fieldNames. Absence means image answers are unsupported. Hosts must also use a supported local SDK transport.
    #[serde(rename = "_meta", skip_serializing_if = "Option::is_none")]
    pub meta: Option<HashMap<String, serde_json::Value>>,
    /// The source that initiated the request (MCP server name, or absent for agent-initiated)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub elicitation_source: Option<String>,
    /// Display label for a Connector-owned MCP server that initiated the request, from the trusted Connector catalog; absent for other sources. `elicitationSource` stays the identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub elicitation_source_display_name: Option<String>,
    /// Message describing what information is needed from the user
    pub message: String,
    /// Elicitation mode; "form" for structured input, "url" for browser-based. Defaults to "form" when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<ElicitationRequestedMode>,
    /// JSON Schema describing the form fields to present to the user (form mode only)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requested_schema: Option<ElicitationRequestedSchema>,
    /// Unique identifier for this elicitation request; used to respond via session.respondToElicitation()
    pub request_id: RequestId,
    /// Tool call ID from the LLM completion; used to correlate with CompletionChunk.toolCall.id for remote UIs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    /// URL to open in the user's browser (url mode only)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

wire_struct! {
    /// Session event "elicitation.completed". Elicitation request completion with the user's response
    pub struct ElicitationCompletedData {
        /// Response metadata. Built-in ask_user image answers use github.com/copilot/ask-user-images version 1 with attachments keyed by requested form property; primitive content is unchanged. Not an MCP image-response standard.
        "_meta" if is_none => pub meta: Option<HashMap<String, serde_json::Value>>,
        /// The user action: "accept" (submitted form), "decline" (explicitly refused), or "cancel" (dismissed)
        "action" if is_none => pub action: Option<ElicitationCompletedAction>,
        /// The submitted form data when action is 'accept'; keys match the requested schema fields
        "content" if is_none => pub content: Option<HashMap<String, serde_json::Value>>,
        /// Request ID of the resolved elicitation request; clients should dismiss any UI for this request
        "requestId" => pub request_id: RequestId,
    }

    /// Session event "sampling.requested". Sampling request from an MCP server; contains the server name and a requestId for correlation
    pub struct SamplingRequestedData {
        /// The JSON-RPC request ID from the MCP protocol
        "mcpRequestId" => pub mcp_request_id: serde_json::Value,
        /// Unique identifier for this sampling request; used to respond via session.respondToSampling()
        "requestId" => pub request_id: RequestId,
        /// Display label for a Connector-owned MCP server, from the trusted Connector catalog; absent for other servers. `serverName` stays the identity for request matching.
        "serverDisplayName" if is_none => pub server_display_name: Option<String>,
        /// Name of the MCP server that initiated the sampling request
        "serverName" => pub server_name: String,
    }

    /// Session event "sampling.completed". Sampling request completion notification signaling UI dismissal
    pub struct SamplingCompletedData {
        /// Request ID of the resolved sampling request; clients should dismiss any UI for this request
        "requestId" => pub request_id: RequestId,
    }

    /// Single HTTP header entry as a name/value pair.
    pub struct HeaderEntry {
        /// HTTP response header name as observed by the runtime.
        "name" => pub name: String,
        /// HTTP response header value as observed by the runtime.
        "value" => pub value: String,
    }

    /// Raw HTTP response details from the OAuth auth challenge, as observed by the runtime.
    pub struct McpOauthHttpResponse {
        /// Complete UTF-8 response body for host-specific challenge handling, including an empty string for an empty body. Omitted when the complete body is not valid UTF-8 or is larger than 1 MiB; body read failures fail the HTTP operation rather than exposing a partial response.
        "body" if is_none => pub body: Option<String>,
        /// HTTP response headers as observed by the runtime. Order and casing are transport-dependent, and duplicate header names may appear multiple times.
        "headers" => pub headers: Vec<HeaderEntry>,
        /// HTTP status code returned with the auth challenge.
        "statusCode" => pub status_code: i32,
    }

    /// Static OAuth client configuration, if the server specifies one
    pub struct McpOauthRequiredStaticClientConfig {
        /// OAuth client ID for the server
        "clientId" => pub client_id: String,
        /// Optional OAuth client secret for confidential static clients, when the runtime can resolve one
        "clientSecret" if is_none => pub client_secret: Option<String>,
        /// Optional non-default OAuth grant type. When set to 'client_credentials', the OAuth flow runs headlessly using the client_id + keychain-stored secret (no browser, no callback server).
        "grantType" if is_none => pub grant_type: Option<McpOauthRequiredStaticClientConfigGrantType>,
        /// Whether this is a public OAuth client
        "publicClient" if is_none => pub public_client: Option<bool>,
        /// Configured OAuth scope string used when the server challenge omits scope or provides an empty scope
        "scope" if is_none => pub scope: Option<String>,
    }

    /// OAuth WWW-Authenticate parameters parsed from an MCP auth challenge
    pub struct McpOauthWWWAuthenticateParams {
        /// OAuth error from the WWW-Authenticate error parameter, if present
        "error" if is_none => pub error: Option<String>,
        /// Protected resource metadata URL from the WWW-Authenticate resource_metadata parameter, if present
        "resourceMetadataUrl" if is_none => pub resource_metadata_url: Option<String>,
        /// Requested OAuth scopes from the WWW-Authenticate scope parameter, if present
        "scope" if is_none => pub scope: Option<String>,
    }

    /// Session event "mcp.oauth_required". OAuth authentication request for an MCP server
    pub struct McpOauthRequiredData {
        /// Space-delimited OAuth scopes configured for the server, used when the server challenge omits scope
        "configuredScope" if is_none => pub configured_scope: Option<String>,
        /// Raw HTTP response details from the OAuth auth challenge, as observed by the runtime. Header order and casing are transport-dependent, and duplicate header names may appear multiple times.
        "httpResponse" if is_none => pub http_response: Option<McpOauthHttpResponse>,
        /// Why the runtime is requesting host-provided OAuth credentials.
        "reason" => pub reason: McpOauthRequestReason,
        /// Unique identifier for this OAuth request; used to respond via session.mcp.oauth.handlePendingRequest
        "requestId" => pub request_id: RequestId,
        /// Raw OAuth protected-resource metadata document fetched for the MCP server, if available
        "resourceMetadata" if is_none => pub resource_metadata: Option<String>,
        /// Whether this Refresh request accepts kind runtimeRefresh to continue noninteractive grant renewal within its original authorization reservation. Missing or false means unsupported; the host must retain its legacy response behavior.
        "runtimeRefreshSupported" if is_none => pub runtime_refresh_supported: Option<bool>,
        /// Display name of the MCP server that requires OAuth
        "serverName" => pub server_name: String,
        /// URL of the MCP server that requires OAuth
        "serverUrl" => pub server_url: String,
        /// Static OAuth client configuration, if the server specifies one
        "staticClientConfig" if is_none => pub static_client_config: Option<McpOauthRequiredStaticClientConfig>,
        /// OAuth WWW-Authenticate parameters parsed from the auth challenge, if available
        "wwwAuthenticateParams" if is_none => pub www_authenticate_params: Option<McpOauthWWWAuthenticateParams>,
    }

    /// Session event "mcp.oauth_completed". MCP OAuth request completion notification
    pub struct McpOauthCompletedData {
        /// How the pending OAuth request was completed. An accepted runtimeRefresh handoff completes once at its authorization terminal: token when recovery succeeded, cancelled when it was cancelled or failed; see mcp.oauth_recovery_completed for the exact outcome.
        "outcome" => pub outcome: McpOauthCompletionOutcome,
        /// Request ID of the resolved OAuth request
        "requestId" => pub request_id: RequestId,
    }

    /// Session event "mcp.oauth_recovery_completed". Terminal outcome of a runtime-owned MCP OAuth recovery accepted through a runtimeRefresh handoff
    pub struct McpOauthRecoveryCompletedData {
        /// Terminal outcome of the original authorization reservation, including reconnect
        "outcome" => pub outcome: McpOauthRecoveryCompletedOutcome,
        /// Request ID of the MCP OAuth request whose runtimeRefresh handoff was accepted
        "requestId" => pub request_id: RequestId,
        /// Name of the MCP server whose authorization recovery completed
        "serverName" => pub server_name: String,
    }

    /// Session event "mcp.headers_refresh_required". Dynamic headers refresh request for a remote MCP server
    pub struct McpHeadersRefreshRequiredData {
        /// Why dynamic headers are being requested.
        "reason" => pub reason: McpHeadersRefreshRequiredReason,
        /// Unique identifier for this headers refresh request; used to respond via session.mcp.headers.handlePendingHeadersRefreshRequest()
        "requestId" => pub request_id: RequestId,
        /// Display name of the remote MCP server requesting headers
        "serverName" => pub server_name: String,
        /// URL of the remote MCP server requesting headers
        "serverUrl" => pub server_url: String,
    }

    /// Session event "mcp.headers_refresh_completed". MCP headers refresh request completion notification
    pub struct McpHeadersRefreshCompletedData {
        /// How the pending MCP headers refresh request resolved.
        "outcome" => pub outcome: McpHeadersRefreshCompletedOutcome,
        /// Request ID of the resolved headers refresh request
        "requestId" => pub request_id: RequestId,
    }

    /// Session event "session.custom_notification". Opaque custom notification data. Consumers may branch on source and name, but payload semantics are source-defined.
    pub struct SessionCustomNotificationData {
        /// Source-defined custom notification name
        "name" => pub name: String,
        /// Source-defined JSON payload for the custom notification
        "payload" => pub payload: serde_json::Value,
        /// Namespace for the custom notification producer
        "source" => pub source: String,
        /// Optional source-defined string identifiers describing the payload subject
        "subject" if is_none => pub subject: Option<HashMap<String, String>>,
        /// Optional source-defined payload schema version
        "version" if is_none => pub version: Option<i64>,
    }
}

experimental_wire! { wire_struct;
    /// Session event "ui.ephemeral_query". Ordered output and terminal state for a transient query that does not modify conversation history.
    pub struct UiEphemeralQueryData {
        /// Full response text, present for the `completed` phase.
        "answer" if is_none => pub answer: Option<String>,
        /// Ordered text delta, present for the `chunk` phase.
        "chunk" if is_none => pub chunk: Option<String>,
        /// Model or transport failure message, present for the `failed` phase.
        "error" if is_none => pub error: Option<String>,
        /// Current query lifecycle phase.
        "phase" => pub phase: UIEphemeralQueryPhase,
        /// Runtime-minted query identifier.
        "requestId" => pub request_id: RequestId,
    }
}

wire_struct! {
    /// Session event "external_tool.requested". External tool invocation request for client-side tool execution
    pub struct ExternalToolRequestedData {
        /// Arguments to pass to the external tool
        "arguments" if is_none => pub arguments: Option<serde_json::Value>,
        /// Stable provider identity captured with an extension-owned tool definition; hosts use it to route the request to the same provider that was offered to the model
        "providerId" if is_none => pub provider_id: Option<String>,
        /// Unique identifier for this request; used to respond via session.respondToExternalTool()
        "requestId" => pub request_id: RequestId,
        /// Session ID that this external tool request belongs to
        "sessionId" => pub session_id: SessionId,
        /// Tool call ID assigned to this external tool invocation
        "toolCallId" => pub tool_call_id: String,
        /// Name of the external tool to invoke
        "toolName" => pub tool_name: String,
        /// W3C Trace Context traceparent header for the execute_tool span
        "traceparent" if is_none => pub traceparent: Option<String>,
        /// W3C Trace Context tracestate header for the execute_tool span
        "tracestate" if is_none => pub tracestate: Option<String>,
        /// Active session working directory, when known.
        "workingDirectory" if is_none => pub working_directory: Option<String>,
    }

    /// Session event "external_tool.completed". External tool completion notification signaling UI dismissal
    pub struct ExternalToolCompletedData {
        /// Request ID of the resolved external tool request; clients should dismiss any UI for this request
        "requestId" => pub request_id: RequestId,
    }

    /// Session event "command.queued". Queued slash command dispatch request for client execution
    pub struct CommandQueuedData {
        /// The slash command text to be executed (e.g., /help, /clear)
        "command" => pub command: String,
        /// Unique identifier for this request; used to respond via session.respondToQueuedCommand()
        "requestId" => pub request_id: RequestId,
        /// Whether a schedule dispatched this command. Consumers must reject commands marked as not schedulable before executing a scheduled request. Absent for ordinary queued commands.
        "scheduled" if is_none => pub scheduled: Option<bool>,
    }

    /// Session event "command.execute". Registered command dispatch request routed to the owning client
    pub struct CommandExecuteData {
        /// Raw argument string after the command name
        "args" => pub args: String,
        /// The full command text (e.g., /deploy production)
        "command" => pub command: String,
        /// Command name without leading /
        "commandName" => pub command_name: String,
        /// Unique identifier; used to respond via session.commands.handlePendingCommand()
        "requestId" => pub request_id: RequestId,
    }

    /// Session event "command.completed". Queued command completion notification signaling UI dismissal
    pub struct CommandCompletedData {
        /// Request ID of the resolved command request; clients should dismiss any UI for this request
        "requestId" => pub request_id: RequestId,
    }

    /// Session event "auto_mode_switch.requested". Auto mode switch request notification requiring user approval
    pub struct AutoModeSwitchRequestedData {
        /// The rate limit error code that triggered this request
        "errorCode" if is_none => pub error_code: Option<String>,
        /// Unique identifier for this request; used to respond via session.respondToAutoModeSwitch()
        "requestId" => pub request_id: RequestId,
        /// Seconds until the rate limit resets, when known. Lets clients render a humanized reset time alongside the prompt.
        "retryAfterSeconds" if is_none => pub retry_after_seconds: Option<i64>,
    }

    /// Session event "auto_mode_switch.completed". Auto mode switch completion notification
    pub struct AutoModeSwitchCompletedData {
        /// Request ID of the resolved request; clients should dismiss any UI for this request
        "requestId" => pub request_id: RequestId,
        /// The user's auto-mode-switch choice
        "response" => pub response: AutoModeSwitchResponse,
    }

    /// Session event "auto_mode_recovery_consent.requested". Recovery consent for a still-active request. Respond using session.ui.handlePendingAutoModeSwitch. The offer has no timer. Entering Autopilot before recovery admission withdraws it. Dismiss it on auto_mode_recovery_consent.completed or on session resume, rebuild, or disconnect; resume can invalidate it without a completed event.
    pub struct AutoModeRecoveryConsentRequestedData {
        /// Whether this offer permits remembering consent with yes_always. Currently true only for per-model rate limits.
        "allowAlways" => pub allow_always: bool,
        /// Eligible upstream failure code: model_degraded, model_overloaded, or user_model_rate_limited.
        "errorCode" => pub error_code: String,
        /// Original logical interaction identity, when available. Do not infer it from transcript order.
        "interactionId" if is_none => pub interaction_id: Option<String>,
        /// Explicit model selected for the failed request before Auto recovery.
        "originalModel" => pub original_model: String,
        /// Initiating user-message identity, when available, distinct from later steering messages.
        "originatingMessageId" if is_none => pub originating_message_id: Option<String>,
        /// One-use offer or recovery episode identifier bound to the originating live session. It cannot be carried across resume or used to replay a settled request.
        "requestId" => pub request_id: RequestId,
        /// Rate-limit reset information when supplied by the provider. This is not a consent deadline.
        "retryAfterSeconds" if is_none => pub retry_after_seconds: Option<f64>,
    }

    /// Session event "auto_mode_recovery_consent.completed". Recovery consent offer closed; clients must dismiss its UI. Completion does not imply consent or recovery success. Events belong to the originating live session; resume can invalidate an offer without this event.
    pub struct AutoModeRecoveryConsentCompletedData {
        /// Settlement reason, distinguishing user acceptance/decline and saved-preference acceptance from cancellation, handler loss, supersession, and emergency disablement. mode_changed withdraws an unanswered offer when the session enters Autopilot before recovery admission.
        "reason" => pub reason: String,
        /// Identifier of the settled offer; clients must dismiss the matching consent UI.
        "requestId" => pub request_id: RequestId,
        /// User response when one was supplied. Absent when the runtime settled the offer without a user answer.
        "response" if is_none => pub response: Option<AutoModeSwitchResponse>,
    }

    /// Session event "auto_mode_recovery.outcome". Authoritative final outcome of an active-request Auto recovery episode, not a retry-start notification or manual response regeneration. Normal response/error and session completion signals still settle the logical request.
    pub struct AutoModeRecoveryOutcomeData {
        /// Whether a recovered Auto inference was allowed to proceed, reported on the final outcome rather than as a live start notification. True does not imply success. False when consent or preparation ended without a retry.
        "autoModeRecoveryAdmitted" => pub auto_mode_recovery_admitted: bool,
        /// Original upstream failure code that qualified the request for recovery.
        "errorCode" => pub error_code: String,
        /// Explicit model selected for the original failed request.
        "originalModel" => pub original_model: String,
        /// Recovery episode identifier, also used by its consent offer when one was displayed.
        "requestId" => pub request_id: RequestId,
        /// Final recovery disposition, such as succeeded, failed, declined, cancelled, superseded, or unavailable. mode_changed means entering Autopilot stopped recovery before admission, including after consent was accepted.
        "status" => pub status: String,
    }

    /// Session event "session_limits_exhausted.requested". Session limit exhaustion notification requiring user action.
    pub struct SessionLimitsExhaustedRequestedData {
        /// Configured max AI Credits for the current accounting window.
        "maxAiCredits" => pub max_ai_credits: f64,
        /// Unique identifier for this request; used to respond via session.ui.handlePendingSessionLimitsExhausted().
        "requestId" => pub request_id: RequestId,
        /// AI Credits already consumed in the current accounting window.
        "usedAiCredits" => pub used_ai_credits: f64,
    }

    /// The user's selected action for an exhausted session limit.
    pub struct SessionLimitsExhaustedResponse {
        /// Action selected by the user.
        "action" => pub action: SessionLimitsExhaustedResponseAction,
        /// AI Credits to add to the current max when action is 'add'.
        "additionalAiCredits" if is_none => pub additional_ai_credits: Option<f64>,
        /// New absolute max AI Credits when action is 'set'.
        "maxAiCredits" if is_none => pub max_ai_credits: Option<f64>,
    }

    /// Session event "session_limits_exhausted.completed". Session limit exhaustion prompt completion notification.
    pub struct SessionLimitsExhaustedCompletedData {
        /// Request ID of the resolved request; clients should dismiss any UI for this request.
        "requestId" => pub request_id: RequestId,
        /// The user's selected session-limit action.
        "response" => pub response: SessionLimitsExhaustedResponse,
    }
}

experimental_wire! { wire_struct;
    /// Session event "session.auto_mode_resolved". Auto or Fusion Single resolution: the concrete model the session settled on, with an optional explanation. Published when routing selects a model that differs from the one last published in the current selection, or when a degraded Fusion fallback occurs (even if chosenModel matches the previously published model); selecting a model, switching Auto tiers, or returning to Auto starts a new selection. Does not change the user's selected model or tier. Lets SDK clients render the chosen model and its selection notice. The core selection fields (chosenModel/reasoningBucket/categoryScores) are stable; the routing-analytics fields (predictedLabel/confidence/candidateModels) mirror the upstream intent service and may evolve, hence the event's experimental stability.
    pub struct SessionAutoModeResolvedData {
        /// The effective Auto routing preference at publication, including managed defaults. Recorded so resume can distinguish an unchanged preference from a tier switch. Absent when no preference is known or in older session histories.
        "autoTier" if is_none => pub auto_tier: Option<AutoTier>,
        /// Models offered to the router for this resolution
        "availableModels" if is_none => pub available_models: Option<Vec<String>>,
        /// Ordered candidate model list the router returned, when not a fallback
        "candidateModels" if is_none => pub candidate_models: Option<Vec<String>>,
        /// Per-category classifier scores (0-1) behind the bucket: the granular HYDRA capability scores (reasoning, code_gen, debugging, tool_use), or the binary needs_reasoning/no_reasoning scores when HYDRA didn't run. Lets clients show a breakdown rather than just the bucket.
        "categoryScores" if is_none => pub category_scores: Option<HashMap<String, f64>>,
        /// The concrete model the session will use after any intent refinement
        "chosenModel" => pub chosen_model: String,
        /// The chosen model's score shortfall relative to the top candidate
        "chosenShortfall" if is_none => pub chosen_shortfall: Option<f64>,
        /// Classifier confidence for the predicted label, when available
        "confidence" if is_none => pub confidence: Option<f64>,
        /// End-to-end client wait time for the router request in milliseconds
        "endToEndLatencyMs" if is_none => pub end_to_end_latency_ms: Option<f64>,
        /// Pre-minted escalation availability metadata for this routed turn, when supplied by CAPI.
        #[doc = experimental_type_docs!()]
        "escalation" if is_none => pub escalation: Option<EscalationAvailability>,
        /// Whether routing fell back to the standard Auto selection or a degraded Fusion fallback model
        "fallback" if is_none => pub fallback: Option<bool>,
        /// Reason for falling back, when available (for example, a server-provided Auto fallback reason or `static_context_budget` for Fusion static-context fallback)
        "fallbackReason" if is_none => pub fallback_reason: Option<String>,
        /// Whether the routed prompt contained an image
        "hasImage" if is_none => pub has_image: Option<bool>,
        /// The predicted classifier label (e.g. `needs_reasoning`), when available
        "predictedLabel" if is_none => pub predicted_label: Option<String>,
        /// Coarse request-difficulty bucket, for explaining why a model was chosen ("picked X because this looks like high-reasoning work")
        "reasoningBucket" if is_none => pub reasoning_bucket: Option<AutoModeResolvedReasoningBucket>,
        /// Server-reported router processing time in milliseconds
        "routerLatencyMs" if is_none => pub router_latency_ms: Option<f64>,
        /// The routing method the server applied, when Auto Intent ran
        "routingMethod" if is_none => pub routing_method: Option<String>,
        /// Short human-readable selection notice. Auto forwards the routing service's explanation when supplied; Fusion Single supplies a neutral announcement of the selected model, without inventing a routing rationale. Otherwise omitted when no explanation is available. The text is display-only: several distinct routing categories share identical wording, so it cannot be used to recover the category or keyed on programmatically.
        "selectionReason" if is_none => pub selection_reason: Option<String>,
        /// Whether a sticky model choice overrode the router result
        "stickyOverride" if is_none => pub sticky_override: Option<bool>,
    }

    /// Session event "session.escalated". Durable record emitted when the user escalates a turn to a stronger model or Fusion plan (Escalate & Fix). Replayed on resume to preserve multi-turn stickiness until `session.escalation_reset` or a model switch.
    pub struct SessionEscalatedData {
        /// Concrete model ID that was running before escalation.
        "fromModel" => pub from_model: String,
        /// Server-supplied HYDRA capability vector for the escalated target, persisted so Auto multi-turn drift re-anchoring survives session resume.
        "hydraScores" if is_none => pub hydra_scores: Option<HashMap<String, f64>>,
        /// Validated model or Fusion workflow plan that escalation switched to.
        "target" => pub target: EscalationTarget,
    }

    /// Session event "session.escalation_reset". Durable record emitted when sticky user-triggered model escalation is cleared (for example by an explicit reset or a manual model/tier switch).
    pub struct SessionEscalationResetData {
        /// Reason why sticky escalation was cleared (e.g. `model_switch`, `tier_switch`, `user_reset`).
        "reason" if is_none => pub reason: Option<String>,
    }

    /// Session event "session.managed_plugin_progress". Experimental transient presentation-neutral progress for organization-required plugin preparation. Clients should localize the phase copy and display plugin specs without translating them.
    pub struct SessionManagedPluginProgressData {
        /// Current preparation phase.
        "phase" => pub phase: ManagedPluginProgressPhase,
        /// Ordered plugin install specs affected by this phase. Empty while managed settings initialize and when preparation completes.
        "pluginSpecs" => pub plugin_specs: Vec<String>,
    }
}

wire_struct! {
    /// Reusable managed permission evaluation context. Treat permissions as runtime-owned policy data and retain it verbatim; it includes source-aware composition metadata. This is a snapshot, not a capability or approval token; only use contexts obtained from trusted policy sources.
    pub struct ManagedPermissionsContext {
        /// Policy could not be determined; evaluation must deny every operation.
        "failClosed" => pub fail_closed: bool,
        /// Runtime-owned composed permissions object. Absent when no permission policy is configured.
        "permissions" if is_none => pub permissions: Option<serde_json::Value>,
    }

    /// Policy Helper failure and recovery features implemented by this runtime. Capability presence, not absence of an optional failure, determines whether a client may rely on these contracts.
    pub struct PolicyHelperCapabilities {
        /// The runtime reports policyHelperDiagnostics on managed-settings events and snapshots. When true, a missing list means the helper reported no diagnostics.
        "diagnostics" if is_none => pub diagnostics: Option<bool>,
        /// The runtime supports session.managedSettings.recheckPolicyHelper for a fresh scoped helper evaluation.
        "recheck" => pub recheck: bool,
        /// The runtime emits PolicyHelperFailure on shared managed-settings snapshots and applicable structured operation errors.
        "structuredFailure" => pub structured_failure: bool,
    }

    /// An explicit bounded absolute HTTP(S) destination supplied by a Policy Helper. The runtime validates but never fetches, previews, resolves redirects for, or opens it; clients must sanitize it again before navigation.
    pub struct PolicyHelperHelpLink {
        /// Optional bounded helper-authored plain-text label. Clients may use localized fallback text when absent.
        "label" if is_none => pub label: Option<String>,
        /// Validated absolute HTTP(S) URL.
        "url" => pub url: String,
    }

    /// One user-facing notice a Policy Helper reported with a successful result. Diagnostics never change which managed settings apply. Helper-authored text and links are bounded but untrusted; render text as plain text and keep it and links out of host logs, mirrors, and telemetry. Never execute it or add it to model context.
    pub struct PolicyHelperDiagnostic {
        /// Stable bounded helper-defined identifier. Not globally unique.
        "code" => pub code: String,
        /// Optional explicit validated additional-information link. URLs embedded in other text are not links.
        "helpLink" if is_none => pub help_link: Option<PolicyHelperHelpLink>,
        /// Bounded helper-authored plain-text explanation.
        "message" => pub message: String,
        /// Optional bounded helper-authored plain-text recovery guidance. It is explanatory and must not be executed automatically.
        "remediation" if is_none => pub remediation: Option<String>,
        /// Helper-requested presentation severity. Known values are warning and info; treat an absent or unknown value as warning.
        "severity" if is_none => pub severity: Option<String>,
    }

    /// One bounded field-specific finding reported by a Policy Helper. The path is a helper-defined logical configuration path, not necessarily a filesystem path.
    pub struct PolicyHelperFailureDetail {
        /// Bounded helper-authored plain-text explanation for this finding.
        "message" => pub message: String,
        /// Optional helper-defined logical configuration path.
        "path" if is_none => pub path: Option<String>,
    }

    /// The latest unresolved Policy Helper failure for this policy context. Helper-authored text is bounded display-intended content but remains untrusted; render it as plain text, keep diagnostics secondary, and do not automatically log, persist, export, execute, or inject it into model context.
    pub struct PolicyHelperFailure {
        /// Managed authority that registered the helper, when known. Known values are device and server; clients must tolerate future values.
        "authority" if is_none => pub authority: Option<String>,
        /// Stable runtime classification. Known values are helper-reported, registration-undetermined, working-directory, resolve, resolve-task, spawn, timeout, exit-status, output-too-large, envelope, schema, and internal. This is not a closed set; clients must tolerate unknown values.
        "category" => pub category: String,
        /// Stable bounded helper-defined identifier for a valid structured helper error. Absent for runtime-detected failures and not globally unique.
        "code" if is_none => pub code: Option<String>,
        /// Optional bounded field-specific findings supplied by the helper.
        "details" if is_none => pub details: Option<Vec<PolicyHelperFailureDetail>>,
        /// Optional bounded untrusted secondary troubleshooting text, such as trimmed stderr. Do not use it as primary UI copy.
        "diagnostic" if is_none => pub diagnostic: Option<String>,
        /// Effective runtime behavior: ignore continues with remaining or retained policy, while failClosed activates restrictive safeguards. This is runtime-owned, not helper-authored.
        "failureMode" => pub failure_mode: String,
        /// Optional explicit validated additional-information link. URLs embedded in other text are not links.
        "helpLink" if is_none => pub help_link: Option<PolicyHelperHelpLink>,
        /// Bounded plain-text primary explanation. Runtime-authored for runtime failures and helper-authored for a valid structured helper error.
        "message" => pub message: String,
        /// True when an earlier successful helper-derived layer still contributes to this effective snapshot. This does not promise that every relaxation from the old layer was retained.
        "previousPolicyRetained" => pub previous_policy_retained: bool,
        /// Invocation reason. Known values are sessionStart and pluginActivation; clients must tolerate future values.
        "reason" => pub reason: String,
        /// Optional bounded helper-authored plain-text recovery guidance. It is explanatory and must not be executed automatically.
        "remediation" if is_none => pub remediation: Option<String>,
        /// Runtime-calculated presentation severity: warning for ignore and error for failClosed. Error severity does not imply that session creation failed.
        "severity" => pub severity: String,
    }
}

experimental_wire! { wire_struct;
    /// Session event "session.managed_settings_resolved". Effective enterprise managed settings applied to the session and their contributing channels. Emitted whenever managed policy is applied or reapplied, including session start, resume, and account switch. This ephemeral live snapshot is delivered to subscribers but not persisted to the session event log; initial resolution occurs before session.start.
    pub struct SessionManagedSettingsResolvedData {
        /// Whether an explicit enterprise policy restriction disables bypass-permissions ("yolo") mode for this session. Deny-wins across layers; an unresolved policy does not force this on by itself.
        "bypassPermissionsDisabled" => pub bypass_permissions_disabled: bool,
        /// Whether a session-local permissions layer injected by the SDK host was present
        "clientManaged" if is_none => pub client_managed: Option<bool>,
        /// Whether an actual device MDM/plist/registry/file managed-settings layer was present
        "deviceManaged" => pub device_managed: bool,
        /// Whether managed policy could not be determined (e.g. a failed server fetch) and unresolved-policy safeguards remain active. This does not by itself disable bypass-permissions; `bypassPermissionsDisabled` reports only an explicit policy restriction.
        "failClosed" => pub fail_closed: bool,
        /// The setting keys under enterprise management in the effective managed settings (e.g. `model`, `enabledPlugins`, `permissions`). Empty when no managed settings are in force.
        "managedKeys" => pub managed_keys: Vec<String>,
        /// Whether at least two managed sources supplied permission allowlists, so enforcement intersects them and the flattened settings payload omits `permissions.allow`.
        "permissionsAllowIntersected" if is_none => pub permissions_allow_intersected: Option<bool>,
        /// Reusable retained managed permission policy for managedSettings.permissions.evaluate, including source composition and session-local injection. Provided by live session snapshots; absent in older events. Refresh the context when managed policy changes.
        "permissionsContext" if is_none => pub permissions_context: Option<ManagedPermissionsContext>,
        /// Explicit Policy Helper structured-failure and recheck capabilities supported by this runtime.
        "policyHelperCapabilities" if is_none => pub policy_helper_capabilities: Option<PolicyHelperCapabilities>,
        /// User-facing warnings the Policy Helper reported with the helper-derived policy in this snapshot. Read only when policyHelperCapabilities.diagnostics is true. Diagnostics never change which managed settings apply.
        "policyHelperDiagnostics" if is_none => pub policy_helper_diagnostics: Option<Vec<PolicyHelperDiagnostic>>,
        /// The latest unresolved Policy Helper failure for this exact policy context. It remains present across retained-policy refresh failures and clears only after fresh success or authoritative removal.
        "policyHelperFailure" if is_none => pub policy_helper_failure: Option<PolicyHelperFailure>,
        /// Whether the policy-helper managed-settings layer was present. The policy helper is the weakest channel: it fills keys no enterprise source set and can never replace one.
        "policyHelperManaged" if is_none => pub policy_helper_managed: Option<bool>,
        /// Whether the effective sandbox policy forces the sandbox on *only* because managed policy could not be determined, rather than because the policy requires it. Lets clients tell a user whose `--no-sandbox` was overridden that the sandbox stayed on as a fail-closed fallback, instead of attributing it to an administrator who set no such policy.
        "sandboxEnabledByUndeterminedPolicy" if is_none => pub sandbox_enabled_by_undetermined_policy: Option<bool>,
        /// Whether the server (account/org) managed-settings layer was present
        "serverManaged" => pub server_managed: bool,
        /// The effective (resolved) managed settings values, so clients can render exactly what is enforced. Absent when no managed policy is in force.
        "settings" if is_none => pub settings: Option<serde_json::Value>,
        /// Channel summary: `server`, `device`, `client`, or `policyHelper` when exactly one channel contributed; `mixed` when multiple channels contributed; otherwise `none`. Consult the per-channel booleans for exact provenance.
        "source" => pub source: ManagedSettingsResolvedSource,
    }

    /// Session event "session.managed_settings_enforced". Runtime enforcement of enterprise managed settings: fires when the session blocks or caps a runtime action because enterprise policy governs it, so SDK clients can explain *why* an action was governed. Unlike `session.managed_settings_resolved` (which reports *what* is managed), this reports a concrete governed action — e.g. a user or host tried to turn on bypass permissions or Assisted Permissions while the corresponding policy disables it. Emitted live (not persisted to the session event log) on user/host-initiated attempts only, never for silent policy application. Marked experimental while the managed-settings surface stabilizes.
    pub struct SessionManagedSettingsEnforcedData {
        /// The category of runtime action that managed policy governed.
        "action" => pub action: ManagedSettingsEnforcedAction,
        /// For a `bypass_permissions_blocked` action, which permission-mode or escalation primitive was refused. Absent for actions without a specific primitive.
        "escalation" if is_none => pub escalation: Option<ManagedSettingsEnforcedEscalation>,
        /// Whether the enforcement was forced by fail-closed handling (managed policy could not be determined) rather than an explicit managed setting. When true, `setting` still names the restriction that was applied.
        "failClosed" => pub fail_closed: bool,
        /// A human-readable explanation of why the action was governed, suitable for surfacing to the user.
        "message" => pub message: String,
        /// The managed setting key responsible for the enforcement (for example `permissions.disableBypassPermissionsMode` or `permissions.disableAssistedPermissionsMode`).
        "setting" => pub setting: String,
    }
}

wire_struct! {
    /// A single slash command available in the session, as listed by the `commands.changed` event.
    pub struct CommandsChangedCommand {
        /// Optional human-readable command description.
        "description" if is_none => pub description: Option<String>,
        /// Slash command name without the leading slash.
        "name" => pub name: String,
    }

    /// Session event "commands.changed". Session command list change notification, for SDK command registration or built-in command availability; `session.commands.list` returns the full list
    pub struct CommandsChangedData {
        /// Current list of registered SDK commands
        "commands" => pub commands: Vec<CommandsChangedCommand>,
    }

    /// UI capability changes
    pub struct CapabilitiesChangedUI {
        /// Whether a recovery-aware Auto-switch responder is registered. This does not imply current eligibility or override model policy.
        "autoModeRecovery" if is_none => pub auto_mode_recovery: Option<bool>,
        /// Whether canvas rendering is now supported
        "canvases" if is_none => pub canvases: Option<bool>,
        /// Whether elicitation is now supported
        "elicitation" if is_none => pub elicitation: Option<bool>,
        /// Whether MCP Apps (SEP-1865) UI passthrough is now supported
        "mcpApps" if is_none => pub mcp_apps: Option<bool>,
    }

    /// Session event "capabilities.changed". Session capability change notification
    pub struct CapabilitiesChangedData {
        /// UI capability changes
        "ui" if is_none => pub ui: Option<CapabilitiesChangedUI>,
    }

    /// Session event "exit_plan_mode.requested". Plan approval request with plan content and available user actions
    pub struct ExitPlanModeRequestedData {
        /// Available actions the user can take
        "actions" => pub actions: Vec<ExitPlanModeAction>,
        /// Model the session had selected when the plan was authored, when one is known
        "model" if is_none => pub model: Option<String>,
        /// Full content of the plan file
        "planContent" => pub plan_content: String,
        /// Recommended action to preselect for the user
        "recommendedAction" => pub recommended_action: ExitPlanModeAction,
        /// Unique identifier for this request; used to respond via session.respondToExitPlanMode()
        "requestId" => pub request_id: RequestId,
        /// Summary of the plan that was created
        "summary" => pub summary: String,
    }

    /// Session event "exit_plan_mode.completed". Plan mode exit completion with the user's approval decision and optional feedback
    pub struct ExitPlanModeCompletedData {
        /// Whether the plan was approved by the user
        "approved" if is_none => pub approved: Option<bool>,
        /// Whether edits should be auto-approved without confirmation
        "autoApproveEdits" if is_none => pub auto_approve_edits: Option<bool>,
        /// Free-form feedback from the user if they requested changes to the plan
        "feedback" if is_none => pub feedback: Option<String>,
        /// Request ID of the resolved exit plan mode request; clients should dismiss any UI for this request
        "requestId" => pub request_id: RequestId,
        /// Action selected by the user
        "selectedAction" if is_none => pub selected_action: Option<ExitPlanModeAction>,
    }

    pub struct HumanResponseRecordedResponseAskUser {
        /// How the person refused the question; absent for an accepted answer.
        "action" if is_none => pub action: Option<HumanResponseAskUserAction>,
        /// Exact answer content accepted from the user; empty when the person refused the question.
        "content" => pub content: HashMap<String, serde_json::Value>,
        /// Exact question displayed to the user.
        "message" => pub message: String,
        /// Exact response schema displayed to the user.
        "requestedSchema" => pub requested_schema: ElicitationRequestedSchema,
        /// Runtime-owned response kind discriminator.
        "responseKind" => pub response_kind: HumanResponseRecordedResponseAskUserResponseKind,
    }

    pub struct HumanResponseRecordedResponseUserInput {
        /// Whether the displayed request allowed a free-form answer.
        "allowFreeform" if is_none => pub allow_freeform: Option<bool>,
        /// Exact selected or free-form answer submitted by the user; empty when the person dismissed the question.
        "answer" => pub answer: String,
        /// Exact choices displayed to the user, when the request offered choices.
        "choices" if is_none => pub choices: Option<Vec<String>>,
        /// True when the person dismissed the question instead of answering it.
        "dismissed" if is_none => pub dismissed: Option<bool>,
        /// Exact question displayed to the user.
        "question" => pub question: String,
        /// Runtime-owned response kind discriminator.
        "responseKind" => pub response_kind: HumanResponseRecordedResponseUserInputResponseKind,
        /// Whether the answer was typed as free-form text rather than selected from the displayed choices.
        "wasFreeform" => pub was_freeform: bool,
    }

    pub struct HumanResponseRecordedResponseExitPlanMode {
        /// Actions offered by the plan review UI.
        "actions" => pub actions: Vec<ExitPlanModeAction>,
        /// Whether the user approved the reviewed plan.
        "approved" => pub approved: bool,
        /// Whether the selected response requested edit auto-approval.
        "autoApproveEdits" if is_none => pub auto_approve_edits: Option<bool>,
        /// Exact feedback submitted with the plan decision, when present.
        "feedback" if is_none => pub feedback: Option<String>,
        /// Exact full plan content available from the review UI.
        "planContent" => pub plan_content: String,
        /// Action the plan review UI recommended.
        "recommendedAction" => pub recommended_action: ExitPlanModeAction,
        /// Runtime-owned response kind discriminator.
        "responseKind" => pub response_kind: HumanResponseRecordedResponseExitPlanModeResponseKind,
        /// Action the runtime applied for an approved plan: the user's selection, or the default an approval without one applies.
        "selectedAction" if is_none => pub selected_action: Option<ExitPlanModeAction>,
        /// Exact plan summary displayed to the user.
        "summary" => pub summary: String,
    }
}

/// Session event "human_response.recorded". Durable request-correlated evidence for a typed response to a runtime-owned question or plan review.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HumanResponseRecordedData {
    /// Controlled actor provenance established at response ingress.
    pub actor: HumanResponseActor,
    /// True when Next Action Prediction answered for the user in autopilot mode, so a client can show the answer as its assistant's.
    #[doc = experimental_type_docs!()]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub predicted: Option<bool>,
    /// Request ID of the runtime-owned question or plan review.
    pub request_id: RequestId,
    /// Typed request and response payload.
    pub response: HumanResponseRecordedResponse,
    /// Tool call ID that opened the request, when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

wire_struct! {
    /// Session event "session.tools_updated". Payload of `session.tools_updated` identifying the model whose resolved tools were updated.
    pub struct SessionToolsUpdatedData {
        /// Identifier of the model the resolved tools apply to.
        "model" => pub model: String,
    }
}

/// Session event "session.background_tasks_changed". Empty payload for `session.background_tasks_changed`, indicating background task state changed.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionBackgroundTasksChangedData {}

experimental_wire! { wire_struct;
    /// Session event "workflow.run_updated". Ephemeral invalidation signal for a changed workflow run.
    pub struct WorkflowRunUpdatedData {
        /// Monotonic revision now available for the run.
        "revision" => pub revision: i64,
        /// Workflow run identifier.
        "runId" => pub run_id: String,
    }

    /// Session event "workflow.run_started". Ephemeral signal that a workflow run attempt began executing.
    pub struct WorkflowRunStartedData {
        /// Attempt number this start committed; a resumed run increments it.
        "attempt" => pub attempt: i64,
        /// Identifier of the workflow run that started.
        "runId" => pub run_id: String,
        /// Name of the workflow this run executes. Low cardinality by construction.
        "workflowName" => pub workflow_name: String,
    }

    /// Session event "workflow.run_settled". Ephemeral signal that a workflow run reached a terminal status.
    pub struct WorkflowRunSettledData {
        /// AI credits this run consumed, in nano-AIU.
        "consumedNanoAiu" => pub consumed_nano_aiu: i64,
        /// Subagents this run consumed against its limits.
        "consumedSubagents" => pub consumed_subagents: i64,
        /// Active milliseconds accumulated across every attempt of this run.
        "elapsedMs" => pub elapsed_ms: i64,
        /// Typed failure class recorded on the run, when it failed with one (e.g. `workflow_limit_reached`).
        "failureType" if is_none => pub failure_type: Option<String>,
        /// Identifier of the workflow run that settled.
        "runId" => pub run_id: String,
        /// Terminal status the run committed.
        "status" => pub status: WorkflowRunSettledStatus,
    }
}

wire_struct! {
    /// Public MCP skill provenance. The server name and resource URI address session.mcp.resources.read without invoking the skill; they do not grant permission or identify a durable server registration.
    pub struct McpSkillOrigin {
        /// Name of the MCP server hosting the skill, matching serverName in session.mcp.resources.read.
        "serverName" => pub server_name: String,
        /// Exact URI of the skill's SKILL.md resource, matching uri in session.mcp.resources.read.
        "uri" => pub uri: String,
    }

    /// A single resolved skill in `session.skills_loaded`, including source, invocability, enabled state, path, and argument hint.
    pub struct SkillsLoadedSkill {
        /// Optional freeform hint describing the skill's expected arguments, from the `argument-hint` frontmatter field
        "argumentHint" if is_none => pub argument_hint: Option<String>,
        /// Canonical slash command name used to invoke the skill, without the leading '/'
        "commandName" if is_none => pub command_name: Option<String>,
        /// Original frontmatter name for an MCP skill, for display only. Use name for identity and enable/disable operations.
        "declaredName" if is_none => pub declared_name: Option<String>,
        /// Description of what the skill does
        "description" => pub description: String,
        /// Whether the skill is currently enabled
        "enabled" => pub enabled: bool,
        /// MCP server and skill resource address when source is 'mcp'. Contains no activation grants or internal verification metadata.
        "mcpOrigin" if is_none => pub mcp_origin: Option<McpSkillOrigin>,
        /// Unique identifier for the skill
        "name" => pub name: String,
        /// Absolute path to the skill file, if available
        "path" if is_none => pub path: Option<String>,
        /// Source location type (e.g., project, personal-copilot, plugin, builtin, remote, sdk)
        "source" => pub source: SkillSource,
        /// Whether this skill exceeded the active `SKILL_CHAR_BUDGET` prompt budget and was partially or completely redacted in the prompt catalog
        "truncated" if is_none => pub truncated: Option<bool>,
        /// Whether the skill can be invoked by the user as a slash command
        "userInvocable" => pub user_invocable: bool,
    }

    /// Prompt-budget truncation summary when active model-invocable skills exceed `SKILL_CHAR_BUDGET`.
    pub struct SkillsTruncation {
        /// Active skill prompt character budget (`SKILL_CHAR_BUDGET`, default 15,000)
        "charBudget" => pub char_budget: i64,
        /// Total UTF-16 character length of all active model-invocable skill entries before truncation
        "totalChars" => pub total_chars: i64,
        /// Number of active model-invocable skills whose descriptions or entries were redacted to fit the budget
        "truncatedCount" => pub truncated_count: i64,
    }

    /// Session event "session.skills_loaded". Payload of `session.skills_loaded` listing resolved skill metadata.
    pub struct SessionSkillsLoadedData {
        /// Errors from the published skill catalog. Older hosts can omit this snapshot.
        "errors" if is_none => pub errors: Option<Vec<String>>,
        /// Array of resolved skill metadata
        "skills" => pub skills: Vec<SkillsLoadedSkill>,
        /// Prompt-budget truncation summary when active model-invocable skills exceeded `SKILL_CHAR_BUDGET`. Omitted when no skills were truncated.
        "truncation" if is_none => pub truncation: Option<SkillsTruncation>,
        /// Warnings from the published skill catalog. Older hosts can omit this snapshot.
        "warnings" if is_none => pub warnings: Option<Vec<String>>,
    }

    /// A single loaded custom agent in `session.custom_agents_updated`, with identity, source, tools, invocability, and authored model configuration.
    pub struct CustomAgentsUpdatedAgent {
        /// Description of what the agent does
        "description" => pub description: String,
        /// Whether model-driven invocation is disabled for this agent.
        "disableModelInvocation" if is_none => pub disable_model_invocation: Option<bool>,
        /// Human-readable display name
        "displayName" => pub display_name: String,
        /// Unique identifier for the agent
        "id" => pub id: String,
        /// Model override for this agent, if set
        "model" if is_none => pub model: Option<String>,
        /// Whether authored models are preferences or required constraints
        "modelPolicy" if is_none => pub model_policy: Option<AgentModelPolicy>,
        /// Authored model ids in priority order, if configured
        "models" if is_none => pub models: Option<Vec<String>>,
        /// Internal name of the agent
        "name" => pub name: String,
        /// Source location: user, project, inherited, remote, or plugin
        "source" => pub source: String,
        /// List of tool names available to this agent, or null when all tools are available
        "tools" => pub tools: Option<Vec<String>>,
        /// Whether the agent can be selected by the user
        "userInvocable" => pub user_invocable: bool,
    }

    /// Session event "session.custom_agents_updated". Payload of `session.custom_agents_updated` with loaded custom agents plus non-fatal warnings and fatal errors.
    pub struct SessionCustomAgentsUpdatedData {
        /// Array of loaded custom agent metadata
        "agents" => pub agents: Vec<CustomAgentsUpdatedAgent>,
        /// Fatal errors from agent loading
        "errors" => pub errors: Vec<String>,
        /// Non-fatal warnings from agent loading
        "warnings" => pub warnings: Vec<String>,
    }

    /// Server-advertised metadata learned through modern discovery or legacy initialization.
    pub struct McpServerMetadata {
        /// Non-empty natural-language guidance for using the server, or null when the server omitted instructions or advertised an empty string.
        "instructions" => pub instructions: Option<String>,
    }

    /// A single MCP server status summary in `session.mcp_servers_loaded`, including name, status, source, transport, and plugin metadata.
    pub struct McpServersLoadedServer {
        /// Human-readable display name supplied by a managed server catalog.
        "displayName" if is_none => pub display_name: Option<String>,
        /// Error message if the server failed to connect
        "error" if is_none => pub error: Option<String>,
        /// Server name (config key)
        "name" => pub name: String,
        /// Name of the plugin that supplied the effective MCP server config, only when source is plugin
        "pluginName" if is_none => pub plugin_name: Option<String>,
        /// Version of the plugin that supplied the effective MCP server config, only when source is plugin
        "pluginVersion" if is_none => pub plugin_version: Option<String>,
        /// Server-advertised metadata for a connected server. Omitted when no live connection metadata is available, including while pending or when failed, disabled, stopped, or not configured.
        "serverMetadata" if is_none => pub server_metadata: Option<McpServerMetadata>,
        /// Configuration source: user, workspace, plugin, builtin, or managed
        "source" if is_none => pub source: Option<McpServerSource>,
        /// Connection status: connected, failed, needs-auth, pending, disabled, stopped, or not_configured
        "status" => pub status: McpServerStatus,
        /// Transport mechanism: stdio, http, sse (deprecated), or memory (in-process MCP server)
        "transport" if is_none => pub transport: Option<McpServerTransport>,
    }

    /// Session event "session.mcp_servers_loaded". Payload of `session.mcp_servers_loaded` listing MCP server status summaries.
    pub struct SessionMcpServersLoadedData {
        /// Array of MCP server status summaries
        "servers" => pub servers: Vec<McpServersLoadedServer>,
    }

    /// Session event "session.mcp_server_status_changed". Payload of `session.mcp_server_status_changed` for one MCP server's status and optional failure error.
    pub struct SessionMcpServerStatusChangedData {
        /// Runtime configuration provenance for a connected or failed server, or unknown when unavailable. Additional string values may be introduced.
        "configSource" if is_none => pub config_source: Option<String>,
        /// Error message if the server entered a failed state
        "error" if is_none => pub error: Option<String>,
        /// Runtime-produced classification for the final failed connection; unclassified means no classification was supplied. Additional string values may be introduced.
        "errorClassification" if is_none => pub error_classification: Option<String>,
        /// Name of the MCP server whose status changed
        "serverName" => pub server_name: String,
        /// Connection status: connected, failed, needs-auth, pending, disabled, stopped, or not_configured
        "status" => pub status: McpServerStatus,
    }

    /// Session event "session.mcp_server_tools_loaded". Payload of `session.mcp_server_tools_loaded`, emitted once per connection when an MCP server's tools first become available from tools/list or a cached snapshot. A connected server is still loading tools if this event has not fired since the server last left connected; it can precede connected when the tools come from a cached snapshot.
    pub struct SessionMcpServerToolsLoadedData {
        /// Name of the MCP server whose tools loaded
        "serverName" => pub server_name: String,
        /// Number of tools the server listed
        "toolCount" => pub tool_count: i64,
    }

    /// Session event "session.mcp_server_removed". Payload of `session.mcp_server_removed` identifying an MCP server the graph no longer runs.
    pub struct SessionMcpServerRemovedData {
        /// Name of the MCP server that was removed from the graph
        "serverName" => pub server_name: String,
    }

    /// Session event "session.mcp_server_needs_reconnect". Payload of `session.mcp_server_needs_reconnect` identifying an MCP server whose connection must be re-established.
    pub struct SessionMcpServerNeedsReconnectData {
        /// Name of the MCP server that needs to reconnect
        "serverName" => pub server_name: String,
    }

    /// Session event "mcp.tools.list_changed". Payload identifying the MCP server associated with a list change.
    pub struct McpToolsListChangedData {
        /// Name of the MCP server whose list changed
        "serverName" => pub server_name: String,
    }

    /// Session event "mcp.resources.list_changed". Payload identifying the MCP server associated with a list change.
    pub struct McpResourcesListChangedData {
        /// Name of the MCP server whose list changed
        "serverName" => pub server_name: String,
    }

    /// Session event "mcp.prompts.list_changed". Payload identifying the MCP server associated with a list change.
    pub struct McpPromptsListChangedData {
        /// Name of the MCP server whose list changed
        "serverName" => pub server_name: String,
    }

    /// A single extension discovered by `session.extensions_loaded`, including qualified ID, source, and current status.
    pub struct ExtensionsLoadedExtension {
        /// Source-qualified extension ID (e.g., 'project:my-ext', 'user:auth-helper', 'plugin:my-plugin:my-ext')
        "id" => pub id: String,
        /// Extension name (directory name)
        "name" => pub name: String,
        /// Discovery source
        "source" => pub source: ExtensionsLoadedExtensionSource,
        /// Current status: running, dormant, disabled, failed, or starting
        "status" => pub status: ExtensionsLoadedExtensionStatus,
    }

    /// Session event "session.extensions_loaded". Payload of `session.extensions_loaded` listing discovered extensions and their statuses.
    pub struct SessionExtensionsLoadedData {
        /// Array of discovered extensions and their status
        "extensions" => pub extensions: Vec<ExtensionsLoadedExtension>,
    }
}

experimental_wire! { wire_struct;
    /// Session event "session.canvas.opened". Payload of `session.canvas.opened` with canvas instance and provider IDs plus optional icon, title, status, URL, and input.
    pub struct SessionCanvasOpenedData {
        /// Provider-local canvas identifier
        "canvasId" => pub canvas_id: String,
        /// Owning provider identifier
        "extensionId" => pub extension_id: String,
        /// Owning extension display name, when available
        "extensionName" if is_none => pub extension_name: Option<String>,
        /// Host-local PNG path for the canvas icon, when supplied
        "icon" if is_none => pub icon: Option<String>,
        /// Input supplied when the instance was opened
        "input" if is_none => pub input: Option<serde_json::Value>,
        /// Stable caller-supplied canvas instance identifier
        "instanceId" => pub instance_id: String,
        /// Provider-supplied status text
        "status" if is_none => pub status: Option<String>,
        /// Rendered title
        "title" if is_none => pub title: Option<String>,
        /// URL for web-rendered canvases
        "url" if is_none => pub url: Option<String>,
    }

    /// A single action within a canvas declaration, with its name, optional description, and optional input schema.
    pub struct CanvasRegistryChangedCanvasAction {
        /// Action description
        "description" if is_none => pub description: Option<String>,
        /// JSON Schema for action input
        "inputSchema" if is_none => pub input_schema: Option<serde_json::Value>,
        /// Action name
        "name" => pub name: String,
    }

    /// A single canvas declaration in `session.canvas.registry_changed`, including provider IDs, display metadata, input schema, and actions.
    pub struct CanvasRegistryChangedCanvas {
        /// Actions the agent or host may invoke
        "actions" if is_none => pub actions: Option<Vec<CanvasRegistryChangedCanvasAction>>,
        /// Provider-local canvas identifier
        "canvasId" => pub canvas_id: String,
        /// Short, single-sentence description shown to the agent in canvas catalogs.
        "description" => pub description: String,
        /// Human-readable canvas name
        "displayName" => pub display_name: String,
        /// Owning provider identifier
        "extensionId" => pub extension_id: String,
        /// Owning extension display name, when available
        "extensionName" if is_none => pub extension_name: Option<String>,
        /// Host-local PNG path for the canvas icon, when supplied
        "icon" if is_none => pub icon: Option<String>,
        /// JSON Schema for canvas open input
        "inputSchema" if is_none => pub input_schema: Option<serde_json::Value>,
    }

    /// Session event "session.canvas.registry_changed". Payload of `session.canvas.registry_changed` listing the canvas declarations currently available.
    pub struct SessionCanvasRegistryChangedData {
        /// Canvas declarations currently available
        "canvases" => pub canvases: Vec<CanvasRegistryChangedCanvas>,
    }

    /// Session event "session.canvas.closed". Payload of `session.canvas.closed` with the closed canvas instance ID, provider ID, and canvas ID.
    pub struct SessionCanvasClosedData {
        /// Provider-local canvas identifier
        "canvasId" => pub canvas_id: String,
        /// Owning provider identifier
        "extensionId" => pub extension_id: String,
        /// Stable caller-supplied identifier of the canvas instance that was closed
        "instanceId" => pub instance_id: String,
    }

    /// Session event "session.canvas.unavailable". Transient signal that an open canvas instance's provider has dropped (for example the extension is reloading mid-session). The host should keep the panel mounted and surface a reconnecting affordance rather than tearing it down; a subsequent `session.canvas.opened` for the same instanceId clears the affordance once the provider reconnects with a fresh url. Ephemeral and never persisted, so it is never replayed on cold resume.
    pub struct SessionCanvasUnavailableData {
        /// Provider-local canvas identifier
        "canvasId" => pub canvas_id: String,
        /// Owning provider identifier
        "extensionId" => pub extension_id: String,
        /// Stable caller-supplied identifier of the canvas instance whose provider became unavailable
        "instanceId" => pub instance_id: String,
    }

    /// Session event "session.canvas.recorded". Durable record that a canvas instance is open, used to restore open canvases on cold session resume. Intentionally omits the transient url and availability.
    pub struct SessionCanvasRecordedData {
        /// Provider-local canvas identifier
        "canvasId" => pub canvas_id: String,
        /// Owning provider identifier
        "extensionId" => pub extension_id: String,
        /// Input supplied when the instance was opened
        "input" if is_none => pub input: Option<serde_json::Value>,
        /// Stable caller-supplied canvas instance identifier
        "instanceId" => pub instance_id: String,
        /// Rendered title
        "title" if is_none => pub title: Option<String>,
    }

    /// Session event "session.canvas.removed". Durable record that a canvas instance was closed, superseding a prior instance_recorded during resume replay.
    pub struct SessionCanvasRemovedData {
        /// Provider-local canvas identifier
        "canvasId" => pub canvas_id: String,
        /// Owning provider identifier
        "extensionId" => pub extension_id: String,
        /// Stable caller-supplied identifier of the canvas instance that was closed
        "instanceId" => pub instance_id: String,
    }
}

wire_struct! {
    /// Session event "session.extensions.attachments_pushed". Payload of `session.extensions.attachments_pushed` with extension-contributed attachments for the next send.
    pub struct SessionExtensionsAttachmentsPushedData {
        /// Attachments contributed by an extension; the host should surface these as composer pills and forward them via the next session.send call.
        "attachments" => pub attachments: Vec<serde_json::Value>,
    }

    /// Set when the underlying tools/call threw an error before returning a CallToolResult
    pub struct McpAppToolCallCompleteError {
        /// Human-readable error message
        "message" => pub message: String,
    }

    /// MCP App tool `_meta.ui` resource URI and SEP-1865 visibility captured with an `mcp_app.tool_call_complete` result.
    pub struct McpAppToolCallCompleteToolMetaUI {
        /// `ui://` URI declared by the tool's `_meta.ui.resourceUri`
        "resourceUri" if is_none => pub resource_uri: Option<String>,
        /// Tool visibility per SEP-1865 (typically a subset of `["model","app"]`)
        "visibility" if is_none => pub visibility: Option<Vec<String>>,
    }

    /// The tool's `_meta.ui` block at the time of the call, so consumers can decide whether to forward the result to the model without re-listing tools.
    pub struct McpAppToolCallCompleteToolMeta {
        /// MCP App tool `_meta.ui` resource URI and SEP-1865 visibility captured with an `mcp_app.tool_call_complete` result.
        "ui" if is_none => pub ui: Option<McpAppToolCallCompleteToolMetaUI>,
    }

    /// Session event "mcp_app.tool_call_complete". MCP App view called a tool on a connected MCP server (SEP-1865)
    pub struct McpAppToolCallCompleteData {
        /// Arguments passed to the tool by the app view, if any
        "arguments" if is_none => pub arguments: Option<HashMap<String, serde_json::Value>>,
        /// Wall-clock duration of the underlying tools/call in milliseconds
        "durationMs" => pub duration_ms: f64,
        /// Set when the underlying tools/call threw an error before returning a CallToolResult
        "error" if is_none => pub error: Option<McpAppToolCallCompleteError>,
        /// Standard MCP CallToolResult returned by the server. Present whether or not the call set isError.
        "result" if is_none => pub result: Option<HashMap<String, serde_json::Value>>,
        /// Name of the MCP server hosting the tool
        "serverName" => pub server_name: String,
        /// True when the call completed without throwing AND the MCP CallToolResult did not set isError
        "success" => pub success: bool,
        /// The tool's `_meta.ui` block at the time of the call, so consumers can decide whether to forward the result to the model without re-listing tools.
        "toolMeta" if is_none => pub tool_meta: Option<McpAppToolCallCompleteToolMeta>,
        /// MCP tool name that was invoked
        "toolName" => pub tool_name: String,
    }
}

experimental_wire! { wire_struct;
    /// A suggested answer to one question (one page) of a pending request.
    pub struct NextActionSuggestionAnswerField {
        /// The form field it answers, absent for a legacy question or a plan review.
        "field" if is_none => pub field: Option<String>,
        /// Options to preselect.
        "selectedOptions" if is_none => pub selected_options: Option<Vec<String>>,
        /// Ghost text for the question's free-response box.
        "text" if is_none => pub text: Option<String>,
    }

    /// Suggested answers for a pending question, one per page of the request.
    pub struct NextActionSuggestionAnswers {
        /// One per question.
        "fields" => pub fields: Vec<NextActionSuggestionAnswerField>,
        /// As on the request's `.requested` event.
        "requestId" => pub request_id: RequestId,
    }

    /// The unsent input text a suggestion continues.
    pub struct NextActionSuggestionContinues {
        /// As reported with `updateInput`.
        "inputId" => pub input_id: String,
        /// The input's `updateInput` version it was made for.
        "version" => pub version: i64,
    }

    /// One open Next Action Prediction suggestion: the user's next message (`reply`) or a correction for the running agent (`steer`).
    pub struct NextActionSuggestion {
        /// For a reply to a pending question, a suggested answer to each of its questions.
        "answers" if is_none => pub answers: Option<NextActionSuggestionAnswers>,
        /// True when the runtime already applied it in autopilot mode, so there is nothing to take.
        "applied" if is_none => pub applied: Option<bool>,
        /// For a suggestion made while the user typed, the input text it continues.
        "continues" if is_none => pub continues: Option<NextActionSuggestionContinues>,
        /// For a steer, true when it relays someone else's instructions; show it with a warning.
        "externalInstruction" if is_none => pub external_instruction: Option<bool>,
        /// Pass this ID to `nextActionPrediction.reportInteraction`; ordinary send and answer APIs need no prediction fields.
        "id" => pub id: String,
        /// Whether it is a reply or a steer.
        "kind" => pub kind: NextActionSuggestionKind,
        /// The message exactly as it would be sent.
        "text" => pub text: String,
    }

    /// Session event "next_action_prediction.changed". Current memory-only suggestions; keep the snapshot with the highest (epoch, revision).
    pub struct NextActionPredictionChangedData {
        /// Session incarnation; changes when the runtime owner is replaced.
        "epoch" => pub epoch: i64,
        /// Monotonic revision within this incarnation.
        "revision" => pub revision: i64,
        /// At most one reply and one steer; empty when disabled or after a cold resume.
        "suggestions" => pub suggestions: Vec<NextActionSuggestion>,
    }
}

/// Session event "session.indexed_search". Transient indexed-search status and diagnostics from the live runtime service. Never persisted or used to infer activation from session history.
pub type SessionIndexedSearchData = IndexedSearchData;

/// Extensible routing preference for the virtual `auto` model. New identifiers must be advertised and enabled by the provider. `fast` is an integrator-only latency preset.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum AutoTier {
    /// Optimize for efficiency.
    Efficiency,
    /// Balance efficiency and intelligence.
    Balance,
    /// Optimize for intelligence.
    Intelligence,
    /// Integrator-only preset that optimizes for latency.
    Fast,
    /// Unknown variant for forward compatibility.
    #[default]
    Unknown,
    /// Provider-advertised identifier, retained verbatim.
    Custom(String),
}
impl AutoTier {
    /// Returns the wire value without losing unknown values.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Efficiency => "efficiency",
            Self::Balance => "balance",
            Self::Intelligence => "intelligence",
            Self::Fast => "fast",
            Self::Unknown => "Unknown",
            Self::Custom(value) => value,
        }
    }
}
impl Serialize for AutoTier {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AutoTier {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "efficiency" => Self::Efficiency,
            "balance" => Self::Balance,
            "intelligence" => Self::Intelligence,
            "fast" => Self::Fast,
            _ => Self::Custom(value),
        })
    }
}

closed_enum! {
    /// Hosting platform type of the repository (github or ado)
    pub enum WorkingDirectoryContextHostType {
        /// Repository is hosted on GitHub.
        GitHub => "github",
        /// Repository is hosted on Azure DevOps.
        Ado => "ado",
    }

    /// Allowed values for the `ContextTier` enumeration.
    pub enum ContextTier {
        /// Default context tier with standard context window size.
        Default => "default",
        /// Extended context tier with a larger context window.
        LongContext => "long_context",
    }

    /// Reasoning summary mode used for model calls, if applicable (e.g. "none", "concise", "detailed")
    pub enum ReasoningSummary {
        /// Do not request reasoning summaries from the model.
        None => "none",
        /// Request a concise summary of the model's reasoning.
        Concise => "concise",
        /// Request a detailed summary of the model's reasoning.
        Detailed => "detailed",
    }
}

/// Extensible model service tier. A tier the runtime does not recognize is kept as the session preference, but requests use the standard tier and the session emits a `service_tier_unsupported` warning.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ServiceTier {
    /// The standard service tier.
    Default,
    /// Lower-priority processing that can take longer to start and complete. Used only when the resolved model advertises `flex` in `supportedServiceTiers`.
    Flex,
    /// Unknown variant for forward compatibility.
    #[default]
    Unknown,
    /// Provider-advertised identifier, retained verbatim.
    Custom(String),
}
impl ServiceTier {
    /// Returns the wire value without losing unknown values.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Default => "default",
            Self::Flex => "flex",
            Self::Unknown => "Unknown",
            Self::Custom(value) => value,
        }
    }
}
impl Serialize for ServiceTier {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ServiceTier {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "default" => Self::Default,
            "flex" => Self::Flex,
            _ => Self::Custom(value),
        })
    }
}

closed_enum! {
    /// Output verbosity level used for supported model calls (e.g. "low", "medium", "high")
    pub enum Verbosity {
        /// A terse response was requested.
        Low => "low",
        /// A medium amount of response detail was requested.
        Medium => "medium",
        /// A more detailed response was requested.
        High => "high",
    }

    /// Data loss prevention (DLP) block reported by the model provider's exact error code. Resending the same conversation is blocked again; rewind to the user.message whose messageId equals the error's originatingMessageId.
    pub enum DlpBlockKind {
        /// The provider's DLP policy blocked the prompt (provider code `prompt_dlp_blocked`).
        PromptDlpBlocked => "prompt_dlp_blocked",
        /// The provider blocked restricted content included inline in the request (provider code `inline_restricted`).
        InlineRestricted => "inline_restricted",
    }

    /// What the user must do to recover from a failure, named as an action rather than as one client's affordance. The runtime cannot know which affordance a client offers — a slash command, a settings pane, a link — so the accompanying message stays host-agnostic and each client renders its own copy from this value. Absent when the runtime knows of no action the user can take.
    pub enum RemediationAction {
        /// Authenticate again with the Copilot backend. The current credential is absent, expired, or rejected.
        SignIn => "sign_in",
        /// Authenticate as a different account. The current account exists but lacks access to the requested resource.
        SwitchAccount => "switch_account",
        /// Inspect which account is currently authenticated before deciding what to change.
        ShowAccount => "show_account",
        /// Review or widen the sandbox policy. The blocked path or host is named by the accompanying message or by the tool result the action arrived with.
        ReviewSandboxPolicy => "review_sandbox_policy",
        /// Permit outbound network access in the sandbox policy.
        AllowSandboxOutbound => "allow_sandbox_outbound",
        /// Discard conversation history back through the blocked request before continuing.
        RewindConversation => "rewind_conversation",
    }

    /// The session mode the agent is operating in
    pub enum SessionMode {
        /// The agent is responding interactively to the user.
        Interactive => "interactive",
        /// The agent is preparing a plan before making changes.
        Plan => "plan",
        /// The agent is working autonomously toward task completion.
        Autopilot => "autopilot",
    }

    /// Who created the schedule: `user` (an explicit user action such as `/every` or `/after`) or `model` (the agent via the `manage_schedule` tool). Gates whether a scheduled skill that opted out of model invocation may fire: only user-created schedules may.
    pub enum ScheduleOrigin {
        /// The schedule was created by an explicit user action, such as `/every` or `/after`.
        User => "user",
        /// The schedule was created by the agent via the `manage_schedule` tool.
        Model => "model",
    }

    /// The type of operation performed on the autopilot objective state file
    pub enum AutopilotObjectiveChangedOperation {
        /// Autopilot objective state file was created for a new objective.
        Create => "create",
        /// Autopilot objective state file was updated for an existing objective.
        Update => "update",
        /// Autopilot objective state file was deleted or cleared.
        Delete => "delete",
    }

    /// Current autopilot objective status, if one exists
    pub enum AutopilotObjectiveChangedStatus {
        /// Objective is active and can drive autopilot continuations.
        Active => "active",
        /// Objective is paused and will not drive autopilot continuations.
        Paused => "paused",
        /// Legacy objective state indicating the previous continuation cap was reached.
        CapReached => "cap_reached",
        /// Objective was completed by the agent.
        Completed => "completed",
    }
}

constant_enum! {
    /// Indexed-search event variant discriminator.
    pub enum IndexedSearchDataStatusKind { Status => "status" }
}

closed_enum! {
    /// Live indexed-search state for this session activation, never inferred from persisted history.
    pub enum IndexedSearchState {
        /// Indexed search is not active for this session.
        Disabled => "disabled",
        /// Indexed-search startup is in progress.
        Starting => "starting",
        /// The indexed-search server started successfully; its index may still be warming.
        Enabled => "enabled",
        /// The indexed-search server and its index are ready.
        Ready => "ready",
        /// Indexed-search startup or the active server failed.
        Failed => "failed",
    }

    /// Configuration, policy, or workspace condition that disabled indexed search.
    pub enum IndexedSearchDisabledReason {
        /// Indexed search was explicitly disabled by the environment.
        UseTgrepFalse => "use_tgrep_false",
        /// Search uses the external ripgrep binary instead of bundled search.
        UseBuiltinRipgrepFalse => "use_builtin_ripgrep_false",
        /// Organization policy disables indexed search.
        Organization => "organization",
        /// Authentication has not resolved organization policy.
        OrganizationPolicyAuthPending => "organization_policy_auth_pending",
        /// Organization policy could not be determined.
        OrganizationPolicyUnknown => "organization_policy_unknown",
        /// The workspace uses a virtualized or network filesystem.
        VirtualFilesystem => "virtual_filesystem",
        /// The workspace is inside a Windows cloud-sync root.
        CloudSyncRoot => "cloud_sync_root",
        /// The Windows cloud-sync safety check failed.
        CloudSyncDetectionFailed => "cloud_sync_detection_failed",
        /// The workspace is not available on the runtime's local filesystem.
        WorkspaceNotLocal => "workspace_not_local",
        /// Another process holds the machine-wide indexed-search server slot.
        ServerLimit => "server_limit",
        /// The workspace is a filesystem or network-share root.
        FilesystemRoot => "filesystem_root",
        /// The workspace is the user's home directory.
        HomeDirectory => "home_directory",
        /// The user's home directory could not be determined.
        HomeDirectoryDetectionFailed => "home_directory_detection_failed",
    }
}

constant_enum! {
    /// Indexed-search event variant discriminator.
    pub enum IndexedSearchDataStartupKind { Startup => "startup" }
}

closed_enum! {
    /// Result of an indexed-search startup attempt.
    pub enum IndexedSearchOutcome {
        /// A new indexed-search server was started.
        Started => "started",
        /// The repository has too few files for automatic indexing.
        SkippedBelowThreshold => "skipped_below_threshold",
        /// No Git repository was found and indexing was not forced.
        SkippedNoGitroot => "skipped_no_gitroot",
        /// Configuration, policy, or workspace safety disabled indexing.
        SkippedDisabled => "skipped_disabled",
        /// An existing indexed-search server was reused.
        ReusedExisting => "reused_existing",
        /// The startup attempt failed.
        Failed => "failed",
    }

    /// Category of an indexed-search server failure.
    pub enum IndexedSearchErrorType {
        /// The indexed-search server could not be spawned.
        SpawnError => "spawn_error",
        /// The indexed-search server exited unexpectedly.
        UnexpectedExit => "unexpected_exit",
        /// The indexed-search server was terminated by a signal.
        KilledBySignal => "killed_by_signal",
    }
}

constant_enum! {
    /// Indexed-search event variant discriminator.
    pub enum IndexedSearchDataServerErrorKind { ServerError => "server_error" }

    /// Indexed-search event variant discriminator.
    pub enum IndexedSearchDataIncrementalKind { Incremental => "incremental" }
}

closed_enum! {
    /// Phase of an incremental indexed-search update.
    pub enum IndexedSearchIncrementalPhase {
        /// A workspace scan found changes to index.
        ChangesDetected => "changes_detected",
        /// The incremental index update completed.
        Updated => "updated",
    }
}

/// Transient indexed-search status and diagnostics from the live runtime service. Never persisted or used to infer activation from session history.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum IndexedSearchData {
    Status(IndexedSearchDataStatus),
    Startup(IndexedSearchDataStartup),
    ServerError(IndexedSearchDataServerError),
    Incremental(IndexedSearchDataIncremental),
}

closed_enum! {
    /// Origin of an effective session model change.
    pub enum ModelChangeSource {
        /// The user selected a model directly with `/model <id>`.
        ModelCommand => "model_command",
        /// The user selected the model with `/settings`.
        SettingsCommand => "settings_command",
        /// The user selected the model with the `/config` alias.
        ConfigCommand => "config_command",
        /// The user selected the model in the model picker, including the picker opened by bare `/model`.
        ModelPicker => "model_picker",
        /// Organization-managed settings selected the model.
        ManagedSettings => "managed_settings",
        /// Repository settings selected the model.
        RepoSettings => "repo_settings",
        /// Startup model resolution selected the model.
        Startup => "startup",
        /// Selecting an agent selected its configured model.
        Agent => "agent",
        /// Entering, leaving, or reconfiguring plan mode selected the model.
        PlanMode => "plan_mode",
        /// The runtime selected the model automatically, such as rate-limit recovery or refusal fallback.
        Automatic => "automatic",
        /// The user selected the promoted model from the changeboarding card or its keyboard shortcut.
        ChangeboardingShortcut => "changeboarding_shortcut",
        /// An SDK or RPC caller selected the model.
        Sdk => "sdk",
        /// The user accepted a CAPI-issued Auto tier recommendation.
        AutoTierRecommendation => "auto_tier_recommendation",
    }

    /// Why the session no longer has an explicitly selected model.
    pub enum ModelDeselectedReason {
        /// A host-managed provider snapshot no longer publishes the selected model.
        ProviderWithdrawn => "provider_withdrawn",
    }
}

/// Enabled Auto preferences that Copilot API can recommend.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum RecommendedAutoTier {
    /// Optimize for efficiency.
    Efficiency,
    /// Balance efficiency and intelligence.
    Balance,
    /// Optimize for intelligence.
    Intelligence,
    /// Unknown variant for forward compatibility.
    #[default]
    Unknown,
    /// Provider-advertised identifier, retained verbatim.
    Custom(String),
}
impl RecommendedAutoTier {
    /// Returns the wire value without losing unknown values.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Efficiency => "efficiency",
            Self::Balance => "balance",
            Self::Intelligence => "intelligence",
            Self::Unknown => "Unknown",
            Self::Custom(value) => value,
        }
    }
}
impl Serialize for RecommendedAutoTier {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RecommendedAutoTier {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "efficiency" => Self::Efficiency,
            "balance" => Self::Balance,
            "intelligence" => Self::Intelligence,
            _ => Self::Custom(value),
        })
    }
}

closed_enum! {
    /// User-initiated change that prompted Fusion feedback.
    pub enum FusionFeedbackReason {
        /// The user switched from Fusion to a concrete model.
        LeftFusion => "left_fusion",
        /// The user changed Fusion tiers.
        SwitchedTier => "switched_tier",
    }

    /// User's rating of the Fusion experience.
    pub enum FusionFeedbackResponse {
        /// The experience was good.
        Positive => "positive",
        /// The experience was bad.
        Negative => "negative",
    }

    /// Terminal reason an Auto preference activation failed.
    pub enum AutoTierSwitchFailureReason {
        /// The candidate model was rejected by model policy.
        PolicyRejected => "policy_rejected",
        /// The Auto routing request failed or returned an unusable response.
        RequestFailed => "request_failed",
        /// The runtime could not prepare the Auto routing request.
        SetupFailed => "setup_failed",
        /// The provider does not support Auto routing.
        Unsupported => "unsupported",
    }
}

experimental_wire! { closed_enum;
    /// Permission mode for the session.
    pub enum PermissionMode {
        /// Permission requests follow the normal approval flow.
        Manual => "manual",
        /// Permission requests include an LLM safety recommendation; clients may automatically approve requests judged acceptable.
        Assisted => "assisted",
        /// Tool, path, and URL permission requests are automatically approved.
        AllowAll => "allow-all",
    }
}

closed_enum! {
    /// The type of operation performed on the plan file
    pub enum PlanChangedOperation {
        /// The plan file was created.
        Create => "create",
        /// The plan file was updated.
        Update => "update",
        /// The plan file was deleted.
        Delete => "delete",
    }

    /// Whether the file was newly created or updated
    pub enum WorkspaceFileChangedOperation {
        /// The workspace file was created.
        Create => "create",
        /// The workspace file was updated.
        Update => "update",
    }

    /// Origin type of the session being handed off
    pub enum HandoffSourceType {
        /// The handoff originated from a remote session.
        Remote => "remote",
        /// The handoff originated from a local session.
        Local => "local",
    }

    /// Whether the accumulated numeric AI-credit subtotal covers the observed calls.
    pub enum AiCreditsStatus {
        /// Every observed call supplied an AI-credit amount, including an explicit zero.
        Complete => "complete",
        /// Some calls supplied amounts and some did not; the numeric value is only a reported subtotal.
        Partial => "partial",
        /// No AI-credit amount was reported for the observed calls. Numeric zero is not a zero-cost claim.
        Unavailable => "unavailable",
    }
}

experimental_wire! { closed_enum;
    /// The neutral kind of a model provider — the model analog of `AccountKind`. A model provider is the live, entitled source a model came from; central code never branches on this beyond a single dispatch.
    pub enum ModelProviderKind {
        /// GitHub Copilot / CAPI models, spawned by a github-resolving account that holds a Copilot seat.
        Copilot => "copilot",
        /// Microsoft 365 Copilot (Loki) inference models, spawned by a resolvable Entra-derived Loki account.
        Loki => "loki",
    }
}

closed_enum! {
    /// Whether the session ended normally ("routine") or due to a crash/fatal error ("error")
    pub enum ShutdownType {
        /// The session ended normally.
        Routine => "routine",
        /// The session ended because of a crash or fatal error.
        Error => "error",
    }
}

experimental_wire! { closed_enum;
    /// How the provider resolved the sensitivity label for one model request
    pub enum SensitivityLabelOutcome {
        /// The request inherited the sensitivity label carried in `label`.
        Inherited => "inherited",
        /// The request's sources carried no sensitivity labels.
        NoSourceLabels => "no_source_labels",
        /// The request's sources were labeled, but no label applies to the request.
        NoApplicableLabel => "no_applicable_label",
        /// The provider could not determine the label; `failure` may describe why.
        Indeterminate => "indeterminate",
    }
}

closed_enum! {
    /// What initiated a conversation compaction
    pub enum CompactionTrigger {
        /// Background compaction started automatically because context utilization crossed the background threshold.
        Threshold => "threshold",
        /// Compaction forced by a context-limit model response (e.g. HTTP 413) before retrying the request.
        ContextLimitRetry => "context_limit_retry",
        /// User-requested compaction, e.g. the /compact command or the history.compact API.
        Manual => "manual",
        /// Emergency compaction triggered by high process memory usage.
        MemoryPressure => "memory_pressure",
        /// Compaction requested while switching to a model with a smaller context window, including a HydraFusion turn's routed root model.
        ModelSwitch => "model_switch",
    }

    /// Controlled reason for a permission-recovery episode transition
    pub enum PermissionRecoveryReason {
        /// An action required permission that Assisted Permissions could not grant.
        PermissionRequired => "permission_required",
        /// The agent repeated an equivalent permission request instead of making progress.
        RepeatedAttempt => "repeated_attempt",
        /// The bounded number of distinct permission attempts was exhausted.
        AttemptsExhausted => "attempts_exhausted",
        /// A responder approved the escalated permission request.
        PermissionApproved => "permission_approved",
        /// A responder denied the escalated permission request.
        PermissionDenied => "permission_denied",
        /// The response-capable client became unavailable while escalation was pending.
        ResponderUnavailable => "responder_unavailable",
        /// A later tool call succeeded without requiring the blocked permission.
        EquivalentAlternativeSucceeded => "equivalent_alternative_succeeded",
    }

    /// Category of structured task blocker
    pub enum TaskBlockerKind {
        /// Autopilot permission recovery requires intervention or has no safe autonomous path.
        PermissionRecovery => "permission_recovery",
    }

    /// Runtime handling applied to a recovery attempt
    pub enum PermissionRecoveryAttemptDisposition {
        /// The request was denied without prompting so the agent could try an alternative.
        Deferred => "deferred",
        /// The request was surfaced to an interactive responder.
        Prompted => "prompted",
        /// The interactive responder approved the request.
        Approved => "approved",
        /// The interactive responder denied the request or became unavailable.
        Denied => "denied",
        /// The request exhausted unattended recovery and produced a blocked outcome.
        Blocked => "blocked",
        /// A tool call succeeded as an equivalent alternative.
        Succeeded => "succeeded",
    }

    /// Controlled reason for an individual attempt disposition
    pub enum PermissionRecoveryAttemptReason {
        /// The attempt required permission that Assisted Permissions could not grant.
        PermissionRequired => "permission_required",
        /// The request repeated an earlier attempt.
        RepeatedAttempt => "repeated_attempt",
        /// The request exceeded the bounded number of distinct attempts.
        AttemptsExhausted => "attempts_exhausted",
        /// The interactive responder approved the request.
        PermissionApproved => "permission_approved",
        /// The interactive responder denied the request.
        PermissionDenied => "permission_denied",
        /// The interactive responder became unavailable.
        ResponderUnavailable => "responder_unavailable",
        /// The tool call succeeded without the blocked permission.
        EquivalentAlternativeSucceeded => "equivalent_alternative_succeeded",
    }

    /// Relationship of an attempt to earlier permission requests
    pub enum PermissionRecoveryAttemptRelation {
        /// The first denied permission request in the episode.
        Initial => "initial",
        /// A request equivalent to an earlier attempt.
        Retry => "retry",
        /// A distinct request or a successful alternative tool call.
        Alternative => "alternative",
    }

    /// Action selected when autonomous recovery cannot continue
    pub enum PermissionRecoveryOnBlocked {
        /// Surface the existing permission prompt to a response-capable client.
        Ask => "ask",
        /// Return a structured unsuccessful blocked outcome because no responder is available.
        Fail => "fail",
    }

    /// Lifecycle state of a permission-recovery episode
    pub enum PermissionRecoveryStatus {
        /// Autopilot may try a bounded equivalent alternative.
        Recovering => "recovering",
        /// An interactive permission response is required.
        AwaitingApproval => "awaiting_approval",
        /// The episode ended through approval or a successful equivalent alternative.
        Resolved => "resolved",
        /// No autonomous path remains and the task requires intervention.
        Blocked => "blocked",
    }

    /// Controlled reason that a task is blocked by permission recovery
    pub enum TaskBlockerReason {
        /// A required action is waiting on or could not obtain permission.
        PermissionRequired => "permission_required",
        /// The agent repeated an equivalent denied permission request.
        RepeatedAttempt => "repeated_attempt",
        /// The bounded autonomous attempts for one permission-recovery episode were exhausted.
        AttemptsExhausted => "attempts_exhausted",
        /// Historical compatibility value for a recovery resolved by permission approval; new task blockers do not emit it.
        PermissionApproved => "permission_approved",
        /// A responder denied the escalated permission request.
        PermissionDenied => "permission_denied",
        /// No response-capable client remained available for the permission request.
        ResponderUnavailable => "responder_unavailable",
        /// Historical compatibility value for a recovery resolved by an equivalent permitted alternative; new task blockers do not emit it.
        EquivalentAlternativeSucceeded => "equivalent_alternative_succeeded",
        /// The epoch-wide consecutive-block or rolling denial-rate limit was reached.
        PermissionRecoveryRunLimit => "permission_recovery_run_limit",
    }

    /// Semantic result of evaluating a task completion request
    pub enum TaskCompletionOutcome {
        /// The completion request was accepted and the objective is complete.
        Completed => "completed",
        /// The completion request was rejected because more work or validation remains.
        Continue => "continue",
        /// Completion cannot proceed without intervention; the active objective is paused when one is identified.
        Blocked => "blocked",
    }

    /// Structured terminal status from a tool completion event.
    pub enum CompletionReceiptToolStatus {
        /// The tool completed successfully.
        Success => "success",
        /// The tool failed without a more specific structured status.
        Failure => "failure",
        /// The tool exceeded its time budget.
        Timeout => "timeout",
        /// The user rejected the tool call.
        Rejected => "rejected",
        /// The permissions service denied the tool call.
        Denied => "denied",
    }

    /// Runtime reason the completion decision was accepted.
    pub enum CompletionReceiptStopReason {
        /// The model reached a natural terminal response.
        Natural => "natural",
        /// A terminal tool ended the interaction.
        TerminalTool => "terminal_tool",
        /// The configured agentStop continuation limit was reached.
        AgentStopBlockLimit => "agent_stop_block_limit",
    }
}

experimental_wire! { closed_enum;
    /// Kind of turn for which HydraFusion routing is running.
    pub enum FusionTurnKind {
        /// A user-message turn.
        User => "user",
        /// A conversation-compaction turn.
        Compaction => "compaction",
    }

    /// Server-recommended routing behavior for a later HydraFusion turn.
    pub enum FusionFollowUpAction {
        /// Reuse the durable primary model without routing.
        ReusePrimary => "reuse_primary",
        /// Request a new routing decision.
        Reroute => "reroute",
    }

    /// Validated HydraFusion execution pattern.
    pub enum FusionPattern {
        /// Run one primary solver phase.
        Single => "single",
        /// Run a primary phase, a judge, and an optional repair.
        Cascade => "cascade",
        /// Run a primary draft, a read-only critique, and a revision.
        Critique => "critique",
    }

    /// HydraFusion phase kind.
    pub enum FusionPhaseKind {
        /// Primary solver phase.
        Primary => "primary",
        /// Read-only cascade judge phase.
        Judge => "judge",
        /// Cascade repair phase.
        Repair => "repair",
        /// Initial critique-pattern draft phase.
        Draft => "draft",
        /// Read-only critique phase.
        Critic => "critic",
        /// Critique-pattern revision phase.
        Revision => "revision",
        /// Follow-up phase continuing from the resolved model.
        FollowUp => "follow_up",
    }

    /// Conversation scope in which a HydraFusion phase executes.
    pub enum FusionConversationScope {
        /// Canonical root conversation history.
        Root => "root",
        /// Isolated read-only review history that does not enter the root conversation.
        Review => "review",
    }
}

closed_enum! {
    /// The agent mode that was active when this message was sent
    pub enum UserMessageAgentMode {
        /// The agent is responding interactively to the user.
        Interactive => "interactive",
        /// The agent is preparing a plan before making changes.
        Plan => "plan",
        /// The agent is working autonomously toward task completion.
        Autopilot => "autopilot",
        /// The agent is in shell-focused UI mode.
        Shell => "shell",
    }

    /// How this user message was delivered to the agentic loop, relative to whether the loop was already running. This is the timing axis only; the message's origin (human vs. system/command/schedule/skill/etc.) is carried separately by `source`. A system-injected message has a delivery too — e.g. a background-task notification waking an idle agent is `idle`, the same mechanism as a human starting a fresh turn.
    pub enum UserMessageDelivery {
        /// Delivered while the loop was idle; starts its own run immediately (a human's fresh turn, or a system notification waking an idle agent).
        Idle => "idle",
        /// Injected into the current in-flight run while the agent was busy (immediate mode).
        Steering => "steering",
        /// Enqueued while the agent was busy; processed as its own run afterward.
        Queued => "queued",
    }

    /// Model-facing role of an instruction supplied by the owning host.
    pub enum HostInstructionRole {
        /// System instruction supplied by the owning host.
        System => "system",
        /// Developer instruction supplied by the owning host.
        Developer => "developer",
    }

    /// What the agent was doing when the user interrupted it.
    pub enum AgentInterruptedActivity {
        /// A request to the model was open.
        ModelCall => "model_call",
        /// The turn was sleeping between retry attempts.
        RetryBackoff => "retry_backoff",
        /// One or more tools were executing.
        ToolCall => "tool_call",
        /// Background sub-agents were running while the main loop was idle.
        BackgroundAgent => "background_agent",
    }

    /// Where the interruption landed relative to the first streamed token.
    pub enum AgentInterruptedCancelPhase {
        /// No output had been produced when the request was cancelled.
        PreFirstToken => "pre_first_token",
        /// The response was already streaming when the request was cancelled.
        MidStream => "mid_stream",
    }

    /// Transport used for a failed model call
    pub enum ModelCallFailureTransport {
        /// HTTP transport, including SSE streams.
        Http => "http",
        /// WebSocket transport.
        Websocket => "websocket",
    }
}

experimental_wire! { closed_enum;
    /// Content-safe activity observed while a HydraFusion phase is running.
    pub enum FusionPhaseActivityKind {
        /// The provider produced additional private output bytes.
        ModelOutput => "model_output",
        /// A tool began executing inside the phase.
        ToolStarted => "tool_started",
        /// A tool finished executing inside the phase.
        ToolCompleted => "tool_completed",
    }

    /// How a durable phase checkpoint contributes its exact message to canonical root history.
    pub(crate) enum FusionProjectionMode {
        /// Append the exact root message immediately.
        Append => "append",
        /// Hold a terminal message outside canonical history until the final commit selects it.
        Staged => "staged",
        /// Do not project the checkpoint into root history.
        None => "none",
    }

    /// Durable outcome status of a HydraFusion phase.
    pub enum FusionPhaseStatus {
        /// The phase completed successfully.
        Succeeded => "succeeded",
        /// The phase failed.
        Failed => "failed",
        /// The phase was cancelled.
        Cancelled => "cancelled",
    }
}

closed_enum! {
    /// Tool call type: "function" for standard tool calls, "custom" for grammar-based tool calls. Defaults to "function" when absent.
    pub enum AssistantMessageToolRequestType {
        /// Standard function-style tool call.
        Function => "function",
        /// Custom grammar-based tool call.
        Custom => "custom",
    }
}

experimental_wire! { closed_enum;
    /// The system that produced a citation.
    pub enum CitationProvider {
        /// Citation produced by an Anthropic (Claude) model response.
        Anthropic => "anthropic",
        /// Citation produced by an OpenAI model response.
        Openai => "openai",
        /// Citation synthesized client-side by the runtime from tool output.
        Client => "client",
    }
}

closed_enum! {
    /// Hosted program caller type
    pub enum AssistantMessageToolRequestCallerType {
        Program => "program",
    }

    /// API endpoint used for this model call, matching CAPI supported_endpoints vocabulary
    pub enum AssistantUsageApiEndpoint {
        /// Chat Completions API endpoint.
        ChatCompletions => "/chat/completions",
        /// Anthropic Messages API endpoint.
        V1Messages => "/v1/messages",
        /// Responses API endpoint.
        Responses => "/responses",
        /// WebSocket Responses API endpoint.
        WsResponses => "ws:/responses",
        /// Gemini Interactions API endpoint.
        Interactions => "/interactions",
    }
}

constant_enum! {
    /// Provider reporting the account quota.
    pub enum QuotaDetailsCopilotProvider { Copilot => "copilot" }
}

closed_enum! {
    /// Outcome of the quota request, independent of the service's access and capacity decisions.
    pub enum M365QuotaAcquisitionStatus {
        /// A service quota observation was received.
        Succeeded => "succeeded",
        /// No service snapshot is available for this caller or surface.
        Unavailable => "unavailable",
        /// Acquisition failed; inspect httpStatus/acquisitionError without inferring a business verdict.
        Failed => "failed",
    }
}

constant_enum! {
    /// Provider reporting the account quota.
    pub enum QuotaDetailsM365Provider { M365 => "m365" }
}

/// Quota information specific to the selected account's provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum QuotaDetails {
    Copilot(QuotaDetailsCopilot),
    M365(Box<QuotaDetailsM365>),
}

closed_enum! {
    /// How the runtime fell back to an uncompressed request body after a compressed body was rejected
    pub enum ModelCallRequestBodyCompressionFallback {
        /// A compressed body was rejected with HTTP 400 or 415 and this outcome comes from the single uncompressed resend.
        Retried => "retried",
        /// Request body compression was already turned off for the session by an earlier rejection, so the body was sent uncompressed.
        Disabled => "disabled",
    }

    /// Content-Encoding applied to the request body sent on the wire
    pub enum ModelCallRequestBodyEncoding {
        /// The request body was sent uncompressed (including every WebSocket request).
        Identity => "identity",
        /// The request body was sent gzip-compressed.
        Gzip => "gzip",
        /// The request body was sent zstd-compressed.
        Zstd => "zstd",
    }

    /// Transport used for a successful model call
    pub enum AssistantUsageTransport {
        /// HTTP transport, including SSE streams.
        Http => "http",
        /// WebSocket transport.
        Websocket => "websocket",
    }

    /// Normalized cause of the WebSocket failure that triggered the HTTP fallback
    pub enum ModelCallWebSocketFallbackErrorKind {
        /// DNS resolution of the WebSocket host failed.
        Dns => "dns",
        /// The TLS handshake or a TLS record failed.
        Tls => "tls",
        /// A WebSocket connect or read timed out.
        Timeout => "timeout",
        /// The peer refused the TCP connection.
        ConnectionRefused => "connection_refused",
        /// The connection was reset, aborted, or ended mid-stream without a close.
        ConnectionReset => "connection_reset",
        /// The peer closed the WebSocket.
        ClosedByPeer => "closed_by_peer",
        /// The runtime closed the WebSocket itself.
        ClosedLocally => "closed_locally",
        /// The socket was already closed before it was used.
        NotConnected => "not_connected",
        /// The upgrade or request was rejected with an HTTP status.
        HttpStatus => "http_status",
        /// A WebSocket protocol violation or an undecodable frame.
        Protocol => "protocol",
        /// The WebSocket request could not be built.
        Configuration => "configuration",
        /// A failure that maps onto none of the other kinds.
        Other => "other",
    }

    /// Why a WebSocket-capable model call was carried by the HTTP fallback
    pub enum ModelCallWebSocketFallbackReason {
        /// The WebSocket connection could not be established.
        ConnectFailed => "connect_failed",
        /// No usable WebSocket connection was available for the request.
        ConnectionUnavailable => "connection_unavailable",
        /// Sending the request over the WebSocket failed.
        SendFailed => "send_failed",
        /// The WebSocket returned a retryable API error.
        ApiError => "api_error",
        /// The WebSocket transport failed before any output reached the consumer.
        TransportFailed => "transport_failed",
    }

    /// For HTTP 400 failures only: whether the response carried a structured CAPI error envelope (structured_error, a deterministic validation failure) or no error body (bodyless, the transient gateway/proxy signature). Absent for non-400 failures.
    pub enum ModelCallFailureBadRequestKind {
        /// The 400 response carried no error body (transient gateway/proxy signature).
        Bodyless => "bodyless",
        /// The 400 response carried a structured CAPI error envelope (deterministic validation failure).
        StructuredError => "structured_error",
    }

    /// Boundary that produced a model call failure
    pub enum ModelCallFailureKind {
        /// The provider returned an API error response.
        Api => "api",
        /// The request transport failed before a usable API response completed.
        Transport => "transport",
    }

    /// Bounded product-state failure classified before telemetry projection.
    pub(crate) enum ModelCallProductStateError {
        /// A Responses input item belongs to a different transport connection.
        InputItemConnectionMismatch => "input_item_connection_mismatch",
    }

    /// Where the failed model call originated
    pub enum ModelCallFailureSource {
        /// Model call from the top-level agent.
        TopLevel => "top_level",
        /// Model call from a sub-agent.
        Subagent => "subagent",
        /// Model call from MCP sampling.
        McpSampling => "mcp_sampling",
    }

    /// Final bounded result of one logical model operation after its internal retry loop settles
    pub enum ModelCallFinalResult {
        /// The final attempt succeeded.
        Success => "success",
        /// The final attempt failed with HTTP 400.
        Http400 => "http_400",
        /// The final attempt failed with HTTP 413.
        Http413 => "http_413",
        /// The final attempt failed with HTTP 429.
        Http429 => "http_429",
        /// The final attempt failed with another HTTP 4xx status.
        Http4xx => "http_4xx",
        /// The final attempt failed with an HTTP 5xx status.
        Http5xx => "http_5xx",
        /// The final attempt failed in the request transport.
        TransportError => "transport_error",
        /// The final attempt failed without another bounded classification.
        OtherError => "other_error",
    }

    /// Final outcome of one logical model dispatch after response acceptance processing
    pub enum ModelCallFinishedOutcome {
        /// The provider response was accepted for continued agent processing.
        Success => "success",
        /// The dispatch ended with a provider or transport error.
        Error => "error",
        /// The dispatch was cancelled before an accepted response was produced.
        Cancelled => "cancelled",
        /// The provider response was rejected during post-response acceptance processing.
        Rejected => "rejected",
    }

    /// Finite reason code describing why the current turn was aborted
    pub enum AbortReason {
        /// The local user requested the abort, for example by pressing Ctrl+C in the CLI.
        UserInitiated => "user_initiated",
        /// A remote command requested the abort.
        RemoteCommand => "remote_command",
        /// An MCP server delivered a user.abort notification.
        UserAbort => "user_abort",
        /// Autopilot stopped the run because the active objective reached its user-set --max-ai-credits limit.
        AutopilotCreditLimit => "autopilot_credit_limit",
    }

    /// Configuration source: user, workspace, plugin, builtin, managed, or account
    pub enum McpServerSource {
        /// Server configured in the user's global MCP configuration.
        User => "user",
        /// Server configured by the current workspace.
        Workspace => "workspace",
        /// Server contributed by an installed plugin.
        Plugin => "plugin",
        /// Server bundled with the runtime.
        Builtin => "builtin",
        /// Server supplied by a trusted host-managed catalog.
        Managed => "managed",
        /// Server contributed by a signed-in account; enablement and organization policy still apply.
        Account => "account",
    }

    /// Transport mechanism: stdio, http, sse (deprecated), or memory (in-process MCP server)
    pub enum McpServerTransport {
        /// Server communicates over stdio with a local child process.
        Stdio => "stdio",
        /// Server communicates over streamable HTTP.
        Http => "http",
        /// Server communicates over Server-Sent Events (deprecated).
        Sse => "sse",
        /// Server is backed by an in-memory runtime implementation.
        Memory => "memory",
    }

    /// Allowed values for the `ToolExecutionStartToolDescriptionMetaUIVisibility` enumeration.
    pub enum ToolExecutionStartToolDescriptionMetaUIVisibility {
        /// Tool is callable by the model (LLM tool surface)
        Model => "model",
        /// Tool is callable by the MCP App view (iframe) via session.mcp.apps.callTool
        App => "app",
    }

    /// Shell output source. Terminal output has no separate stdout/stderr attribution.
    pub enum ToolShellOutputStream {
        /// Output from the shell command's standard output stream. This is the default when stream is omitted.
        Stdout => "stdout",
        /// Output from the shell command's standard error stream.
        Stderr => "stderr",
        /// Inherently merged output that cannot be attributed separately to stdout or stderr.
        Terminal => "terminal",
    }
}

/// Kind of file mutation committed by a built-in editing tool.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum ToolExecutionCompleteFileEditKind {
    /// A file was created.
    Create,
    /// A file was written by an edit operation.
    Edit,
    /// A file was deleted.
    Delete,
    /// An unrecognized operation kind, retaining its wire value.
    Unknown(String),
}
impl Default for ToolExecutionCompleteFileEditKind {
    fn default() -> Self {
        Self::Unknown("unknown".to_owned())
    }
}
impl From<String> for ToolExecutionCompleteFileEditKind {
    fn from(value: String) -> Self {
        match value.as_str() {
            "create" => Self::Create,
            "edit" => Self::Edit,
            "delete" => Self::Delete,
            _ => Self::Unknown(value),
        }
    }
}
impl From<ToolExecutionCompleteFileEditKind> for String {
    fn from(value: ToolExecutionCompleteFileEditKind) -> Self {
        match value {
            ToolExecutionCompleteFileEditKind::Create => "create".to_owned(),
            ToolExecutionCompleteFileEditKind::Edit => "edit".to_owned(),
            ToolExecutionCompleteFileEditKind::Delete => "delete".to_owned(),
            ToolExecutionCompleteFileEditKind::Unknown(value) => value,
        }
    }
}

closed_enum! {
    /// Binary result type discriminator. Use "image" for images and "resource" for other binary data.
    pub enum PersistedBinaryImageType {
        /// Binary image data.
        Image => "image",
        /// Other binary resource data.
        Resource => "resource",
    }

    /// Why the binary data is absent: it exceeded the inline size limit, its asset was unavailable, or its image format was unsupported
    pub enum OmittedBinaryOmittedReason {
        /// Bytes exceeded the session's inline size limit.
        TooLarge => "too_large",
        /// The referenced binary asset could not be found (e.g. a truncated log).
        AssetUnavailable => "asset_unavailable",
        /// The image format or MIME label is not accepted by the model.
        UnsupportedFormat => "unsupported_format",
    }

    /// Binary result type discriminator. Use "image" for images and "resource" for other binary data.
    pub enum OmittedBinaryType {
        /// Binary image data.
        Image => "image",
        /// Other binary resource data.
        Resource => "resource",
    }

    /// Binary result type discriminator. Use "image" for images and "resource" for other binary data.
    pub enum BinaryAssetReferenceType {
        /// Binary image data.
        Image => "image",
        /// Other binary resource data.
        Resource => "resource",
    }
}

/// A model-facing binary result as persisted: full inline data, a size-omitted marker, or a deduplicated asset reference
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PersistedBinaryResult {
    PersistedBinaryImage(PersistedBinaryImage),
    OmittedBinaryResult(OmittedBinaryResult),
    BinaryAssetReference(BinaryAssetReference),
}

constant_enum! {
    /// Content block type discriminator
    pub enum ToolExecutionCompleteContentTextType { Text => "text" }

    /// Content block type discriminator
    pub enum ToolExecutionCompleteContentShellExitType { ShellExit => "shell_exit" }

    /// Content block type discriminator
    pub enum ToolExecutionCompleteContentImageType { Image => "image" }

    /// Content block type discriminator
    pub enum ToolExecutionCompleteContentAudioType { Audio => "audio" }
}

closed_enum! {
    /// Theme variant this icon is intended for
    pub enum ToolExecutionCompleteContentResourceLinkIconTheme {
        /// Icon intended for light themes.
        Light => "light",
        /// Icon intended for dark themes.
        Dark => "dark",
    }
}

constant_enum! {
    /// Content block type discriminator
    pub enum ToolExecutionCompleteContentResourceLinkType { ResourceLink => "resource_link" }
}

/// The embedded resource contents, either text or base64-encoded binary
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ToolExecutionCompleteContentResourceDetails {
    EmbeddedTextResourceContents(EmbeddedTextResourceContents),
    EmbeddedBlobResourceContents(EmbeddedBlobResourceContents),
}

constant_enum! {
    /// Content block type discriminator
    pub enum ToolExecutionCompleteContentResourceType { Resource => "resource" }
}

/// A content block within a tool result, which may be text, terminal output, image, audio, or a resource
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ToolExecutionCompleteContent {
    Text(ToolExecutionCompleteContentText),
    ShellExit(ToolExecutionCompleteContentShellExit),
    Image(ToolExecutionCompleteContentImage),
    Audio(ToolExecutionCompleteContentAudio),
    ResourceLink(ToolExecutionCompleteContentResourceLink),
    Resource(ToolExecutionCompleteContentResource),
}

closed_enum! {
    /// Allowed values for the `ToolExecutionCompleteToolDescriptionMetaUIVisibility` enumeration.
    pub enum ToolExecutionCompleteToolDescriptionMetaUIVisibility {
        /// Tool is callable by the model (LLM tool surface)
        Model => "model",
        /// Tool is callable by the MCP App view (iframe) via session.mcp.apps.callTool
        App => "app",
    }

    /// What triggered the skill invocation: `user-invoked` (explicit user action, such as via a slash command or UI affordance), `agent-invoked` (agent requested the skill), or `context-load` (loaded as part of another context, such as preloading skills configured on a custom agent or subagent)
    pub enum SkillInvokedTrigger {
        /// Skill invocation requested explicitly by the user, such as via a slash command or UI affordance.
        UserInvoked => "user-invoked",
        /// Skill invocation requested by the agent.
        AgentInvoked => "agent-invoked",
        /// Skill content loaded as part of another context, such as a configured custom agent or subagent.
        ContextLoad => "context-load",
    }

    /// Process-containment backend selected for the host platform
    pub enum SandboxBackend {
        /// Apple Seatbelt process sandbox.
        Seatbelt => "seatbelt",
        /// Linux Bubblewrap process sandbox.
        Bubblewrap => "bubblewrap",
        /// Windows ProcessContainer sandbox.
        ProcessContainer => "process_container",
        /// No supported process-containment backend is available.
        Unsupported => "unsupported",
    }

    /// Customer-controllable sandbox governance area
    pub enum SandboxControl {
        /// Process containment and sandbox spawn behavior.
        Process => "process",
        /// Filesystem read, write, and deny policy.
        Filesystem => "filesystem",
        /// Outbound and local-network access policy.
        Network => "network",
        /// Selection of the sandbox or built-in enforcement route.
        Routing => "routing",
        /// Decisions to run outside the process sandbox, whether requested by the model or resolved by a person.
        Bypass => "bypass",
        /// Credential and keychain capability injection.
        Credentials => "credentials",
        /// Host-platform and backend support behavior.
        Platform => "platform",
    }

    /// Finite reason why sandbox enforcement is weaker than configured
    pub enum SandboxDegradationReason {
        /// The selected backend cannot enforce per-path deny rules.
        DeniedPathsUnsupported => "denied_paths_unsupported",
        /// The host platform has no supported process-containment backend.
        UnsupportedPlatform => "unsupported_platform",
    }

    /// Runtime boundary that enforced or routed a sandbox decision
    pub enum SandboxEnforcementPoint {
        /// Shell command process containment.
        Shell => "shell",
        /// Built-in filesystem policy enforcement.
        BuiltinFilesystem => "builtin_filesystem",
        /// Search-tool sandbox or policy enforcement.
        Search => "search",
        /// Web-fetch network policy enforcement.
        WebFetch => "web_fetch",
        /// Model Context Protocol server routing.
        Mcp => "mcp",
        /// Language server process routing.
        Lsp => "lsp",
    }
}

constant_enum! {
    /// Sandbox decision variant discriminator.
    pub enum SandboxDecisionDataPolicyResolvedKind { PolicyResolved => "policy_resolved" }
}

closed_enum! {
    /// Sandbox control whose value the enterprise-managed policy decided
    pub enum SandboxManagedControl {
        /// The managed policy forced the sandbox on.
        Enabled => "enabled",
        /// The managed policy forbade per-command sandbox bypass.
        AllowBypass => "allow_bypass",
    }

    /// Finite result of a sandbox decision. Each `SandboxDecisionData` variant uses a disjoint subset: `policy_resolved` is `resolved | degraded`, `spawn_completed` and `permissive_retry_completed` are `succeeded | failed`, `enforcement_state` is `engaged | inactive | failed`, `access_denied` is `denied`, `access_recorded` is `allowed`, and escalation decisions are `approved | declined`.
    pub enum SandboxOutcome {
        /// The sandbox policy resolved successfully. Describes configuration only and makes no claim that a backend engaged.
        Resolved => "resolved",
        /// No sandbox governed the workload.
        Inactive => "inactive",
        /// A runtime-owned containment backend accepted the workload. Evidence of engagement, not of verified containment for the workload's lifetime.
        Engaged => "engaged",
        /// The sandbox operation completed successfully.
        Succeeded => "succeeded",
        /// The sandbox operation failed.
        Failed => "failed",
        /// The sandbox is active with one or more controls weakened by platform limitations or an explicitly selected relaxed mode.
        Degraded => "degraded",
        /// An enforcement check refused the requested access.
        Denied => "denied",
        /// A request to run outside the process sandbox was granted.
        Approved => "approved",
        /// A request to run outside the process sandbox was not granted.
        Declined => "declined",
        /// Permissive learning mode recorded an access the enforced policy would have refused, and allowed it.
        Allowed => "allowed",
    }

    /// Host operating-system family used for sandbox enforcement
    pub enum SandboxPlatform {
        /// Apple macOS host.
        Macos => "macos",
        /// Linux host.
        Linux => "linux",
        /// Microsoft Windows host.
        Windows => "windows",
        /// Host platform outside the explicitly supported families.
        Other => "other",
    }

    /// Origin of the effective sandbox policy
    pub enum SandboxPolicySource {
        /// Runtime default sandbox policy.
        DefaultPolicy => "default_policy",
        /// User-configured sandbox policy merged with runtime-required grants.
        UserPolicy => "user_policy",
    }

    /// Bounded classification of effective sandbox proxy routing
    pub enum SandboxProxyMode {
        /// No sandbox proxy is configured.
        None => "none",
        /// Traffic routes through a loopback proxy.
        Loopback => "loopback",
        /// Traffic routes through a non-loopback proxy endpoint.
        External => "external",
    }
}

constant_enum! {
    /// Sandbox decision variant discriminator.
    pub enum SandboxDecisionDataSpawnCompletedKind { SpawnCompleted => "spawn_completed" }
}

closed_enum! {
    /// Runtime observation backing an enforcement-state or denial claim. Absent on `enforcement_state` when no observation backs the state.
    pub enum SandboxAttestation {
        /// A containment backend accepted and applied the spawn request.
        SpawnSucceeded => "spawn_succeeded",
        /// The spawn was refused for lack of a usable containment backend.
        Unsupported => "unsupported",
        /// A runtime-owned policy check ran and returned a verdict. Attests the check, not that the caller honoured it.
        BuiltinPolicyChecked => "builtin_policy_checked",
    }
}

constant_enum! {
    /// Sandbox decision variant discriminator.
    pub enum SandboxDecisionDataEnforcementStateKind { EnforcementState => "enforcement_state" }
}

closed_enum! {
    /// How strong the evidence behind a denial is. A denial the sandbox itself recorded is a fact; one inferred from a command's output text is a judgement, and an analysis that cannot tell them apart will treat a false positive as enforcement.
    pub enum SandboxDenialConfidence {
        /// The sandbox's own denial capture recorded the refused access. The strongest evidence available: the kernel observed it, not the runtime.
        Captured => "captured",
        /// The command named a path that the effective policy independently denies. No capture confirmed it, but the policy did.
        PolicyCorroborated => "policy_corroborated",
        /// The failure carried a fingerprint the sandbox itself emits, so the sandbox is known to have refused something even though the resource was not confirmed.
        SandboxReported => "sandbox_reported",
        /// Classified from the command's own output text alone. The weakest evidence: a command that merely prints sandbox-like wording reaches this level.
        OutputClassified => "output_classified",
    }

    /// Bounded class of access an enforcement check refused. Raw resources, commands, and process names accompany it only when content capture is enabled; diagnostic text and matched rules are never exported.
    pub enum SandboxDenialClass {
        /// A read was refused because the effective policy does not grant it.
        FilesystemRead => "filesystem_read",
        /// A write was refused. Distinct from `filesystem_read` because a read-only grant denies writes to a path it otherwise permits.
        FilesystemWrite => "filesystem_write",
        /// A process could not start because the sandbox refused a required process-scoped resource. Currently emitted for the Windows MSYS `BaseNamedObjects` fork failure confirmed by learning-mode capture.
        ProcessStartup => "process_startup",
        /// Windows registry access was refused and correlated with capture evidence.
        RegistryAccess => "registry_access",
        /// Windows ALPC or RPC access was refused and correlated with capture evidence.
        IpcAccess => "ipc_access",
        /// Access to another Windows process was refused and correlated with capture evidence.
        ProcessAccess => "process_access",
        /// Windows job-object access was refused and correlated with capture evidence.
        JobAccess => "job_access",
        /// Windows UI-handle access was refused and correlated with capture evidence.
        UiAccess => "ui_access",
        /// Windows service-control-manager access was refused and correlated with capture evidence.
        ServiceAccess => "service_access",
        /// An outbound connection was refused by `network.allowOutbound`.
        NetworkOutbound => "network_outbound",
        /// A connection to a local or loopback destination was refused by `network.allowLocalNetwork`.
        NetworkLocal => "network_local",
        /// A destination was refused by the sandbox host allow/deny rules.
        NetworkHost => "network_host",
        /// The sandbox's denial capture recorded a refusal its record does not attribute to a more specific control: an unclassified resource (registry, COM, section object) or an AppContainer capability with no network meaning. Deliberately generic — the capture proves the denial happened, and naming a narrower class than the record supports would be a guess.
        OtherAccess => "other_access",
    }
}

constant_enum! {
    /// Sandbox decision variant discriminator.
    pub enum SandboxDecisionDataAccessDeniedKind { AccessDenied => "access_denied" }

    /// Sandbox decision variant discriminator.
    pub enum SandboxDecisionDataAccessRecordedKind { AccessRecorded => "access_recorded" }
}

closed_enum! {
    /// Why a sandboxed run recorded and allowed its process-container access checks instead of enforcing them.
    pub enum SandboxPermissiveSource {
        /// A person approved the permissive retry for this command after a sandboxed attempt was blocked.
        ApprovedRetry => "approved_retry",
        /// Device-managed policy (`sandbox.learningMode: "allow"`) starts sandboxed shell commands in permissive learning mode.
        Policy => "policy",
    }
}

constant_enum! {
    /// Sandbox decision variant discriminator.
    pub enum SandboxDecisionDataBypassDecidedKind { BypassDecided => "bypass_decided" }
}

closed_enum! {
    /// Where a request to run outside the process sandbox originated. Orthogonal to the outcome: the same verdict means a different thing depending on where the request came from.
    pub enum SandboxBypassSource {
        /// No longer produced. The model could once ask for a bypass in the tool call itself; no tool exposes that parameter now. Retained so historical events still deserialize.
        ModelRequested => "model_requested",
        /// The runtime raised the prompt itself — either after a sandboxed attempt looked blocked, or before a run the sandbox cannot enforce at all, such as a detached command — and a person answered it. In the second case nothing had executed when the decision was made.
        UserPrompted => "user_prompted",
        /// The runtime raised the prompt itself — after a sandboxed attempt looked blocked, or before a run it cannot enforce — but the permission flow produced no confirmed human answer. This includes unavailable or unreadable prompts, cancellation, and automated rule, hook, or content-exclusion denials.
        PromptUnavailable => "prompt_unavailable",
    }
}

constant_enum! {
    /// Sandbox decision variant discriminator.
    pub enum SandboxDecisionDataPermissiveRetryDecidedKind { PermissiveRetryDecided => "permissive_retry_decided" }

    /// Sandbox decision variant discriminator.
    pub enum SandboxDecisionDataPermissiveRetryCompletedKind { PermissiveRetryCompleted => "permissive_retry_completed" }
}

/// Payload of `sandbox.decision`, a bounded governance record of what the process sandbox was configured to do and whether it took effect. Discriminated by `kind`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SandboxDecisionData {
    PolicyResolved(SandboxDecisionDataPolicyResolved),
    SpawnCompleted(SandboxDecisionDataSpawnCompleted),
    EnforcementState(SandboxDecisionDataEnforcementState),
    AccessDenied(SandboxDecisionDataAccessDenied),
    AccessRecorded(SandboxDecisionDataAccessRecorded),
    BypassDecided(SandboxDecisionDataBypassDecided),
    PermissiveRetryDecided(SandboxDecisionDataPermissiveRetryDecided),
    PermissiveRetryCompleted(SandboxDecisionDataPermissiveRetryCompleted),
}

closed_enum! {
    /// Authority or runtime mechanism responsible for sub-agent model selection.
    pub enum SubagentModelSelectionSource {
        /// Explicit model supplied by the parent agent on the task call and selected for dispatch.
        ExplicitOverride => "explicit_override",
        /// Required model policy configured for the sub-agent.
        ConfiguredRequired => "configured_required",
        /// Non-required model preference configured for the sub-agent.
        ConfiguredPreference => "configured_preference",
        /// Complementary-model default selected for the sub-agent.
        ComplementaryDefault => "complementary_default",
        /// Model inherited from the parent session.
        SessionInheritance => "session_inheritance",
        /// Default model declared by the agent definition.
        AgentDefinitionDefault => "agent_definition_default",
        /// Runtime policy, Auto mode, or an experiment selected the model.
        RuntimePolicy => "runtime_policy",
    }

    /// Where the model input for a task-tool sub-agent came from.
    pub enum SubagentTaskModelSource {
        /// The spawning agent supplied the task tool's model argument.
        TaskArgument => "task_argument",
        /// The task omitted a model and the per-sub-agent settings entry supplied a concrete one.
        SubagentConfiguration => "subagent_configuration",
        /// The task omitted a model and the user-defined custom agent's definition supplied one.
        CustomAgentDefinition => "custom_agent_definition",
        /// Neither the task call, the per-sub-agent settings entry, nor a custom agent definition supplied a model.
        Unset => "unset",
    }

    /// Binary asset type discriminator. Use "image" for images and "resource" otherwise.
    pub enum BinaryAssetType {
        /// Binary image data.
        Image => "image",
        /// Other binary resource data.
        Resource => "resource",
    }

    /// Message role: "system" for system prompts, "developer" for developer-injected instructions
    pub enum SystemMessageRole {
        /// System prompt message.
        System => "system",
        /// Developer instruction message.
        Developer => "developer",
    }

    /// Authority responsible for an instruction update
    pub enum InstructionUpdateAuthority {
        /// The runtime generated the instruction.
        Runtime => "runtime",
        /// The SDK host supplied the instruction.
        Host => "host",
        /// Managed policy supplied the instruction.
        ManagedPolicy => "managedPolicy",
    }

    /// Earliest legal insertion boundary for an instruction update
    pub enum InstructionUpdateBoundary {
        /// Insert after the current tool-result run and before the next model request.
        AfterToolResults => "afterToolResults",
        /// Insert immediately before the next model request at a provider-legal boundary.
        NextModelRequest => "nextModelRequest",
    }

    /// Deterministic behavior when the active provider cannot represent the requested update
    pub enum InstructionUpdateFallback {
        /// Rebuild the leading system prompt rather than silently dropping the update.
        RebuildSystemPrompt => "rebuildSystemPrompt",
        /// Reject the update without changing authoritative instructions.
        Reject => "reject",
    }

    /// How long an instruction update remains authoritative
    pub enum InstructionUpdateLifetime {
        /// Persists in event order across replay, resume, rewind, fork, and compaction.
        Persistent => "persistent",
        /// Applies only to the current turn and is not restored from durable history.
        Turn => "turn",
    }
}

constant_enum! {
    /// Assisted Permissions assessment outcome discriminator.
    pub enum AssistedApprovalAssessmentUnavailableStatus { Unavailable => "unavailable" }

    /// Assisted Permissions assessment outcome discriminator.
    pub enum AssistedApprovalAssessmentNotRunStatus { NotRun => "not-run" }

    /// Assisted Permissions assessment outcome discriminator.
    pub enum AssistedApprovalAssessmentExcludedStatus { Excluded => "excluded" }
}

experimental_wire! { closed_enum;
    /// Usable verdict returned by the Assisted Permissions judge.
    pub enum AssistedApprovalCompletedRecommendation {
        /// The judge recommends automatic approval.
        Approve => "approve",
        /// The judge requires an explicit permission decision.
        RequireApproval => "requireApproval",
    }
}

constant_enum! {
    /// Assisted Permissions assessment outcome discriminator.
    pub enum AssistedApprovalAssessmentCompletedStatus { Completed => "completed" }

    /// Assisted Permissions assessment outcome discriminator.
    pub enum AssistedApprovalAssessmentFailedStatus { Failed => "failed" }
}

/// Canonical runtime-owned Assisted Permissions assessment for one permission request. This assessment is advisory; `permission.completed` remains the authoritative final permission decision.
#[doc = experimental_type_docs!()]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AssistedApprovalAssessment {
    Unavailable(AssistedApprovalAssessmentUnavailable),
    NotRun(AssistedApprovalAssessmentNotRun),
    Excluded(AssistedApprovalAssessmentExcluded),
    Completed(AssistedApprovalAssessmentCompleted),
    Failed(AssistedApprovalAssessmentFailed),
}

constant_enum! {
    /// Permission kind discriminator
    pub enum PermissionRequestShellKind { Shell => "shell" }
}

closed_enum! {
    /// Access a sandbox path grant confers
    pub enum PermissionSandboxPathGrantAccess {
        /// Read access: the path is added to readonlyPaths.
        Read => "read",
        /// Read and write access: the path is added to readwritePaths.
        ReadWrite => "readWrite",
    }
}

constant_enum! {
    /// Permission kind discriminator
    pub enum PermissionRequestWriteKind { Write => "write" }

    /// Permission kind discriminator
    pub enum PermissionRequestReadKind { Read => "read" }

    /// Permission kind discriminator
    pub enum PermissionRequestMcpKind { Mcp => "mcp" }
}

experimental_wire! { closed_enum;
    /// Advisory recommendation the runtime attaches to a permission request whose origin it can vouch for by construction. Unlike the auto-approval judge this does not depend on auto mode and does not evaluate what the tool call does; its absence simply means the runtime has no opinion and the request follows the host's normal approval flow.
    pub enum PermissionRecommendation {
        /// The runtime vouches for the request's origin and recommends approving it without prompting. The host still owns the decision and may deny it; deny rules, managed policy, and the auto-approval safety judge all outrank this recommendation.
        Approve => "approve",
    }
}

constant_enum! {
    /// Permission kind discriminator
    pub enum PermissionRequestUrlKind { Url => "url" }
}

closed_enum! {
    /// Whether this is a store or vote memory operation
    pub enum PermissionRequestMemoryAction {
        /// Store a new memory.
        Store => "store",
        /// Vote on an existing memory.
        Vote => "vote",
    }

    /// Stage that produced this attribution.
    pub enum PermissionApprovalEvaluationEvaluationStage {
        /// The attribution stage is unknown.
        UnknownValue => "unknown",
        /// The request resolved before assisted-approval evaluation.
        NotReached => "not_reached",
        /// A runtime gate skipped the judge.
        PreJudge => "pre_judge",
        /// The judge interface produced the evaluation.
        Judge => "judge",
        /// A cached recommendation or another request's outcome was reused.
        Reuse => "reuse",
    }

    /// Status of the local judge interface, not proof of a model network call.
    pub enum PermissionApprovalEvaluationJudgeStatus {
        /// No authoritative attribution is available.
        UnknownValue => "unknown",
        /// This evaluation did not invoke the judge interface.
        NotCalled => "not_called",
        /// The judge interface returned a usable verdict.
        Completed => "completed",
        /// The judge interface returned an error.
        Failed => "failed",
        /// This evaluation reused a cached recommendation.
        Cached => "cached",
        /// This request inherited another decision without local judge attribution.
        Inherited => "inherited",
    }

    /// Machine-readable runtime gate reason, never a command, path or human rationale.
    pub enum PermissionApprovalEvaluationReasonCode {
        /// Attribution is missing or outside the supported vocabulary.
        UnknownValue => "unknown",
        /// The request resolved before assisted-approval evaluation.
        NotReached => "not-reached",
        /// Assisted approval was inactive for this request.
        Inactive => "inactive",
        /// The judge was skipped because authorization extraction could not safely establish a complete recent history.
        AuthorizationHistoryIncomplete => "authorization-history-incomplete",
        /// Managed policy required a human decision.
        ManagedApprovalRequired => "managed-approval-required",
        /// An extension capability grant required explicit user consent.
        ExtensionPermissionAccess => "extension-permission-access",
        /// The request asked to bypass sandbox restrictions.
        SandboxBypass => "sandbox-bypass",
        /// An action field exceeded the judge input limit.
        ActionTooLong => "action-too-long",
        /// The action would grant login or privilege to whoever holds a key, which always requires explicit approval.
        CredentialMinting => "credential-minting",
        /// An automation started the turn, and the command would use a live credential from a credential store, which requires explicit approval.
        CredentialExposure => "credential-exposure",
        /// The script path was not authorized for inspection.
        PathNotAuthorized => "path-not-authorized",
        /// A code source was excluded from review by content exclusion policy.
        ContentExcluded => "content-excluded",
        /// The script working directory was invalid.
        InvalidWorkingDirectory => "invalid-working-directory",
        /// The script snapshot could not be read.
        Unreadable => "unreadable",
        /// The script path was not a regular file.
        NotRegularFile => "not-regular-file",
        /// The script snapshot exceeded the size limit.
        TooLarge => "too-large",
        /// The script snapshot was not UTF-8.
        NonUtf8 => "non-utf8",
        /// The script interpreter could not be inspected.
        InterpreterUnavailable => "interpreter-unavailable",
        /// The interpreter snapshot exceeded the size limit.
        InterpreterTooLarge => "interpreter-too-large",
        /// The shell environment could not be reviewed.
        ShellEnvironmentUnreviewable => "shell-environment-unreviewable",
        /// A script path could not be represented for review.
        UnrepresentablePath => "unrepresentable-path",
        /// An interpreter wrapped a script that could not be reviewed.
        InterpreterWrappedScript => "interpreter-wrapped-script",
        /// The script invocation could not be reviewed.
        UnreviewableScriptInvocation => "unreviewable-script-invocation",
        /// The script argument binding could not be reviewed.
        ArgumentBindingUnreviewable => "argument-binding-unreviewable",
        /// The shell command could not be analyzed for execution evidence.
        UnsupportedCommandShape => "unsupported-command-shape",
        /// The shell command used a code source that cannot be bound for review.
        UnsupportedSource => "unsupported-source",
        /// The shell command used a code source computed at run time.
        DynamicSource => "dynamic-source",
        /// The shell command referenced more code sources than can be reviewed.
        TooManySources => "too-many-sources",
        /// A code-bearing executable could not be inspected.
        ExecutableUnavailable => "executable-unavailable",
        /// A code-bearing executable exceeded the binding size limit.
        ExecutableTooLarge => "executable-too-large",
        /// The script review metadata was malformed.
        MalformedScriptActionReview => "malformed-script-action-review",
        /// The script snapshot manifest was malformed.
        MalformedScriptActionManifest => "malformed-script-action-manifest",
        /// Script review was unavailable.
        Unavailable => "unavailable",
        /// The judge interface returned a usable verdict.
        JudgeVerdict => "judge-verdict",
        /// The judge interface returned an error.
        JudgeError => "judge-error",
        /// The fully assembled judge request exceeded the selected model's input capacity after reserving output headroom.
        JudgeContextTooLarge => "judge-context-too-large",
        /// The request inherited an outcome from another decision.
        Inherited => "inherited",
    }
}

experimental_wire! { closed_enum;
    /// Why the assisted-approval judge produced no usable recommendation. Present only alongside an `error` recommendation, where the human-readable reason is a fixed string and therefore cannot distinguish these cases. Intended to make a judge failure reportable by a consumer that has no access to the host's logs.
    pub enum AssistedApprovalJudgeFailureReason {
        /// The judge model call exceeded its deadline.
        Timeout => "timeout",
        /// The judge model call was cancelled before it returned.
        Abort => "abort",
        /// The judge model call completed but returned no content.
        EmptyResponse => "empty_response",
        /// The judge model call failed (for example a transport, authentication, or rate-limit error).
        ModelError => "model_error",
        /// The judge model replied, but the reply carried no ALLOW/DENY verdict.
        ParseError => "parse_error",
    }

    /// Outcome of the assisted-approval safety judge for a permission request. Present only in assisted mode; its absence means the judge did not evaluate the request.
    pub enum AssistedApprovalRecommendation {
        /// The judge evaluated the request and recommends automatically approving it.
        Approve => "approve",
        /// The judge evaluated the request and does not recommend automatically approving it; explicit approval is required. Whether that means prompting, denying, or something else is the consumer's decision.
        RequireApproval => "requireApproval",
        /// Assisted mode is enabled, but this request category is never automatically approvable (for example, sandbox-bypass requests), so the judge was not consulted.
        Excluded => "excluded",
        /// The judge was consulted but did not return a usable recommendation, so the request requires explicit approval.
        Error => "error",
    }
}

closed_enum! {
    /// Vote direction (vote only)
    pub enum PermissionRequestMemoryDirection {
        /// Vote that the memory is useful or accurate.
        Upvote => "upvote",
        /// Vote that the memory is incorrect or outdated.
        Downvote => "downvote",
    }
}

constant_enum! {
    /// Permission kind discriminator
    pub enum PermissionRequestMemoryKind { Memory => "memory" }
}

closed_enum! {
    /// Scope of a stored memory.
    pub enum PermissionRequestMemoryScope {
        /// Store the memory for the current repository.
        Repository => "repository",
        /// Store the memory for the current user.
        User => "user",
    }
}

constant_enum! {
    /// Permission kind discriminator
    pub enum PermissionRequestCustomToolKind { CustomTool => "custom-tool" }

    /// Permission kind discriminator
    pub enum PermissionRequestHookKind { Hook => "hook" }

    /// Permission kind discriminator
    pub enum PermissionRequestExtensionManagementKind { ExtensionManagement => "extension-management" }

    /// Permission kind discriminator
    pub enum PermissionRequestWorkflowKind { Workflow => "workflow" }
}

closed_enum! {
    /// Operation gated by a workflow permission request.
    pub enum WorkflowPermissionOperation {
        /// Running a registered workflow, which spends subagents, active time, and AI credits under the approved limits.
        Run => "run",
        /// Authoring a workflow, which writes JavaScript into a session-scoped extension and loads it.
        Author => "author",
    }
}

constant_enum! {
    /// Permission kind discriminator
    pub enum PermissionRequestExtensionLaunchKind { ExtensionLaunch => "extension-launch" }

    /// Permission kind discriminator
    pub enum PermissionRequestExtensionEnvAccessKind { ExtensionEnvAccess => "extension-env-access" }
}

/// Details of the permission being requested
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PermissionRequest {
    Shell(PermissionRequestShell),
    Write(PermissionRequestWrite),
    Read(PermissionRequestRead),
    Mcp(PermissionRequestMcp),
    Url(PermissionRequestUrl),
    Memory(PermissionRequestMemory),
    CustomTool(PermissionRequestCustomTool),
    Hook(PermissionRequestHook),
    ExtensionManagement(PermissionRequestExtensionManagement),
    Workflow(PermissionRequestWorkflow),
    ExtensionLaunch(PermissionRequestExtensionLaunch),
    ExtensionEnvAccess(PermissionRequestExtensionEnvAccess),
}

constant_enum! {
    /// Prompt kind discriminator
    pub enum PermissionPromptRequestCommandsKind { Commands => "commands" }

    /// Prompt kind discriminator
    pub enum PermissionPromptRequestWriteKind { Write => "write" }

    /// Prompt kind discriminator
    pub enum PermissionPromptRequestReadKind { Read => "read" }

    /// Prompt kind discriminator
    pub enum PermissionPromptRequestMcpKind { Mcp => "mcp" }

    /// Prompt kind discriminator
    pub enum PermissionPromptRequestUrlKind { Url => "url" }

    /// Prompt kind discriminator
    pub enum PermissionPromptRequestMemoryKind { Memory => "memory" }

    /// Prompt kind discriminator
    pub enum PermissionPromptRequestCustomToolKind { CustomTool => "custom-tool" }
}

closed_enum! {
    /// Underlying permission kind that needs path approval
    pub enum PermissionPromptRequestPathAccessKind {
        /// Read access to a filesystem path.
        Read => "read",
        /// Shell command access involving a filesystem path.
        Shell => "shell",
        /// Write access to a filesystem path.
        Write => "write",
    }
}

constant_enum! {
    /// Prompt kind discriminator
    pub enum PermissionPromptRequestPathKind { Path => "path" }

    /// Prompt kind discriminator
    pub enum PermissionPromptRequestHookKind { Hook => "hook" }

    /// Prompt kind discriminator
    pub enum PermissionPromptRequestExtensionManagementKind { ExtensionManagement => "extension-management" }

    /// Prompt kind discriminator
    pub enum PermissionPromptRequestWorkflowKind { Workflow => "workflow" }

    /// Prompt kind discriminator
    pub enum PermissionPromptRequestExtensionLaunchKind { ExtensionLaunch => "extension-launch" }

    /// Prompt kind discriminator
    pub enum PermissionPromptRequestExtensionEnvAccessKind { ExtensionEnvAccess => "extension-env-access" }
}

/// Derived user-facing permission prompt details for UI consumers
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PermissionPromptRequest {
    Commands(PermissionPromptRequestCommands),
    Write(PermissionPromptRequestWrite),
    Read(PermissionPromptRequestRead),
    Mcp(PermissionPromptRequestMcp),
    Url(PermissionPromptRequestUrl),
    Memory(PermissionPromptRequestMemory),
    CustomTool(PermissionPromptRequestCustomTool),
    Path(PermissionPromptRequestPath),
    Hook(PermissionPromptRequestHook),
    ExtensionManagement(PermissionPromptRequestExtensionManagement),
    Workflow(PermissionPromptRequestWorkflow),
    ExtensionLaunch(PermissionPromptRequestExtensionLaunch),
    ExtensionEnvAccess(PermissionPromptRequestExtensionEnvAccess),
}

closed_enum! {
    /// Controlled reason or actor responsible for a permission response.
    pub enum PermissionDecisionSource {
        /// The response followed the assisted-approval judge recommendation.
        AssistedApproval => "assisted_approval",
        /// A human supplied the response through an interactive prompt.
        HumanResponse => "human_response",
        /// The host applied a standing policy or override rather than a judge recommendation or human decision.
        HostPolicy => "host_policy",
        /// The host denied the request because no interactive user response was available.
        UnattendedFallback => "unattended_fallback",
        /// Historical compatibility value for sessions created while authorization carry-forward was executable. Current runtimes do not produce this source.
        AuthorizationCarryForward => "authorization_carry_forward",
    }
}

constant_enum! {
    /// The permission request was approved
    pub enum PermissionApprovedKind { Approved => "approved" }

    /// Approved with read-only directory authority for this session
    pub enum PermissionApprovedReadOnlyForSessionKind { ApprovedReadOnlyForSession => "approved-read-only-for-session" }

    /// Command approval kind
    pub enum UserToolSessionApprovalCommandsKind { Commands => "commands" }

    /// Read approval kind
    pub enum UserToolSessionApprovalReadKind { Read => "read" }

    /// Write approval kind
    pub enum UserToolSessionApprovalWriteKind { Write => "write" }

    /// MCP tool approval kind
    pub enum UserToolSessionApprovalMcpKind { Mcp => "mcp" }

    /// Memory approval kind
    pub enum UserToolSessionApprovalMemoryKind { Memory => "memory" }

    /// Custom tool approval kind
    pub enum UserToolSessionApprovalCustomToolKind { CustomTool => "custom-tool" }

    /// Extension management approval kind
    pub enum UserToolSessionApprovalExtensionManagementKind { ExtensionManagement => "extension-management" }

    /// Workflow approval kind
    pub enum UserToolSessionApprovalWorkflowKind { Workflow => "workflow" }

    /// Extension launch approval kind
    pub enum UserToolSessionApprovalExtensionLaunchKind { ExtensionLaunch => "extension-launch" }

    /// Extension environment access approval kind
    pub enum UserToolSessionApprovalExtensionEnvAccessKind { ExtensionEnvAccess => "extension-env-access" }
}

/// The approval to add as a session-scoped rule
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UserToolSessionApproval {
    Commands(UserToolSessionApprovalCommands),
    Read(UserToolSessionApprovalRead),
    Write(UserToolSessionApprovalWrite),
    Mcp(UserToolSessionApprovalMcp),
    Memory(UserToolSessionApprovalMemory),
    CustomTool(UserToolSessionApprovalCustomTool),
    ExtensionManagement(UserToolSessionApprovalExtensionManagement),
    Workflow(UserToolSessionApprovalWorkflow),
    ExtensionLaunch(UserToolSessionApprovalExtensionLaunch),
    ExtensionEnvAccess(UserToolSessionApprovalExtensionEnvAccess),
}

constant_enum! {
    /// Approved and remembered for the rest of the session
    pub enum PermissionApprovedForSessionKind { ApprovedForSession => "approved-for-session" }

    /// Approved and persisted for this project location
    pub enum PermissionApprovedForLocationKind { ApprovedForLocation => "approved-for-location" }

    /// The permission request was cancelled before a response was used
    pub enum PermissionCancelledKind { Cancelled => "cancelled" }

    /// Denied because approval rules explicitly blocked it
    pub enum PermissionDeniedByRulesKind { DeniedByRules => "denied-by-rules" }

    /// Denied because no approval rule matched and user confirmation was unavailable
    pub enum PermissionDeniedNoApprovalRuleAndCouldNotRequestFromUserKind { DeniedNoApprovalRuleAndCouldNotRequestFromUser => "denied-no-approval-rule-and-could-not-request-from-user" }

    /// Rejected in answer to a permission prompt. Despite the name, this does not mean a person decided; read the completion's `decisionSource`
    pub enum PermissionDeniedInteractivelyByUserKind { DeniedInteractivelyByUser => "denied-interactively-by-user" }

    /// Denied by the organization's content exclusion policy
    pub enum PermissionDeniedByContentExclusionPolicyKind { DeniedByContentExclusionPolicy => "denied-by-content-exclusion-policy" }

    /// Denied by a permission request hook registered by an extension or plugin
    pub enum PermissionDeniedByPermissionRequestHookKind { DeniedByPermissionRequestHook => "denied-by-permission-request-hook" }
}

/// The result of the permission request
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PermissionResult {
    Approved(PermissionApproved),
    ApprovedReadOnlyForSession(PermissionApprovedReadOnlyForSession),
    ApprovedForSession(PermissionApprovedForSession),
    ApprovedForLocation(PermissionApprovedForLocation),
    Cancelled(PermissionCancelled),
    DeniedByRules(PermissionDeniedByRules),
    DeniedNoApprovalRuleAndCouldNotRequestFromUser(
        PermissionDeniedNoApprovalRuleAndCouldNotRequestFromUser,
    ),
    DeniedInteractivelyByUser(PermissionDeniedInteractivelyByUser),
    DeniedByContentExclusionPolicy(PermissionDeniedByContentExclusionPolicy),
    DeniedByPermissionRequestHook(PermissionDeniedByPermissionRequestHook),
}

experimental_wire! { closed_enum;
    /// Direction stored in a historical extractor claim. Current runtimes do not apply it.
    pub enum PermissionMessageAuthorizationPolarity {
        /// Historical claim recorded as a grant.
        Grant => "grant",
        /// Historical claim recorded as a denial.
        Denial => "denial",
    }
}

constant_enum! {
    /// Attachment type. Always image.
    pub enum UserInputImageAttachmentType { Image => "image" }
}

closed_enum! {
    /// Elicitation mode; "form" for structured input, "url" for browser-based. Defaults to "form" when absent.
    pub enum ElicitationRequestedMode {
        /// Structured form-based elicitation.
        Form => "form",
        /// Browser URL-based elicitation.
        Url => "url",
    }
}

constant_enum! {
    /// Schema type indicator (always 'object')
    pub enum ElicitationRequestedSchemaType { Object => "object" }
}

closed_enum! {
    /// The user action: "accept" (submitted form), "decline" (explicitly refused), or "cancel" (dismissed)
    pub enum ElicitationCompletedAction {
        /// The user submitted the requested form.
        Accept => "accept",
        /// The user explicitly declined the request.
        Decline => "decline",
        /// The user dismissed the request.
        Cancel => "cancel",
    }

    /// Reason the runtime is requesting host-provided MCP OAuth credentials
    pub enum McpOauthRequestReason {
        /// Initial credentials are required before connecting to the MCP server.
        Initial => "initial",
        /// The current host-provided credential was rejected and a replacement is requested.
        Refresh => "refresh",
        /// The server requires a new host authorization flow before continuing.
        Reauth => "reauth",
        /// The server requires a credential with additional scope or audience.
        Upscope => "upscope",
    }
}

constant_enum! {
    /// Optional non-default OAuth grant type. When set to 'client_credentials', the OAuth flow runs headlessly using the client_id + keychain-stored secret (no browser, no callback server).
    pub enum McpOauthRequiredStaticClientConfigGrantType { ClientCredentials => "client_credentials" }
}

closed_enum! {
    /// How the pending MCP OAuth request was completed
    pub enum McpOauthCompletionOutcome {
        /// The request completed with a token-backed OAuth provider.
        Token => "token",
        /// The request completed without an OAuth provider.
        Cancelled => "cancelled",
    }

    /// Terminal outcome of the original authorization reservation, including reconnect
    pub enum McpOauthRecoveryCompletedOutcome {
        /// Credentials were renewed and the server reconnected.
        Succeeded => "succeeded",
        /// The recovery was cancelled before it completed.
        Cancelled => "cancelled",
        /// Credential renewal or reconnect failed, or the server was dropped.
        Failed => "failed",
    }

    /// Why dynamic headers are being requested.
    pub enum McpHeadersRefreshRequiredReason {
        /// The transport is making its first dynamic header request for this server.
        Startup => "startup",
        /// The previously cached dynamic headers expired.
        TtlExpired => "ttl-expired",
        /// The server returned 401 and stale dynamic headers were invalidated.
        AuthFailed => "auth-failed",
    }

    /// How the pending MCP headers refresh request resolved.
    pub enum McpHeadersRefreshCompletedOutcome {
        /// The host supplied dynamic headers.
        Headers => "headers",
        /// The host responded with no dynamic headers.
        None => "none",
        /// The host credential broker rejected or failed the refresh.
        Error => "error",
        /// No response arrived within the bounded window.
        Timeout => "timeout",
    }
}

experimental_wire! { closed_enum;
    /// Lifecycle phase for a Rust-owned ephemeral query stream.
    pub enum UIEphemeralQueryPhase {
        /// The ephemeral query stream has begun.
        Started => "started",
        /// A partial result chunk was produced by the stream.
        Chunk => "chunk",
        /// The ephemeral query stream finished successfully.
        Completed => "completed",
        /// The ephemeral query stream ended with an error.
        Failed => "failed",
        /// The ephemeral query stream was cancelled before completing.
        Aborted => "aborted",
    }
}

closed_enum! {
    /// The user's auto-mode-switch choice
    pub enum AutoModeSwitchResponse {
        /// Switch models for this request.
        Yes => "yes",
        /// Switch models now and keep using the replacement automatically.
        YesAlways => "yes_always",
        /// Do not switch models.
        No => "no",
    }

    /// User action selected for an exhausted session limit.
    pub enum SessionLimitsExhaustedResponseAction {
        /// Increase the current max by an exact AI Credits amount.
        Add => "add",
        /// Set a new absolute max AI Credits value.
        Set => "set",
        /// Remove the current session limit.
        Unset => "unset",
        /// Leave the limit unchanged and cancel the blocked model request.
        Cancel => "cancel",
    }

    /// Coarse request-difficulty bucket for UX explainability
    pub enum AutoModeResolvedReasoningBucket {
        /// The request looks low-reasoning; a lighter model is appropriate.
        Low => "low",
        /// The request needs a moderate amount of reasoning.
        Medium => "medium",
        /// The request looks high-reasoning; a stronger model is appropriate.
        High => "high",
    }
}

experimental_wire! { closed_enum;
    /// Current phase of organization-required plugin preparation.
    pub enum ManagedPluginProgressPhase {
        /// Managed settings are still resolving before plugin preparation can be planned.
        Initializing => "initializing",
        /// Required plugin content is being installed.
        Installing => "installing",
        /// Installed required plugin content is being updated.
        Updating => "updating",
        /// Managed plugin preparation has completed.
        Complete => "complete",
    }
}

closed_enum! {
    /// Summary of which managed-settings channels contributed to the effective session policy. Use the per-channel booleans for exact provenance.
    pub enum ManagedSettingsResolvedSource {
        /// Only the server/account channel contributed.
        Server => "server",
        /// Only the device MDM/plist/registry/file channel contributed.
        Device => "device",
        /// Only session-local SDK-host injection contributed.
        Client => "client",
        /// A policy helper registered by device or server policy contributed. Device registration takes priority when present.
        PolicyHelper => "policyHelper",
        /// More than one channel contributed. Ordinary keys resolve device over server over policy helper per key, while permissions compose restrictively across all present layers.
        Mixed => "mixed",
        /// No managed policy is in force (no channel contributed).
        None => "none",
    }

    /// The category of runtime action that enterprise managed settings governed (blocked or capped)
    pub enum ManagedSettingsEnforcedAction {
        /// An attempt to enter a permission mode governed by managed policy was refused or capped. The `setting` and `escalation` fields identify whether this was bypass permissions or Assisted Permissions.
        BypassPermissionsBlocked => "bypass_permissions_blocked",
    }

    /// For a `bypass_permissions_blocked` action, which permission-mode or escalation primitive was refused
    pub enum ManagedSettingsEnforcedEscalation {
        /// Full allow-all permissions — automatically approving tools, paths, and URLs.
        AllowAll => "allow_all",
        /// Automatic approval of all tool permission requests.
        ApproveAll => "approve_all",
        /// Assisted Permissions — uses an LLM review to reduce prompts, distinct from allow-all and not a hard security boundary.
        AssistedApproval => "assisted_approval",
        /// Unrestricted filesystem access outside the session's allowed directories.
        UnrestrictedPaths => "unrestricted_paths",
        /// Unrestricted URL fetch access.
        UnrestrictedUrls => "unrestricted_urls",
        /// A server-wide MCP "Always Allow" (or `--allow-tool <server>`) blanket that would auto-approve every tool from an MCP server. Capped to per-tool approval; each tool still prompts.
        ServerWideMcpApproval => "server_wide_mcp_approval",
    }

    /// Exit plan mode action
    pub enum ExitPlanModeAction {
        /// Exit plan mode without starting implementation.
        ExitOnly => "exit_only",
        /// Exit plan mode and continue in interactive mode.
        Interactive => "interactive",
        /// Exit plan mode and continue autonomously.
        Autopilot => "autopilot",
        /// Exit plan mode and continue with parallel autonomous workers.
        AutopilotFleet => "autopilot_fleet",
    }

    /// Controlled provenance for a typed runtime response. Only `human_response`, minted by a trusted direct-interaction ingress, is human authorization evidence.
    pub enum HumanResponseActor {
        /// A built-in trusted client submitted the response after direct human interaction.
        HumanResponse => "human_response",
        /// A host or SDK automation submitted the response without direct human interaction.
        HostAutomation => "host_automation",
        /// The response came through a legacy or otherwise unattributed ingress.
        UnknownValue => "unknown",
    }

    /// How the person refused a built-in `ask_user` question instead of answering it.
    pub enum HumanResponseAskUserAction {
        /// The person explicitly declined the question.
        Decline => "decline",
        /// The person dismissed the question.
        Cancel => "cancel",
    }
}

constant_enum! {
    /// Runtime-owned response kind discriminator.
    pub enum HumanResponseRecordedResponseAskUserResponseKind { AskUser => "ask_user" }

    /// Runtime-owned response kind discriminator.
    pub enum HumanResponseRecordedResponseUserInputResponseKind { UserInput => "user_input" }

    /// Runtime-owned response kind discriminator.
    pub enum HumanResponseRecordedResponseExitPlanModeResponseKind { ExitPlanMode => "exit_plan_mode" }
}

/// Exact runtime-owned question or reviewed plan paired with the typed response that settled it. A refusal records the question without an answer and never grants authority.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum HumanResponseRecordedResponse {
    AskUser(HumanResponseRecordedResponseAskUser),
    UserInput(HumanResponseRecordedResponseUserInput),
    ExitPlanMode(HumanResponseRecordedResponseExitPlanMode),
}

closed_enum! {
    /// Terminal status a workflow run committed. A settled run is never `pending` or `running`, so those two members of the run-status domain are deliberately absent.
    pub enum WorkflowRunSettledStatus {
        /// The workflow body resolved and its result was committed.
        Completed => "completed",
        /// The run was stopped by a limit, an approval refusal or another policy decision.
        Halted => "halted",
        /// The attempt paused intentionally while preserving resumable run state.
        Paused => "paused",
        /// The run was cancelled by its caller or by session disposal.
        Cancelled => "cancelled",
        /// The run failed, with `failureType` carrying the class when it has one.
        Error => "error",
    }

    /// Source location type (e.g., project, personal-copilot, plugin, builtin, sdk, mcp)
    pub enum SkillSource {
        /// Skill defined in the current project's skill directories.
        Project => "project",
        /// Skill discovered from a parent directory in the current workspace tree.
        Inherited => "inherited",
        /// Skill defined in the user's Copilot skill directory.
        PersonalCopilot => "personal-copilot",
        /// Skill defined in the user's personal agents skill directory.
        PersonalAgents => "personal-agents",
        /// Skill provided by an installed plugin.
        Plugin => "plugin",
        /// Skill loaded from a configured custom skill directory.
        Custom => "custom",
        /// Skill bundled with the runtime.
        Builtin => "builtin",
        /// Pathless skill supplied lazily by an SDK skill provider.
        Sdk => "sdk",
        /// Pathless skill discovered from an MCP server through the skills extension.
        Mcp => "mcp",
    }

    /// Whether configured models are advisory preferences or required constraints
    pub enum AgentModelPolicy {
        /// Treat the authored models as advisory preferences that callers may override.
        Preferred => "preferred",
        /// Require subagent execution to use one of the authored models.
        Required => "required",
    }

    /// Connection status: connected, failed, needs-auth, pending, disabled, stopped, or not_configured
    pub enum McpServerStatus {
        /// The server is connected and available.
        Connected => "connected",
        /// The server failed to connect or initialize.
        Failed => "failed",
        /// The server requires authentication before it can connect.
        NeedsAuth => "needs-auth",
        /// The server connection is still being established.
        Pending => "pending",
        /// The server is configured but disabled.
        Disabled => "disabled",
        /// The server is not running: it may not have started yet, may have been explicitly stopped, or may be quarantined by restrictive managed policy. It can be restarted on demand when policy permits.
        Stopped => "stopped",
        /// The server is not configured for this session.
        NotConfigured => "not_configured",
    }

    /// Extension provenance
    pub enum ExtensionsLoadedExtensionSource {
        /// Extension discovered from the current project.
        Project => "project",
        /// Extension discovered from the user's extension directory.
        User => "user",
        /// Extension contributed by an installed plugin.
        Plugin => "plugin",
        /// Extension discovered from the current session's state directory.
        Session => "session",
        /// Standalone extension supplied by the SDK host through extensionPaths.
        Explicit => "explicit",
    }

    /// Current status: running, dormant, disabled, failed, or starting
    pub enum ExtensionsLoadedExtensionStatus {
        /// The extension process is running.
        Running => "running",
        /// The extension is enabled and discoverable but not yet requested.
        Dormant => "dormant",
        /// The extension is installed but disabled.
        Disabled => "disabled",
        /// The extension failed to start or crashed.
        Failed => "failed",
        /// The extension process is starting.
        Starting => "starting",
    }
}

experimental_wire! { closed_enum;
    /// What a Next Action Prediction suggestion is for.
    pub enum NextActionSuggestionKind {
        /// The user's next message, for the empty input or a pending question.
        Reply => "reply",
        /// A correction for the running agent.
        Steer => "steer",
    }
}
