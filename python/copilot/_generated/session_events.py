"""
AUTO-GENERATED FILE - DO NOT EDIT
Generated from: session-events.schema.json
"""

from __future__ import annotations

import re
import time
from collections.abc import Callable
from dataclasses import dataclass, field
from datetime import datetime, timedelta
from enum import Enum
from typing import Any, ClassVar, TypeVar, cast
from uuid import UUID

import dateutil.parser
import dateutil.tz

T = TypeVar("T")
EnumT = TypeVar("EnumT", bound=Enum)


def from_str(x: Any) -> str:
    assert isinstance(x, str)
    return x


def from_int(x: Any) -> int:
    assert isinstance(x, (int, float)) and not isinstance(x, bool)
    assert not isinstance(x, float) or x.is_integer()
    return int(x)


def to_int(x: Any) -> int:
    assert isinstance(x, int) and not isinstance(x, bool)
    return x


def from_float(x: Any) -> float:
    assert isinstance(x, (float, int)) and not isinstance(x, bool)
    return float(x)


def to_float(x: Any) -> float:
    assert isinstance(x, (float, int)) and not isinstance(x, bool)
    return float(x)


def from_timedelta(x: Any) -> timedelta:
    assert isinstance(x, (float, int)) and not isinstance(x, bool)
    return timedelta(milliseconds=float(x))


def to_timedelta_int(x: timedelta) -> int:
    assert isinstance(x, timedelta)
    milliseconds = x.total_seconds() * 1000.0
    # Durations can carry sub-millisecond precision; round to the nearest whole ms
    # using Python's default banker's rounding (round-half-to-even).
    return round(milliseconds)


def to_timedelta(x: timedelta) -> float:
    assert isinstance(x, timedelta)
    return x.total_seconds() * 1000.0


def from_bool(x: Any) -> bool:
    assert isinstance(x, bool)
    return x


def from_none(x: Any) -> Any:
    assert x is None
    return x


def from_union(fs: list[Callable[[Any], T]], x: Any) -> T:
    for f in fs:
        try:
            return f(x)
        except Exception:
            pass
    assert False


def _put_optional(result: dict, key: str, value: Any, encode: Callable[[Any], Any]) -> None:
    if value is not None:
        result[key] = from_union([from_none, encode], value)


def from_list(f: Callable[[Any], T], x: Any) -> list[T]:
    assert isinstance(x, list)
    return [f(item) for item in x]


def from_dict(f: Callable[[Any], T], x: Any) -> dict[str, T]:
    assert isinstance(x, dict)
    return {key: f(value) for key, value in x.items()}


_WIRE_DATETIME = re.compile(r"[0-9]{4}-[0-9]{2}-[0-9]{2}T(?:[01][0-9]|2[0-3]):[0-9]{2}:[0-9]{2}\.[0-9]{3}Z")


def _wire_utc() -> Any:
    # The tzinfo dateutil gives "Z" when it does not depend on the date, else None.
    if "UTC" not in time.tzname:
        return dateutil.tz.UTC
    if not time.daylight and time.tzname[0] == "UTC":
        return dateutil.tz.tzlocal()
    return None


def from_datetime(x: Any) -> datetime:
    # Fast-path the runtime's UTC wire format; preserve dateutil's other formats and errors.
    if isinstance(x, str) and _WIRE_DATETIME.fullmatch(x):
        tzinfo = _wire_utc()
        if tzinfo is not None:
            try:
                return datetime.fromisoformat(x).replace(tzinfo=tzinfo)
            except ValueError:
                pass
    return dateutil.parser.parse(from_str(x))


def to_datetime(x: datetime) -> str:
    return x.isoformat()


def from_uuid(x: Any) -> UUID:
    return UUID(from_str(x))


def to_uuid(x: UUID) -> str:
    return str(x)


def parse_enum(c: type[EnumT], x: Any) -> EnumT:
    assert isinstance(x, str)
    return c(x)


def to_class(c: type[T], x: Any) -> dict:
    assert isinstance(x, c)
    return cast(Any, x).to_dict()


def to_enum(c: type[EnumT], x: Any) -> str:
    assert isinstance(x, c)
    return cast(str, x.value)


class SessionEventType(Enum):
    SESSION_SANDBOX_STATE_CHANGED = "session.sandbox_state_changed"
    IDE_CONNECTION_CHANGED = "ide.connection_changed"
    IDE_SELECTION_CHANGED = "ide.selection_changed"
    IDE_ADD_FILE_REFERENCE = "ide.add_file_reference"
    IDE_ELICITATION_COMPLETE = "ide.elicitation_complete"
    SESSION_JOURNAL_LINK = "session.journal_link"
    SESSION_START = "session.start"
    SESSION_RESUME = "session.resume"
    SESSION_REMOTE_STEERABLE_CHANGED = "session.remote_steerable_changed"
    SESSION_ERROR = "session.error"
    SESSION_IDLE = "session.idle"
    SESSION_AUTOPILOT_STOPPED = "session.autopilot_stopped"
    SESSION_TITLE_CHANGED = "session.title_changed"
    SESSION_SCHEDULE_CREATED = "session.schedule_created"
    SESSION_SCHEDULE_CANCELLED = "session.schedule_cancelled"
    SESSION_SCHEDULE_REARMED = "session.schedule_rearmed"
    SESSION_AUTOPILOT_OBJECTIVE_CHANGED = "session.autopilot_objective_changed"
    SESSION_INFO = "session.info"
    SESSION_INDEXED_SEARCH = "session.indexed_search"
    SESSION_WARNING = "session.warning"
    SESSION_MODEL_CHANGE = "session.model_change"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_SERVICE_TIER_CHANGED = "session.service_tier_changed"
    SESSION_MODEL_DESELECTED = "session.model_deselected"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_AUTO_TIER_RECOMMENDATION = "session.auto_tier_recommendation"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_FEEDBACK_NUDGE = "session.feedback_nudge"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_FUSION_FEEDBACK_REQUESTED = "session.fusion_feedback_requested"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_FUSION_FEEDBACK_COMPLETED = "session.fusion_feedback_completed"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_FUSION_FEEDBACK_DETAIL_SUBMITTED = "session.fusion_feedback_detail_submitted"
    SESSION_AUTO_TIER_SWITCH_FAILED = "session.auto_tier_switch_failed"
    SESSION_MODE_CHANGED = "session.mode_changed"
    SESSION_MODE_NOTICE_DELIVERED = "session.mode_notice_delivered"
    SESSION_SESSION_LIMITS_CHANGED = "session.session_limits_changed"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_PERMISSIONS_CHANGED = "session.permissions_changed"
    SESSION_PLAN_CHANGED = "session.plan_changed"
    SESSION_TODOS_CHANGED = "session.todos_changed"
    SESSION_WORKSPACE_FILE_CHANGED = "session.workspace_file_changed"
    SESSION_HANDOFF = "session.handoff"
    SESSION_TRUNCATION = "session.truncation"
    SESSION_SNAPSHOT_REWIND = "session.snapshot_rewind"
    SESSION_SHUTDOWN = "session.shutdown"
    SESSION_USAGE_CHECKPOINT = "session.usage_checkpoint"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_QUOTA_OBSERVATION = "session.quota_observation"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_SENSITIVITY_LABEL_OBSERVATION = "session.sensitivity_label_observation"
    SESSION_CONTEXT_CHANGED = "session.context_changed"
    SESSION_USAGE_INFO = "session.usage_info"
    SESSION_CONTEXT_CLEARED = "session.context_cleared"
    SESSION_COMPACTION_START = "session.compaction_start"
    SESSION_COMPACTION_SUMMARIZED = "session.compaction_summarized"
    SESSION_COMPACTION_COMPLETE = "session.compaction_complete"
    SESSION_TASK_COMPLETE = "session.task_complete"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_COMPLETION_RECEIPT = "session.completion_receipt"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_FUSION_ROUTE_STARTED = "session.fusion_route_started"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_FUSION_ROUTE_FAILED = "session.fusion_route_failed"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_FUSION_RESOLVED = "session.fusion_resolved"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_FUSION_COMPLETED = "session.fusion_completed"
    SESSION_PERMISSION_RECOVERY = "session.permission_recovery"
    USER_MESSAGE = "user.message"
    PENDING_MESSAGES_MODIFIED = "pending_messages.modified"
    ASSISTANT_TURN_START = "assistant.turn_start"
    ASSISTANT_TURN_RETRY = "assistant.turn_retry"
    # Experimental: this event is part of an experimental API and may change or be removed.
    ASSISTANT_SERVICE_TIER_WAIT = "assistant.service_tier_wait"
    AGENT_INTERRUPTED = "agent.interrupted"
    ASSISTANT_INTENT = "assistant.intent"
    # Experimental: this event is part of an experimental API and may change or be removed.
    ASSISTANT_FUSION_PHASE_STARTED = "assistant.fusion_phase_started"
    # Experimental: this event is part of an experimental API and may change or be removed.
    ASSISTANT_FUSION_PHASE_ACTIVITY = "assistant.fusion_phase_activity"
    # Experimental: this event is part of an experimental API and may change or be removed.
    ASSISTANT_FUSION_PHASE_COMPLETED = "assistant.fusion_phase_completed"
    # Experimental: this event is part of an experimental API and may change or be removed.
    ASSISTANT_FUSION_PHASE_FAILED = "assistant.fusion_phase_failed"
    ASSISTANT_SERVER_TOOL_PROGRESS = "assistant.server_tool_progress"
    ASSISTANT_REASONING = "assistant.reasoning"
    ASSISTANT_REASONING_DELTA = "assistant.reasoning_delta"
    ASSISTANT_TOOL_CALL_DELTA = "assistant.tool_call_delta"
    ASSISTANT_STREAMING_DELTA = "assistant.streaming_delta"
    ASSISTANT_MESSAGE = "assistant.message"
    ASSISTANT_MESSAGE_START = "assistant.message_start"
    ASSISTANT_MESSAGE_DELTA = "assistant.message_delta"
    ASSISTANT_TURN_END = "assistant.turn_end"
    ASSISTANT_IDLE = "assistant.idle"
    ASSISTANT_USAGE = "assistant.usage"
    PROMPT_CACHE_BREAK = "prompt_cache_break"
    MODEL_CALL_FAILURE = "model.call_failure"
    MODEL_CALL_FINAL_RESULT = "model.call_final_result"
    MODEL_CALL_FINISHED = "model.call_finished"
    MODEL_CALL_START = "model.call_start"
    ABORT = "abort"
    TOOL_USER_REQUESTED = "tool.user_requested"
    TOOL_EXECUTION_START = "tool.execution_start"
    TOOL_SHELL_OUTPUT = "tool.shell_output"
    TOOL_EXECUTION_PROGRESS = "tool.execution_progress"
    TOOL_EXECUTION_COMPLETE = "tool.execution_complete"
    TOOL_SEARCH_ACTIVATED = "tool_search.activated"
    SKILL_INVOKED = "skill.invoked"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SKILL_INVOKED_REF = "skill.invoked_ref"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SKILL_CONTEXT_DELIVERED = "skill.context_delivered"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SKILL_CONTEXT_DELIVERED_REF = "skill.context_delivered_ref"
    SANDBOX_DECISION = "sandbox.decision"
    SUBAGENT_STARTED = "subagent.started"
    SUBAGENT_CONFIGURED = "subagent.configured"
    SUBAGENT_COMPLETED = "subagent.completed"
    SUBAGENT_FAILED = "subagent.failed"
    SUBAGENT_SELECTED = "subagent.selected"
    SUBAGENT_DESELECTED = "subagent.deselected"
    HOOK_START = "hook.start"
    HOOK_END = "hook.end"
    HOOK_PROGRESS = "hook.progress"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_BINARY_ASSET = "session.binary_asset"
    SYSTEM_MESSAGE = "system.message"
    INSTRUCTION_UPDATE = "instruction.update"
    SYSTEM_NOTIFICATION = "system.notification"
    PERMISSION_REQUESTED = "permission.requested"
    PERMISSION_COMPLETED = "permission.completed"
    # Experimental: this event is part of an experimental API and may change or be removed.
    PERMISSION_CARRIED_FORWARD = "permission.carriedForward"
    # Experimental: this event is part of an experimental API and may change or be removed.
    PERMISSION_MESSAGE_AUTHORIZATION = "permission.messageAuthorization"
    # Experimental: this event is part of an experimental API and may change or be removed.
    PERMISSION_MESSAGE_AUTHORIZATION_READ = "permission.messageAuthorizationRead"
    # Experimental: this event is part of an experimental API and may change or be removed.
    PERMISSION_MESSAGE_AUTHORIZATION_DEGRADED = "permission.messageAuthorizationDegraded"
    # Experimental: this event is part of an experimental API and may change or be removed.
    PERMISSION_ASSENT_DETECTED = "permission.assentDetected"
    # Experimental: this event is part of an experimental API and may change or be removed.
    PERMISSION_CONTEXTUAL_AUTHORIZATION = "permission.contextualAuthorization"
    USER_INPUT_REQUESTED = "user_input.requested"
    USER_INPUT_COMPLETED = "user_input.completed"
    ELICITATION_REQUESTED = "elicitation.requested"
    ELICITATION_COMPLETED = "elicitation.completed"
    SAMPLING_REQUESTED = "sampling.requested"
    SAMPLING_COMPLETED = "sampling.completed"
    MCP_OAUTH_REQUIRED = "mcp.oauth_required"
    MCP_OAUTH_COMPLETED = "mcp.oauth_completed"
    MCP_OAUTH_RECOVERY_COMPLETED = "mcp.oauth_recovery_completed"
    MCP_HEADERS_REFRESH_REQUIRED = "mcp.headers_refresh_required"
    MCP_HEADERS_REFRESH_COMPLETED = "mcp.headers_refresh_completed"
    SESSION_CUSTOM_NOTIFICATION = "session.custom_notification"
    # Experimental: this event is part of an experimental API and may change or be removed.
    UI_EPHEMERAL_QUERY = "ui.ephemeral_query"
    EXTERNAL_TOOL_REQUESTED = "external_tool.requested"
    EXTERNAL_TOOL_COMPLETED = "external_tool.completed"
    COMMAND_QUEUED = "command.queued"
    COMMAND_EXECUTE = "command.execute"
    COMMAND_COMPLETED = "command.completed"
    AUTO_MODE_SWITCH_REQUESTED = "auto_mode_switch.requested"
    AUTO_MODE_SWITCH_COMPLETED = "auto_mode_switch.completed"
    AUTO_MODE_RECOVERY_CONSENT_REQUESTED = "auto_mode_recovery_consent.requested"
    AUTO_MODE_RECOVERY_CONSENT_COMPLETED = "auto_mode_recovery_consent.completed"
    AUTO_MODE_RECOVERY_OUTCOME = "auto_mode_recovery.outcome"
    SESSION_LIMITS_EXHAUSTED_REQUESTED = "session_limits_exhausted.requested"
    SESSION_LIMITS_EXHAUSTED_COMPLETED = "session_limits_exhausted.completed"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_AUTO_MODE_RESOLVED = "session.auto_mode_resolved"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_ESCALATED = "session.escalated"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_ESCALATION_RESET = "session.escalation_reset"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_MANAGED_PLUGIN_PROGRESS = "session.managed_plugin_progress"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_MANAGED_SETTINGS_RESOLVED = "session.managed_settings_resolved"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_MANAGED_SETTINGS_ENFORCED = "session.managed_settings_enforced"
    COMMANDS_CHANGED = "commands.changed"
    CAPABILITIES_CHANGED = "capabilities.changed"
    EXIT_PLAN_MODE_REQUESTED = "exit_plan_mode.requested"
    EXIT_PLAN_MODE_COMPLETED = "exit_plan_mode.completed"
    HUMAN_RESPONSE_RECORDED = "human_response.recorded"
    SESSION_TOOLS_UPDATED = "session.tools_updated"
    SESSION_BACKGROUND_TASKS_CHANGED = "session.background_tasks_changed"
    # Experimental: this event is part of an experimental API and may change or be removed.
    WORKFLOW_RUN_UPDATED = "workflow.run_updated"
    # Experimental: this event is part of an experimental API and may change or be removed.
    WORKFLOW_RUN_STARTED = "workflow.run_started"
    # Experimental: this event is part of an experimental API and may change or be removed.
    WORKFLOW_RUN_SETTLED = "workflow.run_settled"
    SESSION_SKILLS_LOADED = "session.skills_loaded"
    SESSION_CUSTOM_AGENTS_UPDATED = "session.custom_agents_updated"
    SESSION_MCP_SERVERS_LOADED = "session.mcp_servers_loaded"
    SESSION_MCP_SERVER_STATUS_CHANGED = "session.mcp_server_status_changed"
    SESSION_MCP_SERVER_TOOLS_LOADED = "session.mcp_server_tools_loaded"
    SESSION_MCP_SERVER_REMOVED = "session.mcp_server_removed"
    SESSION_MCP_SERVER_NEEDS_RECONNECT = "session.mcp_server_needs_reconnect"
    MCP_TOOLS_LIST_CHANGED = "mcp.tools.list_changed"
    MCP_RESOURCES_LIST_CHANGED = "mcp.resources.list_changed"
    MCP_PROMPTS_LIST_CHANGED = "mcp.prompts.list_changed"
    SESSION_EXTENSIONS_LOADED = "session.extensions_loaded"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_CANVAS_OPENED = "session.canvas.opened"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_CANVAS_REGISTRY_CHANGED = "session.canvas.registry_changed"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_CANVAS_CLOSED = "session.canvas.closed"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_CANVAS_UNAVAILABLE = "session.canvas.unavailable"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_CANVAS_RECORDED = "session.canvas.recorded"
    # Experimental: this event is part of an experimental API and may change or be removed.
    SESSION_CANVAS_REMOVED = "session.canvas.removed"
    SESSION_EXTENSIONS_ATTACHMENTS_PUSHED = "session.extensions.attachments_pushed"
    MCP_APP_TOOL_CALL_COMPLETE = "mcp_app.tool_call_complete"
    # Experimental: this event is part of an experimental API and may change or be removed.
    NEXT_ACTION_PREDICTION_CHANGED = "next_action_prediction.changed"
    UNKNOWN = "unknown"

    @classmethod
    def _missing_(cls, value: object) -> "SessionEventType":
        return cls.UNKNOWN


@dataclass
class RawSessionEventData:
    raw: Any

    @staticmethod
    def from_dict(obj: Any) -> "RawSessionEventData":
        return RawSessionEventData(obj)

    def to_dict(self) -> Any:
        return self.raw


def _compat_to_python_key(name: str) -> str:
    normalized = name.replace(".", "_")
    result: list[str] = []
    for index, char in enumerate(normalized):
        if char.isupper() and index > 0 and (not normalized[index - 1].isupper() or (index + 1 < len(normalized) and normalized[index + 1].islower())):
            result.append("_")
        result.append(char.lower())
    return "".join(result)


def _compat_to_json_key(name: str) -> str:
    parts = name.split("_")
    if not parts:
        return name
    return parts[0] + "".join(part[:1].upper() + part[1:] for part in parts[1:])


def _compat_to_json_value(value: Any) -> Any:
    if hasattr(value, "to_dict"):
        return cast(Any, value).to_dict()
    if isinstance(value, Enum):
        return value.value
    if isinstance(value, datetime):
        return value.isoformat()
    if isinstance(value, timedelta):
        return value.total_seconds() * 1000.0
    if isinstance(value, UUID):
        return str(value)
    if isinstance(value, list):
        return [_compat_to_json_value(item) for item in value]
    if isinstance(value, dict):
        return {key: _compat_to_json_value(item) for key, item in value.items()}
    return value


def _compat_from_json_value(value: Any) -> Any:
    return value


class Data:
    """Backward-compatible shim for manually constructed event payloads."""

    def __init__(self, **kwargs: Any):
        self._values = {key: _compat_from_json_value(value) for key, value in kwargs.items()}
        self._json_keys: dict[str, str] = {}
        self._json_values: dict[str, Any] | None = None
        for key, value in self._values.items():
            setattr(self, key, value)

    @staticmethod
    def from_dict(obj: Any) -> "Data":
        assert isinstance(obj, dict)
        data = Data()
        data._values = {}
        data._json_keys = {}
        data._json_values = {}
        for key, value in obj.items():
            py_key = _compat_to_python_key(key)
            json_value = _compat_from_json_value(value)
            data._values[py_key] = json_value
            data._json_keys[py_key] = key
            data._json_values[key] = json_value
            setattr(data, py_key, data._values[py_key])
        return data

    def to_dict(self) -> dict:
        if self._json_values is not None:
            return {key: _compat_to_json_value(value) for key, value in self._json_values.items() if value is not None}
        return {(self._json_keys.get(key) or _compat_to_json_key(key)): _compat_to_json_value(value) for key, value in self._values.items() if value is not None}


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class AssistantFusionPhaseActivityData:
    "Experimental content-safe activity signal for a running HydraFusion phase."
    activity: FusionPhaseActivityKind
    conversation_scope: FusionConversationScope
    fusion_id: str
    pattern: FusionPattern
    phase_id: str
    phase_kind: FusionPhaseKind
    role: str
    tool_call_id: str | None = None
    total_response_size_bytes: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantFusionPhaseActivityData":
        assert isinstance(obj, dict)
        return AssistantFusionPhaseActivityData(
            activity=parse_enum(FusionPhaseActivityKind, obj.get("activity")),
            conversation_scope=parse_enum(FusionConversationScope, obj.get("conversationScope")),
            fusion_id=from_str(obj.get("fusionId")),
            pattern=parse_enum(FusionPattern, obj.get("pattern")),
            phase_id=from_str(obj.get("phaseId")),
            phase_kind=parse_enum(FusionPhaseKind, obj.get("phaseKind")),
            role=from_str(obj.get("role")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
            total_response_size_bytes=from_union([from_none, from_int], obj.get("totalResponseSizeBytes")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["activity"] = to_enum(FusionPhaseActivityKind, self.activity)
        result["conversationScope"] = to_enum(FusionConversationScope, self.conversation_scope)
        result["fusionId"] = from_str(self.fusion_id)
        result["pattern"] = to_enum(FusionPattern, self.pattern)
        result["phaseId"] = from_str(self.phase_id)
        result["phaseKind"] = to_enum(FusionPhaseKind, self.phase_kind)
        result["role"] = from_str(self.role)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        _put_optional(result, "totalResponseSizeBytes", self.total_response_size_bytes, to_int)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class AssistantFusionPhaseCompletedData:
    "Experimental durable HydraFusion phase output and lossless replay checkpoint."
    content: str
    conversation_scope: FusionConversationScope
    duration_ms: float
    fusion_id: str
    model: str
    phase_id: str
    phase_kind: FusionPhaseKind
    role: str
    status: FusionPhaseStatus
    usage: FusionPhaseUsage
    verdict: str | None
    # Experimental: this field is part of an experimental API and may change or be removed.
    ended_with_background_work: bool | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _projection_message: Any = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _projection_mode: _FusionProjectionMode | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    read_only: bool | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    reasoning_effort: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _staged_terminal: _FusionStagedTerminal | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantFusionPhaseCompletedData":
        assert isinstance(obj, dict)
        return AssistantFusionPhaseCompletedData(
            content=from_str(obj.get("content")),
            conversation_scope=parse_enum(FusionConversationScope, obj.get("conversationScope")),
            duration_ms=from_float(obj.get("durationMs")),
            fusion_id=from_str(obj.get("fusionId")),
            model=from_str(obj.get("model")),
            phase_id=from_str(obj.get("phaseId")),
            phase_kind=parse_enum(FusionPhaseKind, obj.get("phaseKind")),
            role=from_str(obj.get("role")),
            status=parse_enum(FusionPhaseStatus, obj.get("status")),
            usage=FusionPhaseUsage.from_dict(obj.get("usage")),
            verdict=from_union([from_none, from_str], obj.get("verdict")),
            ended_with_background_work=from_union([from_none, from_bool], obj.get("endedWithBackgroundWork")),
            _projection_message=obj.get("projectionMessage"),
            _projection_mode=from_union([from_none, lambda x: parse_enum(_FusionProjectionMode, x)], obj.get("projectionMode")),
            read_only=from_union([from_none, from_bool], obj.get("readOnly")),
            reasoning_effort=from_union([from_none, from_str], obj.get("reasoningEffort")),
            _staged_terminal=from_union([from_none, _FusionStagedTerminal.from_dict], obj.get("stagedTerminal")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["content"] = from_str(self.content)
        result["conversationScope"] = to_enum(FusionConversationScope, self.conversation_scope)
        result["durationMs"] = to_float(self.duration_ms)
        result["fusionId"] = from_str(self.fusion_id)
        result["model"] = from_str(self.model)
        result["phaseId"] = from_str(self.phase_id)
        result["phaseKind"] = to_enum(FusionPhaseKind, self.phase_kind)
        result["role"] = from_str(self.role)
        result["status"] = to_enum(FusionPhaseStatus, self.status)
        result["usage"] = to_class(FusionPhaseUsage, self.usage)
        result["verdict"] = from_union([from_none, from_str], self.verdict)
        _put_optional(result, "endedWithBackgroundWork", self.ended_with_background_work, from_bool)
        if self._projection_message is not None:
            result["projectionMessage"] = self._projection_message
        if self._projection_mode is not None:
            result["projectionMode"] = from_union([from_none, lambda x: to_enum(_FusionProjectionMode, x)], self._projection_mode)
        _put_optional(result, "readOnly", self.read_only, from_bool)
        _put_optional(result, "reasoningEffort", self.reasoning_effort, from_str)
        if self._staged_terminal is not None:
            result["stagedTerminal"] = from_union([from_none, lambda x: to_class(_FusionStagedTerminal, x)], self._staged_terminal)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class AssistantFusionPhaseFailedData:
    "Experimental durable typed HydraFusion phase failure and degradation transition."
    conversation_scope: FusionConversationScope
    duration_ms: float
    fusion_id: str
    model: str
    phase_id: str
    phase_kind: FusionPhaseKind
    reason: str
    role: str
    status: FusionPhaseStatus
    usage: FusionPhaseUsage
    degraded_to_phase_id: str | None = None
    error_message: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    reasoning_effort: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantFusionPhaseFailedData":
        assert isinstance(obj, dict)
        return AssistantFusionPhaseFailedData(
            conversation_scope=parse_enum(FusionConversationScope, obj.get("conversationScope")),
            duration_ms=from_float(obj.get("durationMs")),
            fusion_id=from_str(obj.get("fusionId")),
            model=from_str(obj.get("model")),
            phase_id=from_str(obj.get("phaseId")),
            phase_kind=parse_enum(FusionPhaseKind, obj.get("phaseKind")),
            reason=from_str(obj.get("reason")),
            role=from_str(obj.get("role")),
            status=parse_enum(FusionPhaseStatus, obj.get("status")),
            usage=FusionPhaseUsage.from_dict(obj.get("usage")),
            degraded_to_phase_id=from_union([from_none, from_str], obj.get("degradedToPhaseId")),
            error_message=from_union([from_none, from_str], obj.get("errorMessage")),
            reasoning_effort=from_union([from_none, from_str], obj.get("reasoningEffort")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["conversationScope"] = to_enum(FusionConversationScope, self.conversation_scope)
        result["durationMs"] = to_float(self.duration_ms)
        result["fusionId"] = from_str(self.fusion_id)
        result["model"] = from_str(self.model)
        result["phaseId"] = from_str(self.phase_id)
        result["phaseKind"] = to_enum(FusionPhaseKind, self.phase_kind)
        result["reason"] = from_str(self.reason)
        result["role"] = from_str(self.role)
        result["status"] = to_enum(FusionPhaseStatus, self.status)
        result["usage"] = to_class(FusionPhaseUsage, self.usage)
        _put_optional(result, "degradedToPhaseId", self.degraded_to_phase_id, from_str)
        _put_optional(result, "errorMessage", self.error_message, from_str)
        _put_optional(result, "reasoningEffort", self.reasoning_effort, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class AssistantFusionPhaseStartedData:
    "Experimental transient HydraFusion phase/model/role signal."
    conversation_scope: FusionConversationScope
    fusion_id: str
    model: str
    pattern: FusionPattern
    phase_id: str
    phase_kind: FusionPhaseKind
    role: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    reasoning_effort: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantFusionPhaseStartedData":
        assert isinstance(obj, dict)
        return AssistantFusionPhaseStartedData(
            conversation_scope=parse_enum(FusionConversationScope, obj.get("conversationScope")),
            fusion_id=from_str(obj.get("fusionId")),
            model=from_str(obj.get("model")),
            pattern=parse_enum(FusionPattern, obj.get("pattern")),
            phase_id=from_str(obj.get("phaseId")),
            phase_kind=parse_enum(FusionPhaseKind, obj.get("phaseKind")),
            role=from_str(obj.get("role")),
            reasoning_effort=from_union([from_none, from_str], obj.get("reasoningEffort")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["conversationScope"] = to_enum(FusionConversationScope, self.conversation_scope)
        result["fusionId"] = from_str(self.fusion_id)
        result["model"] = from_str(self.model)
        result["pattern"] = to_enum(FusionPattern, self.pattern)
        result["phaseId"] = from_str(self.phase_id)
        result["phaseKind"] = to_enum(FusionPhaseKind, self.phase_kind)
        result["role"] = from_str(self.role)
        _put_optional(result, "reasoningEffort", self.reasoning_effort, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class AssistantMessageReasoningBlocks:
    "Neutral provider-tagged reasoning content blocks preserved verbatim for round-tripping"
    provider: str
    blocks: list[Any] | None = None
    ordered_blocks: list[Any] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantMessageReasoningBlocks":
        assert isinstance(obj, dict)
        return AssistantMessageReasoningBlocks(
            provider=from_str(obj.get("provider")),
            blocks=from_union([from_none, lambda x: from_list(lambda x: x, x)], obj.get("blocks")),
            ordered_blocks=from_union([from_none, lambda x: from_list(lambda x: x, x)], obj.get("orderedBlocks")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["provider"] = from_str(self.provider)
        if self.blocks is not None:
            result["blocks"] = from_union([from_none, lambda x: from_list(lambda x: x, x)], self.blocks)
        if self.ordered_blocks is not None:
            result["orderedBlocks"] = from_union([from_none, lambda x: from_list(lambda x: x, x)], self.ordered_blocks)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class AssistantMessageServerTools:
    "Neutral provider-tagged server-side tool-use payload (tool search, advisor) for verbatim round-tripping"
    provider: str
    advisor_model: str | None = None
    function_call_namespaces: dict[str, str] | None = None
    items: list[Any] | None = None
    raw_content_blocks: list[Any] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantMessageServerTools":
        assert isinstance(obj, dict)
        return AssistantMessageServerTools(
            provider=from_str(obj.get("provider")),
            advisor_model=from_union([from_none, from_str], obj.get("advisorModel")),
            function_call_namespaces=from_union([from_none, lambda x: from_dict(from_str, x)], obj.get("functionCallNamespaces")),
            items=from_union([from_none, lambda x: from_list(lambda x: x, x)], obj.get("items")),
            raw_content_blocks=from_union([from_none, lambda x: from_list(lambda x: x, x)], obj.get("rawContentBlocks")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["provider"] = from_str(self.provider)
        _put_optional(result, "advisorModel", self.advisor_model, from_str)
        if self.function_call_namespaces is not None:
            result["functionCallNamespaces"] = from_union([from_none, lambda x: from_dict(from_str, x)], self.function_call_namespaces)
        if self.items is not None:
            result["items"] = from_union([from_none, lambda x: from_list(lambda x: x, x)], self.items)
        if self.raw_content_blocks is not None:
            result["rawContentBlocks"] = from_union([from_none, lambda x: from_list(lambda x: x, x)], self.raw_content_blocks)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class AssistedApprovalAssessmentCompleted:
    "The Assisted Permissions judge returned a usable verdict."
    recommendation: AssistedApprovalCompletedRecommendation
    status: ClassVar[str] = "completed"
    rationale: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistedApprovalAssessmentCompleted":
        assert isinstance(obj, dict)
        return AssistedApprovalAssessmentCompleted(
            recommendation=parse_enum(AssistedApprovalCompletedRecommendation, obj.get("recommendation")),
            rationale=from_union([from_none, from_str], obj.get("rationale")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["recommendation"] = to_enum(AssistedApprovalCompletedRecommendation, self.recommendation)
        result["status"] = self.status
        _put_optional(result, "rationale", self.rationale, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class AssistedApprovalAssessmentExcluded:
    "A deterministic runtime or policy gate prevented automatic approval without consulting the judge."
    reason: str
    status: ClassVar[str] = "excluded"

    @staticmethod
    def from_dict(obj: Any) -> "AssistedApprovalAssessmentExcluded":
        assert isinstance(obj, dict)
        return AssistedApprovalAssessmentExcluded(
            reason=from_str(obj.get("reason")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["reason"] = from_str(self.reason)
        result["status"] = self.status
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class AssistedApprovalAssessmentFailed:
    "The judge path produced no usable verdict."
    reason: str
    status: ClassVar[str] = "failed"
    message: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistedApprovalAssessmentFailed":
        assert isinstance(obj, dict)
        return AssistedApprovalAssessmentFailed(
            reason=from_str(obj.get("reason")),
            message=from_union([from_none, from_str], obj.get("message")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["reason"] = from_str(self.reason)
        result["status"] = self.status
        _put_optional(result, "message", self.message, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class AssistedApprovalAssessmentNotRun:
    "The request did not reach the Assisted Permissions judge."
    reason: str
    status: ClassVar[str] = "not-run"

    @staticmethod
    def from_dict(obj: Any) -> "AssistedApprovalAssessmentNotRun":
        assert isinstance(obj, dict)
        return AssistedApprovalAssessmentNotRun(
            reason=from_str(obj.get("reason")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["reason"] = from_str(self.reason)
        result["status"] = self.status
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class AssistedApprovalAssessmentUnavailable:
    "No trusted Assisted Permissions assessment is available, including for historical events."
    status: ClassVar[str] = "unavailable"

    @staticmethod
    def from_dict(obj: Any) -> "AssistedApprovalAssessmentUnavailable":
        assert isinstance(obj, dict)
        return AssistedApprovalAssessmentUnavailable(
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["status"] = self.status
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class AttachmentSessionReference:
    "An ID-bound reference to an eligible live session. Supplies identity context only, without sending a message, reading history, or granting permission."
    session_id: str
    type: ClassVar[str] = "session_reference"
    display_name: str | None = None
    mention_index: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentSessionReference":
        assert isinstance(obj, dict)
        return AttachmentSessionReference(
            session_id=from_str(obj.get("sessionId")),
            display_name=from_union([from_none, from_str], obj.get("displayName")),
            mention_index=from_union([from_none, from_int], obj.get("mentionIndex")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["sessionId"] = from_str(self.session_id)
        result["type"] = self.type
        _put_optional(result, "displayName", self.display_name, from_str)
        _put_optional(result, "mentionIndex", self.mention_index, to_int)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class BinaryAssetReference:
    "A reference to binary data persisted once on a session.binary_asset event and shared by id"
    asset_id: str
    byte_length: int
    mime_type: str
    type: BinaryAssetReferenceType
    description: str | None = None
    metadata: dict[str, Any] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "BinaryAssetReference":
        assert isinstance(obj, dict)
        return BinaryAssetReference(
            asset_id=from_str(obj.get("assetId")),
            byte_length=from_int(obj.get("byteLength")),
            mime_type=from_str(obj.get("mimeType")),
            type=parse_enum(BinaryAssetReferenceType, obj.get("type")),
            description=from_union([from_none, from_str], obj.get("description")),
            metadata=from_union([from_none, lambda x: from_dict(lambda x: x, x)], obj.get("metadata")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["assetId"] = from_str(self.asset_id)
        result["byteLength"] = to_int(self.byte_length)
        result["mimeType"] = from_str(self.mime_type)
        result["type"] = to_enum(BinaryAssetReferenceType, self.type)
        _put_optional(result, "description", self.description, from_str)
        if self.metadata is not None:
            result["metadata"] = from_union([from_none, lambda x: from_dict(lambda x: x, x)], self.metadata)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class BlockedPermissionAction:
    "Privacy-safe reference to a permission-protected action that remains blocked for the current Autopilot epoch"
    episode_id: str
    permission_kind: str
    recovery_reason: PermissionRecoveryReason
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "BlockedPermissionAction":
        assert isinstance(obj, dict)
        return BlockedPermissionAction(
            episode_id=from_str(obj.get("episodeId")),
            permission_kind=from_str(obj.get("permissionKind")),
            recovery_reason=parse_enum(PermissionRecoveryReason, obj.get("recoveryReason")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["episodeId"] = from_str(self.episode_id)
        result["permissionKind"] = from_str(self.permission_kind)
        result["recoveryReason"] = to_enum(PermissionRecoveryReason, self.recovery_reason)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class CanvasRegistryChangedCanvas:
    "A single canvas declaration in `session.canvas.registry_changed`, including provider IDs, display metadata, input schema, and actions."
    canvas_id: str
    description: str
    display_name: str
    extension_id: str
    actions: list[CanvasRegistryChangedCanvasAction] | None = None
    extension_name: str | None = None
    icon: str | None = None
    input_schema: Any = None

    @staticmethod
    def from_dict(obj: Any) -> "CanvasRegistryChangedCanvas":
        assert isinstance(obj, dict)
        return CanvasRegistryChangedCanvas(
            canvas_id=from_str(obj.get("canvasId")),
            description=from_str(obj.get("description")),
            display_name=from_str(obj.get("displayName")),
            extension_id=from_str(obj.get("extensionId")),
            actions=from_union([from_none, lambda x: from_list(CanvasRegistryChangedCanvasAction.from_dict, x)], obj.get("actions")),
            extension_name=from_union([from_none, from_str], obj.get("extensionName")),
            icon=from_union([from_none, from_str], obj.get("icon")),
            input_schema=obj.get("inputSchema"),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["canvasId"] = from_str(self.canvas_id)
        result["description"] = from_str(self.description)
        result["displayName"] = from_str(self.display_name)
        result["extensionId"] = from_str(self.extension_id)
        if self.actions is not None:
            result["actions"] = from_union([from_none, lambda x: from_list(lambda x: to_class(CanvasRegistryChangedCanvasAction, x), x)], self.actions)
        _put_optional(result, "extensionName", self.extension_name, from_str)
        _put_optional(result, "icon", self.icon, from_str)
        if self.input_schema is not None:
            result["inputSchema"] = self.input_schema
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class CanvasRegistryChangedCanvasAction:
    "A single action within a canvas declaration, with its name, optional description, and optional input schema."
    name: str
    description: str | None = None
    input_schema: Any = None

    @staticmethod
    def from_dict(obj: Any) -> "CanvasRegistryChangedCanvasAction":
        assert isinstance(obj, dict)
        return CanvasRegistryChangedCanvasAction(
            name=from_str(obj.get("name")),
            description=from_union([from_none, from_str], obj.get("description")),
            input_schema=obj.get("inputSchema"),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["name"] = from_str(self.name)
        _put_optional(result, "description", self.description, from_str)
        if self.input_schema is not None:
            result["inputSchema"] = self.input_schema
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class CitableSource:
    "A source supplied by a tool that should be made available to the model as citable content."
    content: str
    id: str
    path: str | None = None
    title: str | None = None
    url: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "CitableSource":
        assert isinstance(obj, dict)
        return CitableSource(
            content=from_str(obj.get("content")),
            id=from_str(obj.get("id")),
            path=from_union([from_none, from_str], obj.get("path")),
            title=from_union([from_none, from_str], obj.get("title")),
            url=from_union([from_none, from_str], obj.get("url")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["content"] = from_str(self.content)
        result["id"] = from_str(self.id)
        _put_optional(result, "path", self.path, from_str)
        _put_optional(result, "title", self.title, from_str)
        _put_optional(result, "url", self.url, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class CitationLocationBlock:
    "A content-block range within a structured source document."
    end_block: int
    start_block: int
    type: ClassVar[str] = "block"

    @staticmethod
    def from_dict(obj: Any) -> "CitationLocationBlock":
        assert isinstance(obj, dict)
        return CitationLocationBlock(
            end_block=from_int(obj.get("endBlock")),
            start_block=from_int(obj.get("startBlock")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["endBlock"] = to_int(self.end_block)
        result["startBlock"] = to_int(self.start_block)
        result["type"] = self.type
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class CitationLocationChar:
    "A character range within the source's text content."
    end_index: int
    start_index: int
    type: ClassVar[str] = "char"

    @staticmethod
    def from_dict(obj: Any) -> "CitationLocationChar":
        assert isinstance(obj, dict)
        return CitationLocationChar(
            end_index=from_int(obj.get("endIndex")),
            start_index=from_int(obj.get("startIndex")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["endIndex"] = to_int(self.end_index)
        result["startIndex"] = to_int(self.start_index)
        result["type"] = self.type
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class CitationLocationPage:
    "A page range within a paginated source document."
    end_page: int
    start_page: int
    type: ClassVar[str] = "page"

    @staticmethod
    def from_dict(obj: Any) -> "CitationLocationPage":
        assert isinstance(obj, dict)
        return CitationLocationPage(
            end_page=from_int(obj.get("endPage")),
            start_page=from_int(obj.get("startPage")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["endPage"] = to_int(self.end_page)
        result["startPage"] = to_int(self.start_page)
        result["type"] = self.type
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class CitationReference:
    "A single citation occurrence linking a span of generated text to a supporting source."
    source_id: str
    cited_text: str | None = None
    location: CitationLocation | None = None
    provider_metadata: Any = None

    @staticmethod
    def from_dict(obj: Any) -> "CitationReference":
        assert isinstance(obj, dict)
        return CitationReference(
            source_id=from_str(obj.get("sourceId")),
            cited_text=from_union([from_none, from_str], obj.get("citedText")),
            location=from_union([from_none, _load_CitationLocation], obj.get("location")),
            provider_metadata=obj.get("providerMetadata"),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["sourceId"] = from_str(self.source_id)
        _put_optional(result, "citedText", self.cited_text, from_str)
        if self.location is not None:
            result["location"] = from_union([from_none, lambda x: x.to_dict()], self.location)
        if self.provider_metadata is not None:
            result["providerMetadata"] = self.provider_metadata
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class CitationSource:
    "A source that backs one or more cited spans in the assistant's response."
    id: str
    provider: CitationProvider
    path: str | None = None
    title: str | None = None
    url: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "CitationSource":
        assert isinstance(obj, dict)
        return CitationSource(
            id=from_str(obj.get("id")),
            provider=parse_enum(CitationProvider, obj.get("provider")),
            path=from_union([from_none, from_str], obj.get("path")),
            title=from_union([from_none, from_str], obj.get("title")),
            url=from_union([from_none, from_str], obj.get("url")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["id"] = from_str(self.id)
        result["provider"] = to_enum(CitationProvider, self.provider)
        _put_optional(result, "path", self.path, from_str)
        _put_optional(result, "title", self.title, from_str)
        _put_optional(result, "url", self.url, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class CitationSpan:
    "A contiguous span of generated assistant text and the source references that support it."
    end_index: int
    references: list[CitationReference]
    start_index: int

    @staticmethod
    def from_dict(obj: Any) -> "CitationSpan":
        assert isinstance(obj, dict)
        return CitationSpan(
            end_index=from_int(obj.get("endIndex")),
            references=from_list(CitationReference.from_dict, obj.get("references")),
            start_index=from_int(obj.get("startIndex")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["endIndex"] = to_int(self.end_index)
        result["references"] = from_list(lambda x: to_class(CitationReference, x), self.references)
        result["startIndex"] = to_int(self.start_index)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class Citations:
    "Provider-agnostic citations linking spans of the assistant's response to their supporting sources."
    sources: list[CitationSource]
    spans: list[CitationSpan]

    @staticmethod
    def from_dict(obj: Any) -> "Citations":
        assert isinstance(obj, dict)
        return Citations(
            sources=from_list(CitationSource.from_dict, obj.get("sources")),
            spans=from_list(CitationSpan.from_dict, obj.get("spans")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["sources"] = from_list(lambda x: to_class(CitationSource, x), self.sources)
        result["spans"] = from_list(lambda x: to_class(CitationSpan, x), self.spans)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class EscalationAvailability:
    "Whether the user can escalate the current Auto or Fusion turn to a stronger pre-minted model or plan."
    available: bool
    target: EscalationTarget | None = None
    unavailable_reason: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "EscalationAvailability":
        assert isinstance(obj, dict)
        return EscalationAvailability(
            available=from_bool(obj.get("available")),
            target=from_union([from_none, EscalationTarget.from_dict], obj.get("target")),
            unavailable_reason=from_union([from_none, from_str], obj.get("unavailableReason")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["available"] = from_bool(self.available)
        if self.target is not None:
            result["target"] = from_union([from_none, lambda x: to_class(EscalationTarget, x)], self.target)
        _put_optional(result, "unavailableReason", self.unavailable_reason, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class EscalationTarget:
    "Validated model or Fusion workflow plan that escalation targets."
    model_id: str
    pattern: str | None = None
    reasoning_effort: str | None = None
    steps: list[EscalationTargetStep] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "EscalationTarget":
        assert isinstance(obj, dict)
        return EscalationTarget(
            model_id=from_str(obj.get("modelId")),
            pattern=from_union([from_none, from_str], obj.get("pattern")),
            reasoning_effort=from_union([from_none, from_str], obj.get("reasoningEffort")),
            steps=from_union([from_none, lambda x: from_list(EscalationTargetStep.from_dict, x)], obj.get("steps")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["modelId"] = from_str(self.model_id)
        _put_optional(result, "pattern", self.pattern, from_str)
        _put_optional(result, "reasoningEffort", self.reasoning_effort, from_str)
        if self.steps is not None:
            result["steps"] = from_union([from_none, lambda x: from_list(lambda x: to_class(EscalationTargetStep, x), x)], self.steps)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class EscalationTargetStep:
    "A planned step in a multi-model Fusion escalation target."
    model_id: str
    role: str
    reasoning_effort: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "EscalationTargetStep":
        assert isinstance(obj, dict)
        return EscalationTargetStep(
            model_id=from_str(obj.get("modelId")),
            role=from_str(obj.get("role")),
            reasoning_effort=from_union([from_none, from_str], obj.get("reasoningEffort")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["modelId"] = from_str(self.model_id)
        result["role"] = from_str(self.role)
        _put_optional(result, "reasoningEffort", self.reasoning_effort, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class FusionAttribution:
    "Experimental attribution linking an ordinary event to the HydraFusion turn, phase, and concrete source that produced it."
    fusion_id: str
    pattern: str
    policy: str
    synthetic_model: str
    commit_id: str | None = None
    conversation_scope: str | None = None
    has_user_steering: bool | None = None
    occurred_at: str | None = None
    phase_id: str | None = None
    phase_kind: str | None = None
    role: str | None = None
    source_model: str | None = None
    source_phase_id: str | None = None
    turn_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "FusionAttribution":
        assert isinstance(obj, dict)
        return FusionAttribution(
            fusion_id=from_str(obj.get("fusionId")),
            pattern=from_str(obj.get("pattern")),
            policy=from_str(obj.get("policy")),
            synthetic_model=from_str(obj.get("syntheticModel")),
            commit_id=from_union([from_none, from_str], obj.get("commitId")),
            conversation_scope=from_union([from_none, from_str], obj.get("conversationScope")),
            has_user_steering=from_union([from_none, from_bool], obj.get("hasUserSteering")),
            occurred_at=from_union([from_none, from_str], obj.get("occurredAt")),
            phase_id=from_union([from_none, from_str], obj.get("phaseId")),
            phase_kind=from_union([from_none, from_str], obj.get("phaseKind")),
            role=from_union([from_none, from_str], obj.get("role")),
            source_model=from_union([from_none, from_str], obj.get("sourceModel")),
            source_phase_id=from_union([from_none, from_str], obj.get("sourcePhaseId")),
            turn_id=from_union([from_none, from_str], obj.get("turnId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["fusionId"] = from_str(self.fusion_id)
        result["pattern"] = from_str(self.pattern)
        result["policy"] = from_str(self.policy)
        result["syntheticModel"] = from_str(self.synthetic_model)
        _put_optional(result, "commitId", self.commit_id, from_str)
        _put_optional(result, "conversationScope", self.conversation_scope, from_str)
        _put_optional(result, "hasUserSteering", self.has_user_steering, from_bool)
        _put_optional(result, "occurredAt", self.occurred_at, from_str)
        _put_optional(result, "phaseId", self.phase_id, from_str)
        _put_optional(result, "phaseKind", self.phase_kind, from_str)
        _put_optional(result, "role", self.role, from_str)
        _put_optional(result, "sourceModel", self.source_model, from_str)
        _put_optional(result, "sourcePhaseId", self.source_phase_id, from_str)
        _put_optional(result, "turnId", self.turn_id, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class FusionCritic:
    # Experimental: this field is part of an experimental API and may change or be removed.
    model: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    phase_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    reasoning_effort: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "FusionCritic":
        assert isinstance(obj, dict)
        return FusionCritic(
            model=from_str(obj.get("model")),
            phase_id=from_str(obj.get("phaseId")),
            reasoning_effort=from_union([from_none, from_str], obj.get("reasoningEffort")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["model"] = from_str(self.model)
        result["phaseId"] = from_str(self.phase_id)
        _put_optional(result, "reasoningEffort", self.reasoning_effort, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class FusionFollowUpRecommendation:
    "Durable server recommendation for subsequent HydraFusion turns."
    compaction_turn: FusionFollowUpAction
    user_turn: FusionFollowUpAction

    @staticmethod
    def from_dict(obj: Any) -> "FusionFollowUpRecommendation":
        assert isinstance(obj, dict)
        return FusionFollowUpRecommendation(
            compaction_turn=parse_enum(FusionFollowUpAction, obj.get("compactionTurn")),
            user_turn=parse_enum(FusionFollowUpAction, obj.get("userTurn")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["compactionTurn"] = to_enum(FusionFollowUpAction, self.compaction_turn)
        result["userTurn"] = to_enum(FusionFollowUpAction, self.user_turn)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class FusionPhasePlanStep:
    "Presentation-neutral phase planned for a HydraFusion turn."
    conditional: bool
    kind: FusionPhaseKind
    role: str
    scope: FusionConversationScope

    @staticmethod
    def from_dict(obj: Any) -> "FusionPhasePlanStep":
        assert isinstance(obj, dict)
        return FusionPhasePlanStep(
            conditional=from_bool(obj.get("conditional")),
            kind=parse_enum(FusionPhaseKind, obj.get("kind")),
            role=from_str(obj.get("role")),
            scope=parse_enum(FusionConversationScope, obj.get("scope")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["conditional"] = from_bool(self.conditional)
        result["kind"] = to_enum(FusionPhaseKind, self.kind)
        result["role"] = from_str(self.role)
        result["scope"] = to_enum(FusionConversationScope, self.scope)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class FusionPhaseUsage:
    "Aggregate concrete-model usage for one HydraFusion phase."
    cached_tokens: int
    input_tokens: int
    output_tokens: int
    request_count: int
    total_nano_aiu: float
    cache_write_tokens: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "FusionPhaseUsage":
        assert isinstance(obj, dict)
        return FusionPhaseUsage(
            cached_tokens=from_int(obj.get("cachedTokens")),
            input_tokens=from_int(obj.get("inputTokens")),
            output_tokens=from_int(obj.get("outputTokens")),
            request_count=from_int(obj.get("requestCount")),
            total_nano_aiu=from_float(obj.get("totalNanoAiu")),
            cache_write_tokens=from_union([from_none, from_int], obj.get("cacheWriteTokens")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["cachedTokens"] = to_int(self.cached_tokens)
        result["inputTokens"] = to_int(self.input_tokens)
        result["outputTokens"] = to_int(self.output_tokens)
        result["requestCount"] = to_int(self.request_count)
        result["totalNanoAiu"] = to_float(self.total_nano_aiu)
        _put_optional(result, "cacheWriteTokens", self.cache_write_tokens, to_int)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class FusionScores:
    "Validated HydraFusion routing capability scores."
    code_gen: float
    debugging: float
    reasoning: float
    tool_use: float

    @staticmethod
    def from_dict(obj: Any) -> "FusionScores":
        assert isinstance(obj, dict)
        return FusionScores(
            code_gen=from_float(obj.get("codeGen")),
            debugging=from_float(obj.get("debugging")),
            reasoning=from_float(obj.get("reasoning")),
            tool_use=from_float(obj.get("toolUse")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["codeGen"] = to_float(self.code_gen)
        result["debugging"] = to_float(self.debugging)
        result["reasoning"] = to_float(self.reasoning)
        result["toolUse"] = to_float(self.tool_use)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class _FusionStagedTerminal:
    "Internal durable terminal request staged by a HydraFusion phase until an idempotent final commit selects it."
    arguments: str
    assistant_message: Any
    phase_id: str
    tool_call_id: str
    tool_name: str

    @staticmethod
    def from_dict(obj: Any) -> "_FusionStagedTerminal":
        assert isinstance(obj, dict)
        return _FusionStagedTerminal(
            arguments=from_str(obj.get("arguments")),
            assistant_message=obj.get("assistantMessage"),
            phase_id=from_str(obj.get("phaseId")),
            tool_call_id=from_str(obj.get("toolCallId")),
            tool_name=from_str(obj.get("toolName")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["arguments"] = from_str(self.arguments)
        result["assistantMessage"] = self.assistant_message
        result["phaseId"] = from_str(self.phase_id)
        result["toolCallId"] = from_str(self.tool_call_id)
        result["toolName"] = from_str(self.tool_name)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class ModelProviderRef:
    "A neutral reference to the model provider that produced a model: an opaque id, a human-readable label, and the provider kind. Carried on each enumerated Model so consumers can group by provider without reaching into a provider-shaped internal type."
    id: str
    kind: ModelProviderKind
    label: str

    @staticmethod
    def from_dict(obj: Any) -> "ModelProviderRef":
        assert isinstance(obj, dict)
        return ModelProviderRef(
            id=from_str(obj.get("id")),
            kind=parse_enum(ModelProviderKind, obj.get("kind")),
            label=from_str(obj.get("label")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["id"] = from_str(self.id)
        result["kind"] = to_enum(ModelProviderKind, self.kind)
        result["label"] = from_str(self.label)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class NextActionPredictionChangedData:
    "Current memory-only suggestions; keep the snapshot with the highest (epoch, revision)."
    epoch: int
    revision: int
    suggestions: list[NextActionSuggestion]

    @staticmethod
    def from_dict(obj: Any) -> "NextActionPredictionChangedData":
        assert isinstance(obj, dict)
        return NextActionPredictionChangedData(
            epoch=from_int(obj.get("epoch")),
            revision=from_int(obj.get("revision")),
            suggestions=from_list(NextActionSuggestion.from_dict, obj.get("suggestions")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["epoch"] = to_int(self.epoch)
        result["revision"] = to_int(self.revision)
        result["suggestions"] = from_list(lambda x: to_class(NextActionSuggestion, x), self.suggestions)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class NextActionSuggestion:
    "One open Next Action Prediction suggestion: the user's next message (`reply`) or a correction for the running agent (`steer`)."
    id: str
    kind: NextActionSuggestionKind
    text: str
    answers: NextActionSuggestionAnswers | None = None
    applied: bool | None = None
    continues: NextActionSuggestionContinues | None = None
    external_instruction: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "NextActionSuggestion":
        assert isinstance(obj, dict)
        return NextActionSuggestion(
            id=from_str(obj.get("id")),
            kind=parse_enum(NextActionSuggestionKind, obj.get("kind")),
            text=from_str(obj.get("text")),
            answers=from_union([from_none, NextActionSuggestionAnswers.from_dict], obj.get("answers")),
            applied=from_union([from_none, from_bool], obj.get("applied")),
            continues=from_union([from_none, NextActionSuggestionContinues.from_dict], obj.get("continues")),
            external_instruction=from_union([from_none, from_bool], obj.get("externalInstruction")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["id"] = from_str(self.id)
        result["kind"] = to_enum(NextActionSuggestionKind, self.kind)
        result["text"] = from_str(self.text)
        if self.answers is not None:
            result["answers"] = from_union([from_none, lambda x: to_class(NextActionSuggestionAnswers, x)], self.answers)
        _put_optional(result, "applied", self.applied, from_bool)
        if self.continues is not None:
            result["continues"] = from_union([from_none, lambda x: to_class(NextActionSuggestionContinues, x)], self.continues)
        _put_optional(result, "externalInstruction", self.external_instruction, from_bool)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class NextActionSuggestionAnswerField:
    "A suggested answer to one question (one page) of a pending request."
    field: str | None = None
    selected_options: list[str] | None = None
    text: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "NextActionSuggestionAnswerField":
        assert isinstance(obj, dict)
        return NextActionSuggestionAnswerField(
            field=from_union([from_none, from_str], obj.get("field")),
            selected_options=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("selectedOptions")),
            text=from_union([from_none, from_str], obj.get("text")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        _put_optional(result, "field", self.field, from_str)
        if self.selected_options is not None:
            result["selectedOptions"] = from_union([from_none, lambda x: from_list(from_str, x)], self.selected_options)
        _put_optional(result, "text", self.text, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class NextActionSuggestionAnswers:
    "Suggested answers for a pending question, one per page of the request."
    fields: list[NextActionSuggestionAnswerField]
    request_id: str

    @staticmethod
    def from_dict(obj: Any) -> "NextActionSuggestionAnswers":
        assert isinstance(obj, dict)
        return NextActionSuggestionAnswers(
            fields=from_list(NextActionSuggestionAnswerField.from_dict, obj.get("fields")),
            request_id=from_str(obj.get("requestId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["fields"] = from_list(lambda x: to_class(NextActionSuggestionAnswerField, x), self.fields)
        result["requestId"] = from_str(self.request_id)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class NextActionSuggestionContinues:
    "The unsent input text a suggestion continues."
    input_id: str
    version: int

    @staticmethod
    def from_dict(obj: Any) -> "NextActionSuggestionContinues":
        assert isinstance(obj, dict)
        return NextActionSuggestionContinues(
            input_id=from_str(obj.get("inputId")),
            version=from_int(obj.get("version")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["inputId"] = from_str(self.input_id)
        result["version"] = to_int(self.version)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class OmittedBinaryResult:
    "A binary result whose data was omitted from persistence due to the inline size limit"
    byte_length: int
    mime_type: str
    omitted_reason: OmittedBinaryOmittedReason
    type: OmittedBinaryType
    description: str | None = None
    metadata: dict[str, Any] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "OmittedBinaryResult":
        assert isinstance(obj, dict)
        return OmittedBinaryResult(
            byte_length=from_int(obj.get("byteLength")),
            mime_type=from_str(obj.get("mimeType")),
            omitted_reason=parse_enum(OmittedBinaryOmittedReason, obj.get("omittedReason")),
            type=parse_enum(OmittedBinaryType, obj.get("type")),
            description=from_union([from_none, from_str], obj.get("description")),
            metadata=from_union([from_none, lambda x: from_dict(lambda x: x, x)], obj.get("metadata")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["byteLength"] = to_int(self.byte_length)
        result["mimeType"] = from_str(self.mime_type)
        result["omittedReason"] = to_enum(OmittedBinaryOmittedReason, self.omitted_reason)
        result["type"] = to_enum(OmittedBinaryType, self.type)
        _put_optional(result, "description", self.description, from_str)
        if self.metadata is not None:
            result["metadata"] = from_union([from_none, lambda x: from_dict(lambda x: x, x)], self.metadata)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class PermissionAssentDetectedData:
    "Historical decode-only contextual-assent marker. Current runtimes do not project it into the conversation or permission flow."
    # Experimental: this field is part of an experimental API and may change or be removed.
    request_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    turn_index: int

    @staticmethod
    def from_dict(obj: Any) -> "PermissionAssentDetectedData":
        assert isinstance(obj, dict)
        return PermissionAssentDetectedData(
            request_id=from_str(obj.get("requestId")),
            turn_index=from_int(obj.get("turnIndex")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["requestId"] = from_str(self.request_id)
        result["turnIndex"] = to_int(self.turn_index)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class PermissionAssistedApproval:
    "Assisted-approval judge information attached to a permission request. Present only in assisted mode; its absence means the judge did not evaluate the request. The `recommendation` conveys the judge's disposition for this request."
    recommendation: AssistedApprovalRecommendation
    # Experimental: this field is part of an experimental API and may change or be removed.
    approval_required_command_segments: list[int] | None = None
    evaluation: PermissionApprovalEvaluation | None = None
    evaluation_id: str | None = None
    failure_reason: AssistedApprovalJudgeFailureReason | None = None
    model: str | None = None
    reason: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    user_feedback_upload: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionAssistedApproval":
        assert isinstance(obj, dict)
        return PermissionAssistedApproval(
            recommendation=parse_enum(AssistedApprovalRecommendation, obj.get("recommendation")),
            approval_required_command_segments=from_union([from_none, lambda x: from_list(from_int, x)], obj.get("approvalRequiredCommandSegments")),
            evaluation=from_union([from_none, PermissionApprovalEvaluation.from_dict], obj.get("evaluation")),
            evaluation_id=from_union([from_none, from_str], obj.get("evaluationId")),
            failure_reason=from_union([from_none, lambda x: parse_enum(AssistedApprovalJudgeFailureReason, x)], obj.get("failureReason")),
            model=from_union([from_none, from_str], obj.get("model")),
            reason=from_union([from_none, from_str], obj.get("reason")),
            user_feedback_upload=from_union([from_none, from_bool], obj.get("userFeedbackUpload")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["recommendation"] = to_enum(AssistedApprovalRecommendation, self.recommendation)
        if self.approval_required_command_segments is not None:
            result["approvalRequiredCommandSegments"] = from_union([from_none, lambda x: from_list(to_int, x)], self.approval_required_command_segments)
        if self.evaluation is not None:
            result["evaluation"] = from_union([from_none, lambda x: to_class(PermissionApprovalEvaluation, x)], self.evaluation)
        _put_optional(result, "evaluationId", self.evaluation_id, from_str)
        if self.failure_reason is not None:
            result["failureReason"] = from_union([from_none, lambda x: to_enum(AssistedApprovalJudgeFailureReason, x)], self.failure_reason)
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "reason", self.reason, from_str)
        _put_optional(result, "userFeedbackUpload", self.user_feedback_upload, from_bool)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class PermissionCarriedForwardData:
    "Historical decode-only receipt from the retired Assisted Permissions authorization extractor. Current runtimes ignore it for permission decisions."
    # Experimental: this field is part of an experimental API and may change or be removed.
    decision_source: PermissionDecisionSource
    # Experimental: this field is part of an experimental API and may change or be removed.
    record_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    request_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    tool_call_id: str

    @staticmethod
    def from_dict(obj: Any) -> "PermissionCarriedForwardData":
        assert isinstance(obj, dict)
        return PermissionCarriedForwardData(
            decision_source=parse_enum(PermissionDecisionSource, obj.get("decisionSource")),
            record_id=from_str(obj.get("recordId")),
            request_id=from_str(obj.get("requestId")),
            tool_call_id=from_str(obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["decisionSource"] = to_enum(PermissionDecisionSource, self.decision_source)
        result["recordId"] = from_str(self.record_id)
        result["requestId"] = from_str(self.request_id)
        result["toolCallId"] = from_str(self.tool_call_id)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class PermissionContextualAuthorizationData:
    "Historical decode-only contextual authorization claim. Current runtimes preserve the payload but do not establish authority from it."
    # Experimental: this field is part of an experimental API and may change or be removed.
    polarity: PermissionMessageAuthorizationPolarity
    # Experimental: this field is part of an experimental API and may change or be removed.
    record_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    request_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    span_end: int
    # Experimental: this field is part of an experimental API and may change or be removed.
    span_start: int
    # Experimental: this field is part of an experimental API and may change or be removed.
    turn_index: int

    @staticmethod
    def from_dict(obj: Any) -> "PermissionContextualAuthorizationData":
        assert isinstance(obj, dict)
        return PermissionContextualAuthorizationData(
            polarity=parse_enum(PermissionMessageAuthorizationPolarity, obj.get("polarity")),
            record_id=from_str(obj.get("recordId")),
            request_id=from_str(obj.get("requestId")),
            span_end=from_int(obj.get("spanEnd")),
            span_start=from_int(obj.get("spanStart")),
            turn_index=from_int(obj.get("turnIndex")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["polarity"] = to_enum(PermissionMessageAuthorizationPolarity, self.polarity)
        result["recordId"] = from_str(self.record_id)
        result["requestId"] = from_str(self.request_id)
        result["spanEnd"] = to_int(self.span_end)
        result["spanStart"] = to_int(self.span_start)
        result["turnIndex"] = to_int(self.turn_index)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class PermissionMessageAuthorizationData:
    "Historical decode-only claim from the retired Assisted Permissions authorization extractor. Current runtimes preserve the payload but do not establish authority from it."
    # Experimental: this field is part of an experimental API and may change or be removed.
    action_class: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    polarity: PermissionMessageAuthorizationPolarity
    # Experimental: this field is part of an experimental API and may change or be removed.
    record_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    span_end: int
    # Experimental: this field is part of an experimental API and may change or be removed.
    span_start: int
    # Experimental: this field is part of an experimental API and may change or be removed.
    turn_index: int
    # Experimental: this field is part of an experimental API and may change or be removed.
    target_members: list[str] | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    task: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    world: Any = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionMessageAuthorizationData":
        assert isinstance(obj, dict)
        return PermissionMessageAuthorizationData(
            action_class=from_str(obj.get("actionClass")),
            polarity=parse_enum(PermissionMessageAuthorizationPolarity, obj.get("polarity")),
            record_id=from_str(obj.get("recordId")),
            span_end=from_int(obj.get("spanEnd")),
            span_start=from_int(obj.get("spanStart")),
            turn_index=from_int(obj.get("turnIndex")),
            target_members=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("targetMembers")),
            task=from_union([from_none, from_str], obj.get("task")),
            world=obj.get("world"),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["actionClass"] = from_str(self.action_class)
        result["polarity"] = to_enum(PermissionMessageAuthorizationPolarity, self.polarity)
        result["recordId"] = from_str(self.record_id)
        result["spanEnd"] = to_int(self.span_end)
        result["spanStart"] = to_int(self.span_start)
        result["turnIndex"] = to_int(self.turn_index)
        if self.target_members is not None:
            result["targetMembers"] = from_union([from_none, lambda x: from_list(from_str, x)], self.target_members)
        _put_optional(result, "task", self.task, from_str)
        if self.world is not None:
            result["world"] = self.world
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class PermissionMessageAuthorizationDegradedData:
    "Historical decode-only degradation marker from the retired extractor. Current runtimes ignore it for permission decisions."
    # Experimental: this field is part of an experimental API and may change or be removed.
    turn_index: int

    @staticmethod
    def from_dict(obj: Any) -> "PermissionMessageAuthorizationDegradedData":
        assert isinstance(obj, dict)
        return PermissionMessageAuthorizationDegradedData(
            turn_index=from_int(obj.get("turnIndex")),
        )

    def to_dict(self) -> dict:
        return {"turnIndex": to_int(self.turn_index)}


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class PermissionMessageAuthorizationReadData:
    "Historical decode-only extractor progress marker. Current runtimes do not run or resume extraction from it."
    # Experimental: this field is part of an experimental API and may change or be removed.
    turn_index: int
    # Experimental: this field is part of an experimental API and may change or be removed.
    activates_extraction: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionMessageAuthorizationReadData":
        assert isinstance(obj, dict)
        return PermissionMessageAuthorizationReadData(
            turn_index=from_int(obj.get("turnIndex")),
            activates_extraction=from_union([from_none, from_bool], obj.get("activatesExtraction")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["turnIndex"] = to_int(self.turn_index)
        _put_optional(result, "activatesExtraction", self.activates_extraction, from_bool)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class PermissionRecoveryRunState:
    "Replay-safe epoch counters for Autopilot Assisted Permissions recovery"
    consecutive_blocked_episodes: int
    terminal_outcome_claimed: bool
    total_denial_dispositions: int
    permission_recovery_terminal_claimed: bool | None = None
    recent_outcomes: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRecoveryRunState":
        assert isinstance(obj, dict)
        return PermissionRecoveryRunState(
            consecutive_blocked_episodes=from_int(obj.get("consecutiveBlockedEpisodes")),
            terminal_outcome_claimed=from_bool(obj.get("terminalOutcomeClaimed")),
            total_denial_dispositions=from_int(obj.get("totalDenialDispositions")),
            permission_recovery_terminal_claimed=from_union([from_none, from_bool], obj.get("permissionRecoveryTerminalClaimed")),
            recent_outcomes=from_union([from_none, from_str], obj.get("recentOutcomes")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["consecutiveBlockedEpisodes"] = to_int(self.consecutive_blocked_episodes)
        result["terminalOutcomeClaimed"] = from_bool(self.terminal_outcome_claimed)
        result["totalDenialDispositions"] = to_int(self.total_denial_dispositions)
        _put_optional(result, "permissionRecoveryTerminalClaimed", self.permission_recovery_terminal_claimed, from_bool)
        _put_optional(result, "recentOutcomes", self.recent_outcomes, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class PermissionSandboxPathGrant:
    "A sandbox filesystem policy edit that would let a blocked operation run inside the sandbox instead of outside it. Offered only on a sandbox escalation request whose denial adding this path lifts, and only when managed policy permits the grant. A host accepts it with session.sandbox.grantPathForRequest, which adds the path to the session's sandbox policy and re-runs the operation sandboxed. A host that persists sandbox settings must save the optional policy spelling when present; otherwise it must escape every literal `$` in the concrete path as `$$` before saving that path."
    access: PermissionSandboxPathGrantAccess
    path: str
    denied_path: str | None = None
    persisted_path: str | None = None
    removed_readonly_paths: list[str] | None = None
    rerun_may_repeat_side_effects: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionSandboxPathGrant":
        assert isinstance(obj, dict)
        return PermissionSandboxPathGrant(
            access=parse_enum(PermissionSandboxPathGrantAccess, obj.get("access")),
            path=from_str(obj.get("path")),
            denied_path=from_union([from_none, from_str], obj.get("deniedPath")),
            persisted_path=from_union([from_none, from_str], obj.get("persistedPath")),
            removed_readonly_paths=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("removedReadonlyPaths")),
            rerun_may_repeat_side_effects=from_union([from_none, from_bool], obj.get("rerunMayRepeatSideEffects")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["access"] = to_enum(PermissionSandboxPathGrantAccess, self.access)
        result["path"] = from_str(self.path)
        _put_optional(result, "deniedPath", self.denied_path, from_str)
        _put_optional(result, "persistedPath", self.persisted_path, from_str)
        if self.removed_readonly_paths is not None:
            result["removedReadonlyPaths"] = from_union([from_none, lambda x: from_list(from_str, x)], self.removed_readonly_paths)
        _put_optional(result, "rerunMayRepeatSideEffects", self.rerun_may_repeat_side_effects, from_bool)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class ProviderMonthlyUsage:
    "An authoritative monthly usage reading for the observation's provider, account, and service."
    scope: ProviderMonthlyUsageScope
    state: ProviderMonthlyUsageState
    unit: ProviderQuotaUnit
    consumed_quantity: float | None = None
    cycle_start: str | None = None
    queried_at: str | None = None
    reset_on: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ProviderMonthlyUsage":
        assert isinstance(obj, dict)
        return ProviderMonthlyUsage(
            scope=parse_enum(ProviderMonthlyUsageScope, obj.get("scope")),
            state=parse_enum(ProviderMonthlyUsageState, obj.get("state")),
            unit=parse_enum(ProviderQuotaUnit, obj.get("unit")),
            consumed_quantity=from_union([from_none, from_float], obj.get("consumedQuantity")),
            cycle_start=from_union([from_none, from_str], obj.get("cycleStart")),
            queried_at=from_union([from_none, from_str], obj.get("queriedAt")),
            reset_on=from_union([from_none, from_str], obj.get("resetOn")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["scope"] = to_enum(ProviderMonthlyUsageScope, self.scope)
        result["state"] = to_enum(ProviderMonthlyUsageState, self.state)
        result["unit"] = to_enum(ProviderQuotaUnit, self.unit)
        _put_optional(result, "consumedQuantity", self.consumed_quantity, to_float)
        _put_optional(result, "cycleStart", self.cycle_start, from_str)
        _put_optional(result, "queriedAt", self.queried_at, from_str)
        _put_optional(result, "resetOn", self.reset_on, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class ProviderQuotaState:
    "An account quota reading. Absence of a quantity is unknown, never zero."
    access_state: ProviderQuotaAccessState
    capacity_state: ProviderQuotaCapacityState
    provider: ModelProviderRef
    quota_id: str
    unit: ProviderQuotaUnit
    acquisition_error: str | None = None
    acquisition_status: ProviderQuotaAcquisitionStatus | None = None
    available_quantity: int | None = None
    budget_metadata: ProviderQuotaBudgetMetadata | None = None
    compatibility_key: str | None = None
    entitled_quantity: int | None = None
    has_quota: bool | None = None
    http_status: int | None = None
    monthly_usage: ProviderMonthlyUsage | None = None
    observation_kind: ProviderQuotaObservationKind | None = None
    observed_at: str | None = None
    quantity_kind: ProviderQuotaQuantityKind | None = None
    reason: str | None = None
    service: str | None = None
    source: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ProviderQuotaState":
        assert isinstance(obj, dict)
        return ProviderQuotaState(
            access_state=parse_enum(ProviderQuotaAccessState, obj.get("accessState")),
            capacity_state=parse_enum(ProviderQuotaCapacityState, obj.get("capacityState")),
            provider=ModelProviderRef.from_dict(obj.get("provider")),
            quota_id=from_str(obj.get("quotaId")),
            unit=parse_enum(ProviderQuotaUnit, obj.get("unit")),
            acquisition_error=from_union([from_none, from_str], obj.get("acquisitionError")),
            acquisition_status=from_union([from_none, lambda x: parse_enum(ProviderQuotaAcquisitionStatus, x)], obj.get("acquisitionStatus")),
            available_quantity=from_union([from_none, from_int], obj.get("availableQuantity")),
            budget_metadata=from_union([from_none, ProviderQuotaBudgetMetadata.from_dict], obj.get("budgetMetadata")),
            compatibility_key=from_union([from_none, from_str], obj.get("compatibilityKey")),
            entitled_quantity=from_union([from_none, from_int], obj.get("entitledQuantity")),
            has_quota=from_union([from_none, from_bool], obj.get("hasQuota")),
            http_status=from_union([from_none, from_int], obj.get("httpStatus")),
            monthly_usage=from_union([from_none, ProviderMonthlyUsage.from_dict], obj.get("monthlyUsage")),
            observation_kind=from_union([from_none, lambda x: parse_enum(ProviderQuotaObservationKind, x)], obj.get("observationKind")),
            observed_at=from_union([from_none, from_str], obj.get("observedAt")),
            quantity_kind=from_union([from_none, lambda x: parse_enum(ProviderQuotaQuantityKind, x)], obj.get("quantityKind")),
            reason=from_union([from_none, from_str], obj.get("reason")),
            service=from_union([from_none, from_str], obj.get("service")),
            source=from_union([from_none, from_str], obj.get("source")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["accessState"] = to_enum(ProviderQuotaAccessState, self.access_state)
        result["capacityState"] = to_enum(ProviderQuotaCapacityState, self.capacity_state)
        result["provider"] = to_class(ModelProviderRef, self.provider)
        result["quotaId"] = from_str(self.quota_id)
        result["unit"] = to_enum(ProviderQuotaUnit, self.unit)
        _put_optional(result, "acquisitionError", self.acquisition_error, from_str)
        if self.acquisition_status is not None:
            result["acquisitionStatus"] = from_union([from_none, lambda x: to_enum(ProviderQuotaAcquisitionStatus, x)], self.acquisition_status)
        _put_optional(result, "availableQuantity", self.available_quantity, to_int)
        if self.budget_metadata is not None:
            result["budgetMetadata"] = from_union([from_none, lambda x: to_class(ProviderQuotaBudgetMetadata, x)], self.budget_metadata)
        _put_optional(result, "compatibilityKey", self.compatibility_key, from_str)
        _put_optional(result, "entitledQuantity", self.entitled_quantity, to_int)
        _put_optional(result, "hasQuota", self.has_quota, from_bool)
        _put_optional(result, "httpStatus", self.http_status, to_int)
        if self.monthly_usage is not None:
            result["monthlyUsage"] = from_union([from_none, lambda x: to_class(ProviderMonthlyUsage, x)], self.monthly_usage)
        if self.observation_kind is not None:
            result["observationKind"] = from_union([from_none, lambda x: to_enum(ProviderQuotaObservationKind, x)], self.observation_kind)
        _put_optional(result, "observedAt", self.observed_at, from_str)
        if self.quantity_kind is not None:
            result["quantityKind"] = from_union([from_none, lambda x: to_enum(ProviderQuotaQuantityKind, x)], self.quantity_kind)
        _put_optional(result, "reason", self.reason, from_str)
        _put_optional(result, "service", self.service, from_str)
        _put_optional(result, "source", self.source, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SensitivityLabel:
    "A Microsoft Purview sensitivity label, as applied to a model request or reported by a tool result or extension attachment."
    id: str
    name: str
    color: str | None = None
    is_encrypted: bool | None = None
    tooltip: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SensitivityLabel":
        assert isinstance(obj, dict)
        return SensitivityLabel(
            id=from_str(obj.get("id")),
            name=from_str(obj.get("name")),
            color=from_union([from_none, from_str], obj.get("color")),
            is_encrypted=from_union([from_none, from_bool], obj.get("isEncrypted")),
            tooltip=from_union([from_none, from_str], obj.get("tooltip")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["id"] = from_str(self.id)
        result["name"] = from_str(self.name)
        _put_optional(result, "color", self.color, from_str)
        _put_optional(result, "isEncrypted", self.is_encrypted, from_bool)
        _put_optional(result, "tooltip", self.tooltip, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SensitivityLabelFailure:
    "Why the provider could not determine a sensitivity label."
    category: str
    retryable: bool
    status: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SensitivityLabelFailure":
        assert isinstance(obj, dict)
        return SensitivityLabelFailure(
            category=from_str(obj.get("category")),
            retryable=from_bool(obj.get("retryable")),
            status=from_union([from_none, from_int], obj.get("status")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["category"] = from_str(self.category)
        result["retryable"] = from_bool(self.retryable)
        _put_optional(result, "status", self.status, to_int)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class ServiceTierOptions:
    "Service tier preference for the session's model requests. The preference persists across model switches and resume. `flex` applies only to requests whose resolved model advertises it in `supportedServiceTiers`; other requests use the standard tier and the session emits a `service_tier_unsupported` warning when the effective tier changes. Auxiliary requests such as compaction and title generation always use the standard tier."
    tier: ServiceTier
    timeout_seconds: int | None = None
    fallback_tier: ServiceTier | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ServiceTierOptions":
        assert isinstance(obj, dict)
        return ServiceTierOptions(
            tier=parse_enum(ServiceTier, obj.get("tier")),
            timeout_seconds=from_union([from_none, from_int], obj.get("timeoutSeconds")),
            fallback_tier=from_union([from_none, lambda x: parse_enum(ServiceTier, x)], obj.get("fallbackTier")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["tier"] = to_enum(ServiceTier, self.tier)
        _put_optional(result, "timeoutSeconds", self.timeout_seconds, to_int)
        if self.fallback_tier is not None:
            result["fallbackTier"] = from_union([from_none, lambda x: to_enum(ServiceTier, x)], self.fallback_tier)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionAutoModeResolvedData:
    "Auto or Fusion Single resolution: the concrete model the session settled on, with an optional explanation. Published when routing selects a model that differs from the one last published in the current selection, or when a degraded Fusion fallback occurs (even if chosenModel matches the previously published model); selecting a model, switching Auto tiers, or returning to Auto starts a new selection. Does not change the user's selected model or tier. Lets SDK clients render the chosen model and its selection notice. The core selection fields (chosenModel/reasoningBucket/categoryScores) are stable; the routing-analytics fields (predictedLabel/confidence/candidateModels) mirror the upstream intent service and may evolve, hence the event's experimental stability."
    chosen_model: str
    auto_tier: AutoTier | None = None
    available_models: list[str] | None = None
    candidate_models: list[str] | None = None
    category_scores: dict[str, float] | None = None
    chosen_shortfall: float | None = None
    confidence: float | None = None
    end_to_end_latency_ms: float | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    escalation: EscalationAvailability | None = None
    fallback: bool | None = None
    fallback_reason: str | None = None
    has_image: bool | None = None
    predicted_label: str | None = None
    reasoning_bucket: AutoModeResolvedReasoningBucket | None = None
    router_latency_ms: float | None = None
    routing_method: str | None = None
    selection_reason: str | None = None
    sticky_override: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionAutoModeResolvedData":
        assert isinstance(obj, dict)
        return SessionAutoModeResolvedData(
            chosen_model=from_str(obj.get("chosenModel")),
            auto_tier=from_union([from_none, lambda x: parse_enum(AutoTier, x)], obj.get("autoTier")),
            available_models=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("availableModels")),
            candidate_models=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("candidateModels")),
            category_scores=from_union([from_none, lambda x: from_dict(from_float, x)], obj.get("categoryScores")),
            chosen_shortfall=from_union([from_none, from_float], obj.get("chosenShortfall")),
            confidence=from_union([from_none, from_float], obj.get("confidence")),
            end_to_end_latency_ms=from_union([from_none, from_float], obj.get("endToEndLatencyMs")),
            escalation=from_union([from_none, EscalationAvailability.from_dict], obj.get("escalation")),
            fallback=from_union([from_none, from_bool], obj.get("fallback")),
            fallback_reason=from_union([from_none, from_str], obj.get("fallbackReason")),
            has_image=from_union([from_none, from_bool], obj.get("hasImage")),
            predicted_label=from_union([from_none, from_str], obj.get("predictedLabel")),
            reasoning_bucket=from_union([from_none, lambda x: parse_enum(AutoModeResolvedReasoningBucket, x)], obj.get("reasoningBucket")),
            router_latency_ms=from_union([from_none, from_float], obj.get("routerLatencyMs")),
            routing_method=from_union([from_none, from_str], obj.get("routingMethod")),
            selection_reason=from_union([from_none, from_str], obj.get("selectionReason")),
            sticky_override=from_union([from_none, from_bool], obj.get("stickyOverride")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["chosenModel"] = from_str(self.chosen_model)
        if self.auto_tier is not None:
            result["autoTier"] = from_union([from_none, lambda x: to_enum(AutoTier, x)], self.auto_tier)
        if self.available_models is not None:
            result["availableModels"] = from_union([from_none, lambda x: from_list(from_str, x)], self.available_models)
        if self.candidate_models is not None:
            result["candidateModels"] = from_union([from_none, lambda x: from_list(from_str, x)], self.candidate_models)
        if self.category_scores is not None:
            result["categoryScores"] = from_union([from_none, lambda x: from_dict(to_float, x)], self.category_scores)
        _put_optional(result, "chosenShortfall", self.chosen_shortfall, to_float)
        _put_optional(result, "confidence", self.confidence, to_float)
        _put_optional(result, "endToEndLatencyMs", self.end_to_end_latency_ms, to_float)
        if self.escalation is not None:
            result["escalation"] = from_union([from_none, lambda x: to_class(EscalationAvailability, x)], self.escalation)
        _put_optional(result, "fallback", self.fallback, from_bool)
        _put_optional(result, "fallbackReason", self.fallback_reason, from_str)
        _put_optional(result, "hasImage", self.has_image, from_bool)
        _put_optional(result, "predictedLabel", self.predicted_label, from_str)
        if self.reasoning_bucket is not None:
            result["reasoningBucket"] = from_union([from_none, lambda x: to_enum(AutoModeResolvedReasoningBucket, x)], self.reasoning_bucket)
        _put_optional(result, "routerLatencyMs", self.router_latency_ms, to_float)
        _put_optional(result, "routingMethod", self.routing_method, from_str)
        _put_optional(result, "selectionReason", self.selection_reason, from_str)
        _put_optional(result, "stickyOverride", self.sticky_override, from_bool)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionAutoTierRecommendationData:
    "Live-only Auto preference recommendation from Copilot API after a successful Auto model call."
    recommended_auto_tier: RecommendedAutoTier

    @staticmethod
    def from_dict(obj: Any) -> "SessionAutoTierRecommendationData":
        assert isinstance(obj, dict)
        return SessionAutoTierRecommendationData(
            recommended_auto_tier=parse_enum(RecommendedAutoTier, obj.get("recommendedAutoTier")),
        )

    def to_dict(self) -> dict:
        return {"recommendedAutoTier": to_enum(RecommendedAutoTier, self.recommended_auto_tier)}


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionCanvasClosedData:
    "Payload of `session.canvas.closed` with the closed canvas instance ID, provider ID, and canvas ID."
    canvas_id: str
    extension_id: str
    instance_id: str

    @staticmethod
    def from_dict(obj: Any) -> "SessionCanvasClosedData":
        assert isinstance(obj, dict)
        return SessionCanvasClosedData(
            canvas_id=from_str(obj.get("canvasId")),
            extension_id=from_str(obj.get("extensionId")),
            instance_id=from_str(obj.get("instanceId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["canvasId"] = from_str(self.canvas_id)
        result["extensionId"] = from_str(self.extension_id)
        result["instanceId"] = from_str(self.instance_id)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionCanvasOpenedData:
    "Payload of `session.canvas.opened` with canvas instance and provider IDs plus optional icon, title, status, URL, and input."
    canvas_id: str
    extension_id: str
    instance_id: str
    extension_name: str | None = None
    icon: str | None = None
    input: Any = None
    status: str | None = None
    title: str | None = None
    url: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionCanvasOpenedData":
        assert isinstance(obj, dict)
        return SessionCanvasOpenedData(
            canvas_id=from_str(obj.get("canvasId")),
            extension_id=from_str(obj.get("extensionId")),
            instance_id=from_str(obj.get("instanceId")),
            extension_name=from_union([from_none, from_str], obj.get("extensionName")),
            icon=from_union([from_none, from_str], obj.get("icon")),
            input=obj.get("input"),
            status=from_union([from_none, from_str], obj.get("status")),
            title=from_union([from_none, from_str], obj.get("title")),
            url=from_union([from_none, from_str], obj.get("url")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["canvasId"] = from_str(self.canvas_id)
        result["extensionId"] = from_str(self.extension_id)
        result["instanceId"] = from_str(self.instance_id)
        _put_optional(result, "extensionName", self.extension_name, from_str)
        _put_optional(result, "icon", self.icon, from_str)
        if self.input is not None:
            result["input"] = self.input
        _put_optional(result, "status", self.status, from_str)
        _put_optional(result, "title", self.title, from_str)
        _put_optional(result, "url", self.url, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionCanvasRecordedData:
    "Durable record that a canvas instance is open, used to restore open canvases on cold session resume. Intentionally omits the transient url and availability."
    canvas_id: str
    extension_id: str
    instance_id: str
    input: Any = None
    title: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionCanvasRecordedData":
        assert isinstance(obj, dict)
        return SessionCanvasRecordedData(
            canvas_id=from_str(obj.get("canvasId")),
            extension_id=from_str(obj.get("extensionId")),
            instance_id=from_str(obj.get("instanceId")),
            input=obj.get("input"),
            title=from_union([from_none, from_str], obj.get("title")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["canvasId"] = from_str(self.canvas_id)
        result["extensionId"] = from_str(self.extension_id)
        result["instanceId"] = from_str(self.instance_id)
        if self.input is not None:
            result["input"] = self.input
        _put_optional(result, "title", self.title, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionCanvasRegistryChangedData:
    "Payload of `session.canvas.registry_changed` listing the canvas declarations currently available."
    canvases: list[CanvasRegistryChangedCanvas]

    @staticmethod
    def from_dict(obj: Any) -> "SessionCanvasRegistryChangedData":
        assert isinstance(obj, dict)
        return SessionCanvasRegistryChangedData(
            canvases=from_list(CanvasRegistryChangedCanvas.from_dict, obj.get("canvases")),
        )

    def to_dict(self) -> dict:
        return {"canvases": from_list(lambda x: to_class(CanvasRegistryChangedCanvas, x), self.canvases)}


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionCanvasRemovedData:
    "Durable record that a canvas instance was closed, superseding a prior instance_recorded during resume replay."
    canvas_id: str
    extension_id: str
    instance_id: str

    @staticmethod
    def from_dict(obj: Any) -> "SessionCanvasRemovedData":
        assert isinstance(obj, dict)
        return SessionCanvasRemovedData(
            canvas_id=from_str(obj.get("canvasId")),
            extension_id=from_str(obj.get("extensionId")),
            instance_id=from_str(obj.get("instanceId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["canvasId"] = from_str(self.canvas_id)
        result["extensionId"] = from_str(self.extension_id)
        result["instanceId"] = from_str(self.instance_id)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionCanvasUnavailableData:
    "Transient signal that an open canvas instance's provider has dropped (for example the extension is reloading mid-session). The host should keep the panel mounted and surface a reconnecting affordance rather than tearing it down; a subsequent `session.canvas.opened` for the same instanceId clears the affordance once the provider reconnects with a fresh url. Ephemeral and never persisted, so it is never replayed on cold resume."
    canvas_id: str
    extension_id: str
    instance_id: str

    @staticmethod
    def from_dict(obj: Any) -> "SessionCanvasUnavailableData":
        assert isinstance(obj, dict)
        return SessionCanvasUnavailableData(
            canvas_id=from_str(obj.get("canvasId")),
            extension_id=from_str(obj.get("extensionId")),
            instance_id=from_str(obj.get("instanceId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["canvasId"] = from_str(self.canvas_id)
        result["extensionId"] = from_str(self.extension_id)
        result["instanceId"] = from_str(self.instance_id)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionCompletionReceiptData:
    "Behavior-neutral record of structured runtime facts present when an agent completion decision is accepted."
    attempt: int
    event_range: CompletionReceiptEventRange
    failed_tool_count: int
    schema_version: int
    source_event_id: str
    stop_reason: CompletionReceiptStopReason
    successful_tool_count: int
    final_tool: CompletionReceiptFinalTool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionCompletionReceiptData":
        assert isinstance(obj, dict)
        return SessionCompletionReceiptData(
            attempt=from_int(obj.get("attempt")),
            event_range=CompletionReceiptEventRange.from_dict(obj.get("eventRange")),
            failed_tool_count=from_int(obj.get("failedToolCount")),
            schema_version=from_int(obj.get("schemaVersion")),
            source_event_id=from_str(obj.get("sourceEventId")),
            stop_reason=parse_enum(CompletionReceiptStopReason, obj.get("stopReason")),
            successful_tool_count=from_int(obj.get("successfulToolCount")),
            final_tool=from_union([from_none, CompletionReceiptFinalTool.from_dict], obj.get("finalTool")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["attempt"] = to_int(self.attempt)
        result["eventRange"] = to_class(CompletionReceiptEventRange, self.event_range)
        result["failedToolCount"] = to_int(self.failed_tool_count)
        result["schemaVersion"] = to_int(self.schema_version)
        result["sourceEventId"] = from_str(self.source_event_id)
        result["stopReason"] = to_enum(CompletionReceiptStopReason, self.stop_reason)
        result["successfulToolCount"] = to_int(self.successful_tool_count)
        if self.final_tool is not None:
            result["finalTool"] = from_union([from_none, lambda x: to_class(CompletionReceiptFinalTool, x)], self.final_tool)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionEscalatedData:
    "Durable record emitted when the user escalates a turn to a stronger model or Fusion plan (Escalate & Fix). Replayed on resume to preserve multi-turn stickiness until `session.escalation_reset` or a model switch."
    from_model: str
    target: EscalationTarget
    hydra_scores: dict[str, float] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionEscalatedData":
        assert isinstance(obj, dict)
        return SessionEscalatedData(
            from_model=from_str(obj.get("fromModel")),
            target=EscalationTarget.from_dict(obj.get("target")),
            hydra_scores=from_union([from_none, lambda x: from_dict(from_float, x)], obj.get("hydraScores")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["fromModel"] = from_str(self.from_model)
        result["target"] = to_class(EscalationTarget, self.target)
        if self.hydra_scores is not None:
            result["hydraScores"] = from_union([from_none, lambda x: from_dict(to_float, x)], self.hydra_scores)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionEscalationResetData:
    "Durable record emitted when sticky user-triggered model escalation is cleared (for example by an explicit reset or a manual model/tier switch)."
    reason: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionEscalationResetData":
        assert isinstance(obj, dict)
        return SessionEscalationResetData(
            reason=from_union([from_none, from_str], obj.get("reason")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        _put_optional(result, "reason", self.reason, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionFeedbackNudgeData:
    "Live-only suggestion that the host invite the user to share the session as feedback, emitted at most once per session when online-eval signals show the user is clearly frustrated. The runtime also caps it per user across sessions and hosts (once every 30 days, 7 for staff), so hosts can show it as received."
    abort_count: int
    failed_task_count: int
    frustrated_message_count: int
    model_switch_count: int

    @staticmethod
    def from_dict(obj: Any) -> "SessionFeedbackNudgeData":
        assert isinstance(obj, dict)
        return SessionFeedbackNudgeData(
            abort_count=from_int(obj.get("abortCount")),
            failed_task_count=from_int(obj.get("failedTaskCount")),
            frustrated_message_count=from_int(obj.get("frustratedMessageCount")),
            model_switch_count=from_int(obj.get("modelSwitchCount")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["abortCount"] = to_int(self.abort_count)
        result["failedTaskCount"] = to_int(self.failed_task_count)
        result["frustratedMessageCount"] = to_int(self.frustrated_message_count)
        result["modelSwitchCount"] = to_int(self.model_switch_count)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionFusionCompletedData:
    "Experimental durable aggregate outcome of a HydraFusion turn. Phase-free Single reports completed, degraded, failed, or cancelled; staged patterns emit this event only on successful or degraded completion."
    cached_tokens: int
    commit_id: str
    degraded_reason: str | None
    duration_ms: float
    final_source_model: str | None
    final_source_phase_id: str | None
    follow_up_model: str
    fusion_id: str
    input_tokens: int
    outcome: str
    output_tokens: int
    pattern: FusionPattern
    phase_count: int
    request_count: int
    synthetic_model: str
    total_nano_aiu: float
    turn_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    awaiting_background_work: bool | None = None
    cache_write_tokens: int | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    error_message: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    failure_reason: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    reasoning_effort: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    review_skipped_reason: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionFusionCompletedData":
        assert isinstance(obj, dict)
        return SessionFusionCompletedData(
            cached_tokens=from_int(obj.get("cachedTokens")),
            commit_id=from_str(obj.get("commitId")),
            degraded_reason=from_union([from_none, from_str], obj.get("degradedReason")),
            duration_ms=from_float(obj.get("durationMs")),
            final_source_model=from_union([from_none, from_str], obj.get("finalSourceModel")),
            final_source_phase_id=from_union([from_none, from_str], obj.get("finalSourcePhaseId")),
            follow_up_model=from_str(obj.get("followUpModel")),
            fusion_id=from_str(obj.get("fusionId")),
            input_tokens=from_int(obj.get("inputTokens")),
            outcome=from_str(obj.get("outcome")),
            output_tokens=from_int(obj.get("outputTokens")),
            pattern=parse_enum(FusionPattern, obj.get("pattern")),
            phase_count=from_int(obj.get("phaseCount")),
            request_count=from_int(obj.get("requestCount")),
            synthetic_model=from_str(obj.get("syntheticModel")),
            total_nano_aiu=from_float(obj.get("totalNanoAiu")),
            turn_id=from_str(obj.get("turnId")),
            awaiting_background_work=from_union([from_none, from_bool], obj.get("awaitingBackgroundWork")),
            cache_write_tokens=from_union([from_none, from_int], obj.get("cacheWriteTokens")),
            error_message=from_union([from_none, from_str], obj.get("errorMessage")),
            failure_reason=from_union([from_none, from_str], obj.get("failureReason")),
            reasoning_effort=from_union([from_none, from_str], obj.get("reasoningEffort")),
            review_skipped_reason=from_union([from_none, from_str], obj.get("reviewSkippedReason")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["cachedTokens"] = to_int(self.cached_tokens)
        result["commitId"] = from_str(self.commit_id)
        result["degradedReason"] = from_union([from_none, from_str], self.degraded_reason)
        result["durationMs"] = to_float(self.duration_ms)
        result["finalSourceModel"] = from_union([from_none, from_str], self.final_source_model)
        result["finalSourcePhaseId"] = from_union([from_none, from_str], self.final_source_phase_id)
        result["followUpModel"] = from_str(self.follow_up_model)
        result["fusionId"] = from_str(self.fusion_id)
        result["inputTokens"] = to_int(self.input_tokens)
        result["outcome"] = from_str(self.outcome)
        result["outputTokens"] = to_int(self.output_tokens)
        result["pattern"] = to_enum(FusionPattern, self.pattern)
        result["phaseCount"] = to_int(self.phase_count)
        result["requestCount"] = to_int(self.request_count)
        result["syntheticModel"] = from_str(self.synthetic_model)
        result["totalNanoAiu"] = to_float(self.total_nano_aiu)
        result["turnId"] = from_str(self.turn_id)
        _put_optional(result, "awaitingBackgroundWork", self.awaiting_background_work, from_bool)
        _put_optional(result, "cacheWriteTokens", self.cache_write_tokens, to_int)
        _put_optional(result, "errorMessage", self.error_message, from_str)
        _put_optional(result, "failureReason", self.failure_reason, from_str)
        _put_optional(result, "reasoningEffort", self.reasoning_effort, from_str)
        _put_optional(result, "reviewSkippedReason", self.review_skipped_reason, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionFusionFeedbackCompletedData:
    "Live-only accepted rating with the original request's authoritative context."
    reason: FusionFeedbackReason
    request_id: str
    response: FusionFeedbackResponse
    auto_tier: str | None = None
    model_change_event_id: str | None = None
    new_model: str | None = None
    previous_auto_tier: str | None = None
    resolved_model: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionFusionFeedbackCompletedData":
        assert isinstance(obj, dict)
        return SessionFusionFeedbackCompletedData(
            reason=parse_enum(FusionFeedbackReason, obj.get("reason")),
            request_id=from_str(obj.get("requestId")),
            response=parse_enum(FusionFeedbackResponse, obj.get("response")),
            auto_tier=from_union([from_none, from_str], obj.get("autoTier")),
            model_change_event_id=from_union([from_none, from_str], obj.get("modelChangeEventId")),
            new_model=from_union([from_none, from_str], obj.get("newModel")),
            previous_auto_tier=from_union([from_none, from_str], obj.get("previousAutoTier")),
            resolved_model=from_union([from_none, from_str], obj.get("resolvedModel")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["reason"] = to_enum(FusionFeedbackReason, self.reason)
        result["requestId"] = from_str(self.request_id)
        result["response"] = to_enum(FusionFeedbackResponse, self.response)
        _put_optional(result, "autoTier", self.auto_tier, from_str)
        _put_optional(result, "modelChangeEventId", self.model_change_event_id, from_str)
        _put_optional(result, "newModel", self.new_model, from_str)
        _put_optional(result, "previousAutoTier", self.previous_auto_tier, from_str)
        _put_optional(result, "resolvedModel", self.resolved_model, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionFusionFeedbackDetailSubmittedData:
    "Live-only written detail for an accepted negative rating; never persisted or replayed."
    detail: str
    reason: FusionFeedbackReason
    request_id: str
    auto_tier: str | None = None
    model_change_event_id: str | None = None
    new_model: str | None = None
    previous_auto_tier: str | None = None
    resolved_model: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionFusionFeedbackDetailSubmittedData":
        assert isinstance(obj, dict)
        return SessionFusionFeedbackDetailSubmittedData(
            detail=from_str(obj.get("detail")),
            reason=parse_enum(FusionFeedbackReason, obj.get("reason")),
            request_id=from_str(obj.get("requestId")),
            auto_tier=from_union([from_none, from_str], obj.get("autoTier")),
            model_change_event_id=from_union([from_none, from_str], obj.get("modelChangeEventId")),
            new_model=from_union([from_none, from_str], obj.get("newModel")),
            previous_auto_tier=from_union([from_none, from_str], obj.get("previousAutoTier")),
            resolved_model=from_union([from_none, from_str], obj.get("resolvedModel")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["detail"] = from_str(self.detail)
        result["reason"] = to_enum(FusionFeedbackReason, self.reason)
        result["requestId"] = from_str(self.request_id)
        _put_optional(result, "autoTier", self.auto_tier, from_str)
        _put_optional(result, "modelChangeEventId", self.model_change_event_id, from_str)
        _put_optional(result, "newModel", self.new_model, from_str)
        _put_optional(result, "previousAutoTier", self.previous_auto_tier, from_str)
        _put_optional(result, "resolvedModel", self.resolved_model, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionFusionFeedbackRequestedData:
    "Live-only invitation to rate Fusion, not evidence that a client displayed it."
    reason: FusionFeedbackReason
    request_id: str
    auto_tier: str | None = None
    model_change_event_id: str | None = None
    new_model: str | None = None
    previous_auto_tier: str | None = None
    resolved_model: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionFusionFeedbackRequestedData":
        assert isinstance(obj, dict)
        return SessionFusionFeedbackRequestedData(
            reason=parse_enum(FusionFeedbackReason, obj.get("reason")),
            request_id=from_str(obj.get("requestId")),
            auto_tier=from_union([from_none, from_str], obj.get("autoTier")),
            model_change_event_id=from_union([from_none, from_str], obj.get("modelChangeEventId")),
            new_model=from_union([from_none, from_str], obj.get("newModel")),
            previous_auto_tier=from_union([from_none, from_str], obj.get("previousAutoTier")),
            resolved_model=from_union([from_none, from_str], obj.get("resolvedModel")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["reason"] = to_enum(FusionFeedbackReason, self.reason)
        result["requestId"] = from_str(self.request_id)
        _put_optional(result, "autoTier", self.auto_tier, from_str)
        _put_optional(result, "modelChangeEventId", self.model_change_event_id, from_str)
        _put_optional(result, "newModel", self.new_model, from_str)
        _put_optional(result, "previousAutoTier", self.previous_auto_tier, from_str)
        _put_optional(result, "resolvedModel", self.resolved_model, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionFusionResolvedData:
    "Experimental durable validated HydraFusion route and turn policy. An empty phase plan with pattern single runs an ordinary streaming turn, without phase or commit events."
    contract_version: int
    fallback_model: str
    follow_up_model: str
    fusion_id: str
    pattern: FusionPattern
    policy: str
    primary_model: str
    secondary_model: str | None
    synthetic_model: str
    turn_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    critics: list[FusionCritic] | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    escalation: EscalationAvailability | None = None
    follow_up: FusionFollowUpRecommendation | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    hint: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    judge_model: str | None = None
    model_universe_version: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    phase_plan: list[FusionPhasePlanStep] | None = None
    plan_version: str | None = None
    policy_version: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    primary_reasoning_effort: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    repair_model: str | None = None
    route_source: str | None = None
    routing_latency_ms: float | None = None
    rule_id: str | None = None
    rule_index: int | None = None
    rule_name: str | None = None
    scores: FusionScores | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    selected_rule_id: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    router_arm: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionFusionResolvedData":
        assert isinstance(obj, dict)
        return SessionFusionResolvedData(
            contract_version=from_int(obj.get("contractVersion")),
            fallback_model=from_str(obj.get("fallbackModel")),
            follow_up_model=from_str(obj.get("followUpModel")),
            fusion_id=from_str(obj.get("fusionId")),
            pattern=parse_enum(FusionPattern, obj.get("pattern")),
            policy=from_str(obj.get("policy")),
            primary_model=from_str(obj.get("primaryModel")),
            secondary_model=from_union([from_none, from_str], obj.get("secondaryModel")),
            synthetic_model=from_str(obj.get("syntheticModel")),
            turn_id=from_str(obj.get("turnId")),
            critics=from_union([from_none, lambda x: from_list(FusionCritic.from_dict, x)], obj.get("critics")),
            escalation=from_union([from_none, EscalationAvailability.from_dict], obj.get("escalation")),
            follow_up=from_union([from_none, FusionFollowUpRecommendation.from_dict], obj.get("followUp")),
            hint=from_union([from_none, from_str], obj.get("hint")),
            judge_model=from_union([from_none, from_str], obj.get("judgeModel")),
            model_universe_version=from_union([from_none, from_str], obj.get("modelUniverseVersion")),
            phase_plan=from_union([from_none, lambda x: from_list(FusionPhasePlanStep.from_dict, x)], obj.get("phasePlan")),
            plan_version=from_union([from_none, from_str], obj.get("planVersion")),
            policy_version=from_union([from_none, from_str], obj.get("policyVersion")),
            primary_reasoning_effort=from_union([from_none, from_str], obj.get("primaryReasoningEffort")),
            repair_model=from_union([from_none, from_str], obj.get("repairModel")),
            route_source=from_union([from_none, from_str], obj.get("routeSource")),
            routing_latency_ms=from_union([from_none, from_float], obj.get("routingLatencyMs")),
            rule_id=from_union([from_none, from_str], obj.get("ruleId")),
            rule_index=from_union([from_none, from_int], obj.get("ruleIndex")),
            rule_name=from_union([from_none, from_str], obj.get("ruleName")),
            scores=from_union([from_none, FusionScores.from_dict], obj.get("scores")),
            selected_rule_id=from_union([from_none, from_str], obj.get("selectedRuleId")),
            router_arm=from_union([from_none, from_str], obj.get("routerArm")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["contractVersion"] = to_int(self.contract_version)
        result["fallbackModel"] = from_str(self.fallback_model)
        result["followUpModel"] = from_str(self.follow_up_model)
        result["fusionId"] = from_str(self.fusion_id)
        result["pattern"] = to_enum(FusionPattern, self.pattern)
        result["policy"] = from_str(self.policy)
        result["primaryModel"] = from_str(self.primary_model)
        result["secondaryModel"] = from_union([from_none, from_str], self.secondary_model)
        result["syntheticModel"] = from_str(self.synthetic_model)
        result["turnId"] = from_str(self.turn_id)
        if self.critics is not None:
            result["critics"] = from_union([from_none, lambda x: from_list(lambda x: to_class(FusionCritic, x), x)], self.critics)
        if self.escalation is not None:
            result["escalation"] = from_union([from_none, lambda x: to_class(EscalationAvailability, x)], self.escalation)
        if self.follow_up is not None:
            result["followUp"] = from_union([from_none, lambda x: to_class(FusionFollowUpRecommendation, x)], self.follow_up)
        _put_optional(result, "hint", self.hint, from_str)
        _put_optional(result, "judgeModel", self.judge_model, from_str)
        _put_optional(result, "modelUniverseVersion", self.model_universe_version, from_str)
        if self.phase_plan is not None:
            result["phasePlan"] = from_union([from_none, lambda x: from_list(lambda x: to_class(FusionPhasePlanStep, x), x)], self.phase_plan)
        _put_optional(result, "planVersion", self.plan_version, from_str)
        _put_optional(result, "policyVersion", self.policy_version, from_str)
        _put_optional(result, "primaryReasoningEffort", self.primary_reasoning_effort, from_str)
        _put_optional(result, "repairModel", self.repair_model, from_str)
        _put_optional(result, "routeSource", self.route_source, from_str)
        _put_optional(result, "routingLatencyMs", self.routing_latency_ms, to_float)
        _put_optional(result, "ruleId", self.rule_id, from_str)
        _put_optional(result, "ruleIndex", self.rule_index, to_int)
        _put_optional(result, "ruleName", self.rule_name, from_str)
        if self.scores is not None:
            result["scores"] = from_union([from_none, lambda x: to_class(FusionScores, x)], self.scores)
        _put_optional(result, "selectedRuleId", self.selected_rule_id, from_str)
        _put_optional(result, "routerArm", self.router_arm, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionFusionRouteFailedData:
    "Experimental durable HydraFusion routing failure and the deterministic concrete fallback selected for the turn."
    attempt_id: str
    fallback_model: str
    policy: str
    reason: str
    synthetic_model: str
    error_message: str | None = None
    fusion_id: str | None = None
    routing_latency_ms: float | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionFusionRouteFailedData":
        assert isinstance(obj, dict)
        return SessionFusionRouteFailedData(
            attempt_id=from_str(obj.get("attemptId")),
            fallback_model=from_str(obj.get("fallbackModel")),
            policy=from_str(obj.get("policy")),
            reason=from_str(obj.get("reason")),
            synthetic_model=from_str(obj.get("syntheticModel")),
            error_message=from_union([from_none, from_str], obj.get("errorMessage")),
            fusion_id=from_union([from_none, from_str], obj.get("fusionId")),
            routing_latency_ms=from_union([from_none, from_float], obj.get("routingLatencyMs")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["attemptId"] = from_str(self.attempt_id)
        result["fallbackModel"] = from_str(self.fallback_model)
        result["policy"] = from_str(self.policy)
        result["reason"] = from_str(self.reason)
        result["syntheticModel"] = from_str(self.synthetic_model)
        _put_optional(result, "errorMessage", self.error_message, from_str)
        _put_optional(result, "fusionId", self.fusion_id, from_str)
        _put_optional(result, "routingLatencyMs", self.routing_latency_ms, to_float)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionFusionRouteStartedData:
    "Experimental transient signal that HydraFusion routing has started for an eligible turn."
    attempt_id: str
    turn_kind: FusionTurnKind
    policy: str | None = None
    synthetic_model: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionFusionRouteStartedData":
        assert isinstance(obj, dict)
        return SessionFusionRouteStartedData(
            attempt_id=from_str(obj.get("attemptId")),
            turn_kind=parse_enum(FusionTurnKind, obj.get("turnKind")),
            policy=from_union([from_none, from_str], obj.get("policy")),
            synthetic_model=from_union([from_none, from_str], obj.get("syntheticModel")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["attemptId"] = from_str(self.attempt_id)
        result["turnKind"] = to_enum(FusionTurnKind, self.turn_kind)
        _put_optional(result, "policy", self.policy, from_str)
        _put_optional(result, "syntheticModel", self.synthetic_model, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionManagedPluginProgressData:
    "Experimental transient presentation-neutral progress for organization-required plugin preparation. Clients should localize the phase copy and display plugin specs without translating them."
    phase: ManagedPluginProgressPhase
    plugin_specs: list[str]

    @staticmethod
    def from_dict(obj: Any) -> "SessionManagedPluginProgressData":
        assert isinstance(obj, dict)
        return SessionManagedPluginProgressData(
            phase=parse_enum(ManagedPluginProgressPhase, obj.get("phase")),
            plugin_specs=from_list(from_str, obj.get("pluginSpecs")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["phase"] = to_enum(ManagedPluginProgressPhase, self.phase)
        result["pluginSpecs"] = from_list(from_str, self.plugin_specs)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionManagedSettingsEnforcedData:
    "Runtime enforcement of enterprise managed settings: fires when the session blocks or caps a runtime action because enterprise policy governs it, so SDK clients can explain *why* an action was governed. Unlike `session.managed_settings_resolved` (which reports *what* is managed), this reports a concrete governed action — e.g. a user or host tried to turn on bypass permissions or Assisted Permissions while the corresponding policy disables it. Emitted live (not persisted to the session event log) on user/host-initiated attempts only, never for silent policy application. Marked experimental while the managed-settings surface stabilizes."
    action: ManagedSettingsEnforcedAction
    fail_closed: bool
    message: str
    setting: str
    escalation: ManagedSettingsEnforcedEscalation | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionManagedSettingsEnforcedData":
        assert isinstance(obj, dict)
        return SessionManagedSettingsEnforcedData(
            action=parse_enum(ManagedSettingsEnforcedAction, obj.get("action")),
            fail_closed=from_bool(obj.get("failClosed")),
            message=from_str(obj.get("message")),
            setting=from_str(obj.get("setting")),
            escalation=from_union([from_none, lambda x: parse_enum(ManagedSettingsEnforcedEscalation, x)], obj.get("escalation")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["action"] = to_enum(ManagedSettingsEnforcedAction, self.action)
        result["failClosed"] = from_bool(self.fail_closed)
        result["message"] = from_str(self.message)
        result["setting"] = from_str(self.setting)
        if self.escalation is not None:
            result["escalation"] = from_union([from_none, lambda x: to_enum(ManagedSettingsEnforcedEscalation, x)], self.escalation)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionManagedSettingsResolvedData:
    "Effective enterprise managed settings and contributing channels. Session events report applied policy; sessionless resolve reports an account/device snapshot, and compose reports a non-applying preview of candidate documents. Device values take precedence over server values, then the policy helper, per ordinary key, while permissions compose restrictively. Session-local SDK-client policy is included only in session results. Marked experimental while the managed-settings surface stabilizes."
    bypass_permissions_disabled: bool
    device_managed: bool
    fail_closed: bool
    managed_keys: list[str]
    server_managed: bool
    source: ManagedSettingsResolvedSource
    client_managed: bool | None = None
    permissions_allow_intersected: bool | None = None
    permissions_context: ManagedPermissionsContext | None = None
    policy_helper_capabilities: PolicyHelperCapabilities | None = None
    policy_helper_failure: PolicyHelperFailure | None = None
    policy_helper_managed: bool | None = None
    sandbox_enabled_by_undetermined_policy: bool | None = None
    settings: Any = None
    policy_helper_diagnostics: list[PolicyHelperDiagnostic] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionManagedSettingsResolvedData":
        assert isinstance(obj, dict)
        return SessionManagedSettingsResolvedData(
            bypass_permissions_disabled=from_bool(obj.get("bypassPermissionsDisabled")),
            device_managed=from_bool(obj.get("deviceManaged")),
            fail_closed=from_bool(obj.get("failClosed")),
            managed_keys=from_list(from_str, obj.get("managedKeys")),
            server_managed=from_bool(obj.get("serverManaged")),
            source=parse_enum(ManagedSettingsResolvedSource, obj.get("source")),
            client_managed=from_union([from_none, from_bool], obj.get("clientManaged")),
            permissions_allow_intersected=from_union([from_none, from_bool], obj.get("permissionsAllowIntersected")),
            permissions_context=from_union([from_none, ManagedPermissionsContext.from_dict], obj.get("permissionsContext")),
            policy_helper_capabilities=from_union([from_none, PolicyHelperCapabilities.from_dict], obj.get("policyHelperCapabilities")),
            policy_helper_failure=from_union([from_none, PolicyHelperFailure.from_dict], obj.get("policyHelperFailure")),
            policy_helper_managed=from_union([from_none, from_bool], obj.get("policyHelperManaged")),
            sandbox_enabled_by_undetermined_policy=from_union([from_none, from_bool], obj.get("sandboxEnabledByUndeterminedPolicy")),
            settings=obj.get("settings"),
            policy_helper_diagnostics=from_union([from_none, lambda x: from_list(PolicyHelperDiagnostic.from_dict, x)], obj.get("policyHelperDiagnostics")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["bypassPermissionsDisabled"] = from_bool(self.bypass_permissions_disabled)
        result["deviceManaged"] = from_bool(self.device_managed)
        result["failClosed"] = from_bool(self.fail_closed)
        result["managedKeys"] = from_list(from_str, self.managed_keys)
        result["serverManaged"] = from_bool(self.server_managed)
        result["source"] = to_enum(ManagedSettingsResolvedSource, self.source)
        _put_optional(result, "clientManaged", self.client_managed, from_bool)
        _put_optional(result, "permissionsAllowIntersected", self.permissions_allow_intersected, from_bool)
        if self.permissions_context is not None:
            result["permissionsContext"] = from_union([from_none, lambda x: to_class(ManagedPermissionsContext, x)], self.permissions_context)
        if self.policy_helper_capabilities is not None:
            result["policyHelperCapabilities"] = from_union([from_none, lambda x: to_class(PolicyHelperCapabilities, x)], self.policy_helper_capabilities)
        if self.policy_helper_failure is not None:
            result["policyHelperFailure"] = from_union([from_none, lambda x: to_class(PolicyHelperFailure, x)], self.policy_helper_failure)
        _put_optional(result, "policyHelperManaged", self.policy_helper_managed, from_bool)
        _put_optional(result, "sandboxEnabledByUndeterminedPolicy", self.sandbox_enabled_by_undetermined_policy, from_bool)
        if self.settings is not None:
            result["settings"] = self.settings
        if self.policy_helper_diagnostics is not None:
            result["policyHelperDiagnostics"] = from_union([from_none, lambda x: from_list(lambda x: to_class(PolicyHelperDiagnostic, x), x)], self.policy_helper_diagnostics)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionPermissionsChangedData:
    "Permission-mode transition details."
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval_model: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    mode: PermissionMode | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    previous_mode: PermissionMode | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionPermissionsChangedData":
        assert isinstance(obj, dict)
        return SessionPermissionsChangedData(
            assisted_approval_model=from_union([from_none, from_str], obj.get("assistedApprovalModel")),
            mode=from_union([from_none, lambda x: parse_enum(PermissionMode, x)], obj.get("mode")),
            previous_mode=from_union([from_none, lambda x: parse_enum(PermissionMode, x)], obj.get("previousMode")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        _put_optional(result, "assistedApprovalModel", self.assisted_approval_model, from_str)
        if self.mode is not None:
            result["mode"] = from_union([from_none, lambda x: to_enum(PermissionMode, x)], self.mode)
        if self.previous_mode is not None:
            result["previousMode"] = from_union([from_none, lambda x: to_enum(PermissionMode, x)], self.previous_mode)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionQuotaObservationData:
    "A provider-owned quota observation, distinct from per-call usage and charge accounting."
    observation: ProviderQuotaState

    @staticmethod
    def from_dict(obj: Any) -> "SessionQuotaObservationData":
        assert isinstance(obj, dict)
        return SessionQuotaObservationData(
            observation=ProviderQuotaState.from_dict(obj.get("observation")),
        )

    def to_dict(self) -> dict:
        return {"observation": to_class(ProviderQuotaState, self.observation)}


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionSensitivityLabelObservationData:
    "A provider-reported sensitivity label observation for one model request. Each observation describes only its own request; it neither sets nor clears a session-level label."
    outcome: SensitivityLabelOutcome
    provider: ModelProviderRef
    turn_id: str
    failure: SensitivityLabelFailure | None = None
    interaction_id: str | None = None
    label: SensitivityLabel | None = None
    request_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionSensitivityLabelObservationData":
        assert isinstance(obj, dict)
        return SessionSensitivityLabelObservationData(
            outcome=parse_enum(SensitivityLabelOutcome, obj.get("outcome")),
            provider=ModelProviderRef.from_dict(obj.get("provider")),
            turn_id=from_str(obj.get("turnId")),
            failure=from_union([from_none, SensitivityLabelFailure.from_dict], obj.get("failure")),
            interaction_id=from_union([from_none, from_str], obj.get("interactionId")),
            label=from_union([from_none, SensitivityLabel.from_dict], obj.get("label")),
            request_id=from_union([from_none, from_str], obj.get("requestId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["outcome"] = to_enum(SensitivityLabelOutcome, self.outcome)
        result["provider"] = to_class(ModelProviderRef, self.provider)
        result["turnId"] = from_str(self.turn_id)
        if self.failure is not None:
            result["failure"] = from_union([from_none, lambda x: to_class(SensitivityLabelFailure, x)], self.failure)
        _put_optional(result, "interactionId", self.interaction_id, from_str)
        if self.label is not None:
            result["label"] = from_union([from_none, lambda x: to_class(SensitivityLabel, x)], self.label)
        _put_optional(result, "requestId", self.request_id, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class SessionServiceTierChangedData:
    "The session service-tier preference changed. This durable event restores the preference on resume."
    service_tier: ServiceTierOptions

    @staticmethod
    def from_dict(obj: Any) -> "SessionServiceTierChangedData":
        assert isinstance(obj, dict)
        return SessionServiceTierChangedData(
            service_tier=ServiceTierOptions.from_dict(obj.get("serviceTier")),
        )

    def to_dict(self) -> dict:
        return {"serviceTier": to_class(ServiceTierOptions, self.service_tier)}


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class TaskBlocker:
    "Structured reason that the task cannot continue without intervention"
    kind: TaskBlockerKind
    permission_recovery: PermissionRecoveryData
    reason: TaskBlockerReason
    resumable: bool

    @staticmethod
    def from_dict(obj: Any) -> "TaskBlocker":
        assert isinstance(obj, dict)
        return TaskBlocker(
            kind=parse_enum(TaskBlockerKind, obj.get("kind")),
            permission_recovery=PermissionRecoveryData.from_dict(obj.get("permissionRecovery")),
            reason=parse_enum(TaskBlockerReason, obj.get("reason")),
            resumable=from_bool(obj.get("resumable")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = to_enum(TaskBlockerKind, self.kind)
        result["permissionRecovery"] = to_class(PermissionRecoveryData, self.permission_recovery)
        result["reason"] = to_enum(TaskBlockerReason, self.reason)
        result["resumable"] = from_bool(self.resumable)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class ToolExecutionCompleteFileEdit:
    "A file mutation that was actually committed by a built-in file editing tool."
    kind: ToolExecutionCompleteFileEditKind
    path: str

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteFileEdit":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteFileEdit(
            kind=parse_enum(ToolExecutionCompleteFileEditKind, obj.get("kind")),
            path=from_str(obj.get("path")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = to_enum(ToolExecutionCompleteFileEditKind, self.kind)
        result["path"] = from_str(self.path)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class ToolExecutionCompleteSandboxEnforcement:
    "Experimental. What this tool call reported to the session's sandbox decision stream, counted when each decision was handed to the emitter. A missing count means zero. Carries no command, path, resource or identifier."
    decision_count: int
    denied_count: int | None = None
    engaged_count: int | None = None
    failed_count: int | None = None
    inactive_count: int | None = None
    outcome_observed: bool | None = None
    permissive_count: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteSandboxEnforcement":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteSandboxEnforcement(
            decision_count=from_int(obj.get("decisionCount")),
            denied_count=from_union([from_none, from_int], obj.get("deniedCount")),
            engaged_count=from_union([from_none, from_int], obj.get("engagedCount")),
            failed_count=from_union([from_none, from_int], obj.get("failedCount")),
            inactive_count=from_union([from_none, from_int], obj.get("inactiveCount")),
            outcome_observed=from_union([from_none, from_bool], obj.get("outcomeObserved")),
            permissive_count=from_union([from_none, from_int], obj.get("permissiveCount")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["decisionCount"] = to_int(self.decision_count)
        _put_optional(result, "deniedCount", self.denied_count, to_int)
        _put_optional(result, "engagedCount", self.engaged_count, to_int)
        _put_optional(result, "failedCount", self.failed_count, to_int)
        _put_optional(result, "inactiveCount", self.inactive_count, to_int)
        _put_optional(result, "outcomeObserved", self.outcome_observed, from_bool)
        _put_optional(result, "permissiveCount", self.permissive_count, to_int)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class ToolExecutionCompleteShellExecution:
    "Experimental shell completion facts retained independently of the full tool result."
    exit_code: int

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteShellExecution":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteShellExecution(
            exit_code=from_int(obj.get("exitCode")),
        )

    def to_dict(self) -> dict:
        return {"exitCode": to_int(self.exit_code)}


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class ToolExecutionUsage:
    "Authoritative usage reported by a separately metered runtime-owned tool operation. May be present on a failed tool when the service reported usage before local result processing failed. Missing token counts or billing mean unavailable, not zero."
    model: str
    request_id: str
    accounting: UsageAccountingIdentity | None = None
    copilot_usage: AssistantUsageCopilotUsage | None = None
    input_tokens: int | None = None
    input_tokens_details: ToolExecutionUsageTokenDetails | None = None
    output_tokens: int | None = None
    output_tokens_details: ToolExecutionUsageTokenDetails | None = None
    provider: ModelProviderRef | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _quota_snapshots: dict[str, Any] | None = None
    total_tokens: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionUsage":
        assert isinstance(obj, dict)
        return ToolExecutionUsage(
            model=from_str(obj.get("model")),
            request_id=from_str(obj.get("requestId")),
            accounting=from_union([from_none, UsageAccountingIdentity.from_dict], obj.get("accounting")),
            copilot_usage=from_union([from_none, AssistantUsageCopilotUsage.from_dict], obj.get("copilotUsage")),
            input_tokens=from_union([from_none, from_int], obj.get("inputTokens")),
            input_tokens_details=from_union([from_none, ToolExecutionUsageTokenDetails.from_dict], obj.get("inputTokensDetails")),
            output_tokens=from_union([from_none, from_int], obj.get("outputTokens")),
            output_tokens_details=from_union([from_none, ToolExecutionUsageTokenDetails.from_dict], obj.get("outputTokensDetails")),
            provider=from_union([from_none, ModelProviderRef.from_dict], obj.get("provider")),
            _quota_snapshots=from_union([from_none, lambda x: from_dict(lambda x: x, x)], obj.get("quotaSnapshots")),
            total_tokens=from_union([from_none, from_int], obj.get("totalTokens")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["model"] = from_str(self.model)
        result["requestId"] = from_str(self.request_id)
        if self.accounting is not None:
            result["accounting"] = from_union([from_none, lambda x: to_class(UsageAccountingIdentity, x)], self.accounting)
        if self.copilot_usage is not None:
            result["copilotUsage"] = from_union([from_none, lambda x: to_class(AssistantUsageCopilotUsage, x)], self.copilot_usage)
        _put_optional(result, "inputTokens", self.input_tokens, to_int)
        if self.input_tokens_details is not None:
            result["inputTokensDetails"] = from_union([from_none, lambda x: to_class(ToolExecutionUsageTokenDetails, x)], self.input_tokens_details)
        _put_optional(result, "outputTokens", self.output_tokens, to_int)
        if self.output_tokens_details is not None:
            result["outputTokensDetails"] = from_union([from_none, lambda x: to_class(ToolExecutionUsageTokenDetails, x)], self.output_tokens_details)
        if self.provider is not None:
            result["provider"] = from_union([from_none, lambda x: to_class(ModelProviderRef, x)], self.provider)
        if self._quota_snapshots is not None:
            result["quotaSnapshots"] = from_union([from_none, lambda x: from_dict(lambda x: x, x)], self._quota_snapshots)
        _put_optional(result, "totalTokens", self.total_tokens, to_int)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class UiEphemeralQueryData:
    "Ordered output and terminal state for a transient query that does not modify conversation history."
    phase: UIEphemeralQueryPhase
    request_id: str
    answer: str | None = None
    chunk: str | None = None
    error: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "UiEphemeralQueryData":
        assert isinstance(obj, dict)
        return UiEphemeralQueryData(
            phase=parse_enum(UIEphemeralQueryPhase, obj.get("phase")),
            request_id=from_str(obj.get("requestId")),
            answer=from_union([from_none, from_str], obj.get("answer")),
            chunk=from_union([from_none, from_str], obj.get("chunk")),
            error=from_union([from_none, from_str], obj.get("error")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["phase"] = to_enum(UIEphemeralQueryPhase, self.phase)
        result["requestId"] = from_str(self.request_id)
        _put_optional(result, "answer", self.answer, from_str)
        _put_optional(result, "chunk", self.chunk, from_str)
        _put_optional(result, "error", self.error, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class WorkflowRunSettledData:
    "Ephemeral signal that a workflow run reached a terminal status."
    consumed_nano_aiu: int
    consumed_subagents: int
    elapsed_ms: int
    run_id: str
    status: WorkflowRunSettledStatus
    failure_type: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "WorkflowRunSettledData":
        assert isinstance(obj, dict)
        return WorkflowRunSettledData(
            consumed_nano_aiu=from_int(obj.get("consumedNanoAiu")),
            consumed_subagents=from_int(obj.get("consumedSubagents")),
            elapsed_ms=from_int(obj.get("elapsedMs")),
            run_id=from_str(obj.get("runId")),
            status=parse_enum(WorkflowRunSettledStatus, obj.get("status")),
            failure_type=from_union([from_none, from_str], obj.get("failureType")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["consumedNanoAiu"] = to_int(self.consumed_nano_aiu)
        result["consumedSubagents"] = to_int(self.consumed_subagents)
        result["elapsedMs"] = to_int(self.elapsed_ms)
        result["runId"] = from_str(self.run_id)
        result["status"] = to_enum(WorkflowRunSettledStatus, self.status)
        _put_optional(result, "failureType", self.failure_type, from_str)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class WorkflowRunStartedData:
    "Ephemeral signal that a workflow run attempt began executing."
    attempt: int
    run_id: str
    workflow_name: str

    @staticmethod
    def from_dict(obj: Any) -> "WorkflowRunStartedData":
        assert isinstance(obj, dict)
        return WorkflowRunStartedData(
            attempt=from_int(obj.get("attempt")),
            run_id=from_str(obj.get("runId")),
            workflow_name=from_str(obj.get("workflowName")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["attempt"] = to_int(self.attempt)
        result["runId"] = from_str(self.run_id)
        result["workflowName"] = from_str(self.workflow_name)
        return result


# Experimental: this type is part of an experimental API and may change or be removed.
@dataclass
class WorkflowRunUpdatedData:
    "Ephemeral invalidation signal for a changed workflow run."
    revision: int
    run_id: str

    @staticmethod
    def from_dict(obj: Any) -> "WorkflowRunUpdatedData":
        assert isinstance(obj, dict)
        return WorkflowRunUpdatedData(
            revision=from_int(obj.get("revision")),
            run_id=from_str(obj.get("runId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["revision"] = to_int(self.revision)
        result["runId"] = from_str(self.run_id)
        return result


@dataclass
class AbortData:
    "Turn abort information including the reason for termination"
    reason: AbortReason
    originating_message_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AbortData":
        assert isinstance(obj, dict)
        return AbortData(
            reason=parse_enum(AbortReason, obj.get("reason")),
            originating_message_id=from_union([from_none, from_str], obj.get("originatingMessageId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["reason"] = to_enum(AbortReason, self.reason)
        _put_optional(result, "originatingMessageId", self.originating_message_id, from_str)
        return result


@dataclass
class AgentInterruptedData:
    "Metadata for work the user interrupted while the agent was running"
    activity: AgentInterruptedActivity
    elapsed: timedelta
    turn: int
    api_endpoint: str | None = None
    cancel_phase: AgentInterruptedCancelPhase | None = None
    interrupted_agent_count: int | None = None
    model: str | None = None
    output_ttft: timedelta | None = None
    reasoning_effort: str | None = None
    safe_tool_names: list[str] | None = None
    tool_call_ids: list[str] | None = None
    tool_names: list[str] | None = None
    transport: ModelCallFailureTransport | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AgentInterruptedData":
        assert isinstance(obj, dict)
        return AgentInterruptedData(
            activity=parse_enum(AgentInterruptedActivity, obj.get("activity")),
            elapsed=from_timedelta(obj.get("elapsedMs")),
            turn=from_int(obj.get("turn")),
            api_endpoint=from_union([from_none, from_str], obj.get("apiEndpoint")),
            cancel_phase=from_union([from_none, lambda x: parse_enum(AgentInterruptedCancelPhase, x)], obj.get("cancelPhase")),
            interrupted_agent_count=from_union([from_none, from_int], obj.get("interruptedAgentCount")),
            model=from_union([from_none, from_str], obj.get("model")),
            output_ttft=from_union([from_none, from_timedelta], obj.get("outputTtftMs")),
            reasoning_effort=from_union([from_none, from_str], obj.get("reasoningEffort")),
            safe_tool_names=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("safeToolNames")),
            tool_call_ids=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("toolCallIds")),
            tool_names=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("toolNames")),
            transport=from_union([from_none, lambda x: parse_enum(ModelCallFailureTransport, x)], obj.get("transport")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["activity"] = to_enum(AgentInterruptedActivity, self.activity)
        result["elapsedMs"] = to_timedelta(self.elapsed)
        result["turn"] = to_int(self.turn)
        _put_optional(result, "apiEndpoint", self.api_endpoint, from_str)
        if self.cancel_phase is not None:
            result["cancelPhase"] = from_union([from_none, lambda x: to_enum(AgentInterruptedCancelPhase, x)], self.cancel_phase)
        _put_optional(result, "interruptedAgentCount", self.interrupted_agent_count, to_int)
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "outputTtftMs", self.output_ttft, to_timedelta)
        _put_optional(result, "reasoningEffort", self.reasoning_effort, from_str)
        if self.safe_tool_names is not None:
            result["safeToolNames"] = from_union([from_none, lambda x: from_list(from_str, x)], self.safe_tool_names)
        if self.tool_call_ids is not None:
            result["toolCallIds"] = from_union([from_none, lambda x: from_list(from_str, x)], self.tool_call_ids)
        if self.tool_names is not None:
            result["toolNames"] = from_union([from_none, lambda x: from_list(from_str, x)], self.tool_names)
        if self.transport is not None:
            result["transport"] = from_union([from_none, lambda x: to_enum(ModelCallFailureTransport, x)], self.transport)
        return result


@dataclass
class AssistantIdleData:
    "Payload emitted whenever the main agent's processing loop goes idle, including while related background work (running agents or in-flight attached shell commands) is still pending and the session-level idle event is therefore deferred"
    aborted: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantIdleData":
        assert isinstance(obj, dict)
        return AssistantIdleData(
            aborted=from_union([from_none, from_bool], obj.get("aborted")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        _put_optional(result, "aborted", self.aborted, from_bool)
        return result


@dataclass
class AssistantIntentData:
    "Agent intent description for current activity or plan"
    intent: str

    @staticmethod
    def from_dict(obj: Any) -> "AssistantIntentData":
        assert isinstance(obj, dict)
        return AssistantIntentData(
            intent=from_str(obj.get("intent")),
        )

    def to_dict(self) -> dict:
        return {"intent": from_str(self.intent)}


@dataclass
class AssistantMessageData:
    "Assistant response containing text content, optional tool requests, and interaction metadata"
    content: str
    message_id: str
    api_call_id: str | None = None
    chunk_count: int | None = None
    chunk_index: int | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    citations: Citations | None = None
    client_request_id: str | None = None
    # Deprecated: this field is deprecated.
    encrypted_content: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None
    interaction_id: str | None = None
    model: str | None = None
    originating_message_id: str | None = None
    output_tokens: int | None = None
    phase: str | None = None
    provider_id: str | None = None
    reasoning_blocks: AssistantMessageReasoningBlocks | None = None
    reasoning_opaque: str | None = None
    reasoning_text: str | None = None
    reasoning_wire_field: str | None = None
    request_id: str | None = None
    rte: bool | None = None
    server_tools: AssistantMessageServerTools | None = None
    service_request_id: str | None = None
    tool_requests: list[AssistantMessageToolRequest] | None = None
    turn_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantMessageData":
        assert isinstance(obj, dict)
        return AssistantMessageData(
            content=from_str(obj.get("content")),
            message_id=from_str(obj.get("messageId")),
            api_call_id=from_union([from_none, from_str], obj.get("apiCallId")),
            chunk_count=from_union([from_none, from_int], obj.get("chunkCount")),
            chunk_index=from_union([from_none, from_int], obj.get("chunkIndex")),
            citations=from_union([from_none, Citations.from_dict], obj.get("citations")),
            client_request_id=from_union([from_none, from_str], obj.get("clientRequestId")),
            encrypted_content=from_union([from_none, from_str], obj.get("encryptedContent")),
            fusion=from_union([from_none, FusionAttribution.from_dict], obj.get("fusion")),
            interaction_id=from_union([from_none, from_str], obj.get("interactionId")),
            model=from_union([from_none, from_str], obj.get("model")),
            originating_message_id=from_union([from_none, from_str], obj.get("originatingMessageId")),
            output_tokens=from_union([from_none, from_int], obj.get("outputTokens")),
            phase=from_union([from_none, from_str], obj.get("phase")),
            provider_id=from_union([from_none, from_str], obj.get("providerId")),
            reasoning_blocks=from_union([from_none, AssistantMessageReasoningBlocks.from_dict], obj.get("reasoningBlocks")),
            reasoning_opaque=from_union([from_none, from_str], obj.get("reasoningOpaque")),
            reasoning_text=from_union([from_none, from_str], obj.get("reasoningText")),
            reasoning_wire_field=from_union([from_none, from_str], obj.get("reasoningWireField")),
            request_id=from_union([from_none, from_str], obj.get("requestId")),
            rte=from_union([from_none, from_bool], obj.get("rte")),
            server_tools=from_union([from_none, AssistantMessageServerTools.from_dict], obj.get("serverTools")),
            service_request_id=from_union([from_none, from_str], obj.get("serviceRequestId")),
            tool_requests=from_union([from_none, lambda x: from_list(AssistantMessageToolRequest.from_dict, x)], obj.get("toolRequests")),
            turn_id=from_union([from_none, from_str], obj.get("turnId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["content"] = from_str(self.content)
        result["messageId"] = from_str(self.message_id)
        _put_optional(result, "apiCallId", self.api_call_id, from_str)
        _put_optional(result, "chunkCount", self.chunk_count, to_int)
        _put_optional(result, "chunkIndex", self.chunk_index, to_int)
        if self.citations is not None:
            result["citations"] = from_union([from_none, lambda x: to_class(Citations, x)], self.citations)
        _put_optional(result, "clientRequestId", self.client_request_id, from_str)
        _put_optional(result, "encryptedContent", self.encrypted_content, from_str)
        if self.fusion is not None:
            result["fusion"] = from_union([from_none, lambda x: to_class(FusionAttribution, x)], self.fusion)
        _put_optional(result, "interactionId", self.interaction_id, from_str)
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "originatingMessageId", self.originating_message_id, from_str)
        _put_optional(result, "outputTokens", self.output_tokens, to_int)
        _put_optional(result, "phase", self.phase, from_str)
        _put_optional(result, "providerId", self.provider_id, from_str)
        if self.reasoning_blocks is not None:
            result["reasoningBlocks"] = from_union([from_none, lambda x: to_class(AssistantMessageReasoningBlocks, x)], self.reasoning_blocks)
        _put_optional(result, "reasoningOpaque", self.reasoning_opaque, from_str)
        _put_optional(result, "reasoningText", self.reasoning_text, from_str)
        _put_optional(result, "reasoningWireField", self.reasoning_wire_field, from_str)
        _put_optional(result, "requestId", self.request_id, from_str)
        _put_optional(result, "rte", self.rte, from_bool)
        if self.server_tools is not None:
            result["serverTools"] = from_union([from_none, lambda x: to_class(AssistantMessageServerTools, x)], self.server_tools)
        _put_optional(result, "serviceRequestId", self.service_request_id, from_str)
        if self.tool_requests is not None:
            result["toolRequests"] = from_union([from_none, lambda x: from_list(lambda x: to_class(AssistantMessageToolRequest, x), x)], self.tool_requests)
        _put_optional(result, "turnId", self.turn_id, from_str)
        return result


@dataclass
class AssistantMessageDeltaData:
    "Streaming assistant message delta for incremental response updates"
    delta_content: str
    message_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantMessageDeltaData":
        assert isinstance(obj, dict)
        return AssistantMessageDeltaData(
            delta_content=from_str(obj.get("deltaContent")),
            message_id=from_str(obj.get("messageId")),
            fusion=from_union([from_none, FusionAttribution.from_dict], obj.get("fusion")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["deltaContent"] = from_str(self.delta_content)
        result["messageId"] = from_str(self.message_id)
        if self.fusion is not None:
            result["fusion"] = from_union([from_none, lambda x: to_class(FusionAttribution, x)], self.fusion)
        return result


@dataclass
class AssistantMessageStartData:
    "Streaming assistant message start metadata"
    message_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None
    phase: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantMessageStartData":
        assert isinstance(obj, dict)
        return AssistantMessageStartData(
            message_id=from_str(obj.get("messageId")),
            fusion=from_union([from_none, FusionAttribution.from_dict], obj.get("fusion")),
            phase=from_union([from_none, from_str], obj.get("phase")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["messageId"] = from_str(self.message_id)
        if self.fusion is not None:
            result["fusion"] = from_union([from_none, lambda x: to_class(FusionAttribution, x)], self.fusion)
        _put_optional(result, "phase", self.phase, from_str)
        return result


@dataclass
class AssistantMessageToolRequest:
    "A tool invocation request from the assistant"
    name: str
    tool_call_id: str
    arguments: Any = None
    caller: AssistantMessageToolRequestCaller | None = None
    intention_summary: str | None = None
    mcp_server_display_name: str | None = None
    mcp_server_name: str | None = None
    mcp_tool_name: str | None = None
    tool_title: str | None = None
    type: AssistantMessageToolRequestType | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantMessageToolRequest":
        assert isinstance(obj, dict)
        return AssistantMessageToolRequest(
            name=from_str(obj.get("name")),
            tool_call_id=from_str(obj.get("toolCallId")),
            arguments=obj.get("arguments"),
            caller=from_union([from_none, AssistantMessageToolRequestCaller.from_dict], obj.get("caller")),
            intention_summary=from_union([from_none, from_str], obj.get("intentionSummary")),
            mcp_server_display_name=from_union([from_none, from_str], obj.get("mcpServerDisplayName")),
            mcp_server_name=from_union([from_none, from_str], obj.get("mcpServerName")),
            mcp_tool_name=from_union([from_none, from_str], obj.get("mcpToolName")),
            tool_title=from_union([from_none, from_str], obj.get("toolTitle")),
            type=from_union([from_none, lambda x: parse_enum(AssistantMessageToolRequestType, x)], obj.get("type")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["name"] = from_str(self.name)
        result["toolCallId"] = from_str(self.tool_call_id)
        if self.arguments is not None:
            result["arguments"] = self.arguments
        if self.caller is not None:
            result["caller"] = from_union([from_none, lambda x: to_class(AssistantMessageToolRequestCaller, x)], self.caller)
        _put_optional(result, "intentionSummary", self.intention_summary, from_str)
        _put_optional(result, "mcpServerDisplayName", self.mcp_server_display_name, from_str)
        _put_optional(result, "mcpServerName", self.mcp_server_name, from_str)
        _put_optional(result, "mcpToolName", self.mcp_tool_name, from_str)
        _put_optional(result, "toolTitle", self.tool_title, from_str)
        if self.type is not None:
            result["type"] = from_union([from_none, lambda x: to_enum(AssistantMessageToolRequestType, x)], self.type)
        return result


@dataclass
class AssistantMessageToolRequestCaller:
    "Hosted program that requested this client tool call"
    caller_id: str
    type: AssistantMessageToolRequestCallerType

    @staticmethod
    def from_dict(obj: Any) -> "AssistantMessageToolRequestCaller":
        assert isinstance(obj, dict)
        return AssistantMessageToolRequestCaller(
            caller_id=from_str(obj.get("callerId")),
            type=parse_enum(AssistantMessageToolRequestCallerType, obj.get("type")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["callerId"] = from_str(self.caller_id)
        result["type"] = to_enum(AssistantMessageToolRequestCallerType, self.type)
        return result


@dataclass
class AssistantReasoningData:
    "Assistant reasoning content for timeline display with complete thinking text"
    content: str
    reasoning_id: str
    api_call_id: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None
    is_byok: bool | None = None
    model: str | None = None
    rte: bool | None = None
    turn_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantReasoningData":
        assert isinstance(obj, dict)
        return AssistantReasoningData(
            content=from_str(obj.get("content")),
            reasoning_id=from_str(obj.get("reasoningId")),
            api_call_id=from_union([from_none, from_str], obj.get("apiCallId")),
            fusion=from_union([from_none, FusionAttribution.from_dict], obj.get("fusion")),
            is_byok=from_union([from_none, from_bool], obj.get("isByok")),
            model=from_union([from_none, from_str], obj.get("model")),
            rte=from_union([from_none, from_bool], obj.get("rte")),
            turn_id=from_union([from_none, from_str], obj.get("turnId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["content"] = from_str(self.content)
        result["reasoningId"] = from_str(self.reasoning_id)
        _put_optional(result, "apiCallId", self.api_call_id, from_str)
        if self.fusion is not None:
            result["fusion"] = from_union([from_none, lambda x: to_class(FusionAttribution, x)], self.fusion)
        _put_optional(result, "isByok", self.is_byok, from_bool)
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "rte", self.rte, from_bool)
        _put_optional(result, "turnId", self.turn_id, from_str)
        return result


@dataclass
class AssistantReasoningDeltaData:
    "Streaming reasoning delta for incremental extended thinking updates"
    delta_content: str
    reasoning_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantReasoningDeltaData":
        assert isinstance(obj, dict)
        return AssistantReasoningDeltaData(
            delta_content=from_str(obj.get("deltaContent")),
            reasoning_id=from_str(obj.get("reasoningId")),
            fusion=from_union([from_none, FusionAttribution.from_dict], obj.get("fusion")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["deltaContent"] = from_str(self.delta_content)
        result["reasoningId"] = from_str(self.reasoning_id)
        if self.fusion is not None:
            result["fusion"] = from_union([from_none, lambda x: to_class(FusionAttribution, x)], self.fusion)
        return result


@dataclass
class AssistantServerToolProgressData:
    "Live progress signal for a provider-hosted server tool (e.g. hosted web search) while it runs, before the finalized serverTools envelope lands on the terminal assistant.message"
    kind: str
    output_index: int
    status: str

    @staticmethod
    def from_dict(obj: Any) -> "AssistantServerToolProgressData":
        assert isinstance(obj, dict)
        return AssistantServerToolProgressData(
            kind=from_str(obj.get("kind")),
            output_index=from_int(obj.get("outputIndex")),
            status=from_str(obj.get("status")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = from_str(self.kind)
        result["outputIndex"] = to_int(self.output_index)
        result["status"] = from_str(self.status)
        return result


@dataclass
class AssistantServiceTierWaitData:
    "An ephemeral wait before retrying a model request after a service-tier capacity refusal. This event is experimental and is not persisted."
    attempt: int
    remaining_budget_seconds: float
    retry_after_seconds: float
    service_tier: str
    turn_id: str
    discarded_message_ids: list[str] | None = None
    discarded_reasoning_ids: list[str] | None = None
    model: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantServiceTierWaitData":
        assert isinstance(obj, dict)
        return AssistantServiceTierWaitData(
            attempt=from_int(obj.get("attempt")),
            remaining_budget_seconds=from_float(obj.get("remainingBudgetSeconds")),
            retry_after_seconds=from_float(obj.get("retryAfterSeconds")),
            service_tier=from_str(obj.get("serviceTier")),
            turn_id=from_str(obj.get("turnId")),
            discarded_message_ids=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("discardedMessageIds")),
            discarded_reasoning_ids=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("discardedReasoningIds")),
            model=from_union([from_none, from_str], obj.get("model")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["attempt"] = to_int(self.attempt)
        result["remainingBudgetSeconds"] = to_float(self.remaining_budget_seconds)
        result["retryAfterSeconds"] = to_float(self.retry_after_seconds)
        result["serviceTier"] = from_str(self.service_tier)
        result["turnId"] = from_str(self.turn_id)
        if self.discarded_message_ids is not None:
            result["discardedMessageIds"] = from_union([from_none, lambda x: from_list(from_str, x)], self.discarded_message_ids)
        if self.discarded_reasoning_ids is not None:
            result["discardedReasoningIds"] = from_union([from_none, lambda x: from_list(from_str, x)], self.discarded_reasoning_ids)
        _put_optional(result, "model", self.model, from_str)
        return result


@dataclass
class AssistantStreamingDeltaData:
    "Streaming response progress with cumulative byte count"
    total_response_size_bytes: int

    @staticmethod
    def from_dict(obj: Any) -> "AssistantStreamingDeltaData":
        assert isinstance(obj, dict)
        return AssistantStreamingDeltaData(
            total_response_size_bytes=from_int(obj.get("totalResponseSizeBytes")),
        )

    def to_dict(self) -> dict:
        return {"totalResponseSizeBytes": to_int(self.total_response_size_bytes)}


@dataclass
class AssistantToolCallDeltaData:
    "Streaming tool-call input delta for incremental tool-call updates"
    input_delta: str
    tool_call_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None
    tool_name: str | None = None
    tool_type: AssistantMessageToolRequestType | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantToolCallDeltaData":
        assert isinstance(obj, dict)
        return AssistantToolCallDeltaData(
            input_delta=from_str(obj.get("inputDelta")),
            tool_call_id=from_str(obj.get("toolCallId")),
            fusion=from_union([from_none, FusionAttribution.from_dict], obj.get("fusion")),
            tool_name=from_union([from_none, from_str], obj.get("toolName")),
            tool_type=from_union([from_none, lambda x: parse_enum(AssistantMessageToolRequestType, x)], obj.get("toolType")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["inputDelta"] = from_str(self.input_delta)
        result["toolCallId"] = from_str(self.tool_call_id)
        if self.fusion is not None:
            result["fusion"] = from_union([from_none, lambda x: to_class(FusionAttribution, x)], self.fusion)
        _put_optional(result, "toolName", self.tool_name, from_str)
        if self.tool_type is not None:
            result["toolType"] = from_union([from_none, lambda x: to_enum(AssistantMessageToolRequestType, x)], self.tool_type)
        return result


@dataclass
class AssistantTurnEndData:
    "Turn completion metadata including the turn identifier"
    turn_id: str
    model: str | None = None
    parent_tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantTurnEndData":
        assert isinstance(obj, dict)
        return AssistantTurnEndData(
            turn_id=from_str(obj.get("turnId")),
            model=from_union([from_none, from_str], obj.get("model")),
            parent_tool_call_id=from_union([from_none, from_str], obj.get("parentToolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["turnId"] = from_str(self.turn_id)
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "parentToolCallId", self.parent_tool_call_id, from_str)
        return result


@dataclass
class AssistantTurnRetryData:
    "Metadata for an additional model inference attempt within an existing assistant turn"
    turn_id: str
    model: str | None = None
    reason: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantTurnRetryData":
        assert isinstance(obj, dict)
        return AssistantTurnRetryData(
            turn_id=from_str(obj.get("turnId")),
            model=from_union([from_none, from_str], obj.get("model")),
            reason=from_union([from_none, from_str], obj.get("reason")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["turnId"] = from_str(self.turn_id)
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "reason", self.reason, from_str)
        return result


@dataclass
class AssistantTurnStartData:
    "Turn initialization metadata including identifier and interaction tracking"
    turn_id: str
    agent_mode: SessionMode | None = None
    interaction_id: str | None = None
    model: str | None = None
    parent_tool_call_id: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _tool_turn_budget: ToolTurnBudget | None = field(default=None, kw_only=True)

    @staticmethod
    def from_dict(obj: Any) -> "AssistantTurnStartData":
        assert isinstance(obj, dict)
        return AssistantTurnStartData(
            turn_id=from_str(obj.get("turnId")),
            agent_mode=from_union([from_none, lambda x: parse_enum(SessionMode, x)], obj.get("agentMode")),
            interaction_id=from_union([from_none, from_str], obj.get("interactionId")),
            model=from_union([from_none, from_str], obj.get("model")),
            parent_tool_call_id=from_union([from_none, from_str], obj.get("parentToolCallId")),
            _tool_turn_budget=from_union([from_none, ToolTurnBudget.from_dict], obj.get("toolTurnBudget")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["turnId"] = from_str(self.turn_id)
        if self.agent_mode is not None:
            result["agentMode"] = from_union([from_none, lambda x: to_enum(SessionMode, x)], self.agent_mode)
        _put_optional(result, "interactionId", self.interaction_id, from_str)
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "parentToolCallId", self.parent_tool_call_id, from_str)
        if self._tool_turn_budget is not None:
            result["toolTurnBudget"] = from_union([from_none, lambda x: to_class(ToolTurnBudget, x)], self._tool_turn_budget)
        return result


@dataclass
class AssistantUsageCopilotUsage:
    "Per-request cost and usage data from the CAPI copilot_usage response field"
    total_nano_aiu: float
    model: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _token_details: list[AssistantUsageCopilotUsageTokenDetail] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantUsageCopilotUsage":
        assert isinstance(obj, dict)
        return AssistantUsageCopilotUsage(
            total_nano_aiu=from_float(obj.get("totalNanoAiu")),
            model=from_union([from_none, from_str], obj.get("model")),
            _token_details=from_union([from_none, lambda x: from_list(AssistantUsageCopilotUsageTokenDetail.from_dict, x)], obj.get("tokenDetails")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["totalNanoAiu"] = to_float(self.total_nano_aiu)
        _put_optional(result, "model", self.model, from_str)
        if self._token_details is not None:
            result["tokenDetails"] = from_union([from_none, lambda x: from_list(lambda x: to_class(AssistantUsageCopilotUsageTokenDetail, x), x)], self._token_details)
        return result


@dataclass
class AssistantUsageCopilotUsageTokenDetail:
    "Token usage detail for a single billing category"
    batch_size: int
    cost_per_batch: int
    token_count: int
    token_type: str
    model: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantUsageCopilotUsageTokenDetail":
        assert isinstance(obj, dict)
        return AssistantUsageCopilotUsageTokenDetail(
            batch_size=from_int(obj.get("batchSize")),
            cost_per_batch=from_int(obj.get("costPerBatch")),
            token_count=from_int(obj.get("tokenCount")),
            token_type=from_str(obj.get("tokenType")),
            model=from_union([from_none, from_str], obj.get("model")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["batchSize"] = to_int(self.batch_size)
        result["costPerBatch"] = to_int(self.cost_per_batch)
        result["tokenCount"] = to_int(self.token_count)
        result["tokenType"] = from_str(self.token_type)
        _put_optional(result, "model", self.model, from_str)
        return result


@dataclass
class AssistantUsageData:
    "LLM API call usage metrics including tokens, costs, quotas, and billing information"
    model: str
    accepted_prediction_tokens: int | None = None
    accounting: UsageAccountingIdentity | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _after_resume: bool | None = None
    ai_credits_status: AiCreditsStatus | None = None
    api_call_id: str | None = None
    api_endpoint: AssistantUsageApiEndpoint | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _attempt_index: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _available_tool_count: int | None = None
    byok_kind: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _cache_details_reported: bool | None = None
    cache_expires_at: datetime | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _cache_policy_ttl_seconds: int | None = None
    cache_read_tokens: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _cache_ttl_seconds: int | None = None
    cache_write_tokens: int | None = None
    content_filter_triggered: bool | None = None
    copilot_usage: AssistantUsageCopilotUsage | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    cost: float | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _custom_tool_call_count: int | None = None
    duration: timedelta | None = None
    finish_reason: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _frontier_source: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None
    inference_gateway: bool | None = None
    initiator: str | None = None
    input_tokens: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _instruction_update_delivery_id: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _instruction_update_latest_event_id: str | None = None
    interaction_type: str | None = None
    inter_token_latency: timedelta | None = None
    is_auto: bool | None = None
    is_byok: bool | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _logical_request_id: str | None = None
    max_output_tokens: int | None = None
    max_prompt_tokens: int | None = None
    model_display_name: str | None = None
    model_provider: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _num_tool_calls: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _orphan_tool_call_count: int | None = None
    output_tokens: int | None = None
    output_ttft: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _prompt_cache_credits_bucket: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _prompt_cache_ttl_reason: str | None = None
    provider: ModelProviderRef | None = None
    provider_call_id: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _provider_type: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _quota_snapshots: dict[str, _AssistantUsageQuotaSnapshot] | None = None
    reasoning_effort: str | None = None
    reasoning_summary: ReasoningSummary | None = None
    reasoning_tokens: int | None = None
    rejected_prediction_tokens: int | None = None
    request_body_bytes: int | None = None
    request_body_compression_fallback: ModelCallRequestBodyCompressionFallback | None = None
    request_body_compression_fallback_from: ModelCallRequestBodyEncoding | None = None
    request_body_compression_rejected_status: int | None = None
    request_body_encoding: ModelCallRequestBodyEncoding | None = None
    request_body_wire_bytes: int | None = None
    response_model: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _resume_generation: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _retry_index: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _routed_auto_tier: str | None = field(default=None, kw_only=True)
    rte: bool | None = None
    service_request_id: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _thinking_dropped_blocks: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _thinking_dropped_reasons: list[str] | None = None
    time_to_first_token: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _tool_counts: dict[str, int] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _tool_token_count: int | None = None
    transport: AssistantUsageTransport | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _unmatched_tool_result_count: int | None = None
    websocket_fallback_after: timedelta | None = None
    websocket_fallback_close_code: int | None = None
    websocket_fallback_error_kind: ModelCallWebSocketFallbackErrorKind | None = None
    websocket_fallback_reason: ModelCallWebSocketFallbackReason | None = None
    websocket_fallback_reconnect_attempted: bool | None = None
    websocket_fallback_started_this_call: bool | None = None
    websocket_fallback_status_code: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AssistantUsageData":
        assert isinstance(obj, dict)
        return AssistantUsageData(
            model=from_str(obj.get("model")),
            accepted_prediction_tokens=from_union([from_none, from_int], obj.get("acceptedPredictionTokens")),
            accounting=from_union([from_none, UsageAccountingIdentity.from_dict], obj.get("accounting")),
            _after_resume=from_union([from_none, from_bool], obj.get("afterResume")),
            ai_credits_status=from_union([from_none, lambda x: parse_enum(AiCreditsStatus, x)], obj.get("aiCreditsStatus")),
            api_call_id=from_union([from_none, from_str], obj.get("apiCallId")),
            api_endpoint=from_union([from_none, lambda x: parse_enum(AssistantUsageApiEndpoint, x)], obj.get("apiEndpoint")),
            _attempt_index=from_union([from_none, from_int], obj.get("attemptIndex")),
            _available_tool_count=from_union([from_none, from_int], obj.get("availableToolCount")),
            byok_kind=from_union([from_none, from_str], obj.get("byokKind")),
            _cache_details_reported=from_union([from_none, from_bool], obj.get("cacheDetailsReported")),
            cache_expires_at=from_union([from_none, from_datetime], obj.get("cacheExpiresAt")),
            _cache_policy_ttl_seconds=from_union([from_none, from_int], obj.get("cachePolicyTtlSeconds")),
            cache_read_tokens=from_union([from_none, from_int], obj.get("cacheReadTokens")),
            _cache_ttl_seconds=from_union([from_none, from_int], obj.get("cacheTtlSeconds")),
            cache_write_tokens=from_union([from_none, from_int], obj.get("cacheWriteTokens")),
            content_filter_triggered=from_union([from_none, from_bool], obj.get("contentFilterTriggered")),
            copilot_usage=from_union([from_none, AssistantUsageCopilotUsage.from_dict], obj.get("copilotUsage")),
            cost=from_union([from_none, from_float], obj.get("cost")),
            _custom_tool_call_count=from_union([from_none, from_int], obj.get("customToolCallCount")),
            duration=from_union([from_none, from_timedelta], obj.get("duration")),
            finish_reason=from_union([from_none, from_str], obj.get("finishReason")),
            _frontier_source=from_union([from_none, from_str], obj.get("frontierSource")),
            fusion=from_union([from_none, FusionAttribution.from_dict], obj.get("fusion")),
            inference_gateway=from_union([from_none, from_bool], obj.get("inferenceGateway")),
            initiator=from_union([from_none, from_str], obj.get("initiator")),
            input_tokens=from_union([from_none, from_int], obj.get("inputTokens")),
            _instruction_update_delivery_id=from_union([from_none, from_str], obj.get("instructionUpdateDeliveryId")),
            _instruction_update_latest_event_id=from_union([from_none, from_str], obj.get("instructionUpdateLatestEventId")),
            interaction_type=from_union([from_none, from_str], obj.get("interactionType")),
            inter_token_latency=from_union([from_none, from_timedelta], obj.get("interTokenLatencyMs")),
            is_auto=from_union([from_none, from_bool], obj.get("isAuto")),
            is_byok=from_union([from_none, from_bool], obj.get("isByok")),
            _logical_request_id=from_union([from_none, from_str], obj.get("logicalRequestId")),
            max_output_tokens=from_union([from_none, from_int], obj.get("maxOutputTokens")),
            max_prompt_tokens=from_union([from_none, from_int], obj.get("maxPromptTokens")),
            model_display_name=from_union([from_none, from_str], obj.get("modelDisplayName")),
            model_provider=from_union([from_none, from_str], obj.get("modelProvider")),
            _num_tool_calls=from_union([from_none, from_int], obj.get("numToolCalls")),
            _orphan_tool_call_count=from_union([from_none, from_int], obj.get("orphanToolCallCount")),
            output_tokens=from_union([from_none, from_int], obj.get("outputTokens")),
            output_ttft=from_union([from_none, from_timedelta], obj.get("outputTtftMs")),
            _prompt_cache_credits_bucket=from_union([from_none, from_str], obj.get("promptCacheCreditsBucket")),
            _prompt_cache_ttl_reason=from_union([from_none, from_str], obj.get("promptCacheTtlReason")),
            provider=from_union([from_none, ModelProviderRef.from_dict], obj.get("provider")),
            provider_call_id=from_union([from_none, from_str], obj.get("providerCallId")),
            _provider_type=from_union([from_none, from_str], obj.get("providerType")),
            _quota_snapshots=from_union([from_none, lambda x: from_dict(_AssistantUsageQuotaSnapshot.from_dict, x)], obj.get("quotaSnapshots")),
            reasoning_effort=from_union([from_none, from_str], obj.get("reasoningEffort")),
            reasoning_summary=from_union([from_none, lambda x: parse_enum(ReasoningSummary, x)], obj.get("reasoningSummary")),
            reasoning_tokens=from_union([from_none, from_int], obj.get("reasoningTokens")),
            rejected_prediction_tokens=from_union([from_none, from_int], obj.get("rejectedPredictionTokens")),
            request_body_bytes=from_union([from_none, from_int], obj.get("requestBodyBytes")),
            request_body_compression_fallback=from_union([from_none, lambda x: parse_enum(ModelCallRequestBodyCompressionFallback, x)], obj.get("requestBodyCompressionFallback")),
            request_body_compression_fallback_from=from_union([from_none, lambda x: parse_enum(ModelCallRequestBodyEncoding, x)], obj.get("requestBodyCompressionFallbackFrom")),
            request_body_compression_rejected_status=from_union([from_none, from_int], obj.get("requestBodyCompressionRejectedStatus")),
            request_body_encoding=from_union([from_none, lambda x: parse_enum(ModelCallRequestBodyEncoding, x)], obj.get("requestBodyEncoding")),
            request_body_wire_bytes=from_union([from_none, from_int], obj.get("requestBodyWireBytes")),
            response_model=from_union([from_none, from_str], obj.get("responseModel")),
            _resume_generation=from_union([from_none, from_str], obj.get("resumeGeneration")),
            _retry_index=from_union([from_none, from_int], obj.get("retryIndex")),
            _routed_auto_tier=from_union([from_none, from_str], obj.get("routedAutoTier")),
            rte=from_union([from_none, from_bool], obj.get("rte")),
            service_request_id=from_union([from_none, from_str], obj.get("serviceRequestId")),
            _thinking_dropped_blocks=from_union([from_none, from_int], obj.get("thinkingDroppedBlocks")),
            _thinking_dropped_reasons=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("thinkingDroppedReasons")),
            time_to_first_token=from_union([from_none, from_timedelta], obj.get("timeToFirstTokenMs")),
            _tool_counts=from_union([from_none, lambda x: from_dict(from_int, x)], obj.get("toolCounts")),
            _tool_token_count=from_union([from_none, from_int], obj.get("toolTokenCount")),
            transport=from_union([from_none, lambda x: parse_enum(AssistantUsageTransport, x)], obj.get("transport")),
            _unmatched_tool_result_count=from_union([from_none, from_int], obj.get("unmatchedToolResultCount")),
            websocket_fallback_after=from_union([from_none, from_timedelta], obj.get("websocketFallbackAfterMs")),
            websocket_fallback_close_code=from_union([from_none, from_int], obj.get("websocketFallbackCloseCode")),
            websocket_fallback_error_kind=from_union([from_none, lambda x: parse_enum(ModelCallWebSocketFallbackErrorKind, x)], obj.get("websocketFallbackErrorKind")),
            websocket_fallback_reason=from_union([from_none, lambda x: parse_enum(ModelCallWebSocketFallbackReason, x)], obj.get("websocketFallbackReason")),
            websocket_fallback_reconnect_attempted=from_union([from_none, from_bool], obj.get("websocketFallbackReconnectAttempted")),
            websocket_fallback_started_this_call=from_union([from_none, from_bool], obj.get("websocketFallbackStartedThisCall")),
            websocket_fallback_status_code=from_union([from_none, from_int], obj.get("websocketFallbackStatusCode")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["model"] = from_str(self.model)
        _put_optional(result, "acceptedPredictionTokens", self.accepted_prediction_tokens, to_int)
        if self.accounting is not None:
            result["accounting"] = from_union([from_none, lambda x: to_class(UsageAccountingIdentity, x)], self.accounting)
        _put_optional(result, "afterResume", self._after_resume, from_bool)
        if self.ai_credits_status is not None:
            result["aiCreditsStatus"] = from_union([from_none, lambda x: to_enum(AiCreditsStatus, x)], self.ai_credits_status)
        _put_optional(result, "apiCallId", self.api_call_id, from_str)
        if self.api_endpoint is not None:
            result["apiEndpoint"] = from_union([from_none, lambda x: to_enum(AssistantUsageApiEndpoint, x)], self.api_endpoint)
        _put_optional(result, "attemptIndex", self._attempt_index, to_int)
        _put_optional(result, "availableToolCount", self._available_tool_count, to_int)
        _put_optional(result, "byokKind", self.byok_kind, from_str)
        _put_optional(result, "cacheDetailsReported", self._cache_details_reported, from_bool)
        _put_optional(result, "cacheExpiresAt", self.cache_expires_at, to_datetime)
        _put_optional(result, "cachePolicyTtlSeconds", self._cache_policy_ttl_seconds, to_int)
        _put_optional(result, "cacheReadTokens", self.cache_read_tokens, to_int)
        _put_optional(result, "cacheTtlSeconds", self._cache_ttl_seconds, to_int)
        _put_optional(result, "cacheWriteTokens", self.cache_write_tokens, to_int)
        _put_optional(result, "contentFilterTriggered", self.content_filter_triggered, from_bool)
        if self.copilot_usage is not None:
            result["copilotUsage"] = from_union([from_none, lambda x: to_class(AssistantUsageCopilotUsage, x)], self.copilot_usage)
        _put_optional(result, "cost", self.cost, to_float)
        _put_optional(result, "customToolCallCount", self._custom_tool_call_count, to_int)
        _put_optional(result, "duration", self.duration, to_timedelta_int)
        _put_optional(result, "finishReason", self.finish_reason, from_str)
        _put_optional(result, "frontierSource", self._frontier_source, from_str)
        if self.fusion is not None:
            result["fusion"] = from_union([from_none, lambda x: to_class(FusionAttribution, x)], self.fusion)
        _put_optional(result, "inferenceGateway", self.inference_gateway, from_bool)
        _put_optional(result, "initiator", self.initiator, from_str)
        _put_optional(result, "inputTokens", self.input_tokens, to_int)
        _put_optional(result, "instructionUpdateDeliveryId", self._instruction_update_delivery_id, from_str)
        _put_optional(result, "instructionUpdateLatestEventId", self._instruction_update_latest_event_id, from_str)
        _put_optional(result, "interactionType", self.interaction_type, from_str)
        _put_optional(result, "interTokenLatencyMs", self.inter_token_latency, to_timedelta)
        _put_optional(result, "isAuto", self.is_auto, from_bool)
        _put_optional(result, "isByok", self.is_byok, from_bool)
        _put_optional(result, "logicalRequestId", self._logical_request_id, from_str)
        _put_optional(result, "maxOutputTokens", self.max_output_tokens, to_int)
        _put_optional(result, "maxPromptTokens", self.max_prompt_tokens, to_int)
        _put_optional(result, "modelDisplayName", self.model_display_name, from_str)
        _put_optional(result, "modelProvider", self.model_provider, from_str)
        _put_optional(result, "numToolCalls", self._num_tool_calls, to_int)
        _put_optional(result, "orphanToolCallCount", self._orphan_tool_call_count, to_int)
        _put_optional(result, "outputTokens", self.output_tokens, to_int)
        _put_optional(result, "outputTtftMs", self.output_ttft, to_timedelta)
        _put_optional(result, "promptCacheCreditsBucket", self._prompt_cache_credits_bucket, from_str)
        _put_optional(result, "promptCacheTtlReason", self._prompt_cache_ttl_reason, from_str)
        if self.provider is not None:
            result["provider"] = from_union([from_none, lambda x: to_class(ModelProviderRef, x)], self.provider)
        _put_optional(result, "providerCallId", self.provider_call_id, from_str)
        _put_optional(result, "providerType", self._provider_type, from_str)
        if self._quota_snapshots is not None:
            result["quotaSnapshots"] = from_union([from_none, lambda x: from_dict(lambda x: to_class(_AssistantUsageQuotaSnapshot, x), x)], self._quota_snapshots)
        _put_optional(result, "reasoningEffort", self.reasoning_effort, from_str)
        if self.reasoning_summary is not None:
            result["reasoningSummary"] = from_union([from_none, lambda x: to_enum(ReasoningSummary, x)], self.reasoning_summary)
        _put_optional(result, "reasoningTokens", self.reasoning_tokens, to_int)
        _put_optional(result, "rejectedPredictionTokens", self.rejected_prediction_tokens, to_int)
        _put_optional(result, "requestBodyBytes", self.request_body_bytes, to_int)
        if self.request_body_compression_fallback is not None:
            result["requestBodyCompressionFallback"] = from_union([from_none, lambda x: to_enum(ModelCallRequestBodyCompressionFallback, x)], self.request_body_compression_fallback)
        if self.request_body_compression_fallback_from is not None:
            result["requestBodyCompressionFallbackFrom"] = from_union([from_none, lambda x: to_enum(ModelCallRequestBodyEncoding, x)], self.request_body_compression_fallback_from)
        _put_optional(result, "requestBodyCompressionRejectedStatus", self.request_body_compression_rejected_status, to_int)
        if self.request_body_encoding is not None:
            result["requestBodyEncoding"] = from_union([from_none, lambda x: to_enum(ModelCallRequestBodyEncoding, x)], self.request_body_encoding)
        _put_optional(result, "requestBodyWireBytes", self.request_body_wire_bytes, to_int)
        _put_optional(result, "responseModel", self.response_model, from_str)
        _put_optional(result, "resumeGeneration", self._resume_generation, from_str)
        _put_optional(result, "retryIndex", self._retry_index, to_int)
        _put_optional(result, "routedAutoTier", self._routed_auto_tier, from_str)
        _put_optional(result, "rte", self.rte, from_bool)
        _put_optional(result, "serviceRequestId", self.service_request_id, from_str)
        _put_optional(result, "thinkingDroppedBlocks", self._thinking_dropped_blocks, to_int)
        if self._thinking_dropped_reasons is not None:
            result["thinkingDroppedReasons"] = from_union([from_none, lambda x: from_list(from_str, x)], self._thinking_dropped_reasons)
        _put_optional(result, "timeToFirstTokenMs", self.time_to_first_token, to_timedelta)
        if self._tool_counts is not None:
            result["toolCounts"] = from_union([from_none, lambda x: from_dict(to_int, x)], self._tool_counts)
        _put_optional(result, "toolTokenCount", self._tool_token_count, to_int)
        if self.transport is not None:
            result["transport"] = from_union([from_none, lambda x: to_enum(AssistantUsageTransport, x)], self.transport)
        _put_optional(result, "unmatchedToolResultCount", self._unmatched_tool_result_count, to_int)
        _put_optional(result, "websocketFallbackAfterMs", self.websocket_fallback_after, to_timedelta_int)
        _put_optional(result, "websocketFallbackCloseCode", self.websocket_fallback_close_code, to_int)
        if self.websocket_fallback_error_kind is not None:
            result["websocketFallbackErrorKind"] = from_union([from_none, lambda x: to_enum(ModelCallWebSocketFallbackErrorKind, x)], self.websocket_fallback_error_kind)
        if self.websocket_fallback_reason is not None:
            result["websocketFallbackReason"] = from_union([from_none, lambda x: to_enum(ModelCallWebSocketFallbackReason, x)], self.websocket_fallback_reason)
        _put_optional(result, "websocketFallbackReconnectAttempted", self.websocket_fallback_reconnect_attempted, from_bool)
        _put_optional(result, "websocketFallbackStartedThisCall", self.websocket_fallback_started_this_call, from_bool)
        _put_optional(result, "websocketFallbackStatusCode", self.websocket_fallback_status_code, to_int)
        return result


@dataclass
class _AssistantUsageQuotaSnapshot:
    "Internal per-quota snapshot for assistant usage, including entitlement, consumed requests, overage, reset date, and remaining quota."
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _entitlement_requests: int
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _is_unlimited_entitlement: bool
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _overage: float
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _overage_allowed_with_exhausted_quota: bool
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _remaining_percentage: float
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _usage_allowed_with_exhausted_quota: bool
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _used_requests: int
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _has_quota: bool | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _overage_entitlement: float | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _reset_date: datetime | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _token_based_billing: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "_AssistantUsageQuotaSnapshot":
        assert isinstance(obj, dict)
        return _AssistantUsageQuotaSnapshot(
            _entitlement_requests=from_int(obj.get("entitlementRequests")),
            _is_unlimited_entitlement=from_bool(obj.get("isUnlimitedEntitlement")),
            _overage=from_float(obj.get("overage")),
            _overage_allowed_with_exhausted_quota=from_bool(obj.get("overageAllowedWithExhaustedQuota")),
            _remaining_percentage=from_float(obj.get("remainingPercentage")),
            _usage_allowed_with_exhausted_quota=from_bool(obj.get("usageAllowedWithExhaustedQuota")),
            _used_requests=from_int(obj.get("usedRequests")),
            _has_quota=from_union([from_none, from_bool], obj.get("hasQuota")),
            _overage_entitlement=from_union([from_none, from_float], obj.get("overageEntitlement")),
            _reset_date=from_union([from_none, from_datetime], obj.get("resetDate")),
            _token_based_billing=from_union([from_none, from_bool], obj.get("tokenBasedBilling")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["entitlementRequests"] = to_int(self._entitlement_requests)
        result["isUnlimitedEntitlement"] = from_bool(self._is_unlimited_entitlement)
        result["overage"] = to_float(self._overage)
        result["overageAllowedWithExhaustedQuota"] = from_bool(self._overage_allowed_with_exhausted_quota)
        result["remainingPercentage"] = to_float(self._remaining_percentage)
        result["usageAllowedWithExhaustedQuota"] = from_bool(self._usage_allowed_with_exhausted_quota)
        result["usedRequests"] = to_int(self._used_requests)
        _put_optional(result, "hasQuota", self._has_quota, from_bool)
        _put_optional(result, "overageEntitlement", self._overage_entitlement, to_float)
        _put_optional(result, "resetDate", self._reset_date, to_datetime)
        _put_optional(result, "tokenBasedBilling", self._token_based_billing, from_bool)
        return result


@dataclass
class AttachmentBlob:
    "Blob attachment with inline base64-encoded data"
    mime_type: str
    type: ClassVar[str] = "blob"
    asset_id: str | None = None
    byte_length: int | None = None
    data: str | None = None
    display_name: str | None = None
    omitted_reason: OmittedBinaryOmittedReason | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentBlob":
        assert isinstance(obj, dict)
        return AttachmentBlob(
            mime_type=from_str(obj.get("mimeType")),
            asset_id=from_union([from_none, from_str], obj.get("assetId")),
            byte_length=from_union([from_none, from_int], obj.get("byteLength")),
            data=from_union([from_none, from_str], obj.get("data")),
            display_name=from_union([from_none, from_str], obj.get("displayName")),
            omitted_reason=from_union([from_none, lambda x: parse_enum(OmittedBinaryOmittedReason, x)], obj.get("omittedReason")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["mimeType"] = from_str(self.mime_type)
        result["type"] = self.type
        _put_optional(result, "assetId", self.asset_id, from_str)
        _put_optional(result, "byteLength", self.byte_length, to_int)
        _put_optional(result, "data", self.data, from_str)
        _put_optional(result, "displayName", self.display_name, from_str)
        if self.omitted_reason is not None:
            result["omittedReason"] = from_union([from_none, lambda x: to_enum(OmittedBinaryOmittedReason, x)], self.omitted_reason)
        return result


@dataclass
class AttachmentDirectory:
    "Directory attachment"
    display_name: str
    path: str
    type: ClassVar[str] = "directory"
    tagged_files_entry: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentDirectory":
        assert isinstance(obj, dict)
        return AttachmentDirectory(
            display_name=from_str(obj.get("displayName")),
            path=from_str(obj.get("path")),
            tagged_files_entry=from_union([from_none, from_str], obj.get("taggedFilesEntry")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["displayName"] = from_str(self.display_name)
        result["path"] = from_str(self.path)
        result["type"] = self.type
        _put_optional(result, "taggedFilesEntry", self.tagged_files_entry, from_str)
        return result


@dataclass
class AttachmentExtensionContext:
    "Structured context contributed by an extension. Composer pills displayed in the host are forwarded back through session.send.attachments, then rendered into the model prompt as an <extension_context> XML block."
    captured_at: datetime
    extension_id: str
    title: str
    type: ClassVar[str] = "extension_context"
    canvas_id: str | None = None
    instance_id: str | None = None
    payload: Any = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    sensitivity_label: SensitivityLabel | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentExtensionContext":
        assert isinstance(obj, dict)
        return AttachmentExtensionContext(
            captured_at=from_datetime(obj.get("capturedAt")),
            extension_id=from_str(obj.get("extensionId")),
            title=from_str(obj.get("title")),
            canvas_id=from_union([from_none, from_str], obj.get("canvasId")),
            instance_id=from_union([from_none, from_str], obj.get("instanceId")),
            payload=obj.get("payload"),
            sensitivity_label=from_union([from_none, SensitivityLabel.from_dict], obj.get("sensitivityLabel")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["capturedAt"] = to_datetime(self.captured_at)
        result["extensionId"] = from_str(self.extension_id)
        result["title"] = from_str(self.title)
        result["type"] = self.type
        _put_optional(result, "canvasId", self.canvas_id, from_str)
        _put_optional(result, "instanceId", self.instance_id, from_str)
        if self.payload is not None:
            result["payload"] = self.payload
        if self.sensitivity_label is not None:
            result["sensitivityLabel"] = from_union([from_none, lambda x: to_class(SensitivityLabel, x)], self.sensitivity_label)
        return result


@dataclass
class AttachmentFile:
    "File attachment"
    display_name: str
    path: str
    type: ClassVar[str] = "file"
    asset_id: str | None = None
    byte_length: int | None = None
    line_range: AttachmentFileLineRange | None = None
    mime_type: str | None = None
    omitted_reason: OmittedBinaryOmittedReason | None = None
    tagged_files_entry: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentFile":
        assert isinstance(obj, dict)
        return AttachmentFile(
            display_name=from_str(obj.get("displayName")),
            path=from_str(obj.get("path")),
            asset_id=from_union([from_none, from_str], obj.get("assetId")),
            byte_length=from_union([from_none, from_int], obj.get("byteLength")),
            line_range=from_union([from_none, AttachmentFileLineRange.from_dict], obj.get("lineRange")),
            mime_type=from_union([from_none, from_str], obj.get("mimeType")),
            omitted_reason=from_union([from_none, lambda x: parse_enum(OmittedBinaryOmittedReason, x)], obj.get("omittedReason")),
            tagged_files_entry=from_union([from_none, from_str], obj.get("taggedFilesEntry")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["displayName"] = from_str(self.display_name)
        result["path"] = from_str(self.path)
        result["type"] = self.type
        _put_optional(result, "assetId", self.asset_id, from_str)
        _put_optional(result, "byteLength", self.byte_length, to_int)
        if self.line_range is not None:
            result["lineRange"] = from_union([from_none, lambda x: to_class(AttachmentFileLineRange, x)], self.line_range)
        _put_optional(result, "mimeType", self.mime_type, from_str)
        if self.omitted_reason is not None:
            result["omittedReason"] = from_union([from_none, lambda x: to_enum(OmittedBinaryOmittedReason, x)], self.omitted_reason)
        _put_optional(result, "taggedFilesEntry", self.tagged_files_entry, from_str)
        return result


@dataclass
class AttachmentFileLineRange:
    "Optional line range to scope the attachment to a specific section of the file"
    end: int
    start: int

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentFileLineRange":
        assert isinstance(obj, dict)
        return AttachmentFileLineRange(
            end=from_int(obj.get("end")),
            start=from_int(obj.get("start")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["end"] = to_int(self.end)
        result["start"] = to_int(self.start)
        return result


@dataclass
class AttachmentGitHubActionsJob:
    "Pointer to a GitHub Actions job."
    job_id: int
    job_name: str
    repo: GitHubRepoRef
    type: ClassVar[str] = "github_actions_job"
    url: str
    workflow_name: str
    conclusion: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentGitHubActionsJob":
        assert isinstance(obj, dict)
        return AttachmentGitHubActionsJob(
            job_id=from_int(obj.get("jobId")),
            job_name=from_str(obj.get("jobName")),
            repo=GitHubRepoRef.from_dict(obj.get("repo")),
            url=from_str(obj.get("url")),
            workflow_name=from_str(obj.get("workflowName")),
            conclusion=from_union([from_none, from_str], obj.get("conclusion")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["jobId"] = to_int(self.job_id)
        result["jobName"] = from_str(self.job_name)
        result["repo"] = to_class(GitHubRepoRef, self.repo)
        result["type"] = self.type
        result["url"] = from_str(self.url)
        result["workflowName"] = from_str(self.workflow_name)
        _put_optional(result, "conclusion", self.conclusion, from_str)
        return result


@dataclass
class AttachmentGitHubCommit:
    "Pointer to a GitHub commit."
    message: str
    oid: str
    repo: GitHubRepoRef
    type: ClassVar[str] = "github_commit"
    url: str

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentGitHubCommit":
        assert isinstance(obj, dict)
        return AttachmentGitHubCommit(
            message=from_str(obj.get("message")),
            oid=from_str(obj.get("oid")),
            repo=GitHubRepoRef.from_dict(obj.get("repo")),
            url=from_str(obj.get("url")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["message"] = from_str(self.message)
        result["oid"] = from_str(self.oid)
        result["repo"] = to_class(GitHubRepoRef, self.repo)
        result["type"] = self.type
        result["url"] = from_str(self.url)
        return result


@dataclass
class AttachmentGitHubFile:
    "Pointer to a file in a GitHub repository at a specific ref."
    path: str
    ref: str
    repo: GitHubRepoRef
    type: ClassVar[str] = "github_file"
    url: str

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentGitHubFile":
        assert isinstance(obj, dict)
        return AttachmentGitHubFile(
            path=from_str(obj.get("path")),
            ref=from_str(obj.get("ref")),
            repo=GitHubRepoRef.from_dict(obj.get("repo")),
            url=from_str(obj.get("url")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["path"] = from_str(self.path)
        result["ref"] = from_str(self.ref)
        result["repo"] = to_class(GitHubRepoRef, self.repo)
        result["type"] = self.type
        result["url"] = from_str(self.url)
        return result


@dataclass
class AttachmentGitHubFileDiff:
    "Pointer to a single-file diff. At least one of `head` and `base` must be present."
    type: ClassVar[str] = "github_file_diff"
    url: str
    base: AttachmentGitHubFileDiffSide | None = None
    head: AttachmentGitHubFileDiffSide | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentGitHubFileDiff":
        assert isinstance(obj, dict)
        return AttachmentGitHubFileDiff(
            url=from_str(obj.get("url")),
            base=from_union([from_none, AttachmentGitHubFileDiffSide.from_dict], obj.get("base")),
            head=from_union([from_none, AttachmentGitHubFileDiffSide.from_dict], obj.get("head")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["type"] = self.type
        result["url"] = from_str(self.url)
        if self.base is not None:
            result["base"] = from_union([from_none, lambda x: to_class(AttachmentGitHubFileDiffSide, x)], self.base)
        if self.head is not None:
            result["head"] = from_union([from_none, lambda x: to_class(AttachmentGitHubFileDiffSide, x)], self.head)
        return result


@dataclass
class AttachmentGitHubFileDiffSide:
    "One side of a file diff (head or base)"
    path: str
    ref: str
    repo: GitHubRepoRef

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentGitHubFileDiffSide":
        assert isinstance(obj, dict)
        return AttachmentGitHubFileDiffSide(
            path=from_str(obj.get("path")),
            ref=from_str(obj.get("ref")),
            repo=GitHubRepoRef.from_dict(obj.get("repo")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["path"] = from_str(self.path)
        result["ref"] = from_str(self.ref)
        result["repo"] = to_class(GitHubRepoRef, self.repo)
        return result


@dataclass
class AttachmentGitHubReference:
    "GitHub issue, pull request, or discussion reference"
    number: int
    reference_type: AttachmentGitHubReferenceType
    state: str
    title: str
    type: ClassVar[str] = "github_reference"
    url: str

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentGitHubReference":
        assert isinstance(obj, dict)
        return AttachmentGitHubReference(
            number=from_int(obj.get("number")),
            reference_type=parse_enum(AttachmentGitHubReferenceType, obj.get("referenceType")),
            state=from_str(obj.get("state")),
            title=from_str(obj.get("title")),
            url=from_str(obj.get("url")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["number"] = to_int(self.number)
        result["referenceType"] = to_enum(AttachmentGitHubReferenceType, self.reference_type)
        result["state"] = from_str(self.state)
        result["title"] = from_str(self.title)
        result["type"] = self.type
        result["url"] = from_str(self.url)
        return result


@dataclass
class AttachmentGitHubRelease:
    "Pointer to a GitHub release."
    name: str
    repo: GitHubRepoRef
    tag_name: str
    type: ClassVar[str] = "github_release"
    url: str

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentGitHubRelease":
        assert isinstance(obj, dict)
        return AttachmentGitHubRelease(
            name=from_str(obj.get("name")),
            repo=GitHubRepoRef.from_dict(obj.get("repo")),
            tag_name=from_str(obj.get("tagName")),
            url=from_str(obj.get("url")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["name"] = from_str(self.name)
        result["repo"] = to_class(GitHubRepoRef, self.repo)
        result["tagName"] = from_str(self.tag_name)
        result["type"] = self.type
        result["url"] = from_str(self.url)
        return result


@dataclass
class AttachmentGitHubRepository:
    "Pointer to a GitHub repository."
    repo: GitHubRepoRef
    type: ClassVar[str] = "github_repository"
    url: str
    description: str | None = None
    ref: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentGitHubRepository":
        assert isinstance(obj, dict)
        return AttachmentGitHubRepository(
            repo=GitHubRepoRef.from_dict(obj.get("repo")),
            url=from_str(obj.get("url")),
            description=from_union([from_none, from_str], obj.get("description")),
            ref=from_union([from_none, from_str], obj.get("ref")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["repo"] = to_class(GitHubRepoRef, self.repo)
        result["type"] = self.type
        result["url"] = from_str(self.url)
        _put_optional(result, "description", self.description, from_str)
        _put_optional(result, "ref", self.ref, from_str)
        return result


@dataclass
class AttachmentGitHubSnippet:
    "Pointer to a line range inside a file in a GitHub repository."
    line_range: AttachmentFileLineRange
    path: str
    ref: str
    repo: GitHubRepoRef
    type: ClassVar[str] = "github_snippet"
    url: str

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentGitHubSnippet":
        assert isinstance(obj, dict)
        return AttachmentGitHubSnippet(
            line_range=AttachmentFileLineRange.from_dict(obj.get("lineRange")),
            path=from_str(obj.get("path")),
            ref=from_str(obj.get("ref")),
            repo=GitHubRepoRef.from_dict(obj.get("repo")),
            url=from_str(obj.get("url")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["lineRange"] = to_class(AttachmentFileLineRange, self.line_range)
        result["path"] = from_str(self.path)
        result["ref"] = from_str(self.ref)
        result["repo"] = to_class(GitHubRepoRef, self.repo)
        result["type"] = self.type
        result["url"] = from_str(self.url)
        return result


@dataclass
class AttachmentGitHubTreeComparison:
    "Pointer to a comparison between two git revisions."
    base: AttachmentGitHubTreeComparisonSide
    head: AttachmentGitHubTreeComparisonSide
    type: ClassVar[str] = "github_tree_comparison"
    url: str

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentGitHubTreeComparison":
        assert isinstance(obj, dict)
        return AttachmentGitHubTreeComparison(
            base=AttachmentGitHubTreeComparisonSide.from_dict(obj.get("base")),
            head=AttachmentGitHubTreeComparisonSide.from_dict(obj.get("head")),
            url=from_str(obj.get("url")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["base"] = to_class(AttachmentGitHubTreeComparisonSide, self.base)
        result["head"] = to_class(AttachmentGitHubTreeComparisonSide, self.head)
        result["type"] = self.type
        result["url"] = from_str(self.url)
        return result


@dataclass
class AttachmentGitHubTreeComparisonSide:
    "One side of a tree comparison (head or base)"
    repo: GitHubRepoRef
    revision: str

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentGitHubTreeComparisonSide":
        assert isinstance(obj, dict)
        return AttachmentGitHubTreeComparisonSide(
            repo=GitHubRepoRef.from_dict(obj.get("repo")),
            revision=from_str(obj.get("revision")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["repo"] = to_class(GitHubRepoRef, self.repo)
        result["revision"] = from_str(self.revision)
        return result


@dataclass
class AttachmentGitHubUrl:
    "Generic GitHub URL reference."
    type: ClassVar[str] = "github_url"
    url: str

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentGitHubUrl":
        assert isinstance(obj, dict)
        return AttachmentGitHubUrl(
            url=from_str(obj.get("url")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["type"] = self.type
        result["url"] = from_str(self.url)
        return result


@dataclass
class AttachmentSelection:
    "Code selection attachment from an editor"
    display_name: str
    file_path: str
    selection: AttachmentSelectionDetails
    text: str
    type: ClassVar[str] = "selection"

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentSelection":
        assert isinstance(obj, dict)
        return AttachmentSelection(
            display_name=from_str(obj.get("displayName")),
            file_path=from_str(obj.get("filePath")),
            selection=AttachmentSelectionDetails.from_dict(obj.get("selection")),
            text=from_str(obj.get("text")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["displayName"] = from_str(self.display_name)
        result["filePath"] = from_str(self.file_path)
        result["selection"] = to_class(AttachmentSelectionDetails, self.selection)
        result["text"] = from_str(self.text)
        result["type"] = self.type
        return result


@dataclass
class AttachmentSelectionDetails:
    "Position range of the selection within the file"
    end: AttachmentSelectionDetailsEnd
    start: AttachmentSelectionDetailsStart

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentSelectionDetails":
        assert isinstance(obj, dict)
        return AttachmentSelectionDetails(
            end=AttachmentSelectionDetailsEnd.from_dict(obj.get("end")),
            start=AttachmentSelectionDetailsStart.from_dict(obj.get("start")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["end"] = to_class(AttachmentSelectionDetailsEnd, self.end)
        result["start"] = to_class(AttachmentSelectionDetailsStart, self.start)
        return result


@dataclass
class AttachmentSelectionDetailsEnd:
    "End position of the selection"
    character: int
    line: int

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentSelectionDetailsEnd":
        assert isinstance(obj, dict)
        return AttachmentSelectionDetailsEnd(
            character=from_int(obj.get("character")),
            line=from_int(obj.get("line")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["character"] = to_int(self.character)
        result["line"] = to_int(self.line)
        return result


@dataclass
class AttachmentSelectionDetailsStart:
    "Start position of the selection"
    character: int
    line: int

    @staticmethod
    def from_dict(obj: Any) -> "AttachmentSelectionDetailsStart":
        assert isinstance(obj, dict)
        return AttachmentSelectionDetailsStart(
            character=from_int(obj.get("character")),
            line=from_int(obj.get("line")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["character"] = to_int(self.character)
        result["line"] = to_int(self.line)
        return result


@dataclass
class AutoModeRecoveryConsentCompletedData:
    "Recovery consent offer closed; clients must dismiss its UI. Completion does not imply consent or recovery success. Events belong to the originating live session; resume can invalidate an offer without this event."
    reason: str
    request_id: str
    response: AutoModeSwitchResponse | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AutoModeRecoveryConsentCompletedData":
        assert isinstance(obj, dict)
        return AutoModeRecoveryConsentCompletedData(
            reason=from_str(obj.get("reason")),
            request_id=from_str(obj.get("requestId")),
            response=from_union([from_none, lambda x: parse_enum(AutoModeSwitchResponse, x)], obj.get("response")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["reason"] = from_str(self.reason)
        result["requestId"] = from_str(self.request_id)
        if self.response is not None:
            result["response"] = from_union([from_none, lambda x: to_enum(AutoModeSwitchResponse, x)], self.response)
        return result


@dataclass
class AutoModeRecoveryConsentRequestedData:
    "Recovery consent for a still-active request. Respond using session.ui.handlePendingAutoModeSwitch. The offer has no timer. Entering Autopilot before recovery admission withdraws it. Dismiss it on auto_mode_recovery_consent.completed or on session resume, rebuild, or disconnect; resume can invalidate it without a completed event."
    allow_always: bool
    error_code: str
    original_model: str
    request_id: str
    interaction_id: str | None = None
    originating_message_id: str | None = None
    retry_after_seconds: float | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AutoModeRecoveryConsentRequestedData":
        assert isinstance(obj, dict)
        return AutoModeRecoveryConsentRequestedData(
            allow_always=from_bool(obj.get("allowAlways")),
            error_code=from_str(obj.get("errorCode")),
            original_model=from_str(obj.get("originalModel")),
            request_id=from_str(obj.get("requestId")),
            interaction_id=from_union([from_none, from_str], obj.get("interactionId")),
            originating_message_id=from_union([from_none, from_str], obj.get("originatingMessageId")),
            retry_after_seconds=from_union([from_none, from_float], obj.get("retryAfterSeconds")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["allowAlways"] = from_bool(self.allow_always)
        result["errorCode"] = from_str(self.error_code)
        result["originalModel"] = from_str(self.original_model)
        result["requestId"] = from_str(self.request_id)
        _put_optional(result, "interactionId", self.interaction_id, from_str)
        _put_optional(result, "originatingMessageId", self.originating_message_id, from_str)
        _put_optional(result, "retryAfterSeconds", self.retry_after_seconds, to_float)
        return result


@dataclass
class AutoModeRecoveryOutcomeData:
    "Authoritative final outcome of an active-request Auto recovery episode, not a retry-start notification or manual response regeneration. Normal response/error and session completion signals still settle the logical request."
    auto_mode_recovery_admitted: bool
    error_code: str
    original_model: str
    request_id: str
    status: str

    @staticmethod
    def from_dict(obj: Any) -> "AutoModeRecoveryOutcomeData":
        assert isinstance(obj, dict)
        return AutoModeRecoveryOutcomeData(
            auto_mode_recovery_admitted=from_bool(obj.get("autoModeRecoveryAdmitted")),
            error_code=from_str(obj.get("errorCode")),
            original_model=from_str(obj.get("originalModel")),
            request_id=from_str(obj.get("requestId")),
            status=from_str(obj.get("status")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["autoModeRecoveryAdmitted"] = from_bool(self.auto_mode_recovery_admitted)
        result["errorCode"] = from_str(self.error_code)
        result["originalModel"] = from_str(self.original_model)
        result["requestId"] = from_str(self.request_id)
        result["status"] = from_str(self.status)
        return result


@dataclass
class AutoModeSwitchCompletedData:
    "Auto mode switch completion notification"
    request_id: str
    response: AutoModeSwitchResponse

    @staticmethod
    def from_dict(obj: Any) -> "AutoModeSwitchCompletedData":
        assert isinstance(obj, dict)
        return AutoModeSwitchCompletedData(
            request_id=from_str(obj.get("requestId")),
            response=parse_enum(AutoModeSwitchResponse, obj.get("response")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["requestId"] = from_str(self.request_id)
        result["response"] = to_enum(AutoModeSwitchResponse, self.response)
        return result


@dataclass
class AutoModeSwitchRequestedData:
    "Auto mode switch request notification requiring user approval"
    request_id: str
    error_code: str | None = None
    retry_after_seconds: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "AutoModeSwitchRequestedData":
        assert isinstance(obj, dict)
        return AutoModeSwitchRequestedData(
            request_id=from_str(obj.get("requestId")),
            error_code=from_union([from_none, from_str], obj.get("errorCode")),
            retry_after_seconds=from_union([from_none, from_int], obj.get("retryAfterSeconds")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["requestId"] = from_str(self.request_id)
        _put_optional(result, "errorCode", self.error_code, from_str)
        _put_optional(result, "retryAfterSeconds", self.retry_after_seconds, to_int)
        return result


@dataclass
class CapabilitiesChangedData:
    "Session capability change notification"
    ui: CapabilitiesChangedUI | None = None

    @staticmethod
    def from_dict(obj: Any) -> "CapabilitiesChangedData":
        assert isinstance(obj, dict)
        return CapabilitiesChangedData(
            ui=from_union([from_none, CapabilitiesChangedUI.from_dict], obj.get("ui")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        if self.ui is not None:
            result["ui"] = from_union([from_none, lambda x: to_class(CapabilitiesChangedUI, x)], self.ui)
        return result


@dataclass
class CapabilitiesChangedUI:
    "UI capability changes"
    auto_mode_recovery: bool | None = None
    canvases: bool | None = None
    elicitation: bool | None = None
    mcp_apps: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "CapabilitiesChangedUI":
        assert isinstance(obj, dict)
        return CapabilitiesChangedUI(
            auto_mode_recovery=from_union([from_none, from_bool], obj.get("autoModeRecovery")),
            canvases=from_union([from_none, from_bool], obj.get("canvases")),
            elicitation=from_union([from_none, from_bool], obj.get("elicitation")),
            mcp_apps=from_union([from_none, from_bool], obj.get("mcpApps")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        _put_optional(result, "autoModeRecovery", self.auto_mode_recovery, from_bool)
        _put_optional(result, "canvases", self.canvases, from_bool)
        _put_optional(result, "elicitation", self.elicitation, from_bool)
        _put_optional(result, "mcpApps", self.mcp_apps, from_bool)
        return result


@dataclass
class CommandCompletedData:
    "Queued command completion notification signaling UI dismissal"
    request_id: str

    @staticmethod
    def from_dict(obj: Any) -> "CommandCompletedData":
        assert isinstance(obj, dict)
        return CommandCompletedData(
            request_id=from_str(obj.get("requestId")),
        )

    def to_dict(self) -> dict:
        return {"requestId": from_str(self.request_id)}


@dataclass
class CommandExecuteData:
    "Registered command dispatch request routed to the owning client"
    args: str
    command: str
    command_name: str
    request_id: str

    @staticmethod
    def from_dict(obj: Any) -> "CommandExecuteData":
        assert isinstance(obj, dict)
        return CommandExecuteData(
            args=from_str(obj.get("args")),
            command=from_str(obj.get("command")),
            command_name=from_str(obj.get("commandName")),
            request_id=from_str(obj.get("requestId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["args"] = from_str(self.args)
        result["command"] = from_str(self.command)
        result["commandName"] = from_str(self.command_name)
        result["requestId"] = from_str(self.request_id)
        return result


@dataclass
class CommandQueuedData:
    "Queued slash command dispatch request for client execution"
    command: str
    request_id: str
    scheduled: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "CommandQueuedData":
        assert isinstance(obj, dict)
        return CommandQueuedData(
            command=from_str(obj.get("command")),
            request_id=from_str(obj.get("requestId")),
            scheduled=from_union([from_none, from_bool], obj.get("scheduled")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["command"] = from_str(self.command)
        result["requestId"] = from_str(self.request_id)
        _put_optional(result, "scheduled", self.scheduled, from_bool)
        return result


@dataclass
class CommandsChangedCommand:
    "A single slash command available in the session, as listed by the `commands.changed` event."
    name: str
    description: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "CommandsChangedCommand":
        assert isinstance(obj, dict)
        return CommandsChangedCommand(
            name=from_str(obj.get("name")),
            description=from_union([from_none, from_str], obj.get("description")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["name"] = from_str(self.name)
        _put_optional(result, "description", self.description, from_str)
        return result


@dataclass
class CommandsChangedData:
    "Session command list change notification, for SDK command registration or built-in command availability; `session.commands.list` returns the full list"
    commands: list[CommandsChangedCommand]

    @staticmethod
    def from_dict(obj: Any) -> "CommandsChangedData":
        assert isinstance(obj, dict)
        return CommandsChangedData(
            commands=from_list(CommandsChangedCommand.from_dict, obj.get("commands")),
        )

    def to_dict(self) -> dict:
        return {"commands": from_list(lambda x: to_class(CommandsChangedCommand, x), self.commands)}


@dataclass
class _CompactionCompleteAttemptMetrics:
    "End-to-end timing of a compaction attempt and the configuration it ran under, measured from the start of the compaction to its terminal event."
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _duration: timedelta
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _admission_input_tokens: float | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _admission_limit_tokens: float | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _admission_output_reserve_tokens: float | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _apply_delay: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _blocking_wait: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _cancelled_request_count: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _capacity_refresh_outcome: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _capacity_source: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _context_limit_omitted_tool_outputs: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _context_limit_shrink_count: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _deadline_limit: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _deadline_overshoot: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _deadline_policy: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _dispatch_wait: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _failed_request_count: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _failed_request_input_tokens_estimate: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _failure_operation: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _inferred_context_limit_tokens: float | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _last_retry_after: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _max_output_tokens: float | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _requested_reasoning_effort: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _retry_wait: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _shrink_removed_attachments: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _shrink_stripped_reasoning: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _summarizer_reasoning_effort: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _summarizer_setup_stage: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _suspended: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _trigger_threshold: float | None = None

    @staticmethod
    def from_dict(obj: Any) -> "_CompactionCompleteAttemptMetrics":
        assert isinstance(obj, dict)
        return _CompactionCompleteAttemptMetrics(
            _duration=from_timedelta(obj.get("durationMs")),
            _admission_input_tokens=from_union([from_none, from_float], obj.get("admissionInputTokens")),
            _admission_limit_tokens=from_union([from_none, from_float], obj.get("admissionLimitTokens")),
            _admission_output_reserve_tokens=from_union([from_none, from_float], obj.get("admissionOutputReserveTokens")),
            _apply_delay=from_union([from_none, from_timedelta], obj.get("applyDelayMs")),
            _blocking_wait=from_union([from_none, from_timedelta], obj.get("blockingWaitMs")),
            _cancelled_request_count=from_union([from_none, from_int], obj.get("cancelledRequestCount")),
            _capacity_refresh_outcome=from_union([from_none, from_str], obj.get("capacityRefreshOutcome")),
            _capacity_source=from_union([from_none, from_str], obj.get("capacitySource")),
            _context_limit_omitted_tool_outputs=from_union([from_none, from_int], obj.get("contextLimitOmittedToolOutputs")),
            _context_limit_shrink_count=from_union([from_none, from_int], obj.get("contextLimitShrinkCount")),
            _deadline_limit=from_union([from_none, from_timedelta], obj.get("deadlineLimitMs")),
            _deadline_overshoot=from_union([from_none, from_timedelta], obj.get("deadlineOvershootMs")),
            _deadline_policy=from_union([from_none, from_str], obj.get("deadlinePolicy")),
            _dispatch_wait=from_union([from_none, from_timedelta], obj.get("dispatchWaitMs")),
            _failed_request_count=from_union([from_none, from_int], obj.get("failedRequestCount")),
            _failed_request_input_tokens_estimate=from_union([from_none, from_int], obj.get("failedRequestInputTokensEstimate")),
            _failure_operation=from_union([from_none, from_str], obj.get("failureOperation")),
            _inferred_context_limit_tokens=from_union([from_none, from_float], obj.get("inferredContextLimitTokens")),
            _last_retry_after=from_union([from_none, from_timedelta], obj.get("lastRetryAfterMs")),
            _max_output_tokens=from_union([from_none, from_float], obj.get("maxOutputTokens")),
            _requested_reasoning_effort=from_union([from_none, from_str], obj.get("requestedReasoningEffort")),
            _retry_wait=from_union([from_none, from_timedelta], obj.get("retryWaitMs")),
            _shrink_removed_attachments=from_union([from_none, from_int], obj.get("shrinkRemovedAttachments")),
            _shrink_stripped_reasoning=from_union([from_none, from_int], obj.get("shrinkStrippedReasoning")),
            _summarizer_reasoning_effort=from_union([from_none, from_str], obj.get("summarizerReasoningEffort")),
            _summarizer_setup_stage=from_union([from_none, from_str], obj.get("summarizerSetupStage")),
            _suspended=from_union([from_none, from_timedelta], obj.get("suspendedMs")),
            _trigger_threshold=from_union([from_none, from_float], obj.get("triggerThreshold")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["durationMs"] = to_timedelta_int(self._duration)
        _put_optional(result, "admissionInputTokens", self._admission_input_tokens, to_float)
        _put_optional(result, "admissionLimitTokens", self._admission_limit_tokens, to_float)
        _put_optional(result, "admissionOutputReserveTokens", self._admission_output_reserve_tokens, to_float)
        _put_optional(result, "applyDelayMs", self._apply_delay, to_timedelta_int)
        _put_optional(result, "blockingWaitMs", self._blocking_wait, to_timedelta_int)
        _put_optional(result, "cancelledRequestCount", self._cancelled_request_count, to_int)
        _put_optional(result, "capacityRefreshOutcome", self._capacity_refresh_outcome, from_str)
        _put_optional(result, "capacitySource", self._capacity_source, from_str)
        _put_optional(result, "contextLimitOmittedToolOutputs", self._context_limit_omitted_tool_outputs, to_int)
        _put_optional(result, "contextLimitShrinkCount", self._context_limit_shrink_count, to_int)
        _put_optional(result, "deadlineLimitMs", self._deadline_limit, to_timedelta_int)
        _put_optional(result, "deadlineOvershootMs", self._deadline_overshoot, to_timedelta_int)
        _put_optional(result, "deadlinePolicy", self._deadline_policy, from_str)
        _put_optional(result, "dispatchWaitMs", self._dispatch_wait, to_timedelta_int)
        _put_optional(result, "failedRequestCount", self._failed_request_count, to_int)
        _put_optional(result, "failedRequestInputTokensEstimate", self._failed_request_input_tokens_estimate, to_int)
        _put_optional(result, "failureOperation", self._failure_operation, from_str)
        _put_optional(result, "inferredContextLimitTokens", self._inferred_context_limit_tokens, to_float)
        _put_optional(result, "lastRetryAfterMs", self._last_retry_after, to_timedelta_int)
        _put_optional(result, "maxOutputTokens", self._max_output_tokens, to_float)
        _put_optional(result, "requestedReasoningEffort", self._requested_reasoning_effort, from_str)
        _put_optional(result, "retryWaitMs", self._retry_wait, to_timedelta_int)
        _put_optional(result, "shrinkRemovedAttachments", self._shrink_removed_attachments, to_int)
        _put_optional(result, "shrinkStrippedReasoning", self._shrink_stripped_reasoning, to_int)
        _put_optional(result, "summarizerReasoningEffort", self._summarizer_reasoning_effort, from_str)
        _put_optional(result, "summarizerSetupStage", self._summarizer_setup_stage, from_str)
        _put_optional(result, "suspendedMs", self._suspended, to_timedelta_int)
        _put_optional(result, "triggerThreshold", self._trigger_threshold, to_float)
        return result


@dataclass
class CompactionCompleteCompactionTokensUsed:
    "Token usage breakdown for the compaction LLM call (aligned with assistant.usage format)"
    ai_credits_status: AiCreditsStatus | None = None
    cache_read_tokens: int | None = None
    cache_write_tokens: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _copilot_usage: _CompactionCompleteCompactionTokensUsedCopilotUsage | None = None
    duration: timedelta | None = None
    input_tokens: int | None = None
    model: str | None = None
    model_display_name: str | None = None
    output_tokens: int | None = None
    provider: ModelProviderRef | None = None
    request_count: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "CompactionCompleteCompactionTokensUsed":
        assert isinstance(obj, dict)
        return CompactionCompleteCompactionTokensUsed(
            ai_credits_status=from_union([from_none, lambda x: parse_enum(AiCreditsStatus, x)], obj.get("aiCreditsStatus")),
            cache_read_tokens=from_union([from_none, from_int], obj.get("cacheReadTokens")),
            cache_write_tokens=from_union([from_none, from_int], obj.get("cacheWriteTokens")),
            _copilot_usage=from_union([from_none, _CompactionCompleteCompactionTokensUsedCopilotUsage.from_dict], obj.get("copilotUsage")),
            duration=from_union([from_none, from_timedelta], obj.get("duration")),
            input_tokens=from_union([from_none, from_int], obj.get("inputTokens")),
            model=from_union([from_none, from_str], obj.get("model")),
            model_display_name=from_union([from_none, from_str], obj.get("modelDisplayName")),
            output_tokens=from_union([from_none, from_int], obj.get("outputTokens")),
            provider=from_union([from_none, ModelProviderRef.from_dict], obj.get("provider")),
            request_count=from_union([from_none, from_int], obj.get("requestCount")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        if self.ai_credits_status is not None:
            result["aiCreditsStatus"] = from_union([from_none, lambda x: to_enum(AiCreditsStatus, x)], self.ai_credits_status)
        _put_optional(result, "cacheReadTokens", self.cache_read_tokens, to_int)
        _put_optional(result, "cacheWriteTokens", self.cache_write_tokens, to_int)
        if self._copilot_usage is not None:
            result["copilotUsage"] = from_union([from_none, lambda x: to_class(_CompactionCompleteCompactionTokensUsedCopilotUsage, x)], self._copilot_usage)
        _put_optional(result, "duration", self.duration, to_timedelta_int)
        _put_optional(result, "inputTokens", self.input_tokens, to_int)
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "modelDisplayName", self.model_display_name, from_str)
        _put_optional(result, "outputTokens", self.output_tokens, to_int)
        if self.provider is not None:
            result["provider"] = from_union([from_none, lambda x: to_class(ModelProviderRef, x)], self.provider)
        _put_optional(result, "requestCount", self.request_count, to_int)
        return result


@dataclass
class _CompactionCompleteCompactionTokensUsedCopilotUsage:
    "Per-request cost and usage data from the CAPI copilot_usage response field"
    total_nano_aiu: float
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _model: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _token_details: list[CompactionCompleteCompactionTokensUsedCopilotUsageTokenDetail] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "_CompactionCompleteCompactionTokensUsedCopilotUsage":
        assert isinstance(obj, dict)
        return _CompactionCompleteCompactionTokensUsedCopilotUsage(
            total_nano_aiu=from_float(obj.get("totalNanoAiu")),
            _model=from_union([from_none, from_str], obj.get("model")),
            _token_details=from_union([from_none, lambda x: from_list(CompactionCompleteCompactionTokensUsedCopilotUsageTokenDetail.from_dict, x)], obj.get("tokenDetails")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["totalNanoAiu"] = to_float(self.total_nano_aiu)
        _put_optional(result, "model", self._model, from_str)
        if self._token_details is not None:
            result["tokenDetails"] = from_union([from_none, lambda x: from_list(lambda x: to_class(CompactionCompleteCompactionTokensUsedCopilotUsageTokenDetail, x), x)], self._token_details)
        return result


@dataclass
class CompactionCompleteCompactionTokensUsedCopilotUsageTokenDetail:
    "Token usage detail for a single billing category"
    batch_size: int
    cost_per_batch: int
    token_count: int
    token_type: str
    model: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "CompactionCompleteCompactionTokensUsedCopilotUsageTokenDetail":
        assert isinstance(obj, dict)
        return CompactionCompleteCompactionTokensUsedCopilotUsageTokenDetail(
            batch_size=from_int(obj.get("batchSize")),
            cost_per_batch=from_int(obj.get("costPerBatch")),
            token_count=from_int(obj.get("tokenCount")),
            token_type=from_str(obj.get("tokenType")),
            model=from_union([from_none, from_str], obj.get("model")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["batchSize"] = to_int(self.batch_size)
        result["costPerBatch"] = to_int(self.cost_per_batch)
        result["tokenCount"] = to_int(self.token_count)
        result["tokenType"] = from_str(self.token_type)
        _put_optional(result, "model", self.model, from_str)
        return result


@dataclass
class _CompactionCompleteFailureDiagnostics:
    "Evidence about the summarizer's latest model call when a compaction failed. Every value is a string so that new values stay readable by older runtimes."
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _finish_reason: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _last_attempt_failure_reason: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _provider_error_code: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _transport_error_kind: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "_CompactionCompleteFailureDiagnostics":
        assert isinstance(obj, dict)
        return _CompactionCompleteFailureDiagnostics(
            _finish_reason=from_union([from_none, from_str], obj.get("finishReason")),
            _last_attempt_failure_reason=from_union([from_none, from_str], obj.get("lastAttemptFailureReason")),
            _provider_error_code=from_union([from_none, from_str], obj.get("providerErrorCode")),
            _transport_error_kind=from_union([from_none, from_str], obj.get("transportErrorKind")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        _put_optional(result, "finishReason", self._finish_reason, from_str)
        _put_optional(result, "lastAttemptFailureReason", self._last_attempt_failure_reason, from_str)
        _put_optional(result, "providerErrorCode", self._provider_error_code, from_str)
        _put_optional(result, "transportErrorKind", self._transport_error_kind, from_str)
        return result


@dataclass
class _CompactionCompleteSummarizerProgress:
    "How far the compaction's summarizer model calls had progressed when the compaction's outcome was decided. Stream statistics describe the latest model request; durationMs and attemptCount cover every request."
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _attempt_count: int
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _duration: timedelta
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _output_event_count: int
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _stream_event_count: int
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _answer_chars: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _attempt_age: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _attempt_settled: bool | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _idle: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _input_shrunk: bool | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _input_tokens_estimate: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _max_output_gap_after_answer: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _max_output_gap_before_answer: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _max_stream_event_gap: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _reasoning_chars: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _since_last_output: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _time_to_first_answer_output: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _time_to_first_output: timedelta | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _time_to_first_token: timedelta | None = None

    @staticmethod
    def from_dict(obj: Any) -> "_CompactionCompleteSummarizerProgress":
        assert isinstance(obj, dict)
        return _CompactionCompleteSummarizerProgress(
            _attempt_count=from_int(obj.get("attemptCount")),
            _duration=from_timedelta(obj.get("durationMs")),
            _output_event_count=from_int(obj.get("outputEventCount")),
            _stream_event_count=from_int(obj.get("streamEventCount")),
            _answer_chars=from_union([from_none, from_int], obj.get("answerChars")),
            _attempt_age=from_union([from_none, from_timedelta], obj.get("attemptAgeMs")),
            _attempt_settled=from_union([from_none, from_bool], obj.get("attemptSettled")),
            _idle=from_union([from_none, from_timedelta], obj.get("idleMs")),
            _input_shrunk=from_union([from_none, from_bool], obj.get("inputShrunk")),
            _input_tokens_estimate=from_union([from_none, from_int], obj.get("inputTokensEstimate")),
            _max_output_gap_after_answer=from_union([from_none, from_timedelta], obj.get("maxOutputGapAfterAnswerMs")),
            _max_output_gap_before_answer=from_union([from_none, from_timedelta], obj.get("maxOutputGapBeforeAnswerMs")),
            _max_stream_event_gap=from_union([from_none, from_timedelta], obj.get("maxStreamEventGapMs")),
            _reasoning_chars=from_union([from_none, from_int], obj.get("reasoningChars")),
            _since_last_output=from_union([from_none, from_timedelta], obj.get("sinceLastOutputMs")),
            _time_to_first_answer_output=from_union([from_none, from_timedelta], obj.get("timeToFirstAnswerOutputMs")),
            _time_to_first_output=from_union([from_none, from_timedelta], obj.get("timeToFirstOutputMs")),
            _time_to_first_token=from_union([from_none, from_timedelta], obj.get("timeToFirstTokenMs")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["attemptCount"] = to_int(self._attempt_count)
        result["durationMs"] = to_timedelta_int(self._duration)
        result["outputEventCount"] = to_int(self._output_event_count)
        result["streamEventCount"] = to_int(self._stream_event_count)
        _put_optional(result, "answerChars", self._answer_chars, to_int)
        _put_optional(result, "attemptAgeMs", self._attempt_age, to_timedelta_int)
        _put_optional(result, "attemptSettled", self._attempt_settled, from_bool)
        _put_optional(result, "idleMs", self._idle, to_timedelta_int)
        _put_optional(result, "inputShrunk", self._input_shrunk, from_bool)
        _put_optional(result, "inputTokensEstimate", self._input_tokens_estimate, to_int)
        _put_optional(result, "maxOutputGapAfterAnswerMs", self._max_output_gap_after_answer, to_timedelta_int)
        _put_optional(result, "maxOutputGapBeforeAnswerMs", self._max_output_gap_before_answer, to_timedelta_int)
        _put_optional(result, "maxStreamEventGapMs", self._max_stream_event_gap, to_timedelta_int)
        _put_optional(result, "reasoningChars", self._reasoning_chars, to_int)
        _put_optional(result, "sinceLastOutputMs", self._since_last_output, to_timedelta_int)
        _put_optional(result, "timeToFirstAnswerOutputMs", self._time_to_first_answer_output, to_timedelta_int)
        _put_optional(result, "timeToFirstOutputMs", self._time_to_first_output, to_timedelta_int)
        _put_optional(result, "timeToFirstTokenMs", self._time_to_first_token, to_timedelta_int)
        return result


@dataclass
class CompletionReceiptEventRange:
    "Inclusive durable event range summarized by a completion receipt."
    end_event_id: str
    start_event_id: str

    @staticmethod
    def from_dict(obj: Any) -> "CompletionReceiptEventRange":
        assert isinstance(obj, dict)
        return CompletionReceiptEventRange(
            end_event_id=from_str(obj.get("endEventId")),
            start_event_id=from_str(obj.get("startEventId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["endEventId"] = from_str(self.end_event_id)
        result["startEventId"] = from_str(self.start_event_id)
        return result


@dataclass
class CompletionReceiptFinalTool:
    "Final structured tool completion in the covered event range."
    status: CompletionReceiptToolStatus
    tool_call_id: str
    exit_code: int | None = None
    tool_name: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "CompletionReceiptFinalTool":
        assert isinstance(obj, dict)
        return CompletionReceiptFinalTool(
            status=parse_enum(CompletionReceiptToolStatus, obj.get("status")),
            tool_call_id=from_str(obj.get("toolCallId")),
            exit_code=from_union([from_none, from_int], obj.get("exitCode")),
            tool_name=from_union([from_none, from_str], obj.get("toolName")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["status"] = to_enum(CompletionReceiptToolStatus, self.status)
        result["toolCallId"] = from_str(self.tool_call_id)
        _put_optional(result, "exitCode", self.exit_code, to_int)
        _put_optional(result, "toolName", self.tool_name, from_str)
        return result


@dataclass
class CustomAgentsUpdatedAgent:
    "A single loaded custom agent in `session.custom_agents_updated`, with identity, source, tools, invocability, and authored model configuration."
    description: str
    display_name: str
    id: str
    name: str
    source: str
    tools: list[str] | None
    user_invocable: bool
    disable_model_invocation: bool | None = None
    model: str | None = None
    model_policy: AgentModelPolicy | None = None
    models: list[str] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "CustomAgentsUpdatedAgent":
        assert isinstance(obj, dict)
        return CustomAgentsUpdatedAgent(
            description=from_str(obj.get("description")),
            display_name=from_str(obj.get("displayName")),
            id=from_str(obj.get("id")),
            name=from_str(obj.get("name")),
            source=from_str(obj.get("source")),
            tools=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("tools")),
            user_invocable=from_bool(obj.get("userInvocable")),
            disable_model_invocation=from_union([from_none, from_bool], obj.get("disableModelInvocation")),
            model=from_union([from_none, from_str], obj.get("model")),
            model_policy=from_union([from_none, lambda x: parse_enum(AgentModelPolicy, x)], obj.get("modelPolicy")),
            models=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("models")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["description"] = from_str(self.description)
        result["displayName"] = from_str(self.display_name)
        result["id"] = from_str(self.id)
        result["name"] = from_str(self.name)
        result["source"] = from_str(self.source)
        result["tools"] = from_union([from_none, lambda x: from_list(from_str, x)], self.tools)
        result["userInvocable"] = from_bool(self.user_invocable)
        _put_optional(result, "disableModelInvocation", self.disable_model_invocation, from_bool)
        _put_optional(result, "model", self.model, from_str)
        if self.model_policy is not None:
            result["modelPolicy"] = from_union([from_none, lambda x: to_enum(AgentModelPolicy, x)], self.model_policy)
        if self.models is not None:
            result["models"] = from_union([from_none, lambda x: from_list(from_str, x)], self.models)
        return result


@dataclass
class ElicitationCompletedData:
    "Elicitation request completion with the user's response"
    request_id: str
    action: ElicitationCompletedAction | None = None
    content: dict[str, Any] | None = None
    _meta: dict[str, Any] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ElicitationCompletedData":
        assert isinstance(obj, dict)
        return ElicitationCompletedData(
            request_id=from_str(obj.get("requestId")),
            action=from_union([from_none, lambda x: parse_enum(ElicitationCompletedAction, x)], obj.get("action")),
            content=from_union([from_none, lambda x: from_dict(lambda x: x, x)], obj.get("content")),
            _meta=from_union([from_none, lambda x: from_dict(lambda x: x, x)], obj.get("_meta")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["requestId"] = from_str(self.request_id)
        if self.action is not None:
            result["action"] = from_union([from_none, lambda x: to_enum(ElicitationCompletedAction, x)], self.action)
        if self.content is not None:
            result["content"] = from_union([from_none, lambda x: from_dict(lambda x: x, x)], self.content)
        if self._meta is not None:
            result["_meta"] = from_union([from_none, lambda x: from_dict(lambda x: x, x)], self._meta)
        return result


@dataclass
class ElicitationRequestedData:
    "Elicitation request; may be form-based (structured input) or URL-based (browser redirect)"
    message: str
    request_id: str
    elicitation_source: str | None = None
    elicitation_source_display_name: str | None = None
    mode: ElicitationRequestedMode | None = None
    requested_schema: ElicitationRequestedSchema | None = None
    tool_call_id: str | None = None
    url: str | None = None
    _meta: dict[str, Any] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ElicitationRequestedData":
        assert isinstance(obj, dict)
        return ElicitationRequestedData(
            message=from_str(obj.get("message")),
            request_id=from_str(obj.get("requestId")),
            elicitation_source=from_union([from_none, from_str], obj.get("elicitationSource")),
            elicitation_source_display_name=from_union([from_none, from_str], obj.get("elicitationSourceDisplayName")),
            mode=from_union([from_none, lambda x: parse_enum(ElicitationRequestedMode, x)], obj.get("mode")),
            requested_schema=from_union([from_none, ElicitationRequestedSchema.from_dict], obj.get("requestedSchema")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
            url=from_union([from_none, from_str], obj.get("url")),
            _meta=from_union([from_none, lambda x: from_dict(lambda x: x, x)], obj.get("_meta")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["message"] = from_str(self.message)
        result["requestId"] = from_str(self.request_id)
        _put_optional(result, "elicitationSource", self.elicitation_source, from_str)
        _put_optional(result, "elicitationSourceDisplayName", self.elicitation_source_display_name, from_str)
        if self.mode is not None:
            result["mode"] = from_union([from_none, lambda x: to_enum(ElicitationRequestedMode, x)], self.mode)
        if self.requested_schema is not None:
            result["requestedSchema"] = from_union([from_none, lambda x: to_class(ElicitationRequestedSchema, x)], self.requested_schema)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        _put_optional(result, "url", self.url, from_str)
        if self._meta is not None:
            result["_meta"] = from_union([from_none, lambda x: from_dict(lambda x: x, x)], self._meta)
        return result


@dataclass
class ElicitationRequestedSchema:
    "JSON Schema describing the form fields to present to the user (form mode only)"
    properties: dict[str, Any]
    type: str
    required: list[str] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ElicitationRequestedSchema":
        assert isinstance(obj, dict)
        return ElicitationRequestedSchema(
            properties=from_dict(lambda x: x, obj.get("properties")),
            type=from_str(obj.get("type")),
            required=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("required")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["properties"] = from_dict(lambda x: x, self.properties)
        result["type"] = from_str(self.type)
        if self.required is not None:
            result["required"] = from_union([from_none, lambda x: from_list(from_str, x)], self.required)
        return result


@dataclass
class EmbeddedBlobResourceContents:
    "Embedded binary resource contents identified by a URI, with an optional MIME type and a base64-encoded blob."
    blob: str
    uri: str
    mime_type: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "EmbeddedBlobResourceContents":
        assert isinstance(obj, dict)
        return EmbeddedBlobResourceContents(
            blob=from_str(obj.get("blob")),
            uri=from_str(obj.get("uri")),
            mime_type=from_union([from_none, from_str], obj.get("mimeType")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["blob"] = from_str(self.blob)
        result["uri"] = from_str(self.uri)
        _put_optional(result, "mimeType", self.mime_type, from_str)
        return result


@dataclass
class EmbeddedTextResourceContents:
    "Embedded text resource contents identified by a URI, with an optional MIME type and a text payload."
    text: str
    uri: str
    mime_type: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "EmbeddedTextResourceContents":
        assert isinstance(obj, dict)
        return EmbeddedTextResourceContents(
            text=from_str(obj.get("text")),
            uri=from_str(obj.get("uri")),
            mime_type=from_union([from_none, from_str], obj.get("mimeType")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["text"] = from_str(self.text)
        result["uri"] = from_str(self.uri)
        _put_optional(result, "mimeType", self.mime_type, from_str)
        return result


@dataclass
class ExitPlanModeCompletedData:
    "Plan mode exit completion with the user's approval decision and optional feedback"
    request_id: str
    approved: bool | None = None
    auto_approve_edits: bool | None = None
    feedback: str | None = None
    selected_action: ExitPlanModeAction | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ExitPlanModeCompletedData":
        assert isinstance(obj, dict)
        return ExitPlanModeCompletedData(
            request_id=from_str(obj.get("requestId")),
            approved=from_union([from_none, from_bool], obj.get("approved")),
            auto_approve_edits=from_union([from_none, from_bool], obj.get("autoApproveEdits")),
            feedback=from_union([from_none, from_str], obj.get("feedback")),
            selected_action=from_union([from_none, lambda x: parse_enum(ExitPlanModeAction, x)], obj.get("selectedAction")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["requestId"] = from_str(self.request_id)
        _put_optional(result, "approved", self.approved, from_bool)
        _put_optional(result, "autoApproveEdits", self.auto_approve_edits, from_bool)
        _put_optional(result, "feedback", self.feedback, from_str)
        if self.selected_action is not None:
            result["selectedAction"] = from_union([from_none, lambda x: to_enum(ExitPlanModeAction, x)], self.selected_action)
        return result


@dataclass
class ExitPlanModeRequestedData:
    "Plan approval request with plan content and available user actions"
    actions: list[ExitPlanModeAction]
    plan_content: str
    recommended_action: ExitPlanModeAction
    request_id: str
    summary: str
    model: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ExitPlanModeRequestedData":
        assert isinstance(obj, dict)
        return ExitPlanModeRequestedData(
            actions=from_list(lambda x: parse_enum(ExitPlanModeAction, x), obj.get("actions")),
            plan_content=from_str(obj.get("planContent")),
            recommended_action=parse_enum(ExitPlanModeAction, obj.get("recommendedAction")),
            request_id=from_str(obj.get("requestId")),
            summary=from_str(obj.get("summary")),
            model=from_union([from_none, from_str], obj.get("model")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["actions"] = from_list(lambda x: to_enum(ExitPlanModeAction, x), self.actions)
        result["planContent"] = from_str(self.plan_content)
        result["recommendedAction"] = to_enum(ExitPlanModeAction, self.recommended_action)
        result["requestId"] = from_str(self.request_id)
        result["summary"] = from_str(self.summary)
        _put_optional(result, "model", self.model, from_str)
        return result


@dataclass
class ExtensionsLoadedExtension:
    "A single extension discovered by `session.extensions_loaded`, including qualified ID, source, and current status."
    id: str
    name: str
    source: ExtensionsLoadedExtensionSource
    status: ExtensionsLoadedExtensionStatus

    @staticmethod
    def from_dict(obj: Any) -> "ExtensionsLoadedExtension":
        assert isinstance(obj, dict)
        return ExtensionsLoadedExtension(
            id=from_str(obj.get("id")),
            name=from_str(obj.get("name")),
            source=parse_enum(ExtensionsLoadedExtensionSource, obj.get("source")),
            status=parse_enum(ExtensionsLoadedExtensionStatus, obj.get("status")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["id"] = from_str(self.id)
        result["name"] = from_str(self.name)
        result["source"] = to_enum(ExtensionsLoadedExtensionSource, self.source)
        result["status"] = to_enum(ExtensionsLoadedExtensionStatus, self.status)
        return result


@dataclass
class ExternalToolCompletedData:
    "External tool completion notification signaling UI dismissal"
    request_id: str

    @staticmethod
    def from_dict(obj: Any) -> "ExternalToolCompletedData":
        assert isinstance(obj, dict)
        return ExternalToolCompletedData(
            request_id=from_str(obj.get("requestId")),
        )

    def to_dict(self) -> dict:
        return {"requestId": from_str(self.request_id)}


@dataclass
class ExternalToolRequestedData:
    "External tool invocation request for client-side tool execution"
    request_id: str
    session_id: str
    tool_call_id: str
    tool_name: str
    arguments: Any = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _has_handler: bool | None = None
    provider_id: str | None = None
    traceparent: str | None = None
    tracestate: str | None = None
    working_directory: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ExternalToolRequestedData":
        assert isinstance(obj, dict)
        return ExternalToolRequestedData(
            request_id=from_str(obj.get("requestId")),
            session_id=from_str(obj.get("sessionId")),
            tool_call_id=from_str(obj.get("toolCallId")),
            tool_name=from_str(obj.get("toolName")),
            arguments=obj.get("arguments"),
            _has_handler=from_union([from_none, from_bool], obj.get("hasHandler")),
            provider_id=from_union([from_none, from_str], obj.get("providerId")),
            traceparent=from_union([from_none, from_str], obj.get("traceparent")),
            tracestate=from_union([from_none, from_str], obj.get("tracestate")),
            working_directory=from_union([from_none, from_str], obj.get("workingDirectory")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["requestId"] = from_str(self.request_id)
        result["sessionId"] = from_str(self.session_id)
        result["toolCallId"] = from_str(self.tool_call_id)
        result["toolName"] = from_str(self.tool_name)
        if self.arguments is not None:
            result["arguments"] = self.arguments
        _put_optional(result, "hasHandler", self._has_handler, from_bool)
        _put_optional(result, "providerId", self.provider_id, from_str)
        _put_optional(result, "traceparent", self.traceparent, from_str)
        _put_optional(result, "tracestate", self.tracestate, from_str)
        _put_optional(result, "workingDirectory", self.working_directory, from_str)
        return result


@dataclass
class GitHubMcpToolConfig:
    "Per-session configuration for the built-in GitHub MCP server"
    additional_tools: list[str] | None = None
    additional_toolsets: list[str] | None = None
    enable_all_tools: bool | None = None
    enable_insiders_mode: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "GitHubMcpToolConfig":
        assert isinstance(obj, dict)
        return GitHubMcpToolConfig(
            additional_tools=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("additionalTools")),
            additional_toolsets=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("additionalToolsets")),
            enable_all_tools=from_union([from_none, from_bool], obj.get("enableAllTools")),
            enable_insiders_mode=from_union([from_none, from_bool], obj.get("enableInsidersMode")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        if self.additional_tools is not None:
            result["additionalTools"] = from_union([from_none, lambda x: from_list(from_str, x)], self.additional_tools)
        if self.additional_toolsets is not None:
            result["additionalToolsets"] = from_union([from_none, lambda x: from_list(from_str, x)], self.additional_toolsets)
        _put_optional(result, "enableAllTools", self.enable_all_tools, from_bool)
        _put_optional(result, "enableInsidersMode", self.enable_insiders_mode, from_bool)
        return result


@dataclass
class GitHubRepoRef:
    "Pointer to a GitHub repository."
    name: str
    owner: str
    id: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "GitHubRepoRef":
        assert isinstance(obj, dict)
        return GitHubRepoRef(
            name=from_str(obj.get("name")),
            owner=from_str(obj.get("owner")),
            id=from_union([from_none, from_int], obj.get("id")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["name"] = from_str(self.name)
        result["owner"] = from_str(self.owner)
        _put_optional(result, "id", self.id, to_int)
        return result


@dataclass
class HandoffRepository:
    "Repository context for the handed-off session"
    name: str
    owner: str
    branch: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "HandoffRepository":
        assert isinstance(obj, dict)
        return HandoffRepository(
            name=from_str(obj.get("name")),
            owner=from_str(obj.get("owner")),
            branch=from_union([from_none, from_str], obj.get("branch")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["name"] = from_str(self.name)
        result["owner"] = from_str(self.owner)
        _put_optional(result, "branch", self.branch, from_str)
        return result


@dataclass
class HeaderEntry:
    "Single HTTP header entry as a name/value pair."
    name: str
    value: str

    @staticmethod
    def from_dict(obj: Any) -> "HeaderEntry":
        assert isinstance(obj, dict)
        return HeaderEntry(
            name=from_str(obj.get("name")),
            value=from_str(obj.get("value")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["name"] = from_str(self.name)
        result["value"] = from_str(self.value)
        return result


@dataclass
class HookEndData:
    "Hook invocation completion details including output, success status, and error information"
    hook_invocation_id: str
    hook_type: str
    success: bool
    error: HookEndError | None = None
    output: Any = None
    parent_tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "HookEndData":
        assert isinstance(obj, dict)
        return HookEndData(
            hook_invocation_id=from_str(obj.get("hookInvocationId")),
            hook_type=from_str(obj.get("hookType")),
            success=from_bool(obj.get("success")),
            error=from_union([from_none, HookEndError.from_dict], obj.get("error")),
            output=obj.get("output"),
            parent_tool_call_id=from_union([from_none, from_str], obj.get("parentToolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["hookInvocationId"] = from_str(self.hook_invocation_id)
        result["hookType"] = from_str(self.hook_type)
        result["success"] = from_bool(self.success)
        if self.error is not None:
            result["error"] = from_union([from_none, lambda x: to_class(HookEndError, x)], self.error)
        if self.output is not None:
            result["output"] = self.output
        _put_optional(result, "parentToolCallId", self.parent_tool_call_id, from_str)
        return result


@dataclass
class HookEndError:
    "Error details when the hook failed"
    message: str
    source: str | None = None
    stack: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "HookEndError":
        assert isinstance(obj, dict)
        return HookEndError(
            message=from_str(obj.get("message")),
            source=from_union([from_none, from_str], obj.get("source")),
            stack=from_union([from_none, from_str], obj.get("stack")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["message"] = from_str(self.message)
        _put_optional(result, "source", self.source, from_str)
        _put_optional(result, "stack", self.stack, from_str)
        return result


@dataclass
class HookProgressData:
    "Ephemeral progress update from a running hook process"
    message: str
    temporary: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "HookProgressData":
        assert isinstance(obj, dict)
        return HookProgressData(
            message=from_str(obj.get("message")),
            temporary=from_union([from_none, from_bool], obj.get("temporary")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["message"] = from_str(self.message)
        _put_optional(result, "temporary", self.temporary, from_bool)
        return result


@dataclass
class HookStartData:
    "Hook invocation start details including type and input data"
    hook_invocation_id: str
    hook_type: str
    input: Any = None
    parent_tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "HookStartData":
        assert isinstance(obj, dict)
        return HookStartData(
            hook_invocation_id=from_str(obj.get("hookInvocationId")),
            hook_type=from_str(obj.get("hookType")),
            input=obj.get("input"),
            parent_tool_call_id=from_union([from_none, from_str], obj.get("parentToolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["hookInvocationId"] = from_str(self.hook_invocation_id)
        result["hookType"] = from_str(self.hook_type)
        if self.input is not None:
            result["input"] = self.input
        _put_optional(result, "parentToolCallId", self.parent_tool_call_id, from_str)
        return result


@dataclass
class HostInstructionData:
    "A stored instruction supplied by the owning host. It is not a user message or fixed session policy."
    content: str
    message_id: str
    role: HostInstructionRole

    @staticmethod
    def from_dict(obj: Any) -> "HostInstructionData":
        assert isinstance(obj, dict)
        return HostInstructionData(
            content=from_str(obj.get("content")),
            message_id=from_str(obj.get("messageId")),
            role=parse_enum(HostInstructionRole, obj.get("role")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["content"] = from_str(self.content)
        result["messageId"] = from_str(self.message_id)
        result["role"] = to_enum(HostInstructionRole, self.role)
        return result


@dataclass
class HumanResponseRecordedData:
    "Durable request-correlated evidence for a typed response to a runtime-owned question or plan review."
    actor: HumanResponseActor
    request_id: str
    response: HumanResponseRecordedResponse
    tool_call_id: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    predicted: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "HumanResponseRecordedData":
        assert isinstance(obj, dict)
        return HumanResponseRecordedData(
            actor=parse_enum(HumanResponseActor, obj.get("actor")),
            request_id=from_str(obj.get("requestId")),
            response=HumanResponseRecordedResponse.from_dict(obj.get("response")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
            predicted=from_union([from_none, from_bool], obj.get("predicted")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["actor"] = to_enum(HumanResponseActor, self.actor)
        result["requestId"] = from_str(self.request_id)
        result["response"] = to_class(HumanResponseRecordedResponse, self.response)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        _put_optional(result, "predicted", self.predicted, from_bool)
        return result


@dataclass
class HumanResponseRecordedResponse:
    "Exact runtime-owned question or reviewed plan paired with the typed response that settled it. A refusal records the question without an answer and never grants authority."
    response_kind: HumanResponseRecordedResponseResponseKind
    action: HumanResponseAskUserAction | None = None
    actions: list[ExitPlanModeAction] | None = None
    allow_freeform: bool | None = None
    answer: str | None = None
    approved: bool | None = None
    auto_approve_edits: bool | None = None
    choices: list[str] | None = None
    content: dict[str, Any] | None = None
    dismissed: bool | None = None
    feedback: str | None = None
    message: str | None = None
    plan_content: str | None = None
    question: str | None = None
    recommended_action: ExitPlanModeAction | None = None
    requested_schema: ElicitationRequestedSchema | None = None
    selected_action: ExitPlanModeAction | None = None
    summary: str | None = None
    was_freeform: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "HumanResponseRecordedResponse":
        assert isinstance(obj, dict)
        return HumanResponseRecordedResponse(
            response_kind=parse_enum(HumanResponseRecordedResponseResponseKind, obj.get("responseKind")),
            action=from_union([from_none, lambda x: parse_enum(HumanResponseAskUserAction, x)], obj.get("action")),
            actions=from_union([from_none, lambda x: from_list(lambda x: parse_enum(ExitPlanModeAction, x), x)], obj.get("actions")),
            allow_freeform=from_union([from_none, from_bool], obj.get("allowFreeform")),
            answer=from_union([from_none, from_str], obj.get("answer")),
            approved=from_union([from_none, from_bool], obj.get("approved")),
            auto_approve_edits=from_union([from_none, from_bool], obj.get("autoApproveEdits")),
            choices=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("choices")),
            content=from_union([from_none, lambda x: from_dict(lambda x: x, x)], obj.get("content")),
            dismissed=from_union([from_none, from_bool], obj.get("dismissed")),
            feedback=from_union([from_none, from_str], obj.get("feedback")),
            message=from_union([from_none, from_str], obj.get("message")),
            plan_content=from_union([from_none, from_str], obj.get("planContent")),
            question=from_union([from_none, from_str], obj.get("question")),
            recommended_action=from_union([from_none, lambda x: parse_enum(ExitPlanModeAction, x)], obj.get("recommendedAction")),
            requested_schema=from_union([from_none, ElicitationRequestedSchema.from_dict], obj.get("requestedSchema")),
            selected_action=from_union([from_none, lambda x: parse_enum(ExitPlanModeAction, x)], obj.get("selectedAction")),
            summary=from_union([from_none, from_str], obj.get("summary")),
            was_freeform=from_union([from_none, from_bool], obj.get("wasFreeform")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["responseKind"] = to_enum(HumanResponseRecordedResponseResponseKind, self.response_kind)
        if self.action is not None:
            result["action"] = from_union([from_none, lambda x: to_enum(HumanResponseAskUserAction, x)], self.action)
        if self.actions is not None:
            result["actions"] = from_union([from_none, lambda x: from_list(lambda x: to_enum(ExitPlanModeAction, x), x)], self.actions)
        _put_optional(result, "allowFreeform", self.allow_freeform, from_bool)
        _put_optional(result, "answer", self.answer, from_str)
        _put_optional(result, "approved", self.approved, from_bool)
        _put_optional(result, "autoApproveEdits", self.auto_approve_edits, from_bool)
        if self.choices is not None:
            result["choices"] = from_union([from_none, lambda x: from_list(from_str, x)], self.choices)
        if self.content is not None:
            result["content"] = from_union([from_none, lambda x: from_dict(lambda x: x, x)], self.content)
        _put_optional(result, "dismissed", self.dismissed, from_bool)
        _put_optional(result, "feedback", self.feedback, from_str)
        _put_optional(result, "message", self.message, from_str)
        _put_optional(result, "planContent", self.plan_content, from_str)
        _put_optional(result, "question", self.question, from_str)
        if self.recommended_action is not None:
            result["recommendedAction"] = from_union([from_none, lambda x: to_enum(ExitPlanModeAction, x)], self.recommended_action)
        if self.requested_schema is not None:
            result["requestedSchema"] = from_union([from_none, lambda x: to_class(ElicitationRequestedSchema, x)], self.requested_schema)
        if self.selected_action is not None:
            result["selectedAction"] = from_union([from_none, lambda x: to_enum(ExitPlanModeAction, x)], self.selected_action)
        _put_optional(result, "summary", self.summary, from_str)
        _put_optional(result, "wasFreeform", self.was_freeform, from_bool)
        return result


@dataclass
class IdeAddFileReferenceData:
    "An IDE request to attach a file or selection to the composer."
    reference: IdeFileReference

    @staticmethod
    def from_dict(obj: Any) -> "IdeAddFileReferenceData":
        assert isinstance(obj, dict)
        return IdeAddFileReferenceData(
            reference=IdeFileReference.from_dict(obj.get("reference")),
        )

    def to_dict(self) -> dict:
        return {"reference": to_class(IdeFileReference, self.reference)}


@dataclass
class IdeConnectedInfo:
    "An IDE connection on the runtime host."
    ide_name: str
    lock_file_path: str
    pid: int
    server_name: str
    workspace_folder: str

    @staticmethod
    def from_dict(obj: Any) -> "IdeConnectedInfo":
        assert isinstance(obj, dict)
        return IdeConnectedInfo(
            ide_name=from_str(obj.get("ideName")),
            lock_file_path=from_str(obj.get("lockFilePath")),
            pid=from_int(obj.get("pid")),
            server_name=from_str(obj.get("serverName")),
            workspace_folder=from_str(obj.get("workspaceFolder")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["ideName"] = from_str(self.ide_name)
        result["lockFilePath"] = from_str(self.lock_file_path)
        result["pid"] = to_int(self.pid)
        result["serverName"] = from_str(self.server_name)
        result["workspaceFolder"] = from_str(self.workspace_folder)
        return result


@dataclass
class IdeConnectionChangedData:
    "Live IDE state. This state never restores a connection from session history."
    connected_ide: IdeConnectedInfo | None = None
    retained_ide: IdeConnectedInfo | None = None
    selection: IdeSelection | None = None

    @staticmethod
    def from_dict(obj: Any) -> "IdeConnectionChangedData":
        assert isinstance(obj, dict)
        return IdeConnectionChangedData(
            connected_ide=from_union([from_none, IdeConnectedInfo.from_dict], obj.get("connectedIde")),
            retained_ide=from_union([from_none, IdeConnectedInfo.from_dict], obj.get("retainedIde")),
            selection=from_union([from_none, IdeSelection.from_dict], obj.get("selection")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        if self.connected_ide is not None:
            result["connectedIde"] = from_union([from_none, lambda x: to_class(IdeConnectedInfo, x)], self.connected_ide)
        if self.retained_ide is not None:
            result["retainedIde"] = from_union([from_none, lambda x: to_class(IdeConnectedInfo, x)], self.retained_ide)
        if self.selection is not None:
            result["selection"] = from_union([from_none, lambda x: to_class(IdeSelection, x)], self.selection)
        return result


@dataclass
class IdeElicitationCompleteData:
    "An IDE elicitation completion notification."
    elicitation_id: str

    @staticmethod
    def from_dict(obj: Any) -> "IdeElicitationCompleteData":
        assert isinstance(obj, dict)
        return IdeElicitationCompleteData(
            elicitation_id=from_str(obj.get("elicitationId")),
        )

    def to_dict(self) -> dict:
        return {"elicitationId": from_str(self.elicitation_id)}


@dataclass
class IdeFileReference:
    "A validated IDE request to attach a file or selected text."
    file_path: str
    file_url: str
    selected_text: str | None
    selection: IdeRange | None

    @staticmethod
    def from_dict(obj: Any) -> "IdeFileReference":
        assert isinstance(obj, dict)
        return IdeFileReference(
            file_path=from_str(obj.get("filePath")),
            file_url=from_str(obj.get("fileUrl")),
            selected_text=from_union([from_none, from_str], obj.get("selectedText")),
            selection=from_union([from_none, IdeRange.from_dict], obj.get("selection")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["filePath"] = from_str(self.file_path)
        result["fileUrl"] = from_str(self.file_url)
        result["selectedText"] = from_union([from_none, from_str], self.selected_text)
        result["selection"] = from_union([from_none, lambda x: to_class(IdeRange, x)], self.selection)
        return result


@dataclass
class IdePosition:
    "A zero-based location in an IDE document."
    character: float
    line: float

    @staticmethod
    def from_dict(obj: Any) -> "IdePosition":
        assert isinstance(obj, dict)
        return IdePosition(
            character=from_float(obj.get("character")),
            line=from_float(obj.get("line")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["character"] = to_float(self.character)
        result["line"] = to_float(self.line)
        return result


@dataclass
class IdeRange:
    "The endpoints of an IDE file reference."
    end: IdePosition
    start: IdePosition

    @staticmethod
    def from_dict(obj: Any) -> "IdeRange":
        assert isinstance(obj, dict)
        return IdeRange(
            end=IdePosition.from_dict(obj.get("end")),
            start=IdePosition.from_dict(obj.get("start")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["end"] = to_class(IdePosition, self.end)
        result["start"] = to_class(IdePosition, self.start)
        return result


@dataclass
class IdeSelection:
    "A validated live IDE selection."
    file_path: str
    file_url: str
    selection: IdeSelectionRange
    text: str
    current: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "IdeSelection":
        assert isinstance(obj, dict)
        return IdeSelection(
            file_path=from_str(obj.get("filePath")),
            file_url=from_str(obj.get("fileUrl")),
            selection=IdeSelectionRange.from_dict(obj.get("selection")),
            text=from_str(obj.get("text")),
            current=from_union([from_none, from_bool], obj.get("current")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["filePath"] = from_str(self.file_path)
        result["fileUrl"] = from_str(self.file_url)
        result["selection"] = to_class(IdeSelectionRange, self.selection)
        result["text"] = from_str(self.text)
        _put_optional(result, "current", self.current, from_bool)
        return result


@dataclass
class IdeSelectionChangedData:
    "A validated selection from the live IDE, or an explicit clear."
    selection: IdeSelection | None

    @staticmethod
    def from_dict(obj: Any) -> "IdeSelectionChangedData":
        assert isinstance(obj, dict)
        return IdeSelectionChangedData(
            selection=from_union([from_none, IdeSelection.from_dict], obj.get("selection")),
        )

    def to_dict(self) -> dict:
        return {"selection": from_union([from_none, lambda x: to_class(IdeSelection, x)], self.selection)}


@dataclass
class IdeSelectionRange:
    "The active selection range in an IDE document."
    end: IdePosition
    is_empty: bool
    start: IdePosition

    @staticmethod
    def from_dict(obj: Any) -> "IdeSelectionRange":
        assert isinstance(obj, dict)
        return IdeSelectionRange(
            end=IdePosition.from_dict(obj.get("end")),
            is_empty=from_bool(obj.get("isEmpty")),
            start=IdePosition.from_dict(obj.get("start")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["end"] = to_class(IdePosition, self.end)
        result["isEmpty"] = from_bool(self.is_empty)
        result["start"] = to_class(IdePosition, self.start)
        return result


@dataclass
class InstructionUpdateData:
    "An authoritative developer-instruction update. Event order defines instruction order. Persistent updates are durable and restore across replay, resume, rewind, fork, and compaction; turn-scoped updates must be emitted with ephemeral=true and are never restored."
    authority: InstructionUpdateAuthority
    boundary: InstructionUpdateBoundary
    content: str
    fallback: InstructionUpdateFallback
    lifetime: InstructionUpdateLifetime
    name: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _post_initial: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "InstructionUpdateData":
        assert isinstance(obj, dict)
        return InstructionUpdateData(
            authority=parse_enum(InstructionUpdateAuthority, obj.get("authority")),
            boundary=parse_enum(InstructionUpdateBoundary, obj.get("boundary")),
            content=from_str(obj.get("content")),
            fallback=parse_enum(InstructionUpdateFallback, obj.get("fallback")),
            lifetime=parse_enum(InstructionUpdateLifetime, obj.get("lifetime")),
            name=from_union([from_none, from_str], obj.get("name")),
            _post_initial=from_union([from_none, from_bool], obj.get("postInitial")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["authority"] = to_enum(InstructionUpdateAuthority, self.authority)
        result["boundary"] = to_enum(InstructionUpdateBoundary, self.boundary)
        result["content"] = from_str(self.content)
        result["fallback"] = to_enum(InstructionUpdateFallback, self.fallback)
        result["lifetime"] = to_enum(InstructionUpdateLifetime, self.lifetime)
        _put_optional(result, "name", self.name, from_str)
        _put_optional(result, "postInitial", self._post_initial, from_bool)
        return result


@dataclass
class ManagedPermissionsContext:
    "Reusable managed permission evaluation context. Treat permissions as runtime-owned policy data and retain it verbatim; it includes source-aware composition metadata. This is a snapshot, not a capability or approval token; only use contexts obtained from trusted policy sources."
    fail_closed: bool
    permissions: Any = None

    @staticmethod
    def from_dict(obj: Any) -> "ManagedPermissionsContext":
        assert isinstance(obj, dict)
        return ManagedPermissionsContext(
            fail_closed=from_bool(obj.get("failClosed")),
            permissions=obj.get("permissions"),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["failClosed"] = from_bool(self.fail_closed)
        if self.permissions is not None:
            result["permissions"] = self.permissions
        return result


@dataclass
class McpAppToolCallCompleteData:
    "MCP App view called a tool on a connected MCP server (SEP-1865)"
    duration_ms: float
    server_name: str
    success: bool
    tool_name: str
    arguments: dict[str, Any] | None = None
    error: McpAppToolCallCompleteError | None = None
    result: dict[str, Any] | None = None
    tool_meta: McpAppToolCallCompleteToolMeta | None = None

    @staticmethod
    def from_dict(obj: Any) -> "McpAppToolCallCompleteData":
        assert isinstance(obj, dict)
        return McpAppToolCallCompleteData(
            duration_ms=from_float(obj.get("durationMs")),
            server_name=from_str(obj.get("serverName")),
            success=from_bool(obj.get("success")),
            tool_name=from_str(obj.get("toolName")),
            arguments=from_union([from_none, lambda x: from_dict(lambda x: x, x)], obj.get("arguments")),
            error=from_union([from_none, McpAppToolCallCompleteError.from_dict], obj.get("error")),
            result=from_union([from_none, lambda x: from_dict(lambda x: x, x)], obj.get("result")),
            tool_meta=from_union([from_none, McpAppToolCallCompleteToolMeta.from_dict], obj.get("toolMeta")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["durationMs"] = to_float(self.duration_ms)
        result["serverName"] = from_str(self.server_name)
        result["success"] = from_bool(self.success)
        result["toolName"] = from_str(self.tool_name)
        if self.arguments is not None:
            result["arguments"] = from_union([from_none, lambda x: from_dict(lambda x: x, x)], self.arguments)
        if self.error is not None:
            result["error"] = from_union([from_none, lambda x: to_class(McpAppToolCallCompleteError, x)], self.error)
        if self.result is not None:
            result["result"] = from_union([from_none, lambda x: from_dict(lambda x: x, x)], self.result)
        if self.tool_meta is not None:
            result["toolMeta"] = from_union([from_none, lambda x: to_class(McpAppToolCallCompleteToolMeta, x)], self.tool_meta)
        return result


@dataclass
class McpAppToolCallCompleteError:
    "Set when the underlying tools/call threw an error before returning a CallToolResult"
    message: str

    @staticmethod
    def from_dict(obj: Any) -> "McpAppToolCallCompleteError":
        assert isinstance(obj, dict)
        return McpAppToolCallCompleteError(
            message=from_str(obj.get("message")),
        )

    def to_dict(self) -> dict:
        return {"message": from_str(self.message)}


@dataclass
class McpAppToolCallCompleteToolMeta:
    "The tool's `_meta.ui` block at the time of the call, so consumers can decide whether to forward the result to the model without re-listing tools."
    ui: McpAppToolCallCompleteToolMetaUI | None = None

    @staticmethod
    def from_dict(obj: Any) -> "McpAppToolCallCompleteToolMeta":
        assert isinstance(obj, dict)
        return McpAppToolCallCompleteToolMeta(
            ui=from_union([from_none, McpAppToolCallCompleteToolMetaUI.from_dict], obj.get("ui")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        if self.ui is not None:
            result["ui"] = from_union([from_none, lambda x: to_class(McpAppToolCallCompleteToolMetaUI, x)], self.ui)
        return result


@dataclass
class McpAppToolCallCompleteToolMetaUI:
    "MCP App tool `_meta.ui` resource URI and SEP-1865 visibility captured with an `mcp_app.tool_call_complete` result."
    resource_uri: str | None = None
    visibility: list[str] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "McpAppToolCallCompleteToolMetaUI":
        assert isinstance(obj, dict)
        return McpAppToolCallCompleteToolMetaUI(
            resource_uri=from_union([from_none, from_str], obj.get("resourceUri")),
            visibility=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("visibility")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        _put_optional(result, "resourceUri", self.resource_uri, from_str)
        if self.visibility is not None:
            result["visibility"] = from_union([from_none, lambda x: from_list(from_str, x)], self.visibility)
        return result


@dataclass
class McpHeadersRefreshCompletedData:
    "MCP headers refresh request completion notification"
    outcome: McpHeadersRefreshCompletedOutcome
    request_id: str

    @staticmethod
    def from_dict(obj: Any) -> "McpHeadersRefreshCompletedData":
        assert isinstance(obj, dict)
        return McpHeadersRefreshCompletedData(
            outcome=parse_enum(McpHeadersRefreshCompletedOutcome, obj.get("outcome")),
            request_id=from_str(obj.get("requestId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["outcome"] = to_enum(McpHeadersRefreshCompletedOutcome, self.outcome)
        result["requestId"] = from_str(self.request_id)
        return result


@dataclass
class McpHeadersRefreshRequiredData:
    "Dynamic headers refresh request for a remote MCP server"
    reason: McpHeadersRefreshRequiredReason
    request_id: str
    server_name: str
    server_url: str

    @staticmethod
    def from_dict(obj: Any) -> "McpHeadersRefreshRequiredData":
        assert isinstance(obj, dict)
        return McpHeadersRefreshRequiredData(
            reason=parse_enum(McpHeadersRefreshRequiredReason, obj.get("reason")),
            request_id=from_str(obj.get("requestId")),
            server_name=from_str(obj.get("serverName")),
            server_url=from_str(obj.get("serverUrl")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["reason"] = to_enum(McpHeadersRefreshRequiredReason, self.reason)
        result["requestId"] = from_str(self.request_id)
        result["serverName"] = from_str(self.server_name)
        result["serverUrl"] = from_str(self.server_url)
        return result


@dataclass
class McpOauthCompletedData:
    "MCP OAuth request completion notification"
    outcome: McpOauthCompletionOutcome
    request_id: str

    @staticmethod
    def from_dict(obj: Any) -> "McpOauthCompletedData":
        assert isinstance(obj, dict)
        return McpOauthCompletedData(
            outcome=parse_enum(McpOauthCompletionOutcome, obj.get("outcome")),
            request_id=from_str(obj.get("requestId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["outcome"] = to_enum(McpOauthCompletionOutcome, self.outcome)
        result["requestId"] = from_str(self.request_id)
        return result


@dataclass
class McpOauthHttpResponse:
    "Raw HTTP response details from the OAuth auth challenge, as observed by the runtime."
    headers: list[HeaderEntry]
    status_code: int
    body: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "McpOauthHttpResponse":
        assert isinstance(obj, dict)
        return McpOauthHttpResponse(
            headers=from_list(HeaderEntry.from_dict, obj.get("headers")),
            status_code=from_int(obj.get("statusCode")),
            body=from_union([from_none, from_str], obj.get("body")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["headers"] = from_list(lambda x: to_class(HeaderEntry, x), self.headers)
        result["statusCode"] = to_int(self.status_code)
        _put_optional(result, "body", self.body, from_str)
        return result


@dataclass
class McpOauthRecoveryCompletedData:
    "Terminal outcome of a runtime-owned MCP OAuth recovery accepted through a runtimeRefresh handoff"
    outcome: McpOauthRecoveryCompletedOutcome
    request_id: str
    server_name: str

    @staticmethod
    def from_dict(obj: Any) -> "McpOauthRecoveryCompletedData":
        assert isinstance(obj, dict)
        return McpOauthRecoveryCompletedData(
            outcome=parse_enum(McpOauthRecoveryCompletedOutcome, obj.get("outcome")),
            request_id=from_str(obj.get("requestId")),
            server_name=from_str(obj.get("serverName")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["outcome"] = to_enum(McpOauthRecoveryCompletedOutcome, self.outcome)
        result["requestId"] = from_str(self.request_id)
        result["serverName"] = from_str(self.server_name)
        return result


@dataclass
class McpOauthRequiredData:
    "OAuth authentication request for an MCP server"
    reason: McpOauthRequestReason
    request_id: str
    server_name: str
    server_url: str
    http_response: McpOauthHttpResponse | None = None
    resource_metadata: str | None = None
    runtime_refresh_supported: bool | None = None
    static_client_config: McpOauthRequiredStaticClientConfig | None = None
    www_authenticate_params: McpOauthWWWAuthenticateParams | None = None
    configured_scope: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "McpOauthRequiredData":
        assert isinstance(obj, dict)
        return McpOauthRequiredData(
            reason=parse_enum(McpOauthRequestReason, obj.get("reason")),
            request_id=from_str(obj.get("requestId")),
            server_name=from_str(obj.get("serverName")),
            server_url=from_str(obj.get("serverUrl")),
            http_response=from_union([from_none, McpOauthHttpResponse.from_dict], obj.get("httpResponse")),
            resource_metadata=from_union([from_none, from_str], obj.get("resourceMetadata")),
            runtime_refresh_supported=from_union([from_none, from_bool], obj.get("runtimeRefreshSupported")),
            static_client_config=from_union([from_none, McpOauthRequiredStaticClientConfig.from_dict], obj.get("staticClientConfig")),
            www_authenticate_params=from_union([from_none, McpOauthWWWAuthenticateParams.from_dict], obj.get("wwwAuthenticateParams")),
            configured_scope=from_union([from_none, from_str], obj.get("configuredScope")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["reason"] = to_enum(McpOauthRequestReason, self.reason)
        result["requestId"] = from_str(self.request_id)
        result["serverName"] = from_str(self.server_name)
        result["serverUrl"] = from_str(self.server_url)
        if self.http_response is not None:
            result["httpResponse"] = from_union([from_none, lambda x: to_class(McpOauthHttpResponse, x)], self.http_response)
        _put_optional(result, "resourceMetadata", self.resource_metadata, from_str)
        _put_optional(result, "runtimeRefreshSupported", self.runtime_refresh_supported, from_bool)
        if self.static_client_config is not None:
            result["staticClientConfig"] = from_union([from_none, lambda x: to_class(McpOauthRequiredStaticClientConfig, x)], self.static_client_config)
        if self.www_authenticate_params is not None:
            result["wwwAuthenticateParams"] = from_union([from_none, lambda x: to_class(McpOauthWWWAuthenticateParams, x)], self.www_authenticate_params)
        _put_optional(result, "configuredScope", self.configured_scope, from_str)
        return result


@dataclass
class McpOauthRequiredStaticClientConfig:
    "Static OAuth client configuration, if the server specifies one"
    client_id: str
    client_secret: str | None = None
    grant_type: str | None = None
    public_client: bool | None = None
    scope: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "McpOauthRequiredStaticClientConfig":
        assert isinstance(obj, dict)
        return McpOauthRequiredStaticClientConfig(
            client_id=from_str(obj.get("clientId")),
            client_secret=from_union([from_none, from_str], obj.get("clientSecret")),
            grant_type=from_union([from_none, from_str], obj.get("grantType")),
            public_client=from_union([from_none, from_bool], obj.get("publicClient")),
            scope=from_union([from_none, from_str], obj.get("scope")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["clientId"] = from_str(self.client_id)
        _put_optional(result, "clientSecret", self.client_secret, from_str)
        _put_optional(result, "grantType", self.grant_type, from_str)
        _put_optional(result, "publicClient", self.public_client, from_bool)
        _put_optional(result, "scope", self.scope, from_str)
        return result


@dataclass
class McpOauthWWWAuthenticateParams:
    "OAuth WWW-Authenticate parameters parsed from an MCP auth challenge"
    error: str | None = None
    resource_metadata_url: str | None = None
    scope: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "McpOauthWWWAuthenticateParams":
        assert isinstance(obj, dict)
        return McpOauthWWWAuthenticateParams(
            error=from_union([from_none, from_str], obj.get("error")),
            resource_metadata_url=from_union([from_none, from_str], obj.get("resourceMetadataUrl")),
            scope=from_union([from_none, from_str], obj.get("scope")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        _put_optional(result, "error", self.error, from_str)
        _put_optional(result, "resourceMetadataUrl", self.resource_metadata_url, from_str)
        _put_optional(result, "scope", self.scope, from_str)
        return result


@dataclass
class McpPromptsListChangedData:
    "Payload identifying the MCP server associated with a list change."
    server_name: str

    @staticmethod
    def from_dict(obj: Any) -> "McpPromptsListChangedData":
        assert isinstance(obj, dict)
        return McpPromptsListChangedData(
            server_name=from_str(obj.get("serverName")),
        )

    def to_dict(self) -> dict:
        return {"serverName": from_str(self.server_name)}


@dataclass
class McpResourcesListChangedData:
    "Payload identifying the MCP server associated with a list change."
    server_name: str

    @staticmethod
    def from_dict(obj: Any) -> "McpResourcesListChangedData":
        assert isinstance(obj, dict)
        return McpResourcesListChangedData(
            server_name=from_str(obj.get("serverName")),
        )

    def to_dict(self) -> dict:
        return {"serverName": from_str(self.server_name)}


@dataclass
class McpServerMetadata:
    "Server-advertised metadata learned through modern discovery or legacy initialization."
    instructions: str | None

    @staticmethod
    def from_dict(obj: Any) -> "McpServerMetadata":
        assert isinstance(obj, dict)
        return McpServerMetadata(
            instructions=from_union([from_none, from_str], obj.get("instructions")),
        )

    def to_dict(self) -> dict:
        return {"instructions": from_union([from_none, from_str], self.instructions)}


@dataclass
class McpServersLoadedServer:
    "A single MCP server status summary in `session.mcp_servers_loaded`, including name, status, source, transport, and plugin metadata."
    name: str
    status: McpServerStatus
    display_name: str | None = None
    error: str | None = None
    plugin_name: str | None = None
    plugin_version: str | None = None
    server_metadata: McpServerMetadata | None = None
    source: McpServerSource | None = None
    transport: McpServerTransport | None = None

    @staticmethod
    def from_dict(obj: Any) -> "McpServersLoadedServer":
        assert isinstance(obj, dict)
        return McpServersLoadedServer(
            name=from_str(obj.get("name")),
            status=parse_enum(McpServerStatus, obj.get("status")),
            display_name=from_union([from_none, from_str], obj.get("displayName")),
            error=from_union([from_none, from_str], obj.get("error")),
            plugin_name=from_union([from_none, from_str], obj.get("pluginName")),
            plugin_version=from_union([from_none, from_str], obj.get("pluginVersion")),
            server_metadata=from_union([from_none, McpServerMetadata.from_dict], obj.get("serverMetadata")),
            source=from_union([from_none, lambda x: parse_enum(McpServerSource, x)], obj.get("source")),
            transport=from_union([from_none, lambda x: parse_enum(McpServerTransport, x)], obj.get("transport")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["name"] = from_str(self.name)
        result["status"] = to_enum(McpServerStatus, self.status)
        _put_optional(result, "displayName", self.display_name, from_str)
        _put_optional(result, "error", self.error, from_str)
        _put_optional(result, "pluginName", self.plugin_name, from_str)
        _put_optional(result, "pluginVersion", self.plugin_version, from_str)
        if self.server_metadata is not None:
            result["serverMetadata"] = from_union([from_none, lambda x: to_class(McpServerMetadata, x)], self.server_metadata)
        if self.source is not None:
            result["source"] = from_union([from_none, lambda x: to_enum(McpServerSource, x)], self.source)
        if self.transport is not None:
            result["transport"] = from_union([from_none, lambda x: to_enum(McpServerTransport, x)], self.transport)
        return result


@dataclass
class McpSkillOrigin:
    "Public MCP skill provenance. The server name and resource URI address session.mcp.resources.read without invoking the skill; they do not grant permission or identify a durable server registration."
    server_name: str
    uri: str

    @staticmethod
    def from_dict(obj: Any) -> "McpSkillOrigin":
        assert isinstance(obj, dict)
        return McpSkillOrigin(
            server_name=from_str(obj.get("serverName")),
            uri=from_str(obj.get("uri")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["serverName"] = from_str(self.server_name)
        result["uri"] = from_str(self.uri)
        return result


@dataclass
class McpToolsListChangedData:
    "Payload identifying the MCP server associated with a list change."
    server_name: str

    @staticmethod
    def from_dict(obj: Any) -> "McpToolsListChangedData":
        assert isinstance(obj, dict)
        return McpToolsListChangedData(
            server_name=from_str(obj.get("serverName")),
        )

    def to_dict(self) -> dict:
        return {"serverName": from_str(self.server_name)}


@dataclass
class ModelCallFailureData:
    "Failed LLM API call metadata for telemetry"
    source: ModelCallFailureSource
    api_call_id: str | None = None
    api_endpoint: AssistantUsageApiEndpoint | None = None
    bad_request_kind: ModelCallFailureBadRequestKind | None = None
    byok_kind: str | None = None
    duration: timedelta | None = None
    error_code: str | None = None
    error_message: str | None = None
    error_type: str | None = None
    failure_kind: ModelCallFailureKind | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None
    incomplete_stream_reason: str | None = None
    inference_gateway: bool | None = None
    initiator: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _instruction_update_delivery_id: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _instruction_update_latest_event_id: str | None = None
    interaction_type: str | None = None
    is_auto: bool | None = None
    is_byok: bool | None = None
    max_output_tokens: int | None = None
    max_prompt_tokens: int | None = None
    model: str | None = None
    model_provider: str | None = None
    parent_tool_call_id: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _product_state_error: _ModelCallProductStateError | None = None
    provider_call_id: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _provider_type: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _quota_snapshots: dict[str, _AssistantUsageQuotaSnapshot] | None = None
    reasoning_effort: str | None = None
    request_body_bytes: int | None = None
    request_body_compression_fallback: ModelCallRequestBodyCompressionFallback | None = None
    request_body_compression_fallback_from: ModelCallRequestBodyEncoding | None = None
    request_body_compression_rejected_status: int | None = None
    request_body_encoding: ModelCallRequestBodyEncoding | None = None
    request_body_wire_bytes: int | None = None
    request_fingerprint: ModelCallFailureRequestFingerprint | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _response_ids_from_git_hub: bool | None = field(default=None, kw_only=True)
    retry_attempt: int | None = None
    rte: bool | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _runtime_request_id: str | None = field(default=None, kw_only=True)
    service_request_id: str | None = None
    status_code: int | None = None
    stream_done_received: bool | None = None
    transport: ModelCallFailureTransport | None = None
    transport_connect_stage: bool | None = field(default=None, kw_only=True)
    transport_error_kind: str | None = field(default=None, kw_only=True)
    transport_error_origin: str | None = field(default=None, kw_only=True)
    transport_error_phase: str | None = field(default=None, kw_only=True)
    transport_failure_class: str | None = field(default=None, kw_only=True)
    transport_failure_operation: str | None = field(default=None, kw_only=True)
    transport_network_error_code: str | None = field(default=None, kw_only=True)
    transport_protocol_reason: str | None = field(default=None, kw_only=True)
    websocket_attempt_disposition: str | None = field(default=None, kw_only=True)
    websocket_connection_reused: bool | None = field(default=None, kw_only=True)
    websocket_fallback_after: timedelta | None = None
    websocket_fallback_close_code: int | None = None
    websocket_fallback_error_kind: ModelCallWebSocketFallbackErrorKind | None = None
    websocket_fallback_reason: ModelCallWebSocketFallbackReason | None = None
    websocket_fallback_reconnect_attempted: bool | None = None
    websocket_fallback_started_this_call: bool | None = None
    websocket_fallback_status_code: int | None = None
    websocket_saw_response_created: bool | None = field(default=None, kw_only=True)
    websocket_streamed_to_consumer: bool | None = field(default=None, kw_only=True)

    @staticmethod
    def from_dict(obj: Any) -> "ModelCallFailureData":
        assert isinstance(obj, dict)
        return ModelCallFailureData(
            source=parse_enum(ModelCallFailureSource, obj.get("source")),
            api_call_id=from_union([from_none, from_str], obj.get("apiCallId")),
            api_endpoint=from_union([from_none, lambda x: parse_enum(AssistantUsageApiEndpoint, x)], obj.get("apiEndpoint")),
            bad_request_kind=from_union([from_none, lambda x: parse_enum(ModelCallFailureBadRequestKind, x)], obj.get("badRequestKind")),
            byok_kind=from_union([from_none, from_str], obj.get("byokKind")),
            duration=from_union([from_none, from_timedelta], obj.get("durationMs")),
            error_code=from_union([from_none, from_str], obj.get("errorCode")),
            error_message=from_union([from_none, from_str], obj.get("errorMessage")),
            error_type=from_union([from_none, from_str], obj.get("errorType")),
            failure_kind=from_union([from_none, lambda x: parse_enum(ModelCallFailureKind, x)], obj.get("failureKind")),
            fusion=from_union([from_none, FusionAttribution.from_dict], obj.get("fusion")),
            incomplete_stream_reason=from_union([from_none, from_str], obj.get("incompleteStreamReason")),
            inference_gateway=from_union([from_none, from_bool], obj.get("inferenceGateway")),
            initiator=from_union([from_none, from_str], obj.get("initiator")),
            _instruction_update_delivery_id=from_union([from_none, from_str], obj.get("instructionUpdateDeliveryId")),
            _instruction_update_latest_event_id=from_union([from_none, from_str], obj.get("instructionUpdateLatestEventId")),
            interaction_type=from_union([from_none, from_str], obj.get("interactionType")),
            is_auto=from_union([from_none, from_bool], obj.get("isAuto")),
            is_byok=from_union([from_none, from_bool], obj.get("isByok")),
            max_output_tokens=from_union([from_none, from_int], obj.get("maxOutputTokens")),
            max_prompt_tokens=from_union([from_none, from_int], obj.get("maxPromptTokens")),
            model=from_union([from_none, from_str], obj.get("model")),
            model_provider=from_union([from_none, from_str], obj.get("modelProvider")),
            parent_tool_call_id=from_union([from_none, from_str], obj.get("parentToolCallId")),
            _product_state_error=from_union([from_none, lambda x: parse_enum(_ModelCallProductStateError, x)], obj.get("productStateError")),
            provider_call_id=from_union([from_none, from_str], obj.get("providerCallId")),
            _provider_type=from_union([from_none, from_str], obj.get("providerType")),
            _quota_snapshots=from_union([from_none, lambda x: from_dict(_AssistantUsageQuotaSnapshot.from_dict, x)], obj.get("quotaSnapshots")),
            reasoning_effort=from_union([from_none, from_str], obj.get("reasoningEffort")),
            request_body_bytes=from_union([from_none, from_int], obj.get("requestBodyBytes")),
            request_body_compression_fallback=from_union([from_none, lambda x: parse_enum(ModelCallRequestBodyCompressionFallback, x)], obj.get("requestBodyCompressionFallback")),
            request_body_compression_fallback_from=from_union([from_none, lambda x: parse_enum(ModelCallRequestBodyEncoding, x)], obj.get("requestBodyCompressionFallbackFrom")),
            request_body_compression_rejected_status=from_union([from_none, from_int], obj.get("requestBodyCompressionRejectedStatus")),
            request_body_encoding=from_union([from_none, lambda x: parse_enum(ModelCallRequestBodyEncoding, x)], obj.get("requestBodyEncoding")),
            request_body_wire_bytes=from_union([from_none, from_int], obj.get("requestBodyWireBytes")),
            request_fingerprint=from_union([from_none, ModelCallFailureRequestFingerprint.from_dict], obj.get("requestFingerprint")),
            _response_ids_from_git_hub=from_union([from_none, from_bool], obj.get("responseIdsFromGitHub")),
            retry_attempt=from_union([from_none, from_int], obj.get("retryAttempt")),
            rte=from_union([from_none, from_bool], obj.get("rte")),
            _runtime_request_id=from_union([from_none, from_str], obj.get("runtimeRequestId")),
            service_request_id=from_union([from_none, from_str], obj.get("serviceRequestId")),
            status_code=from_union([from_none, from_int], obj.get("statusCode")),
            stream_done_received=from_union([from_none, from_bool], obj.get("streamDoneReceived")),
            transport=from_union([from_none, lambda x: parse_enum(ModelCallFailureTransport, x)], obj.get("transport")),
            transport_connect_stage=from_union([from_none, from_bool], obj.get("transportConnectStage")),
            transport_error_kind=from_union([from_none, from_str], obj.get("transportErrorKind")),
            transport_error_origin=from_union([from_none, from_str], obj.get("transportErrorOrigin")),
            transport_error_phase=from_union([from_none, from_str], obj.get("transportErrorPhase")),
            transport_failure_class=from_union([from_none, from_str], obj.get("transportFailureClass")),
            transport_failure_operation=from_union([from_none, from_str], obj.get("transportFailureOperation")),
            transport_network_error_code=from_union([from_none, from_str], obj.get("transportNetworkErrorCode")),
            transport_protocol_reason=from_union([from_none, from_str], obj.get("transportProtocolReason")),
            websocket_attempt_disposition=from_union([from_none, from_str], obj.get("websocketAttemptDisposition")),
            websocket_connection_reused=from_union([from_none, from_bool], obj.get("websocketConnectionReused")),
            websocket_fallback_after=from_union([from_none, from_timedelta], obj.get("websocketFallbackAfterMs")),
            websocket_fallback_close_code=from_union([from_none, from_int], obj.get("websocketFallbackCloseCode")),
            websocket_fallback_error_kind=from_union([from_none, lambda x: parse_enum(ModelCallWebSocketFallbackErrorKind, x)], obj.get("websocketFallbackErrorKind")),
            websocket_fallback_reason=from_union([from_none, lambda x: parse_enum(ModelCallWebSocketFallbackReason, x)], obj.get("websocketFallbackReason")),
            websocket_fallback_reconnect_attempted=from_union([from_none, from_bool], obj.get("websocketFallbackReconnectAttempted")),
            websocket_fallback_started_this_call=from_union([from_none, from_bool], obj.get("websocketFallbackStartedThisCall")),
            websocket_fallback_status_code=from_union([from_none, from_int], obj.get("websocketFallbackStatusCode")),
            websocket_saw_response_created=from_union([from_none, from_bool], obj.get("websocketSawResponseCreated")),
            websocket_streamed_to_consumer=from_union([from_none, from_bool], obj.get("websocketStreamedToConsumer")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["source"] = to_enum(ModelCallFailureSource, self.source)
        _put_optional(result, "apiCallId", self.api_call_id, from_str)
        if self.api_endpoint is not None:
            result["apiEndpoint"] = from_union([from_none, lambda x: to_enum(AssistantUsageApiEndpoint, x)], self.api_endpoint)
        if self.bad_request_kind is not None:
            result["badRequestKind"] = from_union([from_none, lambda x: to_enum(ModelCallFailureBadRequestKind, x)], self.bad_request_kind)
        _put_optional(result, "byokKind", self.byok_kind, from_str)
        _put_optional(result, "durationMs", self.duration, to_timedelta_int)
        _put_optional(result, "errorCode", self.error_code, from_str)
        _put_optional(result, "errorMessage", self.error_message, from_str)
        _put_optional(result, "errorType", self.error_type, from_str)
        if self.failure_kind is not None:
            result["failureKind"] = from_union([from_none, lambda x: to_enum(ModelCallFailureKind, x)], self.failure_kind)
        if self.fusion is not None:
            result["fusion"] = from_union([from_none, lambda x: to_class(FusionAttribution, x)], self.fusion)
        _put_optional(result, "incompleteStreamReason", self.incomplete_stream_reason, from_str)
        _put_optional(result, "inferenceGateway", self.inference_gateway, from_bool)
        _put_optional(result, "initiator", self.initiator, from_str)
        _put_optional(result, "instructionUpdateDeliveryId", self._instruction_update_delivery_id, from_str)
        _put_optional(result, "instructionUpdateLatestEventId", self._instruction_update_latest_event_id, from_str)
        _put_optional(result, "interactionType", self.interaction_type, from_str)
        _put_optional(result, "isAuto", self.is_auto, from_bool)
        _put_optional(result, "isByok", self.is_byok, from_bool)
        _put_optional(result, "maxOutputTokens", self.max_output_tokens, to_int)
        _put_optional(result, "maxPromptTokens", self.max_prompt_tokens, to_int)
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "modelProvider", self.model_provider, from_str)
        _put_optional(result, "parentToolCallId", self.parent_tool_call_id, from_str)
        if self._product_state_error is not None:
            result["productStateError"] = from_union([from_none, lambda x: to_enum(_ModelCallProductStateError, x)], self._product_state_error)
        _put_optional(result, "providerCallId", self.provider_call_id, from_str)
        _put_optional(result, "providerType", self._provider_type, from_str)
        if self._quota_snapshots is not None:
            result["quotaSnapshots"] = from_union([from_none, lambda x: from_dict(lambda x: to_class(_AssistantUsageQuotaSnapshot, x), x)], self._quota_snapshots)
        _put_optional(result, "reasoningEffort", self.reasoning_effort, from_str)
        _put_optional(result, "requestBodyBytes", self.request_body_bytes, to_int)
        if self.request_body_compression_fallback is not None:
            result["requestBodyCompressionFallback"] = from_union([from_none, lambda x: to_enum(ModelCallRequestBodyCompressionFallback, x)], self.request_body_compression_fallback)
        if self.request_body_compression_fallback_from is not None:
            result["requestBodyCompressionFallbackFrom"] = from_union([from_none, lambda x: to_enum(ModelCallRequestBodyEncoding, x)], self.request_body_compression_fallback_from)
        _put_optional(result, "requestBodyCompressionRejectedStatus", self.request_body_compression_rejected_status, to_int)
        if self.request_body_encoding is not None:
            result["requestBodyEncoding"] = from_union([from_none, lambda x: to_enum(ModelCallRequestBodyEncoding, x)], self.request_body_encoding)
        _put_optional(result, "requestBodyWireBytes", self.request_body_wire_bytes, to_int)
        if self.request_fingerprint is not None:
            result["requestFingerprint"] = from_union([from_none, lambda x: to_class(ModelCallFailureRequestFingerprint, x)], self.request_fingerprint)
        _put_optional(result, "responseIdsFromGitHub", self._response_ids_from_git_hub, from_bool)
        _put_optional(result, "retryAttempt", self.retry_attempt, to_int)
        _put_optional(result, "rte", self.rte, from_bool)
        _put_optional(result, "runtimeRequestId", self._runtime_request_id, from_str)
        _put_optional(result, "serviceRequestId", self.service_request_id, from_str)
        _put_optional(result, "statusCode", self.status_code, to_int)
        _put_optional(result, "streamDoneReceived", self.stream_done_received, from_bool)
        if self.transport is not None:
            result["transport"] = from_union([from_none, lambda x: to_enum(ModelCallFailureTransport, x)], self.transport)
        _put_optional(result, "transportConnectStage", self.transport_connect_stage, from_bool)
        _put_optional(result, "transportErrorKind", self.transport_error_kind, from_str)
        _put_optional(result, "transportErrorOrigin", self.transport_error_origin, from_str)
        _put_optional(result, "transportErrorPhase", self.transport_error_phase, from_str)
        _put_optional(result, "transportFailureClass", self.transport_failure_class, from_str)
        _put_optional(result, "transportFailureOperation", self.transport_failure_operation, from_str)
        _put_optional(result, "transportNetworkErrorCode", self.transport_network_error_code, from_str)
        _put_optional(result, "transportProtocolReason", self.transport_protocol_reason, from_str)
        _put_optional(result, "websocketAttemptDisposition", self.websocket_attempt_disposition, from_str)
        _put_optional(result, "websocketConnectionReused", self.websocket_connection_reused, from_bool)
        _put_optional(result, "websocketFallbackAfterMs", self.websocket_fallback_after, to_timedelta_int)
        _put_optional(result, "websocketFallbackCloseCode", self.websocket_fallback_close_code, to_int)
        if self.websocket_fallback_error_kind is not None:
            result["websocketFallbackErrorKind"] = from_union([from_none, lambda x: to_enum(ModelCallWebSocketFallbackErrorKind, x)], self.websocket_fallback_error_kind)
        if self.websocket_fallback_reason is not None:
            result["websocketFallbackReason"] = from_union([from_none, lambda x: to_enum(ModelCallWebSocketFallbackReason, x)], self.websocket_fallback_reason)
        _put_optional(result, "websocketFallbackReconnectAttempted", self.websocket_fallback_reconnect_attempted, from_bool)
        _put_optional(result, "websocketFallbackStartedThisCall", self.websocket_fallback_started_this_call, from_bool)
        _put_optional(result, "websocketFallbackStatusCode", self.websocket_fallback_status_code, to_int)
        _put_optional(result, "websocketSawResponseCreated", self.websocket_saw_response_created, from_bool)
        _put_optional(result, "websocketStreamedToConsumer", self.websocket_streamed_to_consumer, from_bool)
        return result


@dataclass
class ModelCallFailureRequestFingerprint:
    "Content-free structural summary of the failing request for diagnosing malformed 4xx calls"
    image_part_count: int
    image_parts_missing_media_type: int
    message_count: int
    nameless_tool_call_count: int
    tool_call_count: int
    tool_result_message_count: int
    custom_tool_call_count: int | None = None
    encrypted_content_bytes: int | None = None
    image_bytes: int | None = None
    last_message_role: str | None = None
    orphan_tool_call_count: int | None = None
    reasoning_item_count: int | None = None
    unmatched_tool_result_count: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ModelCallFailureRequestFingerprint":
        assert isinstance(obj, dict)
        return ModelCallFailureRequestFingerprint(
            image_part_count=from_int(obj.get("imagePartCount")),
            image_parts_missing_media_type=from_int(obj.get("imagePartsMissingMediaType")),
            message_count=from_int(obj.get("messageCount")),
            nameless_tool_call_count=from_int(obj.get("namelessToolCallCount")),
            tool_call_count=from_int(obj.get("toolCallCount")),
            tool_result_message_count=from_int(obj.get("toolResultMessageCount")),
            custom_tool_call_count=from_union([from_none, from_int], obj.get("customToolCallCount")),
            encrypted_content_bytes=from_union([from_none, from_int], obj.get("encryptedContentBytes")),
            image_bytes=from_union([from_none, from_int], obj.get("imageBytes")),
            last_message_role=from_union([from_none, from_str], obj.get("lastMessageRole")),
            orphan_tool_call_count=from_union([from_none, from_int], obj.get("orphanToolCallCount")),
            reasoning_item_count=from_union([from_none, from_int], obj.get("reasoningItemCount")),
            unmatched_tool_result_count=from_union([from_none, from_int], obj.get("unmatchedToolResultCount")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["imagePartCount"] = to_int(self.image_part_count)
        result["imagePartsMissingMediaType"] = to_int(self.image_parts_missing_media_type)
        result["messageCount"] = to_int(self.message_count)
        result["namelessToolCallCount"] = to_int(self.nameless_tool_call_count)
        result["toolCallCount"] = to_int(self.tool_call_count)
        result["toolResultMessageCount"] = to_int(self.tool_result_message_count)
        _put_optional(result, "customToolCallCount", self.custom_tool_call_count, to_int)
        _put_optional(result, "encryptedContentBytes", self.encrypted_content_bytes, to_int)
        _put_optional(result, "imageBytes", self.image_bytes, to_int)
        _put_optional(result, "lastMessageRole", self.last_message_role, from_str)
        _put_optional(result, "orphanToolCallCount", self.orphan_tool_call_count, to_int)
        _put_optional(result, "reasoningItemCount", self.reasoning_item_count, to_int)
        _put_optional(result, "unmatchedToolResultCount", self.unmatched_tool_result_count, to_int)
        return result


@dataclass
class ModelCallFinalResultData:
    "Internal telemetry result for one logical model operation after all orchestrator-owned retries settle"
    model: str
    result: ModelCallFinalResult
    is_byok: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ModelCallFinalResultData":
        assert isinstance(obj, dict)
        return ModelCallFinalResultData(
            model=from_str(obj.get("model")),
            result=parse_enum(ModelCallFinalResult, obj.get("result")),
            is_byok=from_union([from_none, from_bool], obj.get("isByok")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["model"] = from_str(self.model)
        result["result"] = to_enum(ModelCallFinalResult, self.result)
        _put_optional(result, "isByok", self.is_byok, from_bool)
        return result


@dataclass
class ModelCallFinishedData:
    "Final lifecycle outcome for one logical model dispatch. A logical dispatch may include internal reconnect or fallback work, so event count is not provider HTTP-request count."
    dispatch_duration: timedelta
    edit_classifier_version: int
    outcome: ModelCallFinishedOutcome
    turn_id: str
    contains_built_in_file_edit_request: bool | None = None
    interaction_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ModelCallFinishedData":
        assert isinstance(obj, dict)
        return ModelCallFinishedData(
            dispatch_duration=from_timedelta(obj.get("dispatchDurationMs")),
            edit_classifier_version=from_int(obj.get("editClassifierVersion")),
            outcome=parse_enum(ModelCallFinishedOutcome, obj.get("outcome")),
            turn_id=from_str(obj.get("turnId")),
            contains_built_in_file_edit_request=from_union([from_none, from_bool], obj.get("containsBuiltInFileEditRequest")),
            interaction_id=from_union([from_none, from_str], obj.get("interactionId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["dispatchDurationMs"] = to_timedelta(self.dispatch_duration)
        result["editClassifierVersion"] = to_int(self.edit_classifier_version)
        result["outcome"] = to_enum(ModelCallFinishedOutcome, self.outcome)
        result["turnId"] = from_str(self.turn_id)
        _put_optional(result, "containsBuiltInFileEditRequest", self.contains_built_in_file_edit_request, from_bool)
        _put_optional(result, "interactionId", self.interaction_id, from_str)
        return result


@dataclass
class ModelCallStartData:
    "Model API dispatch metadata for internal telemetry"
    turn_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None
    model: str | None = None
    parent_tool_call_id: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _previous_response_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ModelCallStartData":
        assert isinstance(obj, dict)
        return ModelCallStartData(
            turn_id=from_str(obj.get("turnId")),
            fusion=from_union([from_none, FusionAttribution.from_dict], obj.get("fusion")),
            model=from_union([from_none, from_str], obj.get("model")),
            parent_tool_call_id=from_union([from_none, from_str], obj.get("parentToolCallId")),
            _previous_response_id=from_union([from_none, from_str], obj.get("previousResponseId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["turnId"] = from_str(self.turn_id)
        if self.fusion is not None:
            result["fusion"] = from_union([from_none, lambda x: to_class(FusionAttribution, x)], self.fusion)
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "parentToolCallId", self.parent_tool_call_id, from_str)
        _put_optional(result, "previousResponseId", self._previous_response_id, from_str)
        return result


@dataclass
class PendingMessagesModifiedData:
    "Empty payload; the event signals that the pending message queue has changed"
    @staticmethod
    def from_dict(obj: Any) -> "PendingMessagesModifiedData":
        assert isinstance(obj, dict)
        return PendingMessagesModifiedData()

    def to_dict(self) -> dict:
        return {}


@dataclass
class PermissionApprovalEvaluation:
    "Bounded runtime attribution, independent of free-text rationale. Telemetry revalidates this vocabulary before standard collection."
    evaluation_stage: PermissionApprovalEvaluationEvaluationStage
    judge_status: PermissionApprovalEvaluationJudgeStatus
    reason_code: PermissionApprovalEvaluationReasonCode
    judge_attempted: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionApprovalEvaluation":
        assert isinstance(obj, dict)
        return PermissionApprovalEvaluation(
            evaluation_stage=parse_enum(PermissionApprovalEvaluationEvaluationStage, obj.get("evaluationStage")),
            judge_status=parse_enum(PermissionApprovalEvaluationJudgeStatus, obj.get("judgeStatus")),
            reason_code=parse_enum(PermissionApprovalEvaluationReasonCode, obj.get("reasonCode")),
            judge_attempted=from_union([from_none, from_bool], obj.get("judgeAttempted")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["evaluationStage"] = to_enum(PermissionApprovalEvaluationEvaluationStage, self.evaluation_stage)
        result["judgeStatus"] = to_enum(PermissionApprovalEvaluationJudgeStatus, self.judge_status)
        result["reasonCode"] = to_enum(PermissionApprovalEvaluationReasonCode, self.reason_code)
        _put_optional(result, "judgeAttempted", self.judge_attempted, from_bool)
        return result


@dataclass
class PermissionApprovalPolicy:
    "Runtime-computed approval policy for a permission request, stating which non-human approval paths policy permits. When both fields are false, a human decision is required."
    can_accept_assisted_approval: bool
    host_auto_approval_allowed: bool

    @staticmethod
    def from_dict(obj: Any) -> "PermissionApprovalPolicy":
        assert isinstance(obj, dict)
        return PermissionApprovalPolicy(
            can_accept_assisted_approval=from_bool(obj.get("canAcceptAssistedApproval")),
            host_auto_approval_allowed=from_bool(obj.get("hostAutoApprovalAllowed")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["canAcceptAssistedApproval"] = from_bool(self.can_accept_assisted_approval)
        result["hostAutoApprovalAllowed"] = from_bool(self.host_auto_approval_allowed)
        return result


@dataclass
class PermissionApproved:
    "Permission response variant indicating the request was approved without persisting an approval rule."
    kind: ClassVar[str] = "approved"
    managed_approval_handled: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionApproved":
        assert isinstance(obj, dict)
        return PermissionApproved(
            managed_approval_handled=from_union([from_none, from_bool], obj.get("managedApprovalHandled")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        _put_optional(result, "managedApprovalHandled", self.managed_approval_handled, from_bool)
        return result


@dataclass
class PermissionApprovedForLocation:
    "Permission response variant that approves a request and persists the provided approval to a project location key."
    approval: UserToolSessionApproval
    kind: ClassVar[str] = "approved-for-location"
    location_key: str
    managed_approval_handled: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionApprovedForLocation":
        assert isinstance(obj, dict)
        return PermissionApprovedForLocation(
            approval=_load_UserToolSessionApproval(obj.get("approval")),
            location_key=from_str(obj.get("locationKey")),
            managed_approval_handled=from_union([from_none, from_bool], obj.get("managedApprovalHandled")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["approval"] = self.approval.to_dict()
        result["kind"] = self.kind
        result["locationKey"] = from_str(self.location_key)
        _put_optional(result, "managedApprovalHandled", self.managed_approval_handled, from_bool)
        return result


@dataclass
class PermissionApprovedForSession:
    "Permission response variant that approves a request and remembers the provided approval for the rest of the session."
    approval: UserToolSessionApproval
    kind: ClassVar[str] = "approved-for-session"
    managed_approval_handled: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionApprovedForSession":
        assert isinstance(obj, dict)
        return PermissionApprovedForSession(
            approval=_load_UserToolSessionApproval(obj.get("approval")),
            managed_approval_handled=from_union([from_none, from_bool], obj.get("managedApprovalHandled")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["approval"] = self.approval.to_dict()
        result["kind"] = self.kind
        _put_optional(result, "managedApprovalHandled", self.managed_approval_handled, from_bool)
        return result


@dataclass
class PermissionApprovedReadOnlyForSession:
    "Permission response variant that approves a request and records file-tool read authority for specific directories in this logical session."
    directories: list[str]
    kind: ClassVar[str] = "approved-read-only-for-session"

    @staticmethod
    def from_dict(obj: Any) -> "PermissionApprovedReadOnlyForSession":
        assert isinstance(obj, dict)
        return PermissionApprovedReadOnlyForSession(
            directories=from_list(from_str, obj.get("directories")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["directories"] = from_list(from_str, self.directories)
        result["kind"] = self.kind
        return result


@dataclass
class PermissionCancelled:
    "Permission response variant indicating the request was cancelled before use, with an optional reason."
    kind: ClassVar[str] = "cancelled"
    reason: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionCancelled":
        assert isinstance(obj, dict)
        return PermissionCancelled(
            reason=from_union([from_none, from_str], obj.get("reason")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        _put_optional(result, "reason", self.reason, from_str)
        return result


@dataclass
class PermissionCompletedData:
    "Permission request completion notification signaling UI dismissal"
    request_id: str
    result: PermissionResult
    blocker: TaskBlocker | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    decision_source: PermissionDecisionSource | None = None
    recovery_episode_id: str | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionCompletedData":
        assert isinstance(obj, dict)
        return PermissionCompletedData(
            request_id=from_str(obj.get("requestId")),
            result=_load_PermissionResult(obj.get("result")),
            blocker=from_union([from_none, TaskBlocker.from_dict], obj.get("blocker")),
            decision_source=from_union([from_none, lambda x: parse_enum(PermissionDecisionSource, x)], obj.get("decisionSource")),
            recovery_episode_id=from_union([from_none, from_str], obj.get("recoveryEpisodeId")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["requestId"] = from_str(self.request_id)
        result["result"] = self.result.to_dict()
        if self.blocker is not None:
            result["blocker"] = from_union([from_none, lambda x: to_class(TaskBlocker, x)], self.blocker)
        if self.decision_source is not None:
            result["decisionSource"] = from_union([from_none, lambda x: to_enum(PermissionDecisionSource, x)], self.decision_source)
        _put_optional(result, "recoveryEpisodeId", self.recovery_episode_id, from_str)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionDeniedByContentExclusionPolicy:
    "Permission response variant denying a path under content exclusion policy, with the path and message."
    kind: ClassVar[str] = "denied-by-content-exclusion-policy"
    message: str
    path: str

    @staticmethod
    def from_dict(obj: Any) -> "PermissionDeniedByContentExclusionPolicy":
        assert isinstance(obj, dict)
        return PermissionDeniedByContentExclusionPolicy(
            message=from_str(obj.get("message")),
            path=from_str(obj.get("path")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        result["message"] = from_str(self.message)
        result["path"] = from_str(self.path)
        return result


@dataclass
class PermissionDeniedByPermissionRequestHook:
    "Permission response variant denied by a permission-request hook, with optional message and interrupt flag."
    kind: ClassVar[str] = "denied-by-permission-request-hook"
    interrupt: bool | None = None
    message: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionDeniedByPermissionRequestHook":
        assert isinstance(obj, dict)
        return PermissionDeniedByPermissionRequestHook(
            interrupt=from_union([from_none, from_bool], obj.get("interrupt")),
            message=from_union([from_none, from_str], obj.get("message")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        _put_optional(result, "interrupt", self.interrupt, from_bool)
        _put_optional(result, "message", self.message, from_str)
        return result


@dataclass
class PermissionDeniedByRules:
    "Permission response variant denied because matching approval rules explicitly blocked the request."
    kind: ClassVar[str] = "denied-by-rules"
    rules: list[PermissionRule]

    @staticmethod
    def from_dict(obj: Any) -> "PermissionDeniedByRules":
        assert isinstance(obj, dict)
        return PermissionDeniedByRules(
            rules=from_list(PermissionRule.from_dict, obj.get("rules")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        result["rules"] = from_list(lambda x: to_class(PermissionRule, x), self.rules)
        return result


@dataclass
class PermissionDeniedInteractivelyByUser:
    "Permission response variant for a rejection given in answer to a permission prompt, with optional feedback and force-reject flag. A person or an automated responder, such as the Assisted Permissions judge or a host policy, may have given it; the completion's `decisionSource` says which."
    kind: ClassVar[str] = "denied-interactively-by-user"
    feedback: str | None = None
    force_reject: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionDeniedInteractivelyByUser":
        assert isinstance(obj, dict)
        return PermissionDeniedInteractivelyByUser(
            feedback=from_union([from_none, from_str], obj.get("feedback")),
            force_reject=from_union([from_none, from_bool], obj.get("forceReject")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        _put_optional(result, "feedback", self.feedback, from_str)
        _put_optional(result, "forceReject", self.force_reject, from_bool)
        return result


@dataclass
class PermissionDeniedNoApprovalRuleAndCouldNotRequestFromUser:
    "Permission response variant denied because no approval rule matched and user confirmation was unavailable."
    kind: ClassVar[str] = "denied-no-approval-rule-and-could-not-request-from-user"

    @staticmethod
    def from_dict(obj: Any) -> "PermissionDeniedNoApprovalRuleAndCouldNotRequestFromUser":
        assert isinstance(obj, dict)
        return PermissionDeniedNoApprovalRuleAndCouldNotRequestFromUser(
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        return result


@dataclass
class PermissionPromptRequestCommands:
    "Shell command permission prompt"
    can_offer_session_approval: bool
    command_identifiers: list[str]
    full_command_text: str
    intention: str
    kind: ClassVar[str] = "commands"
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    managed_approval_required: bool | None = None
    read_only: bool | None = field(default=None, kw_only=True)
    request_sandbox_bypass: bool | None = None
    request_sandbox_bypass_reason: str | None = None
    request_sandbox_permissive: bool | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    sandbox_path_grant: PermissionSandboxPathGrant | None = None
    tool_call_id: str | None = None
    warning: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionPromptRequestCommands":
        assert isinstance(obj, dict)
        return PermissionPromptRequestCommands(
            can_offer_session_approval=from_bool(obj.get("canOfferSessionApproval")),
            command_identifiers=from_list(from_str, obj.get("commandIdentifiers")),
            full_command_text=from_str(obj.get("fullCommandText")),
            intention=from_str(obj.get("intention")),
            assisted_approval=from_union([from_none, PermissionAssistedApproval.from_dict], obj.get("assistedApproval")),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            read_only=from_union([from_none, from_bool], obj.get("readOnly")),
            request_sandbox_bypass=from_union([from_none, from_bool], obj.get("requestSandboxBypass")),
            request_sandbox_bypass_reason=from_union([from_none, from_str], obj.get("requestSandboxBypassReason")),
            request_sandbox_permissive=from_union([from_none, from_bool], obj.get("requestSandboxPermissive")),
            sandbox_path_grant=from_union([from_none, PermissionSandboxPathGrant.from_dict], obj.get("sandboxPathGrant")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
            warning=from_union([from_none, from_str], obj.get("warning")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["canOfferSessionApproval"] = from_bool(self.can_offer_session_approval)
        result["commandIdentifiers"] = from_list(from_str, self.command_identifiers)
        result["fullCommandText"] = from_str(self.full_command_text)
        result["intention"] = from_str(self.intention)
        result["kind"] = self.kind
        if self.assisted_approval is not None:
            result["assistedApproval"] = from_union([from_none, lambda x: to_class(PermissionAssistedApproval, x)], self.assisted_approval)
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        _put_optional(result, "readOnly", self.read_only, from_bool)
        _put_optional(result, "requestSandboxBypass", self.request_sandbox_bypass, from_bool)
        _put_optional(result, "requestSandboxBypassReason", self.request_sandbox_bypass_reason, from_str)
        _put_optional(result, "requestSandboxPermissive", self.request_sandbox_permissive, from_bool)
        if self.sandbox_path_grant is not None:
            result["sandboxPathGrant"] = from_union([from_none, lambda x: to_class(PermissionSandboxPathGrant, x)], self.sandbox_path_grant)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        _put_optional(result, "warning", self.warning, from_str)
        return result


@dataclass
class PermissionPromptRequestCustomTool:
    "Custom tool invocation permission prompt"
    kind: ClassVar[str] = "custom-tool"
    tool_description: str
    tool_name: str
    args: Any = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionPromptRequestCustomTool":
        assert isinstance(obj, dict)
        return PermissionPromptRequestCustomTool(
            tool_description=from_str(obj.get("toolDescription")),
            tool_name=from_str(obj.get("toolName")),
            args=obj.get("args"),
            assisted_approval=from_union([from_none, PermissionAssistedApproval.from_dict], obj.get("assistedApproval")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        result["toolDescription"] = from_str(self.tool_description)
        result["toolName"] = from_str(self.tool_name)
        if self.args is not None:
            result["args"] = self.args
        if self.assisted_approval is not None:
            result["assistedApproval"] = from_union([from_none, lambda x: to_class(PermissionAssistedApproval, x)], self.assisted_approval)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionPromptRequestExtensionEnvAccess:
    "Extension sensitive environment variable access prompt"
    environment_variables: list[str]
    extension_name: str
    kind: ClassVar[str] = "extension-env-access"
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionPromptRequestExtensionEnvAccess":
        assert isinstance(obj, dict)
        return PermissionPromptRequestExtensionEnvAccess(
            environment_variables=from_list(from_str, obj.get("environmentVariables")),
            extension_name=from_str(obj.get("extensionName")),
            assisted_approval=from_union([from_none, PermissionAssistedApproval.from_dict], obj.get("assistedApproval")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["environmentVariables"] = from_list(from_str, self.environment_variables)
        result["extensionName"] = from_str(self.extension_name)
        result["kind"] = self.kind
        if self.assisted_approval is not None:
            result["assistedApproval"] = from_union([from_none, lambda x: to_class(PermissionAssistedApproval, x)], self.assisted_approval)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionPromptRequestExtensionLaunch:
    "Approval to run extension code and access the session before its process starts."
    extension_name: str
    kind: ClassVar[str] = "extension-launch"
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    capabilities: list[str] | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    remembered_consent: bool | None = field(default=None, kw_only=True)
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionPromptRequestExtensionLaunch":
        assert isinstance(obj, dict)
        return PermissionPromptRequestExtensionLaunch(
            extension_name=from_str(obj.get("extensionName")),
            assisted_approval=from_union([from_none, PermissionAssistedApproval.from_dict], obj.get("assistedApproval")),
            capabilities=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("capabilities")),
            remembered_consent=from_union([from_none, from_bool], obj.get("rememberedConsent")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["extensionName"] = from_str(self.extension_name)
        result["kind"] = self.kind
        if self.assisted_approval is not None:
            result["assistedApproval"] = from_union([from_none, lambda x: to_class(PermissionAssistedApproval, x)], self.assisted_approval)
        if self.capabilities is not None:
            result["capabilities"] = from_union([from_none, lambda x: from_list(from_str, x)], self.capabilities)
        _put_optional(result, "rememberedConsent", self.remembered_consent, from_bool)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionPromptRequestExtensionManagement:
    "Extension management permission prompt"
    kind: ClassVar[str] = "extension-management"
    operation: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    extension_name: str | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionPromptRequestExtensionManagement":
        assert isinstance(obj, dict)
        return PermissionPromptRequestExtensionManagement(
            operation=from_str(obj.get("operation")),
            assisted_approval=from_union([from_none, PermissionAssistedApproval.from_dict], obj.get("assistedApproval")),
            extension_name=from_union([from_none, from_str], obj.get("extensionName")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        result["operation"] = from_str(self.operation)
        if self.assisted_approval is not None:
            result["assistedApproval"] = from_union([from_none, lambda x: to_class(PermissionAssistedApproval, x)], self.assisted_approval)
        _put_optional(result, "extensionName", self.extension_name, from_str)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionPromptRequestHook:
    "Hook confirmation permission prompt"
    kind: ClassVar[str] = "hook"
    tool_name: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    hook_message: str | None = None
    tool_args: Any = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionPromptRequestHook":
        assert isinstance(obj, dict)
        return PermissionPromptRequestHook(
            tool_name=from_str(obj.get("toolName")),
            assisted_approval=from_union([from_none, PermissionAssistedApproval.from_dict], obj.get("assistedApproval")),
            hook_message=from_union([from_none, from_str], obj.get("hookMessage")),
            tool_args=obj.get("toolArgs"),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        result["toolName"] = from_str(self.tool_name)
        if self.assisted_approval is not None:
            result["assistedApproval"] = from_union([from_none, lambda x: to_class(PermissionAssistedApproval, x)], self.assisted_approval)
        _put_optional(result, "hookMessage", self.hook_message, from_str)
        if self.tool_args is not None:
            result["toolArgs"] = self.tool_args
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionPromptRequestMcp:
    "MCP tool invocation permission prompt"
    kind: ClassVar[str] = "mcp"
    server_name: str
    tool_name: str
    tool_title: str
    args: Any = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    can_offer_server_wide_approval: bool | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    permission_recommendation: PermissionRecommendation | None = None
    server_display_name: str | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionPromptRequestMcp":
        assert isinstance(obj, dict)
        return PermissionPromptRequestMcp(
            server_name=from_str(obj.get("serverName")),
            tool_name=from_str(obj.get("toolName")),
            tool_title=from_str(obj.get("toolTitle")),
            args=obj.get("args"),
            assisted_approval=from_union([from_none, PermissionAssistedApproval.from_dict], obj.get("assistedApproval")),
            can_offer_server_wide_approval=from_union([from_none, from_bool], obj.get("canOfferServerWideApproval")),
            permission_recommendation=from_union([from_none, lambda x: parse_enum(PermissionRecommendation, x)], obj.get("permissionRecommendation")),
            server_display_name=from_union([from_none, from_str], obj.get("serverDisplayName")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        result["serverName"] = from_str(self.server_name)
        result["toolName"] = from_str(self.tool_name)
        result["toolTitle"] = from_str(self.tool_title)
        if self.args is not None:
            result["args"] = self.args
        if self.assisted_approval is not None:
            result["assistedApproval"] = from_union([from_none, lambda x: to_class(PermissionAssistedApproval, x)], self.assisted_approval)
        _put_optional(result, "canOfferServerWideApproval", self.can_offer_server_wide_approval, from_bool)
        if self.permission_recommendation is not None:
            result["permissionRecommendation"] = from_union([from_none, lambda x: to_enum(PermissionRecommendation, x)], self.permission_recommendation)
        _put_optional(result, "serverDisplayName", self.server_display_name, from_str)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionPromptRequestMemory:
    "Memory operation permission prompt"
    fact: str
    kind: ClassVar[str] = "memory"
    action: PermissionRequestMemoryAction | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    citations: str | None = None
    direction: PermissionRequestMemoryDirection | None = None
    reason: str | None = None
    subject: str | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionPromptRequestMemory":
        assert isinstance(obj, dict)
        return PermissionPromptRequestMemory(
            fact=from_str(obj.get("fact")),
            action=from_union([from_none, lambda x: parse_enum(PermissionRequestMemoryAction, x)], obj.get("action")),
            assisted_approval=from_union([from_none, PermissionAssistedApproval.from_dict], obj.get("assistedApproval")),
            citations=from_union([from_none, from_str], obj.get("citations")),
            direction=from_union([from_none, lambda x: parse_enum(PermissionRequestMemoryDirection, x)], obj.get("direction")),
            reason=from_union([from_none, from_str], obj.get("reason")),
            subject=from_union([from_none, from_str], obj.get("subject")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["fact"] = from_str(self.fact)
        result["kind"] = self.kind
        if self.action is not None:
            result["action"] = from_union([from_none, lambda x: to_enum(PermissionRequestMemoryAction, x)], self.action)
        if self.assisted_approval is not None:
            result["assistedApproval"] = from_union([from_none, lambda x: to_class(PermissionAssistedApproval, x)], self.assisted_approval)
        _put_optional(result, "citations", self.citations, from_str)
        if self.direction is not None:
            result["direction"] = from_union([from_none, lambda x: to_enum(PermissionRequestMemoryDirection, x)], self.direction)
        _put_optional(result, "reason", self.reason, from_str)
        _put_optional(result, "subject", self.subject, from_str)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionPromptRequestPath:
    "Path access permission prompt"
    access_kind: PermissionPromptRequestPathAccessKind
    kind: ClassVar[str] = "path"
    paths: list[str]
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    full_command_text: str | None = field(default=None, kw_only=True)
    intention: str | None = field(default=None, kw_only=True)
    # Experimental: this field is part of an experimental API and may change or be removed.
    read_only_directories: list[str] | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionPromptRequestPath":
        assert isinstance(obj, dict)
        return PermissionPromptRequestPath(
            access_kind=parse_enum(PermissionPromptRequestPathAccessKind, obj.get("accessKind")),
            paths=from_list(from_str, obj.get("paths")),
            assisted_approval=from_union([from_none, PermissionAssistedApproval.from_dict], obj.get("assistedApproval")),
            full_command_text=from_union([from_none, from_str], obj.get("fullCommandText")),
            intention=from_union([from_none, from_str], obj.get("intention")),
            read_only_directories=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("readOnlyDirectories")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["accessKind"] = to_enum(PermissionPromptRequestPathAccessKind, self.access_kind)
        result["kind"] = self.kind
        result["paths"] = from_list(from_str, self.paths)
        if self.assisted_approval is not None:
            result["assistedApproval"] = from_union([from_none, lambda x: to_class(PermissionAssistedApproval, x)], self.assisted_approval)
        _put_optional(result, "fullCommandText", self.full_command_text, from_str)
        _put_optional(result, "intention", self.intention, from_str)
        if self.read_only_directories is not None:
            result["readOnlyDirectories"] = from_union([from_none, lambda x: from_list(from_str, x)], self.read_only_directories)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionPromptRequestRead:
    "File read permission prompt"
    intention: str
    kind: ClassVar[str] = "read"
    path: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    managed_approval_required: bool | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    resolved_path: str | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionPromptRequestRead":
        assert isinstance(obj, dict)
        return PermissionPromptRequestRead(
            intention=from_str(obj.get("intention")),
            path=from_str(obj.get("path")),
            assisted_approval=from_union([from_none, PermissionAssistedApproval.from_dict], obj.get("assistedApproval")),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            resolved_path=from_union([from_none, from_str], obj.get("resolvedPath")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["intention"] = from_str(self.intention)
        result["kind"] = self.kind
        result["path"] = from_str(self.path)
        if self.assisted_approval is not None:
            result["assistedApproval"] = from_union([from_none, lambda x: to_class(PermissionAssistedApproval, x)], self.assisted_approval)
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        _put_optional(result, "resolvedPath", self.resolved_path, from_str)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionPromptRequestUrl:
    "URL access permission prompt"
    intention: str
    kind: ClassVar[str] = "url"
    url: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    managed_approval_required: bool | None = None
    parent_domain_pattern: str | None = None
    redirected_from: str | None = None
    request_sandbox_bypass: bool | None = None
    request_sandbox_bypass_reason: str | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionPromptRequestUrl":
        assert isinstance(obj, dict)
        return PermissionPromptRequestUrl(
            intention=from_str(obj.get("intention")),
            url=from_str(obj.get("url")),
            assisted_approval=from_union([from_none, PermissionAssistedApproval.from_dict], obj.get("assistedApproval")),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            parent_domain_pattern=from_union([from_none, from_str], obj.get("parentDomainPattern")),
            redirected_from=from_union([from_none, from_str], obj.get("redirectedFrom")),
            request_sandbox_bypass=from_union([from_none, from_bool], obj.get("requestSandboxBypass")),
            request_sandbox_bypass_reason=from_union([from_none, from_str], obj.get("requestSandboxBypassReason")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["intention"] = from_str(self.intention)
        result["kind"] = self.kind
        result["url"] = from_str(self.url)
        if self.assisted_approval is not None:
            result["assistedApproval"] = from_union([from_none, lambda x: to_class(PermissionAssistedApproval, x)], self.assisted_approval)
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        _put_optional(result, "parentDomainPattern", self.parent_domain_pattern, from_str)
        _put_optional(result, "redirectedFrom", self.redirected_from, from_str)
        _put_optional(result, "requestSandboxBypass", self.request_sandbox_bypass, from_bool)
        _put_optional(result, "requestSandboxBypassReason", self.request_sandbox_bypass_reason, from_str)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionPromptRequestWorkflow:
    "Workflow run or authoring permission prompt"
    approval_key: str
    can_persist_approval: bool
    description: str
    kind: ClassVar[str] = "workflow"
    name: str
    operation: WorkflowPermissionOperation
    phases: list[WorkflowPermissionPhase]
    args: Any = field(default=None, kw_only=True)
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    declared_max_ai_credits: float | None = None
    declared_max_concurrent_subagents: int | None = None
    declared_max_total_subagents: int | None = None
    declared_timeout_seconds: float | None = None
    managed_approval_required: bool | None = None
    max_ai_credits: float | None = None
    max_concurrent_subagents: int | None = None
    max_total_subagents: int | None = None
    timeout_seconds: float | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionPromptRequestWorkflow":
        assert isinstance(obj, dict)
        return PermissionPromptRequestWorkflow(
            approval_key=from_str(obj.get("approvalKey")),
            can_persist_approval=from_bool(obj.get("canPersistApproval")),
            description=from_str(obj.get("description")),
            name=from_str(obj.get("name")),
            operation=parse_enum(WorkflowPermissionOperation, obj.get("operation")),
            phases=from_list(WorkflowPermissionPhase.from_dict, obj.get("phases")),
            args=obj.get("args"),
            assisted_approval=from_union([from_none, PermissionAssistedApproval.from_dict], obj.get("assistedApproval")),
            declared_max_ai_credits=from_union([from_none, from_float], obj.get("declaredMaxAiCredits")),
            declared_max_concurrent_subagents=from_union([from_none, from_int], obj.get("declaredMaxConcurrentSubagents")),
            declared_max_total_subagents=from_union([from_none, from_int], obj.get("declaredMaxTotalSubagents")),
            declared_timeout_seconds=from_union([from_none, from_float], obj.get("declaredTimeoutSeconds")),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            max_ai_credits=from_union([from_none, from_float], obj.get("maxAiCredits")),
            max_concurrent_subagents=from_union([from_none, from_int], obj.get("maxConcurrentSubagents")),
            max_total_subagents=from_union([from_none, from_int], obj.get("maxTotalSubagents")),
            timeout_seconds=from_union([from_none, from_float], obj.get("timeoutSeconds")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["approvalKey"] = from_str(self.approval_key)
        result["canPersistApproval"] = from_bool(self.can_persist_approval)
        result["description"] = from_str(self.description)
        result["kind"] = self.kind
        result["name"] = from_str(self.name)
        result["operation"] = to_enum(WorkflowPermissionOperation, self.operation)
        result["phases"] = from_list(lambda x: to_class(WorkflowPermissionPhase, x), self.phases)
        if self.args is not None:
            result["args"] = self.args
        if self.assisted_approval is not None:
            result["assistedApproval"] = from_union([from_none, lambda x: to_class(PermissionAssistedApproval, x)], self.assisted_approval)
        _put_optional(result, "declaredMaxAiCredits", self.declared_max_ai_credits, to_float)
        _put_optional(result, "declaredMaxConcurrentSubagents", self.declared_max_concurrent_subagents, to_int)
        _put_optional(result, "declaredMaxTotalSubagents", self.declared_max_total_subagents, to_int)
        _put_optional(result, "declaredTimeoutSeconds", self.declared_timeout_seconds, to_float)
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        _put_optional(result, "maxAiCredits", self.max_ai_credits, to_float)
        _put_optional(result, "maxConcurrentSubagents", self.max_concurrent_subagents, to_int)
        _put_optional(result, "maxTotalSubagents", self.max_total_subagents, to_int)
        _put_optional(result, "timeoutSeconds", self.timeout_seconds, to_float)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionPromptRequestWrite:
    "File write permission prompt"
    can_offer_session_approval: bool
    diff: str
    file_name: str
    intention: str
    kind: ClassVar[str] = "write"
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    file_edits: list[PermissionWriteFileEdit] | None = None
    managed_approval_required: bool | None = None
    new_file_contents: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    resolved_path: str | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionPromptRequestWrite":
        assert isinstance(obj, dict)
        return PermissionPromptRequestWrite(
            can_offer_session_approval=from_bool(obj.get("canOfferSessionApproval")),
            diff=from_str(obj.get("diff")),
            file_name=from_str(obj.get("fileName")),
            intention=from_str(obj.get("intention")),
            assisted_approval=from_union([from_none, PermissionAssistedApproval.from_dict], obj.get("assistedApproval")),
            file_edits=from_union([from_none, lambda x: from_list(PermissionWriteFileEdit.from_dict, x)], obj.get("fileEdits")),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            new_file_contents=from_union([from_none, from_str], obj.get("newFileContents")),
            resolved_path=from_union([from_none, from_str], obj.get("resolvedPath")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["canOfferSessionApproval"] = from_bool(self.can_offer_session_approval)
        result["diff"] = from_str(self.diff)
        result["fileName"] = from_str(self.file_name)
        result["intention"] = from_str(self.intention)
        result["kind"] = self.kind
        if self.assisted_approval is not None:
            result["assistedApproval"] = from_union([from_none, lambda x: to_class(PermissionAssistedApproval, x)], self.assisted_approval)
        if self.file_edits is not None:
            result["fileEdits"] = from_union([from_none, lambda x: from_list(lambda x: to_class(PermissionWriteFileEdit, x), x)], self.file_edits)
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        _put_optional(result, "newFileContents", self.new_file_contents, from_str)
        _put_optional(result, "resolvedPath", self.resolved_path, from_str)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionRecoveryAttempt:
    attempt_id: str
    disposition: PermissionRecoveryAttemptDisposition
    ordinal: int
    permission_kind: str
    reason: PermissionRecoveryAttemptReason
    relation: PermissionRecoveryAttemptRelation
    request_fingerprint: str
    review_incomplete: bool | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRecoveryAttempt":
        assert isinstance(obj, dict)
        return PermissionRecoveryAttempt(
            attempt_id=from_str(obj.get("attemptId")),
            disposition=parse_enum(PermissionRecoveryAttemptDisposition, obj.get("disposition")),
            ordinal=from_int(obj.get("ordinal")),
            permission_kind=from_str(obj.get("permissionKind")),
            reason=parse_enum(PermissionRecoveryAttemptReason, obj.get("reason")),
            relation=parse_enum(PermissionRecoveryAttemptRelation, obj.get("relation")),
            request_fingerprint=from_str(obj.get("requestFingerprint")),
            review_incomplete=from_union([from_none, from_bool], obj.get("reviewIncomplete")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["attemptId"] = from_str(self.attempt_id)
        result["disposition"] = to_enum(PermissionRecoveryAttemptDisposition, self.disposition)
        result["ordinal"] = to_int(self.ordinal)
        result["permissionKind"] = from_str(self.permission_kind)
        result["reason"] = to_enum(PermissionRecoveryAttemptReason, self.reason)
        result["relation"] = to_enum(PermissionRecoveryAttemptRelation, self.relation)
        result["requestFingerprint"] = from_str(self.request_fingerprint)
        _put_optional(result, "reviewIncomplete", self.review_incomplete, from_bool)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionRecoveryData:
    "Authoritative snapshot of an Autopilot permission-recovery episode"
    attempts: list[PermissionRecoveryAttempt]
    episode_id: str
    max_attempts: int
    on_blocked: PermissionRecoveryOnBlocked
    reason: PermissionRecoveryReason
    status: PermissionRecoveryStatus
    owner_agent_id: str | None = None
    owner_session_id: str | None = None
    run_state: PermissionRecoveryRunState | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRecoveryData":
        assert isinstance(obj, dict)
        return PermissionRecoveryData(
            attempts=from_list(PermissionRecoveryAttempt.from_dict, obj.get("attempts")),
            episode_id=from_str(obj.get("episodeId")),
            max_attempts=from_int(obj.get("maxAttempts")),
            on_blocked=parse_enum(PermissionRecoveryOnBlocked, obj.get("onBlocked")),
            reason=parse_enum(PermissionRecoveryReason, obj.get("reason")),
            status=parse_enum(PermissionRecoveryStatus, obj.get("status")),
            owner_agent_id=from_union([from_none, from_str], obj.get("ownerAgentId")),
            owner_session_id=from_union([from_none, from_str], obj.get("ownerSessionId")),
            run_state=from_union([from_none, PermissionRecoveryRunState.from_dict], obj.get("runState")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["attempts"] = from_list(lambda x: to_class(PermissionRecoveryAttempt, x), self.attempts)
        result["episodeId"] = from_str(self.episode_id)
        result["maxAttempts"] = to_int(self.max_attempts)
        result["onBlocked"] = to_enum(PermissionRecoveryOnBlocked, self.on_blocked)
        result["reason"] = to_enum(PermissionRecoveryReason, self.reason)
        result["status"] = to_enum(PermissionRecoveryStatus, self.status)
        _put_optional(result, "ownerAgentId", self.owner_agent_id, from_str)
        _put_optional(result, "ownerSessionId", self.owner_session_id, from_str)
        if self.run_state is not None:
            result["runState"] = from_union([from_none, lambda x: to_class(PermissionRecoveryRunState, x)], self.run_state)
        return result


@dataclass
class PermissionRequestCustomTool:
    "Custom tool invocation permission request"
    kind: ClassVar[str] = "custom-tool"
    tool_description: str
    tool_name: str
    args: Any = None
    managed_approval_required: bool | None = None
    skip_permission: bool | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRequestCustomTool":
        assert isinstance(obj, dict)
        return PermissionRequestCustomTool(
            tool_description=from_str(obj.get("toolDescription")),
            tool_name=from_str(obj.get("toolName")),
            args=obj.get("args"),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            skip_permission=from_union([from_none, from_bool], obj.get("skipPermission")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        result["toolDescription"] = from_str(self.tool_description)
        result["toolName"] = from_str(self.tool_name)
        if self.args is not None:
            result["args"] = self.args
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        _put_optional(result, "skipPermission", self.skip_permission, from_bool)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionRequestExtensionEnvAccess:
    "Extension sensitive environment variable access request"
    environment_variables: list[str]
    extension_name: str
    kind: ClassVar[str] = "extension-env-access"
    managed_approval_required: bool | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRequestExtensionEnvAccess":
        assert isinstance(obj, dict)
        return PermissionRequestExtensionEnvAccess(
            environment_variables=from_list(from_str, obj.get("environmentVariables")),
            extension_name=from_str(obj.get("extensionName")),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["environmentVariables"] = from_list(from_str, self.environment_variables)
        result["extensionName"] = from_str(self.extension_name)
        result["kind"] = self.kind
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionRequestExtensionLaunch:
    "Request approval before starting an extension process."
    extension_name: str
    kind: ClassVar[str] = "extension-launch"
    capabilities: list[str] | None = None
    managed_approval_required: bool | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRequestExtensionLaunch":
        assert isinstance(obj, dict)
        return PermissionRequestExtensionLaunch(
            extension_name=from_str(obj.get("extensionName")),
            capabilities=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("capabilities")),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["extensionName"] = from_str(self.extension_name)
        result["kind"] = self.kind
        if self.capabilities is not None:
            result["capabilities"] = from_union([from_none, lambda x: from_list(from_str, x)], self.capabilities)
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionRequestExtensionManagement:
    "Extension management permission request"
    kind: ClassVar[str] = "extension-management"
    operation: str
    extension_name: str | None = None
    managed_approval_required: bool | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRequestExtensionManagement":
        assert isinstance(obj, dict)
        return PermissionRequestExtensionManagement(
            operation=from_str(obj.get("operation")),
            extension_name=from_union([from_none, from_str], obj.get("extensionName")),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        result["operation"] = from_str(self.operation)
        _put_optional(result, "extensionName", self.extension_name, from_str)
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionRequestHook:
    "Hook confirmation permission request"
    kind: ClassVar[str] = "hook"
    tool_name: str
    hook_message: str | None = None
    managed_approval_required: bool | None = None
    tool_args: Any = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRequestHook":
        assert isinstance(obj, dict)
        return PermissionRequestHook(
            tool_name=from_str(obj.get("toolName")),
            hook_message=from_union([from_none, from_str], obj.get("hookMessage")),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            tool_args=obj.get("toolArgs"),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        result["toolName"] = from_str(self.tool_name)
        _put_optional(result, "hookMessage", self.hook_message, from_str)
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        if self.tool_args is not None:
            result["toolArgs"] = self.tool_args
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionRequestMcp:
    "MCP tool invocation permission request"
    kind: ClassVar[str] = "mcp"
    read_only: bool
    server_name: str
    tool_name: str
    tool_title: str
    args: Any = None
    managed_approval_required: bool | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    permission_recommendation: PermissionRecommendation | None = None
    server_display_name: str | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRequestMcp":
        assert isinstance(obj, dict)
        return PermissionRequestMcp(
            read_only=from_bool(obj.get("readOnly")),
            server_name=from_str(obj.get("serverName")),
            tool_name=from_str(obj.get("toolName")),
            tool_title=from_str(obj.get("toolTitle")),
            args=obj.get("args"),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            permission_recommendation=from_union([from_none, lambda x: parse_enum(PermissionRecommendation, x)], obj.get("permissionRecommendation")),
            server_display_name=from_union([from_none, from_str], obj.get("serverDisplayName")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        result["readOnly"] = from_bool(self.read_only)
        result["serverName"] = from_str(self.server_name)
        result["toolName"] = from_str(self.tool_name)
        result["toolTitle"] = from_str(self.tool_title)
        if self.args is not None:
            result["args"] = self.args
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        if self.permission_recommendation is not None:
            result["permissionRecommendation"] = from_union([from_none, lambda x: to_enum(PermissionRecommendation, x)], self.permission_recommendation)
        _put_optional(result, "serverDisplayName", self.server_display_name, from_str)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionRequestMemory:
    "Memory operation permission request"
    fact: str
    kind: ClassVar[str] = "memory"
    action: PermissionRequestMemoryAction | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    citations: str | None = None
    direction: PermissionRequestMemoryDirection | None = None
    managed_approval_required: bool | None = None
    reason: str | None = None
    repo_nwo: str | None = None
    scope: PermissionRequestMemoryScope | None = None
    subject: str | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRequestMemory":
        assert isinstance(obj, dict)
        return PermissionRequestMemory(
            fact=from_str(obj.get("fact")),
            action=from_union([from_none, lambda x: parse_enum(PermissionRequestMemoryAction, x)], obj.get("action")),
            assisted_approval=from_union([from_none, PermissionAssistedApproval.from_dict], obj.get("assistedApproval")),
            citations=from_union([from_none, from_str], obj.get("citations")),
            direction=from_union([from_none, lambda x: parse_enum(PermissionRequestMemoryDirection, x)], obj.get("direction")),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            reason=from_union([from_none, from_str], obj.get("reason")),
            repo_nwo=from_union([from_none, from_str], obj.get("repoNwo")),
            scope=from_union([from_none, lambda x: parse_enum(PermissionRequestMemoryScope, x)], obj.get("scope")),
            subject=from_union([from_none, from_str], obj.get("subject")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["fact"] = from_str(self.fact)
        result["kind"] = self.kind
        if self.action is not None:
            result["action"] = from_union([from_none, lambda x: to_enum(PermissionRequestMemoryAction, x)], self.action)
        if self.assisted_approval is not None:
            result["assistedApproval"] = from_union([from_none, lambda x: to_class(PermissionAssistedApproval, x)], self.assisted_approval)
        _put_optional(result, "citations", self.citations, from_str)
        if self.direction is not None:
            result["direction"] = from_union([from_none, lambda x: to_enum(PermissionRequestMemoryDirection, x)], self.direction)
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        _put_optional(result, "reason", self.reason, from_str)
        _put_optional(result, "repoNwo", self.repo_nwo, from_str)
        if self.scope is not None:
            result["scope"] = from_union([from_none, lambda x: to_enum(PermissionRequestMemoryScope, x)], self.scope)
        _put_optional(result, "subject", self.subject, from_str)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionRequestRead:
    "File or directory read permission request"
    intention: str
    kind: ClassVar[str] = "read"
    path: str
    managed_approval_required: bool | None = None
    request_sandbox_bypass: bool | None = None
    request_sandbox_bypass_reason: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    resolved_path: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    sandbox_path_grant: PermissionSandboxPathGrant | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRequestRead":
        assert isinstance(obj, dict)
        return PermissionRequestRead(
            intention=from_str(obj.get("intention")),
            path=from_str(obj.get("path")),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            request_sandbox_bypass=from_union([from_none, from_bool], obj.get("requestSandboxBypass")),
            request_sandbox_bypass_reason=from_union([from_none, from_str], obj.get("requestSandboxBypassReason")),
            resolved_path=from_union([from_none, from_str], obj.get("resolvedPath")),
            sandbox_path_grant=from_union([from_none, PermissionSandboxPathGrant.from_dict], obj.get("sandboxPathGrant")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["intention"] = from_str(self.intention)
        result["kind"] = self.kind
        result["path"] = from_str(self.path)
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        _put_optional(result, "requestSandboxBypass", self.request_sandbox_bypass, from_bool)
        _put_optional(result, "requestSandboxBypassReason", self.request_sandbox_bypass_reason, from_str)
        _put_optional(result, "resolvedPath", self.resolved_path, from_str)
        if self.sandbox_path_grant is not None:
            result["sandboxPathGrant"] = from_union([from_none, lambda x: to_class(PermissionSandboxPathGrant, x)], self.sandbox_path_grant)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionRequestShell:
    "Shell command permission request"
    can_offer_session_approval: bool
    commands: list[PermissionRequestShellCommand]
    full_command_text: str
    has_write_file_redirection: bool
    intention: str
    kind: ClassVar[str] = "shell"
    possible_paths: list[str]
    possible_urls: list[PermissionRequestShellPossibleUrl]
    command_segments: list[PermissionRequestShellCommandSegment] | None = None
    managed_approval_required: bool | None = None
    read_only: bool | None = field(default=None, kw_only=True)
    request_sandbox_bypass: bool | None = None
    request_sandbox_bypass_reason: str | None = None
    request_sandbox_permissive: bool | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    resolved_paths: dict[str, str] | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    resolved_working_directory: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    sandbox_path_grant: PermissionSandboxPathGrant | None = None
    tool_call_id: str | None = None
    warning: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRequestShell":
        assert isinstance(obj, dict)
        return PermissionRequestShell(
            can_offer_session_approval=from_bool(obj.get("canOfferSessionApproval")),
            commands=from_list(PermissionRequestShellCommand.from_dict, obj.get("commands")),
            full_command_text=from_str(obj.get("fullCommandText")),
            has_write_file_redirection=from_bool(obj.get("hasWriteFileRedirection")),
            intention=from_str(obj.get("intention")),
            possible_paths=from_list(from_str, obj.get("possiblePaths")),
            possible_urls=from_list(PermissionRequestShellPossibleUrl.from_dict, obj.get("possibleUrls")),
            command_segments=from_union([from_none, lambda x: from_list(PermissionRequestShellCommandSegment.from_dict, x)], obj.get("commandSegments")),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            read_only=from_union([from_none, from_bool], obj.get("readOnly")),
            request_sandbox_bypass=from_union([from_none, from_bool], obj.get("requestSandboxBypass")),
            request_sandbox_bypass_reason=from_union([from_none, from_str], obj.get("requestSandboxBypassReason")),
            request_sandbox_permissive=from_union([from_none, from_bool], obj.get("requestSandboxPermissive")),
            resolved_paths=from_union([from_none, lambda x: from_dict(from_str, x)], obj.get("resolvedPaths")),
            resolved_working_directory=from_union([from_none, from_str], obj.get("resolvedWorkingDirectory")),
            sandbox_path_grant=from_union([from_none, PermissionSandboxPathGrant.from_dict], obj.get("sandboxPathGrant")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
            warning=from_union([from_none, from_str], obj.get("warning")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["canOfferSessionApproval"] = from_bool(self.can_offer_session_approval)
        result["commands"] = from_list(lambda x: to_class(PermissionRequestShellCommand, x), self.commands)
        result["fullCommandText"] = from_str(self.full_command_text)
        result["hasWriteFileRedirection"] = from_bool(self.has_write_file_redirection)
        result["intention"] = from_str(self.intention)
        result["kind"] = self.kind
        result["possiblePaths"] = from_list(from_str, self.possible_paths)
        result["possibleUrls"] = from_list(lambda x: to_class(PermissionRequestShellPossibleUrl, x), self.possible_urls)
        if self.command_segments is not None:
            result["commandSegments"] = from_union([from_none, lambda x: from_list(lambda x: to_class(PermissionRequestShellCommandSegment, x), x)], self.command_segments)
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        _put_optional(result, "readOnly", self.read_only, from_bool)
        _put_optional(result, "requestSandboxBypass", self.request_sandbox_bypass, from_bool)
        _put_optional(result, "requestSandboxBypassReason", self.request_sandbox_bypass_reason, from_str)
        _put_optional(result, "requestSandboxPermissive", self.request_sandbox_permissive, from_bool)
        if self.resolved_paths is not None:
            result["resolvedPaths"] = from_union([from_none, lambda x: from_dict(from_str, x)], self.resolved_paths)
        _put_optional(result, "resolvedWorkingDirectory", self.resolved_working_directory, from_str)
        if self.sandbox_path_grant is not None:
            result["sandboxPathGrant"] = from_union([from_none, lambda x: to_class(PermissionSandboxPathGrant, x)], self.sandbox_path_grant)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        _put_optional(result, "warning", self.warning, from_str)
        return result


@dataclass
class PermissionRequestShellCommand:
    "A parsed command identifier in a shell permission request, including whether it is read-only."
    identifier: str
    read_only: bool

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRequestShellCommand":
        assert isinstance(obj, dict)
        return PermissionRequestShellCommand(
            identifier=from_str(obj.get("identifier")),
            read_only=from_bool(obj.get("readOnly")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["identifier"] = from_str(self.identifier)
        result["readOnly"] = from_bool(self.read_only)
        return result


@dataclass
class PermissionRequestShellCommandSegment:
    "A parsed shell command segment used for argument-aware managed policy matching."
    full_command_text: str
    identifier: str

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRequestShellCommandSegment":
        assert isinstance(obj, dict)
        return PermissionRequestShellCommandSegment(
            full_command_text=from_str(obj.get("fullCommandText")),
            identifier=from_str(obj.get("identifier")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["fullCommandText"] = from_str(self.full_command_text)
        result["identifier"] = from_str(self.identifier)
        return result


@dataclass
class PermissionRequestShellPossibleUrl:
    "A URL that may be accessed by a command in a shell permission request."
    url: str

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRequestShellPossibleUrl":
        assert isinstance(obj, dict)
        return PermissionRequestShellPossibleUrl(
            url=from_str(obj.get("url")),
        )

    def to_dict(self) -> dict:
        return {"url": from_str(self.url)}


@dataclass
class PermissionRequestUrl:
    "URL access permission request"
    intention: str
    kind: ClassVar[str] = "url"
    url: str
    managed_approval_required: bool | None = None
    redirected_from: str | None = None
    request_sandbox_bypass: bool | None = None
    request_sandbox_bypass_reason: str | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRequestUrl":
        assert isinstance(obj, dict)
        return PermissionRequestUrl(
            intention=from_str(obj.get("intention")),
            url=from_str(obj.get("url")),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            redirected_from=from_union([from_none, from_str], obj.get("redirectedFrom")),
            request_sandbox_bypass=from_union([from_none, from_bool], obj.get("requestSandboxBypass")),
            request_sandbox_bypass_reason=from_union([from_none, from_str], obj.get("requestSandboxBypassReason")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["intention"] = from_str(self.intention)
        result["kind"] = self.kind
        result["url"] = from_str(self.url)
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        _put_optional(result, "redirectedFrom", self.redirected_from, from_str)
        _put_optional(result, "requestSandboxBypass", self.request_sandbox_bypass, from_bool)
        _put_optional(result, "requestSandboxBypassReason", self.request_sandbox_bypass_reason, from_str)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionRequestWorkflow:
    "Workflow run or authoring permission request"
    approval_key: str
    can_persist_approval: bool
    description: str
    kind: ClassVar[str] = "workflow"
    name: str
    operation: WorkflowPermissionOperation
    phases: list[WorkflowPermissionPhase]
    args: Any = field(default=None, kw_only=True)
    declared_max_ai_credits: float | None = None
    declared_max_concurrent_subagents: int | None = None
    declared_max_total_subagents: int | None = None
    declared_timeout_seconds: float | None = None
    managed_approval_required: bool | None = None
    max_ai_credits: float | None = None
    max_concurrent_subagents: int | None = None
    max_total_subagents: int | None = None
    timeout_seconds: float | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRequestWorkflow":
        assert isinstance(obj, dict)
        return PermissionRequestWorkflow(
            approval_key=from_str(obj.get("approvalKey")),
            can_persist_approval=from_bool(obj.get("canPersistApproval")),
            description=from_str(obj.get("description")),
            name=from_str(obj.get("name")),
            operation=parse_enum(WorkflowPermissionOperation, obj.get("operation")),
            phases=from_list(WorkflowPermissionPhase.from_dict, obj.get("phases")),
            args=obj.get("args"),
            declared_max_ai_credits=from_union([from_none, from_float], obj.get("declaredMaxAiCredits")),
            declared_max_concurrent_subagents=from_union([from_none, from_int], obj.get("declaredMaxConcurrentSubagents")),
            declared_max_total_subagents=from_union([from_none, from_int], obj.get("declaredMaxTotalSubagents")),
            declared_timeout_seconds=from_union([from_none, from_float], obj.get("declaredTimeoutSeconds")),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            max_ai_credits=from_union([from_none, from_float], obj.get("maxAiCredits")),
            max_concurrent_subagents=from_union([from_none, from_int], obj.get("maxConcurrentSubagents")),
            max_total_subagents=from_union([from_none, from_int], obj.get("maxTotalSubagents")),
            timeout_seconds=from_union([from_none, from_float], obj.get("timeoutSeconds")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["approvalKey"] = from_str(self.approval_key)
        result["canPersistApproval"] = from_bool(self.can_persist_approval)
        result["description"] = from_str(self.description)
        result["kind"] = self.kind
        result["name"] = from_str(self.name)
        result["operation"] = to_enum(WorkflowPermissionOperation, self.operation)
        result["phases"] = from_list(lambda x: to_class(WorkflowPermissionPhase, x), self.phases)
        if self.args is not None:
            result["args"] = self.args
        _put_optional(result, "declaredMaxAiCredits", self.declared_max_ai_credits, to_float)
        _put_optional(result, "declaredMaxConcurrentSubagents", self.declared_max_concurrent_subagents, to_int)
        _put_optional(result, "declaredMaxTotalSubagents", self.declared_max_total_subagents, to_int)
        _put_optional(result, "declaredTimeoutSeconds", self.declared_timeout_seconds, to_float)
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        _put_optional(result, "maxAiCredits", self.max_ai_credits, to_float)
        _put_optional(result, "maxConcurrentSubagents", self.max_concurrent_subagents, to_int)
        _put_optional(result, "maxTotalSubagents", self.max_total_subagents, to_int)
        _put_optional(result, "timeoutSeconds", self.timeout_seconds, to_float)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionRequestWrite:
    "File write permission request"
    can_offer_session_approval: bool
    diff: str
    file_name: str
    intention: str
    kind: ClassVar[str] = "write"
    file_edits: list[PermissionWriteFileEdit] | None = None
    managed_approval_required: bool | None = None
    new_file_contents: str | None = None
    request_sandbox_bypass: bool | None = None
    request_sandbox_bypass_reason: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    resolved_path: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    sandbox_path_grant: PermissionSandboxPathGrant | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRequestWrite":
        assert isinstance(obj, dict)
        return PermissionRequestWrite(
            can_offer_session_approval=from_bool(obj.get("canOfferSessionApproval")),
            diff=from_str(obj.get("diff")),
            file_name=from_str(obj.get("fileName")),
            intention=from_str(obj.get("intention")),
            file_edits=from_union([from_none, lambda x: from_list(PermissionWriteFileEdit.from_dict, x)], obj.get("fileEdits")),
            managed_approval_required=from_union([from_none, from_bool], obj.get("managedApprovalRequired")),
            new_file_contents=from_union([from_none, from_str], obj.get("newFileContents")),
            request_sandbox_bypass=from_union([from_none, from_bool], obj.get("requestSandboxBypass")),
            request_sandbox_bypass_reason=from_union([from_none, from_str], obj.get("requestSandboxBypassReason")),
            resolved_path=from_union([from_none, from_str], obj.get("resolvedPath")),
            sandbox_path_grant=from_union([from_none, PermissionSandboxPathGrant.from_dict], obj.get("sandboxPathGrant")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["canOfferSessionApproval"] = from_bool(self.can_offer_session_approval)
        result["diff"] = from_str(self.diff)
        result["fileName"] = from_str(self.file_name)
        result["intention"] = from_str(self.intention)
        result["kind"] = self.kind
        if self.file_edits is not None:
            result["fileEdits"] = from_union([from_none, lambda x: from_list(lambda x: to_class(PermissionWriteFileEdit, x), x)], self.file_edits)
        _put_optional(result, "managedApprovalRequired", self.managed_approval_required, from_bool)
        _put_optional(result, "newFileContents", self.new_file_contents, from_str)
        _put_optional(result, "requestSandboxBypass", self.request_sandbox_bypass, from_bool)
        _put_optional(result, "requestSandboxBypassReason", self.request_sandbox_bypass_reason, from_str)
        _put_optional(result, "resolvedPath", self.resolved_path, from_str)
        if self.sandbox_path_grant is not None:
            result["sandboxPathGrant"] = from_union([from_none, lambda x: to_class(PermissionSandboxPathGrant, x)], self.sandbox_path_grant)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class PermissionRequestedData:
    "Permission request notification requiring client approval with request details"
    permission_request: PermissionRequest
    request_id: str
    agent_mode: SessionMode | None = None
    approval_policy: PermissionApprovalPolicy | None = field(default=None, kw_only=True)
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval_assessment: AssistedApprovalAssessment | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    command_summary: str | None = field(default=None, kw_only=True)
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None
    owner_agent_id: str | None = None
    owner_session_id: str | None = None
    permission_mode: PermissionMode | None = None
    program_tool_call_id: str | None = field(default=None, kw_only=True)
    prompt_request: PermissionPromptRequest | None = None
    recovery_episode_id: str | None = None
    resolved_by_hook: bool | None = None
    risk_assessment: Any = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRequestedData":
        assert isinstance(obj, dict)
        return PermissionRequestedData(
            permission_request=_load_PermissionRequest(obj.get("permissionRequest")),
            request_id=from_str(obj.get("requestId")),
            agent_mode=from_union([from_none, lambda x: parse_enum(SessionMode, x)], obj.get("agentMode")),
            approval_policy=from_union([from_none, PermissionApprovalPolicy.from_dict], obj.get("approvalPolicy")),
            assisted_approval_assessment=from_union([from_none, _load_AssistedApprovalAssessment], obj.get("assistedApprovalAssessment")),
            command_summary=from_union([from_none, from_str], obj.get("commandSummary")),
            fusion=from_union([from_none, FusionAttribution.from_dict], obj.get("fusion")),
            owner_agent_id=from_union([from_none, from_str], obj.get("ownerAgentId")),
            owner_session_id=from_union([from_none, from_str], obj.get("ownerSessionId")),
            permission_mode=from_union([from_none, lambda x: parse_enum(PermissionMode, x)], obj.get("permissionMode")),
            program_tool_call_id=from_union([from_none, from_str], obj.get("programToolCallId")),
            prompt_request=from_union([from_none, _load_PermissionPromptRequest], obj.get("promptRequest")),
            recovery_episode_id=from_union([from_none, from_str], obj.get("recoveryEpisodeId")),
            resolved_by_hook=from_union([from_none, from_bool], obj.get("resolvedByHook")),
            risk_assessment=obj.get("riskAssessment"),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["permissionRequest"] = self.permission_request.to_dict()
        result["requestId"] = from_str(self.request_id)
        if self.agent_mode is not None:
            result["agentMode"] = from_union([from_none, lambda x: to_enum(SessionMode, x)], self.agent_mode)
        if self.approval_policy is not None:
            result["approvalPolicy"] = from_union([from_none, lambda x: to_class(PermissionApprovalPolicy, x)], self.approval_policy)
        if self.assisted_approval_assessment is not None:
            result["assistedApprovalAssessment"] = from_union([from_none, lambda x: x.to_dict()], self.assisted_approval_assessment)
        _put_optional(result, "commandSummary", self.command_summary, from_str)
        if self.fusion is not None:
            result["fusion"] = from_union([from_none, lambda x: to_class(FusionAttribution, x)], self.fusion)
        _put_optional(result, "ownerAgentId", self.owner_agent_id, from_str)
        _put_optional(result, "ownerSessionId", self.owner_session_id, from_str)
        if self.permission_mode is not None:
            result["permissionMode"] = from_union([from_none, lambda x: to_enum(PermissionMode, x)], self.permission_mode)
        _put_optional(result, "programToolCallId", self.program_tool_call_id, from_str)
        if self.prompt_request is not None:
            result["promptRequest"] = from_union([from_none, lambda x: x.to_dict()], self.prompt_request)
        _put_optional(result, "recoveryEpisodeId", self.recovery_episode_id, from_str)
        _put_optional(result, "resolvedByHook", self.resolved_by_hook, from_bool)
        if self.risk_assessment is not None:
            result["riskAssessment"] = self.risk_assessment
        return result


@dataclass
class PermissionRule:
    "A permission approval or denial rule matched against a tool request, identified by a rule kind with an optional argument value."
    argument: str | None
    kind: str

    @staticmethod
    def from_dict(obj: Any) -> "PermissionRule":
        assert isinstance(obj, dict)
        return PermissionRule(
            argument=from_union([from_none, from_str], obj.get("argument")),
            kind=from_str(obj.get("kind")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["argument"] = from_union([from_none, from_str], self.argument)
        result["kind"] = from_str(self.kind)
        return result


@dataclass
class PermissionWriteFileContent:
    "A named, complete UTF-8 text snapshot for a pending file operation."
    content: str
    path: str

    @staticmethod
    def from_dict(obj: Any) -> "PermissionWriteFileContent":
        assert isinstance(obj, dict)
        return PermissionWriteFileContent(
            content=from_str(obj.get("content")),
            path=from_str(obj.get("path")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["content"] = from_str(self.content)
        result["path"] = from_str(self.path)
        return result


@dataclass
class PermissionWriteFileEdit:
    "Complete text snapshots for one proposed file change. At least one side is present. Different before and after paths describe a move."
    after: PermissionWriteFileContent | None = None
    before: PermissionWriteFileContent | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PermissionWriteFileEdit":
        assert isinstance(obj, dict)
        return PermissionWriteFileEdit(
            after=from_union([from_none, PermissionWriteFileContent.from_dict], obj.get("after")),
            before=from_union([from_none, PermissionWriteFileContent.from_dict], obj.get("before")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        if self.after is not None:
            result["after"] = from_union([from_none, lambda x: to_class(PermissionWriteFileContent, x)], self.after)
        if self.before is not None:
            result["before"] = from_union([from_none, lambda x: to_class(PermissionWriteFileContent, x)], self.before)
        return result


@dataclass
class PersistedBinaryImage:
    "Binary result returned by a tool for the model"
    data: str
    mime_type: str
    type: PersistedBinaryImageType
    description: str | None = None
    metadata: dict[str, Any] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PersistedBinaryImage":
        assert isinstance(obj, dict)
        return PersistedBinaryImage(
            data=from_str(obj.get("data")),
            mime_type=from_str(obj.get("mimeType")),
            type=parse_enum(PersistedBinaryImageType, obj.get("type")),
            description=from_union([from_none, from_str], obj.get("description")),
            metadata=from_union([from_none, lambda x: from_dict(lambda x: x, x)], obj.get("metadata")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["data"] = from_str(self.data)
        result["mimeType"] = from_str(self.mime_type)
        result["type"] = to_enum(PersistedBinaryImageType, self.type)
        _put_optional(result, "description", self.description, from_str)
        if self.metadata is not None:
            result["metadata"] = from_union([from_none, lambda x: from_dict(lambda x: x, x)], self.metadata)
        return result


@dataclass
class PolicyHelperCapabilities:
    "Policy Helper failure and recovery features implemented by this runtime. Capability presence, not absence of an optional failure, determines whether a client may rely on these contracts."
    recheck: bool
    structured_failure: bool
    diagnostics: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PolicyHelperCapabilities":
        assert isinstance(obj, dict)
        return PolicyHelperCapabilities(
            recheck=from_bool(obj.get("recheck")),
            structured_failure=from_bool(obj.get("structuredFailure")),
            diagnostics=from_union([from_none, from_bool], obj.get("diagnostics")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["recheck"] = from_bool(self.recheck)
        result["structuredFailure"] = from_bool(self.structured_failure)
        _put_optional(result, "diagnostics", self.diagnostics, from_bool)
        return result


@dataclass
class PolicyHelperDiagnostic:
    "One user-facing notice a Policy Helper reported with a successful result. Diagnostics never change which managed settings apply. Helper-authored text and links are bounded but untrusted; render text as plain text and keep it and links out of host logs, mirrors, and telemetry. Never execute it or add it to model context."
    code: str
    message: str
    help_link: PolicyHelperHelpLink | None = None
    remediation: str | None = None
    severity: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PolicyHelperDiagnostic":
        assert isinstance(obj, dict)
        return PolicyHelperDiagnostic(
            code=from_str(obj.get("code")),
            message=from_str(obj.get("message")),
            help_link=from_union([from_none, PolicyHelperHelpLink.from_dict], obj.get("helpLink")),
            remediation=from_union([from_none, from_str], obj.get("remediation")),
            severity=from_union([from_none, from_str], obj.get("severity")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["code"] = from_str(self.code)
        result["message"] = from_str(self.message)
        if self.help_link is not None:
            result["helpLink"] = from_union([from_none, lambda x: to_class(PolicyHelperHelpLink, x)], self.help_link)
        _put_optional(result, "remediation", self.remediation, from_str)
        _put_optional(result, "severity", self.severity, from_str)
        return result


@dataclass
class PolicyHelperFailure:
    "The latest unresolved Policy Helper failure for this policy context. Helper-authored text is bounded display-intended content but remains untrusted; render it as plain text, keep diagnostics secondary, and do not automatically log, persist, export, execute, or inject it into model context."
    category: str
    failure_mode: str
    message: str
    previous_policy_retained: bool
    reason: str
    severity: str
    authority: str | None = None
    code: str | None = None
    details: list[PolicyHelperFailureDetail] | None = None
    diagnostic: str | None = None
    help_link: PolicyHelperHelpLink | None = None
    remediation: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PolicyHelperFailure":
        assert isinstance(obj, dict)
        return PolicyHelperFailure(
            category=from_str(obj.get("category")),
            failure_mode=from_str(obj.get("failureMode")),
            message=from_str(obj.get("message")),
            previous_policy_retained=from_bool(obj.get("previousPolicyRetained")),
            reason=from_str(obj.get("reason")),
            severity=from_str(obj.get("severity")),
            authority=from_union([from_none, from_str], obj.get("authority")),
            code=from_union([from_none, from_str], obj.get("code")),
            details=from_union([from_none, lambda x: from_list(PolicyHelperFailureDetail.from_dict, x)], obj.get("details")),
            diagnostic=from_union([from_none, from_str], obj.get("diagnostic")),
            help_link=from_union([from_none, PolicyHelperHelpLink.from_dict], obj.get("helpLink")),
            remediation=from_union([from_none, from_str], obj.get("remediation")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["category"] = from_str(self.category)
        result["failureMode"] = from_str(self.failure_mode)
        result["message"] = from_str(self.message)
        result["previousPolicyRetained"] = from_bool(self.previous_policy_retained)
        result["reason"] = from_str(self.reason)
        result["severity"] = from_str(self.severity)
        _put_optional(result, "authority", self.authority, from_str)
        _put_optional(result, "code", self.code, from_str)
        if self.details is not None:
            result["details"] = from_union([from_none, lambda x: from_list(lambda x: to_class(PolicyHelperFailureDetail, x), x)], self.details)
        _put_optional(result, "diagnostic", self.diagnostic, from_str)
        if self.help_link is not None:
            result["helpLink"] = from_union([from_none, lambda x: to_class(PolicyHelperHelpLink, x)], self.help_link)
        _put_optional(result, "remediation", self.remediation, from_str)
        return result


@dataclass
class PolicyHelperFailureDetail:
    "One bounded field-specific finding reported by a Policy Helper. The path is a helper-defined logical configuration path, not necessarily a filesystem path."
    message: str
    path: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PolicyHelperFailureDetail":
        assert isinstance(obj, dict)
        return PolicyHelperFailureDetail(
            message=from_str(obj.get("message")),
            path=from_union([from_none, from_str], obj.get("path")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["message"] = from_str(self.message)
        _put_optional(result, "path", self.path, from_str)
        return result


@dataclass
class PolicyHelperHelpLink:
    "An explicit bounded absolute HTTP(S) destination supplied by a Policy Helper. The runtime validates but never fetches, previews, resolves redirects for, or opens it; clients must sanitize it again before navigation."
    url: str
    label: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PolicyHelperHelpLink":
        assert isinstance(obj, dict)
        return PolicyHelperHelpLink(
            url=from_str(obj.get("url")),
            label=from_union([from_none, from_str], obj.get("label")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["url"] = from_str(self.url)
        _put_optional(result, "label", self.label, from_str)
        return result


@dataclass
class PromptCacheBreakData:
    "A detected loss of a previously cached prompt prefix"
    contributing_reasons: list[str]
    frontier_tokens: int
    primary_reason: str
    retention_ratio: float
    shortfall_tokens: int
    survived_tokens: int
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _after_request: Any = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _agent_name: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _before_request: Any = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _cache_config_changed_fields: list[str] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _excess_tokens: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _model_from: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _model_to: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _rewrite_changed_fields: list[str] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _rewrite_explains_shortfall: bool | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _rewrite_index_exact: bool | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _rewrite_index_lower_bound: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _rewrite_is_insertion: bool | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _rewrite_message_index: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _rewrite_part_kinds: list[str] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _rewrite_previous_part_kinds: list[str] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _rewrite_role: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _rewrite_shape: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _rewrite_source: list[str] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _rewrite_token_offset: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _system_segments_changed: list[str] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _tools_added: list[str] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _tools_added_raw: list[str] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _tools_redefined: list[str] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _tools_redefined_parts: list[str] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _tools_redefined_raw: list[str] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _tools_removed: list[str] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _tools_removed_raw: list[str] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _tools_reordered: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "PromptCacheBreakData":
        assert isinstance(obj, dict)
        return PromptCacheBreakData(
            contributing_reasons=from_list(from_str, obj.get("contributingReasons")),
            frontier_tokens=from_int(obj.get("frontierTokens")),
            primary_reason=from_str(obj.get("primaryReason")),
            retention_ratio=from_float(obj.get("retentionRatio")),
            shortfall_tokens=from_int(obj.get("shortfallTokens")),
            survived_tokens=from_int(obj.get("survivedTokens")),
            _after_request=obj.get("afterRequest"),
            _agent_name=from_union([from_none, from_str], obj.get("agentName")),
            _before_request=obj.get("beforeRequest"),
            _cache_config_changed_fields=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("cacheConfigChangedFields")),
            _excess_tokens=from_union([from_none, from_int], obj.get("excessTokens")),
            _model_from=from_union([from_none, from_str], obj.get("modelFrom")),
            _model_to=from_union([from_none, from_str], obj.get("modelTo")),
            _rewrite_changed_fields=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("rewriteChangedFields")),
            _rewrite_explains_shortfall=from_union([from_none, from_bool], obj.get("rewriteExplainsShortfall")),
            _rewrite_index_exact=from_union([from_none, from_bool], obj.get("rewriteIndexExact")),
            _rewrite_index_lower_bound=from_union([from_none, from_int], obj.get("rewriteIndexLowerBound")),
            _rewrite_is_insertion=from_union([from_none, from_bool], obj.get("rewriteIsInsertion")),
            _rewrite_message_index=from_union([from_none, from_int], obj.get("rewriteMessageIndex")),
            _rewrite_part_kinds=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("rewritePartKinds")),
            _rewrite_previous_part_kinds=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("rewritePreviousPartKinds")),
            _rewrite_role=from_union([from_none, from_str], obj.get("rewriteRole")),
            _rewrite_shape=from_union([from_none, from_str], obj.get("rewriteShape")),
            _rewrite_source=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("rewriteSource")),
            _rewrite_token_offset=from_union([from_none, from_int], obj.get("rewriteTokenOffset")),
            _system_segments_changed=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("systemSegmentsChanged")),
            _tools_added=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("toolsAdded")),
            _tools_added_raw=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("toolsAddedRaw")),
            _tools_redefined=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("toolsRedefined")),
            _tools_redefined_parts=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("toolsRedefinedParts")),
            _tools_redefined_raw=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("toolsRedefinedRaw")),
            _tools_removed=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("toolsRemoved")),
            _tools_removed_raw=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("toolsRemovedRaw")),
            _tools_reordered=from_union([from_none, from_bool], obj.get("toolsReordered")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["contributingReasons"] = from_list(from_str, self.contributing_reasons)
        result["frontierTokens"] = to_int(self.frontier_tokens)
        result["primaryReason"] = from_str(self.primary_reason)
        result["retentionRatio"] = to_float(self.retention_ratio)
        result["shortfallTokens"] = to_int(self.shortfall_tokens)
        result["survivedTokens"] = to_int(self.survived_tokens)
        if self._after_request is not None:
            result["afterRequest"] = self._after_request
        _put_optional(result, "agentName", self._agent_name, from_str)
        if self._before_request is not None:
            result["beforeRequest"] = self._before_request
        if self._cache_config_changed_fields is not None:
            result["cacheConfigChangedFields"] = from_union([from_none, lambda x: from_list(from_str, x)], self._cache_config_changed_fields)
        _put_optional(result, "excessTokens", self._excess_tokens, to_int)
        _put_optional(result, "modelFrom", self._model_from, from_str)
        _put_optional(result, "modelTo", self._model_to, from_str)
        if self._rewrite_changed_fields is not None:
            result["rewriteChangedFields"] = from_union([from_none, lambda x: from_list(from_str, x)], self._rewrite_changed_fields)
        _put_optional(result, "rewriteExplainsShortfall", self._rewrite_explains_shortfall, from_bool)
        _put_optional(result, "rewriteIndexExact", self._rewrite_index_exact, from_bool)
        _put_optional(result, "rewriteIndexLowerBound", self._rewrite_index_lower_bound, to_int)
        _put_optional(result, "rewriteIsInsertion", self._rewrite_is_insertion, from_bool)
        _put_optional(result, "rewriteMessageIndex", self._rewrite_message_index, to_int)
        if self._rewrite_part_kinds is not None:
            result["rewritePartKinds"] = from_union([from_none, lambda x: from_list(from_str, x)], self._rewrite_part_kinds)
        if self._rewrite_previous_part_kinds is not None:
            result["rewritePreviousPartKinds"] = from_union([from_none, lambda x: from_list(from_str, x)], self._rewrite_previous_part_kinds)
        _put_optional(result, "rewriteRole", self._rewrite_role, from_str)
        _put_optional(result, "rewriteShape", self._rewrite_shape, from_str)
        if self._rewrite_source is not None:
            result["rewriteSource"] = from_union([from_none, lambda x: from_list(from_str, x)], self._rewrite_source)
        _put_optional(result, "rewriteTokenOffset", self._rewrite_token_offset, to_int)
        if self._system_segments_changed is not None:
            result["systemSegmentsChanged"] = from_union([from_none, lambda x: from_list(from_str, x)], self._system_segments_changed)
        if self._tools_added is not None:
            result["toolsAdded"] = from_union([from_none, lambda x: from_list(from_str, x)], self._tools_added)
        if self._tools_added_raw is not None:
            result["toolsAddedRaw"] = from_union([from_none, lambda x: from_list(from_str, x)], self._tools_added_raw)
        if self._tools_redefined is not None:
            result["toolsRedefined"] = from_union([from_none, lambda x: from_list(from_str, x)], self._tools_redefined)
        if self._tools_redefined_parts is not None:
            result["toolsRedefinedParts"] = from_union([from_none, lambda x: from_list(from_str, x)], self._tools_redefined_parts)
        if self._tools_redefined_raw is not None:
            result["toolsRedefinedRaw"] = from_union([from_none, lambda x: from_list(from_str, x)], self._tools_redefined_raw)
        if self._tools_removed is not None:
            result["toolsRemoved"] = from_union([from_none, lambda x: from_list(from_str, x)], self._tools_removed)
        if self._tools_removed_raw is not None:
            result["toolsRemovedRaw"] = from_union([from_none, lambda x: from_list(from_str, x)], self._tools_removed_raw)
        _put_optional(result, "toolsReordered", self._tools_reordered, from_bool)
        return result


@dataclass
class ProviderQuotaBudgetMetadata:
    "Authoritative budget measurements and policy metadata, independent of provider."
    consumed: float
    entitlement: float
    overage: float
    overage_allowed_when_exhausted: bool
    remaining_percentage: float
    unlimited: bool
    usage_allowed_when_exhausted: bool
    overage_limit: float | None = None
    reset_at_epoch_ms: float | None = None
    reset_estimated: bool | None = None
    token_based_billing: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ProviderQuotaBudgetMetadata":
        assert isinstance(obj, dict)
        return ProviderQuotaBudgetMetadata(
            consumed=from_float(obj.get("consumed")),
            entitlement=from_float(obj.get("entitlement")),
            overage=from_float(obj.get("overage")),
            overage_allowed_when_exhausted=from_bool(obj.get("overageAllowedWhenExhausted")),
            remaining_percentage=from_float(obj.get("remainingPercentage")),
            unlimited=from_bool(obj.get("unlimited")),
            usage_allowed_when_exhausted=from_bool(obj.get("usageAllowedWhenExhausted")),
            overage_limit=from_union([from_none, from_float], obj.get("overageLimit")),
            reset_at_epoch_ms=from_union([from_none, from_float], obj.get("resetAtEpochMs")),
            reset_estimated=from_union([from_none, from_bool], obj.get("resetEstimated")),
            token_based_billing=from_union([from_none, from_bool], obj.get("tokenBasedBilling")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["consumed"] = to_float(self.consumed)
        result["entitlement"] = to_float(self.entitlement)
        result["overage"] = to_float(self.overage)
        result["overageAllowedWhenExhausted"] = from_bool(self.overage_allowed_when_exhausted)
        result["remainingPercentage"] = to_float(self.remaining_percentage)
        result["unlimited"] = from_bool(self.unlimited)
        result["usageAllowedWhenExhausted"] = from_bool(self.usage_allowed_when_exhausted)
        _put_optional(result, "overageLimit", self.overage_limit, to_float)
        _put_optional(result, "resetAtEpochMs", self.reset_at_epoch_ms, to_float)
        _put_optional(result, "resetEstimated", self.reset_estimated, from_bool)
        _put_optional(result, "tokenBasedBilling", self.token_based_billing, from_bool)
        return result


@dataclass
class ResponsesReasoning:
    "Original request-level and effective conversation reasoning effort for a provider history boundary; the historical type name is retained for compatibility"
    effort: str
    initial_effort: str
    model: str

    @staticmethod
    def from_dict(obj: Any) -> "ResponsesReasoning":
        assert isinstance(obj, dict)
        return ResponsesReasoning(
            effort=from_str(obj.get("effort")),
            initial_effort=from_str(obj.get("initialEffort")),
            model=from_str(obj.get("model")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["effort"] = from_str(self.effort)
        result["initialEffort"] = from_str(self.initial_effort)
        result["model"] = from_str(self.model)
        return result


@dataclass
class ResponsesTextFormat:
    "Original request-level and effective output format for a provider history boundary, in the session.send responseFormat shape; an absent format is plain text"
    format: Any = None
    initial_format: Any = None

    @staticmethod
    def from_dict(obj: Any) -> "ResponsesTextFormat":
        assert isinstance(obj, dict)
        return ResponsesTextFormat(
            format=obj.get("format"),
            initial_format=obj.get("initialFormat"),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        if self.format is not None:
            result["format"] = self.format
        if self.initial_format is not None:
            result["initialFormat"] = self.initial_format
        return result


@dataclass
class SamplingCompletedData:
    "Sampling request completion notification signaling UI dismissal"
    request_id: str

    @staticmethod
    def from_dict(obj: Any) -> "SamplingCompletedData":
        assert isinstance(obj, dict)
        return SamplingCompletedData(
            request_id=from_str(obj.get("requestId")),
        )

    def to_dict(self) -> dict:
        return {"requestId": from_str(self.request_id)}


@dataclass
class SamplingRequestedData:
    "Sampling request from an MCP server; contains the server name and a requestId for correlation"
    mcp_request_id: Any
    request_id: str
    server_name: str
    server_display_name: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SamplingRequestedData":
        assert isinstance(obj, dict)
        return SamplingRequestedData(
            mcp_request_id=obj.get("mcpRequestId"),
            request_id=from_str(obj.get("requestId")),
            server_name=from_str(obj.get("serverName")),
            server_display_name=from_union([from_none, from_str], obj.get("serverDisplayName")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["mcpRequestId"] = self.mcp_request_id
        result["requestId"] = from_str(self.request_id)
        result["serverName"] = from_str(self.server_name)
        _put_optional(result, "serverDisplayName", self.server_display_name, from_str)
        return result


@dataclass
class SandboxDecisionData:
    "Payload of `sandbox.decision`, a bounded governance record of what the process sandbox was configured to do and whether it took effect. Discriminated by `kind`."
    control: SandboxControl
    enforcement_point: SandboxEnforcementPoint
    kind: SandboxDecisionDataKind
    outcome: SandboxOutcome
    platform: SandboxPlatform
    add_current_working_directory: bool | None = None
    allow_bypass: bool | None = None
    allow_local_network: bool | None = None
    allow_outbound: bool | None = None
    allow_temp_storage: bool | None = None
    attestation: SandboxAttestation | None = None
    backend: SandboxBackend | None = None
    command: str | None = None
    confidence: SandboxDenialConfidence | None = None
    degradation_reason: SandboxDegradationReason | None = None
    denial_class: SandboxDenialClass | None = None
    denied_paths_count: int | None = None
    denied_resource: str | None = None
    duration_ms: float | None = None
    effective_filesystem_policy: SandboxFilesystemPolicyDetails | None = None
    gh_auth: bool | None = None
    git_auth: bool | None = None
    keychain_access: bool | None = None
    managed_controls: list[SandboxManagedControl] | None = None
    permissive_source: SandboxPermissiveSource | None = None
    policy_source: SandboxPolicySource | None = None
    process_name: str | None = None
    proxy_mode: SandboxProxyMode | None = None
    readonly_paths_count: int | None = None
    readwrite_paths_count: int | None = None
    source: SandboxBypassSource | None = None
    tool_call_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SandboxDecisionData":
        assert isinstance(obj, dict)
        return SandboxDecisionData(
            control=parse_enum(SandboxControl, obj.get("control")),
            enforcement_point=parse_enum(SandboxEnforcementPoint, obj.get("enforcementPoint")),
            kind=parse_enum(SandboxDecisionDataKind, obj.get("kind")),
            outcome=parse_enum(SandboxOutcome, obj.get("outcome")),
            platform=parse_enum(SandboxPlatform, obj.get("platform")),
            add_current_working_directory=from_union([from_none, from_bool], obj.get("addCurrentWorkingDirectory")),
            allow_bypass=from_union([from_none, from_bool], obj.get("allowBypass")),
            allow_local_network=from_union([from_none, from_bool], obj.get("allowLocalNetwork")),
            allow_outbound=from_union([from_none, from_bool], obj.get("allowOutbound")),
            allow_temp_storage=from_union([from_none, from_bool], obj.get("allowTempStorage")),
            attestation=from_union([from_none, lambda x: parse_enum(SandboxAttestation, x)], obj.get("attestation")),
            backend=from_union([from_none, lambda x: parse_enum(SandboxBackend, x)], obj.get("backend")),
            command=from_union([from_none, from_str], obj.get("command")),
            confidence=from_union([from_none, lambda x: parse_enum(SandboxDenialConfidence, x)], obj.get("confidence")),
            degradation_reason=from_union([from_none, lambda x: parse_enum(SandboxDegradationReason, x)], obj.get("degradationReason")),
            denial_class=from_union([from_none, lambda x: parse_enum(SandboxDenialClass, x)], obj.get("denialClass")),
            denied_paths_count=from_union([from_none, from_int], obj.get("deniedPathsCount")),
            denied_resource=from_union([from_none, from_str], obj.get("deniedResource")),
            duration_ms=from_union([from_none, from_float], obj.get("durationMs")),
            effective_filesystem_policy=from_union([from_none, SandboxFilesystemPolicyDetails.from_dict], obj.get("effectiveFilesystemPolicy")),
            gh_auth=from_union([from_none, from_bool], obj.get("ghAuth")),
            git_auth=from_union([from_none, from_bool], obj.get("gitAuth")),
            keychain_access=from_union([from_none, from_bool], obj.get("keychainAccess")),
            managed_controls=from_union([from_none, lambda x: from_list(lambda x: parse_enum(SandboxManagedControl, x), x)], obj.get("managedControls")),
            permissive_source=from_union([from_none, lambda x: parse_enum(SandboxPermissiveSource, x)], obj.get("permissiveSource")),
            policy_source=from_union([from_none, lambda x: parse_enum(SandboxPolicySource, x)], obj.get("policySource")),
            process_name=from_union([from_none, from_str], obj.get("processName")),
            proxy_mode=from_union([from_none, lambda x: parse_enum(SandboxProxyMode, x)], obj.get("proxyMode")),
            readonly_paths_count=from_union([from_none, from_int], obj.get("readonlyPathsCount")),
            readwrite_paths_count=from_union([from_none, from_int], obj.get("readwritePathsCount")),
            source=from_union([from_none, lambda x: parse_enum(SandboxBypassSource, x)], obj.get("source")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["control"] = to_enum(SandboxControl, self.control)
        result["enforcementPoint"] = to_enum(SandboxEnforcementPoint, self.enforcement_point)
        result["kind"] = to_enum(SandboxDecisionDataKind, self.kind)
        result["outcome"] = to_enum(SandboxOutcome, self.outcome)
        result["platform"] = to_enum(SandboxPlatform, self.platform)
        _put_optional(result, "addCurrentWorkingDirectory", self.add_current_working_directory, from_bool)
        _put_optional(result, "allowBypass", self.allow_bypass, from_bool)
        _put_optional(result, "allowLocalNetwork", self.allow_local_network, from_bool)
        _put_optional(result, "allowOutbound", self.allow_outbound, from_bool)
        _put_optional(result, "allowTempStorage", self.allow_temp_storage, from_bool)
        if self.attestation is not None:
            result["attestation"] = from_union([from_none, lambda x: to_enum(SandboxAttestation, x)], self.attestation)
        if self.backend is not None:
            result["backend"] = from_union([from_none, lambda x: to_enum(SandboxBackend, x)], self.backend)
        _put_optional(result, "command", self.command, from_str)
        if self.confidence is not None:
            result["confidence"] = from_union([from_none, lambda x: to_enum(SandboxDenialConfidence, x)], self.confidence)
        if self.degradation_reason is not None:
            result["degradationReason"] = from_union([from_none, lambda x: to_enum(SandboxDegradationReason, x)], self.degradation_reason)
        if self.denial_class is not None:
            result["denialClass"] = from_union([from_none, lambda x: to_enum(SandboxDenialClass, x)], self.denial_class)
        _put_optional(result, "deniedPathsCount", self.denied_paths_count, to_int)
        _put_optional(result, "deniedResource", self.denied_resource, from_str)
        _put_optional(result, "durationMs", self.duration_ms, to_float)
        if self.effective_filesystem_policy is not None:
            result["effectiveFilesystemPolicy"] = from_union([from_none, lambda x: to_class(SandboxFilesystemPolicyDetails, x)], self.effective_filesystem_policy)
        _put_optional(result, "ghAuth", self.gh_auth, from_bool)
        _put_optional(result, "gitAuth", self.git_auth, from_bool)
        _put_optional(result, "keychainAccess", self.keychain_access, from_bool)
        if self.managed_controls is not None:
            result["managedControls"] = from_union([from_none, lambda x: from_list(lambda x: to_enum(SandboxManagedControl, x), x)], self.managed_controls)
        if self.permissive_source is not None:
            result["permissiveSource"] = from_union([from_none, lambda x: to_enum(SandboxPermissiveSource, x)], self.permissive_source)
        if self.policy_source is not None:
            result["policySource"] = from_union([from_none, lambda x: to_enum(SandboxPolicySource, x)], self.policy_source)
        _put_optional(result, "processName", self.process_name, from_str)
        if self.proxy_mode is not None:
            result["proxyMode"] = from_union([from_none, lambda x: to_enum(SandboxProxyMode, x)], self.proxy_mode)
        _put_optional(result, "readonlyPathsCount", self.readonly_paths_count, to_int)
        _put_optional(result, "readwritePathsCount", self.readwrite_paths_count, to_int)
        if self.source is not None:
            result["source"] = from_union([from_none, lambda x: to_enum(SandboxBypassSource, x)], self.source)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@dataclass
class SandboxFilesystemPolicyDetails:
    "Effective sandbox filesystem rules, in policy order. Only populated when content capture is enabled, since these are real host paths."
    denied_paths: list[str]
    readonly_paths: list[str]
    readwrite_paths: list[str]

    @staticmethod
    def from_dict(obj: Any) -> "SandboxFilesystemPolicyDetails":
        assert isinstance(obj, dict)
        return SandboxFilesystemPolicyDetails(
            denied_paths=from_list(from_str, obj.get("deniedPaths")),
            readonly_paths=from_list(from_str, obj.get("readonlyPaths")),
            readwrite_paths=from_list(from_str, obj.get("readwritePaths")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["deniedPaths"] = from_list(from_str, self.denied_paths)
        result["readonlyPaths"] = from_list(from_str, self.readonly_paths)
        result["readwritePaths"] = from_list(from_str, self.readwrite_paths)
        return result


@dataclass
class SessionAutoTierSwitchFailedData:
    "A transient Auto preference failure emitted when the runtime cannot mint or accept a usable model and token pair. The previously effective preference remains active, so SDK clients can surface a non-blocking failure without changing their committed-tier state. This event is ephemeral and is not persisted or replayed on resume."
    reason: AutoTierSwitchFailureReason
    requested_auto_tier: AutoTier | None
    effective_auto_tier: AutoTier | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionAutoTierSwitchFailedData":
        assert isinstance(obj, dict)
        return SessionAutoTierSwitchFailedData(
            reason=parse_enum(AutoTierSwitchFailureReason, obj.get("reason")),
            requested_auto_tier=from_union([from_none, lambda x: parse_enum(AutoTier, x)], obj.get("requestedAutoTier")),
            effective_auto_tier=from_union([from_none, lambda x: parse_enum(AutoTier, x)], obj.get("effectiveAutoTier")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["reason"] = to_enum(AutoTierSwitchFailureReason, self.reason)
        result["requestedAutoTier"] = from_union([from_none, lambda x: to_enum(AutoTier, x)], self.requested_auto_tier)
        if self.effective_auto_tier is not None:
            result["effectiveAutoTier"] = from_union([from_none, lambda x: to_enum(AutoTier, x)], self.effective_auto_tier)
        return result


@dataclass
class SessionAutopilotObjectiveChangedData:
    "Autopilot objective state file operation details indicating what changed"
    operation: AutopilotObjectiveChangedOperation
    id: int | None = None
    status: AutopilotObjectiveChangedStatus | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionAutopilotObjectiveChangedData":
        assert isinstance(obj, dict)
        return SessionAutopilotObjectiveChangedData(
            operation=parse_enum(AutopilotObjectiveChangedOperation, obj.get("operation")),
            id=from_union([from_none, from_int], obj.get("id")),
            status=from_union([from_none, lambda x: parse_enum(AutopilotObjectiveChangedStatus, x)], obj.get("status")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["operation"] = to_enum(AutopilotObjectiveChangedOperation, self.operation)
        _put_optional(result, "id", self.id, to_int)
        if self.status is not None:
            result["status"] = from_union([from_none, lambda x: to_enum(AutopilotObjectiveChangedStatus, x)], self.status)
        return result


@dataclass
class SessionAutopilotStoppedData:
    "The runtime has stopped continuing one Autopilot request. Attached background work may remain active; this is not session-wide idle."
    reason: str
    request_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionAutopilotStoppedData":
        assert isinstance(obj, dict)
        return SessionAutopilotStoppedData(
            reason=from_str(obj.get("reason")),
            request_id=from_union([from_none, from_str], obj.get("requestId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["reason"] = from_str(self.reason)
        _put_optional(result, "requestId", self.request_id, from_str)
        return result


@dataclass
class SessionBackgroundTasksChangedData:
    "Empty payload for `session.background_tasks_changed`, indicating background task state changed."
    @staticmethod
    def from_dict(obj: Any) -> "SessionBackgroundTasksChangedData":
        assert isinstance(obj, dict)
        return SessionBackgroundTasksChangedData()

    def to_dict(self) -> dict:
        return {}


@dataclass
class SessionBinaryAssetData:
    "Canonical bytes for a content-addressed binary asset shared by reference across events"
    asset_id: str
    byte_length: int
    data: str
    mime_type: str
    type: BinaryAssetType
    description: str | None = None
    metadata: dict[str, Any] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionBinaryAssetData":
        assert isinstance(obj, dict)
        return SessionBinaryAssetData(
            asset_id=from_str(obj.get("assetId")),
            byte_length=from_int(obj.get("byteLength")),
            data=from_str(obj.get("data")),
            mime_type=from_str(obj.get("mimeType")),
            type=parse_enum(BinaryAssetType, obj.get("type")),
            description=from_union([from_none, from_str], obj.get("description")),
            metadata=from_union([from_none, lambda x: from_dict(lambda x: x, x)], obj.get("metadata")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["assetId"] = from_str(self.asset_id)
        result["byteLength"] = to_int(self.byte_length)
        result["data"] = from_str(self.data)
        result["mimeType"] = from_str(self.mime_type)
        result["type"] = to_enum(BinaryAssetType, self.type)
        _put_optional(result, "description", self.description, from_str)
        if self.metadata is not None:
            result["metadata"] = from_union([from_none, lambda x: from_dict(lambda x: x, x)], self.metadata)
        return result


@dataclass
class SessionCompactionCompleteData:
    "Conversation compaction results including success status, metrics, and optional error details"
    success: bool
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _active_workflow_summary: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _attempt_metrics: _CompactionCompleteAttemptMetrics | None = None
    behavior_model_id: str | None = None
    checkpoint_number: int | None = None
    checkpoint_path: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _client_request_id: str | None = None
    compaction_attempt_id: str | None = None
    compaction_tokens_used: CompactionCompleteCompactionTokensUsed | None = None
    conversation_tokens: int | None = None
    custom_instructions: str | None = None
    error: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _execution: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _failure_diagnostics: _CompactionCompleteFailureDiagnostics | None = None
    failure_reason: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None
    initial_model: str | None = None
    messages_removed: int | None = None
    model: str | None = None
    outcome: str | None = None
    outcome_reason: str | None = None
    post_compaction_tokens: int | None = None
    pre_compaction_messages_length: int | None = None
    pre_compaction_tokens: int | None = None
    reasoning_effort: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _reasoning_pruned: bool | None = field(default=None, kw_only=True)
    request_id: str | None = None
    responses_reasoning: ResponsesReasoning | None = None
    service_request_id: str | None = None
    status_code: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _summarizer_progress: _CompactionCompleteSummarizerProgress | None = None
    summary_content: str | None = None
    switch_target_model: str | None = None
    system_tokens: int | None = None
    target_prompt_token_limit: int | None = None
    token_accounting_basis: str | None = None
    token_limit: int | None = None
    tokens_removed: int | None = None
    tool_definitions_tokens: int | None = None
    trigger: CompactionTrigger | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionCompactionCompleteData":
        assert isinstance(obj, dict)
        return SessionCompactionCompleteData(
            success=from_bool(obj.get("success")),
            _active_workflow_summary=from_union([from_none, from_str], obj.get("activeWorkflowSummary")),
            _attempt_metrics=from_union([from_none, _CompactionCompleteAttemptMetrics.from_dict], obj.get("attemptMetrics")),
            behavior_model_id=from_union([from_none, from_str], obj.get("behaviorModelId")),
            checkpoint_number=from_union([from_none, from_int], obj.get("checkpointNumber")),
            checkpoint_path=from_union([from_none, from_str], obj.get("checkpointPath")),
            _client_request_id=from_union([from_none, from_str], obj.get("clientRequestId")),
            compaction_attempt_id=from_union([from_none, from_str], obj.get("compactionAttemptId")),
            compaction_tokens_used=from_union([from_none, CompactionCompleteCompactionTokensUsed.from_dict], obj.get("compactionTokensUsed")),
            conversation_tokens=from_union([from_none, from_int], obj.get("conversationTokens")),
            custom_instructions=from_union([from_none, from_str], obj.get("customInstructions")),
            error=from_union([from_none, from_str], obj.get("error")),
            _execution=from_union([from_none, from_str], obj.get("execution")),
            _failure_diagnostics=from_union([from_none, _CompactionCompleteFailureDiagnostics.from_dict], obj.get("failureDiagnostics")),
            failure_reason=from_union([from_none, from_str], obj.get("failureReason")),
            fusion=from_union([from_none, FusionAttribution.from_dict], obj.get("fusion")),
            initial_model=from_union([from_none, from_str], obj.get("initialModel")),
            messages_removed=from_union([from_none, from_int], obj.get("messagesRemoved")),
            model=from_union([from_none, from_str], obj.get("model")),
            outcome=from_union([from_none, from_str], obj.get("outcome")),
            outcome_reason=from_union([from_none, from_str], obj.get("outcomeReason")),
            post_compaction_tokens=from_union([from_none, from_int], obj.get("postCompactionTokens")),
            pre_compaction_messages_length=from_union([from_none, from_int], obj.get("preCompactionMessagesLength")),
            pre_compaction_tokens=from_union([from_none, from_int], obj.get("preCompactionTokens")),
            reasoning_effort=from_union([from_none, from_str], obj.get("reasoningEffort")),
            _reasoning_pruned=from_union([from_none, from_bool], obj.get("reasoningPruned")),
            request_id=from_union([from_none, from_str], obj.get("requestId")),
            responses_reasoning=from_union([from_none, ResponsesReasoning.from_dict], obj.get("responsesReasoning")),
            service_request_id=from_union([from_none, from_str], obj.get("serviceRequestId")),
            status_code=from_union([from_none, from_int], obj.get("statusCode")),
            _summarizer_progress=from_union([from_none, _CompactionCompleteSummarizerProgress.from_dict], obj.get("summarizerProgress")),
            summary_content=from_union([from_none, from_str], obj.get("summaryContent")),
            switch_target_model=from_union([from_none, from_str], obj.get("switchTargetModel")),
            system_tokens=from_union([from_none, from_int], obj.get("systemTokens")),
            target_prompt_token_limit=from_union([from_none, from_int], obj.get("targetPromptTokenLimit")),
            token_accounting_basis=from_union([from_none, from_str], obj.get("tokenAccountingBasis")),
            token_limit=from_union([from_none, from_int], obj.get("tokenLimit")),
            tokens_removed=from_union([from_none, from_int], obj.get("tokensRemoved")),
            tool_definitions_tokens=from_union([from_none, from_int], obj.get("toolDefinitionsTokens")),
            trigger=from_union([from_none, lambda x: parse_enum(CompactionTrigger, x)], obj.get("trigger")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["success"] = from_bool(self.success)
        _put_optional(result, "activeWorkflowSummary", self._active_workflow_summary, from_str)
        if self._attempt_metrics is not None:
            result["attemptMetrics"] = from_union([from_none, lambda x: to_class(_CompactionCompleteAttemptMetrics, x)], self._attempt_metrics)
        _put_optional(result, "behaviorModelId", self.behavior_model_id, from_str)
        _put_optional(result, "checkpointNumber", self.checkpoint_number, to_int)
        _put_optional(result, "checkpointPath", self.checkpoint_path, from_str)
        _put_optional(result, "clientRequestId", self._client_request_id, from_str)
        _put_optional(result, "compactionAttemptId", self.compaction_attempt_id, from_str)
        if self.compaction_tokens_used is not None:
            result["compactionTokensUsed"] = from_union([from_none, lambda x: to_class(CompactionCompleteCompactionTokensUsed, x)], self.compaction_tokens_used)
        _put_optional(result, "conversationTokens", self.conversation_tokens, to_int)
        _put_optional(result, "customInstructions", self.custom_instructions, from_str)
        _put_optional(result, "error", self.error, from_str)
        _put_optional(result, "execution", self._execution, from_str)
        if self._failure_diagnostics is not None:
            result["failureDiagnostics"] = from_union([from_none, lambda x: to_class(_CompactionCompleteFailureDiagnostics, x)], self._failure_diagnostics)
        _put_optional(result, "failureReason", self.failure_reason, from_str)
        if self.fusion is not None:
            result["fusion"] = from_union([from_none, lambda x: to_class(FusionAttribution, x)], self.fusion)
        _put_optional(result, "initialModel", self.initial_model, from_str)
        _put_optional(result, "messagesRemoved", self.messages_removed, to_int)
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "outcome", self.outcome, from_str)
        _put_optional(result, "outcomeReason", self.outcome_reason, from_str)
        _put_optional(result, "postCompactionTokens", self.post_compaction_tokens, to_int)
        _put_optional(result, "preCompactionMessagesLength", self.pre_compaction_messages_length, to_int)
        _put_optional(result, "preCompactionTokens", self.pre_compaction_tokens, to_int)
        _put_optional(result, "reasoningEffort", self.reasoning_effort, from_str)
        _put_optional(result, "reasoningPruned", self._reasoning_pruned, from_bool)
        _put_optional(result, "requestId", self.request_id, from_str)
        if self.responses_reasoning is not None:
            result["responsesReasoning"] = from_union([from_none, lambda x: to_class(ResponsesReasoning, x)], self.responses_reasoning)
        _put_optional(result, "serviceRequestId", self.service_request_id, from_str)
        _put_optional(result, "statusCode", self.status_code, to_int)
        if self._summarizer_progress is not None:
            result["summarizerProgress"] = from_union([from_none, lambda x: to_class(_CompactionCompleteSummarizerProgress, x)], self._summarizer_progress)
        _put_optional(result, "summaryContent", self.summary_content, from_str)
        _put_optional(result, "switchTargetModel", self.switch_target_model, from_str)
        _put_optional(result, "systemTokens", self.system_tokens, to_int)
        _put_optional(result, "targetPromptTokenLimit", self.target_prompt_token_limit, to_int)
        _put_optional(result, "tokenAccountingBasis", self.token_accounting_basis, from_str)
        _put_optional(result, "tokenLimit", self.token_limit, to_int)
        _put_optional(result, "tokensRemoved", self.tokens_removed, to_int)
        _put_optional(result, "toolDefinitionsTokens", self.tool_definitions_tokens, to_int)
        if self.trigger is not None:
            result["trigger"] = from_union([from_none, lambda x: to_enum(CompactionTrigger, x)], self.trigger)
        return result


@dataclass
class SessionCompactionStartData:
    "Context window breakdown at the start of LLM-powered conversation compaction"
    compaction_attempt_id: str | None = None
    conversation_tokens: int | None = None
    current_tokens: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _execution: str | None = None
    model: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _rejected_request_tokens: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _rejection_kind: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _retained_input_messages: int | None = None
    switch_target_model: str | None = None
    system_tokens: int | None = None
    target_prompt_token_limit: int | None = None
    token_limit: int | None = None
    tool_definitions_tokens: int | None = None
    trigger: CompactionTrigger | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionCompactionStartData":
        assert isinstance(obj, dict)
        return SessionCompactionStartData(
            compaction_attempt_id=from_union([from_none, from_str], obj.get("compactionAttemptId")),
            conversation_tokens=from_union([from_none, from_int], obj.get("conversationTokens")),
            current_tokens=from_union([from_none, from_int], obj.get("currentTokens")),
            _execution=from_union([from_none, from_str], obj.get("execution")),
            model=from_union([from_none, from_str], obj.get("model")),
            _rejected_request_tokens=from_union([from_none, from_int], obj.get("rejectedRequestTokens")),
            _rejection_kind=from_union([from_none, from_str], obj.get("rejectionKind")),
            _retained_input_messages=from_union([from_none, from_int], obj.get("retainedInputMessages")),
            switch_target_model=from_union([from_none, from_str], obj.get("switchTargetModel")),
            system_tokens=from_union([from_none, from_int], obj.get("systemTokens")),
            target_prompt_token_limit=from_union([from_none, from_int], obj.get("targetPromptTokenLimit")),
            token_limit=from_union([from_none, from_int], obj.get("tokenLimit")),
            tool_definitions_tokens=from_union([from_none, from_int], obj.get("toolDefinitionsTokens")),
            trigger=from_union([from_none, lambda x: parse_enum(CompactionTrigger, x)], obj.get("trigger")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        _put_optional(result, "compactionAttemptId", self.compaction_attempt_id, from_str)
        _put_optional(result, "conversationTokens", self.conversation_tokens, to_int)
        _put_optional(result, "currentTokens", self.current_tokens, to_int)
        _put_optional(result, "execution", self._execution, from_str)
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "rejectedRequestTokens", self._rejected_request_tokens, to_int)
        _put_optional(result, "rejectionKind", self._rejection_kind, from_str)
        _put_optional(result, "retainedInputMessages", self._retained_input_messages, to_int)
        _put_optional(result, "switchTargetModel", self.switch_target_model, from_str)
        _put_optional(result, "systemTokens", self.system_tokens, to_int)
        _put_optional(result, "targetPromptTokenLimit", self.target_prompt_token_limit, to_int)
        _put_optional(result, "tokenLimit", self.token_limit, to_int)
        _put_optional(result, "toolDefinitionsTokens", self.tool_definitions_tokens, to_int)
        if self.trigger is not None:
            result["trigger"] = from_union([from_none, lambda x: to_enum(CompactionTrigger, x)], self.trigger)
        return result


@dataclass
class SessionCompactionSummarizedData:
    "A background compaction's summarizer settled; its summary is not applied to the conversation yet. The matching session.compaction_complete follows once it is applied (or discarded) and remains authoritative."
    apply_pending: bool
    compaction_attempt_id: str
    execution: str
    outcome: str
    success: bool
    error: str | None = None
    failure_reason: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionCompactionSummarizedData":
        assert isinstance(obj, dict)
        return SessionCompactionSummarizedData(
            apply_pending=from_bool(obj.get("applyPending")),
            compaction_attempt_id=from_str(obj.get("compactionAttemptId")),
            execution=from_str(obj.get("execution")),
            outcome=from_str(obj.get("outcome")),
            success=from_bool(obj.get("success")),
            error=from_union([from_none, from_str], obj.get("error")),
            failure_reason=from_union([from_none, from_str], obj.get("failureReason")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["applyPending"] = from_bool(self.apply_pending)
        result["compactionAttemptId"] = from_str(self.compaction_attempt_id)
        result["execution"] = from_str(self.execution)
        result["outcome"] = from_str(self.outcome)
        result["success"] = from_bool(self.success)
        _put_optional(result, "error", self.error, from_str)
        _put_optional(result, "failureReason", self.failure_reason, from_str)
        return result


@dataclass
class SessionContextChangedData:
    "Working directory and git context at session start"
    cwd: str
    base_commit: str | None = None
    branch: str | None = None
    git_root: str | None = None
    head_commit: str | None = None
    host_type: WorkingDirectoryContextHostType | None = None
    pending_git_context: bool | None = None
    repository: str | None = None
    repository_host: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionContextChangedData":
        assert isinstance(obj, dict)
        return SessionContextChangedData(
            cwd=from_str(obj.get("cwd")),
            base_commit=from_union([from_none, from_str], obj.get("baseCommit")),
            branch=from_union([from_none, from_str], obj.get("branch")),
            git_root=from_union([from_none, from_str], obj.get("gitRoot")),
            head_commit=from_union([from_none, from_str], obj.get("headCommit")),
            host_type=from_union([from_none, lambda x: parse_enum(WorkingDirectoryContextHostType, x)], obj.get("hostType")),
            pending_git_context=from_union([from_none, from_bool], obj.get("pendingGitContext")),
            repository=from_union([from_none, from_str], obj.get("repository")),
            repository_host=from_union([from_none, from_str], obj.get("repositoryHost")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["cwd"] = from_str(self.cwd)
        _put_optional(result, "baseCommit", self.base_commit, from_str)
        _put_optional(result, "branch", self.branch, from_str)
        _put_optional(result, "gitRoot", self.git_root, from_str)
        _put_optional(result, "headCommit", self.head_commit, from_str)
        if self.host_type is not None:
            result["hostType"] = from_union([from_none, lambda x: to_enum(WorkingDirectoryContextHostType, x)], self.host_type)
        _put_optional(result, "pendingGitContext", self.pending_git_context, from_bool)
        _put_optional(result, "repository", self.repository, from_str)
        _put_optional(result, "repositoryHost", self.repository_host, from_str)
        return result


@dataclass
class SessionContextClearedData:
    "Context-cleared details emitted when the conversation is cleared (the session.history.clearContext RPC, or the runtime starting a fresh context window)"
    messages_cleared: int
    initial_message: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionContextClearedData":
        assert isinstance(obj, dict)
        return SessionContextClearedData(
            messages_cleared=from_int(obj.get("messagesCleared")),
            initial_message=from_union([from_none, from_str], obj.get("initialMessage")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["messagesCleared"] = to_int(self.messages_cleared)
        _put_optional(result, "initialMessage", self.initial_message, from_str)
        return result


@dataclass
class SessionCustomAgentsUpdatedData:
    "Payload of `session.custom_agents_updated` with loaded custom agents plus non-fatal warnings and fatal errors."
    agents: list[CustomAgentsUpdatedAgent]
    errors: list[str]
    warnings: list[str]

    @staticmethod
    def from_dict(obj: Any) -> "SessionCustomAgentsUpdatedData":
        assert isinstance(obj, dict)
        return SessionCustomAgentsUpdatedData(
            agents=from_list(CustomAgentsUpdatedAgent.from_dict, obj.get("agents")),
            errors=from_list(from_str, obj.get("errors")),
            warnings=from_list(from_str, obj.get("warnings")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["agents"] = from_list(lambda x: to_class(CustomAgentsUpdatedAgent, x), self.agents)
        result["errors"] = from_list(from_str, self.errors)
        result["warnings"] = from_list(from_str, self.warnings)
        return result


@dataclass
class SessionCustomNotificationData:
    "Opaque custom notification data. Consumers may branch on source and name, but payload semantics are source-defined."
    name: str
    payload: Any
    source: str
    subject: dict[str, str] | None = None
    version: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionCustomNotificationData":
        assert isinstance(obj, dict)
        return SessionCustomNotificationData(
            name=from_str(obj.get("name")),
            payload=obj.get("payload"),
            source=from_str(obj.get("source")),
            subject=from_union([from_none, lambda x: from_dict(from_str, x)], obj.get("subject")),
            version=from_union([from_none, from_int], obj.get("version")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["name"] = from_str(self.name)
        result["payload"] = self.payload
        result["source"] = from_str(self.source)
        if self.subject is not None:
            result["subject"] = from_union([from_none, lambda x: from_dict(from_str, x)], self.subject)
        _put_optional(result, "version", self.version, to_int)
        return result


@dataclass
class SessionErrorData:
    "Session error details for timeline display. Request-correlated completion RPC failures carry the terminal error's same fields in their error data, with stack and completionEventId. errorCode is an optional runtime or Copilot API classification, not a closed enum; clients must tolerate unknown values. CAPI HTTP 429 normalizes missing or unknown codes to rate_limited, while HTTP 402 forwards upstream codes or omits an absent code. Direct BYOK provider codes use the separate providerErrorCode field. A code alone does not define remediation or retry policy."
    error_type: str
    message: str
    dlp_block: DlpBlockKind | None = None
    eligible_for_auto_switch: bool | None = None
    error_code: str | None = None
    originating_message_id: str | None = None
    provider_call_id: str | None = None
    provider_error_code: str | None = None
    provider_error_param: str | None = None
    provider_error_type: str | None = None
    remediation: RemediationAction | None = None
    service_request_id: str | None = None
    stack: str | None = None
    status_code: int | None = None
    turn_id: str | None = None
    url: str | None = None
    retry_after_seconds: float | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionErrorData":
        assert isinstance(obj, dict)
        return SessionErrorData(
            error_type=from_str(obj.get("errorType")),
            message=from_str(obj.get("message")),
            dlp_block=from_union([from_none, lambda x: parse_enum(DlpBlockKind, x)], obj.get("dlpBlock")),
            eligible_for_auto_switch=from_union([from_none, from_bool], obj.get("eligibleForAutoSwitch")),
            error_code=from_union([from_none, from_str], obj.get("errorCode")),
            originating_message_id=from_union([from_none, from_str], obj.get("originatingMessageId")),
            provider_call_id=from_union([from_none, from_str], obj.get("providerCallId")),
            provider_error_code=from_union([from_none, from_str], obj.get("providerErrorCode")),
            provider_error_param=from_union([from_none, from_str], obj.get("providerErrorParam")),
            provider_error_type=from_union([from_none, from_str], obj.get("providerErrorType")),
            remediation=from_union([from_none, lambda x: parse_enum(RemediationAction, x)], obj.get("remediation")),
            service_request_id=from_union([from_none, from_str], obj.get("serviceRequestId")),
            stack=from_union([from_none, from_str], obj.get("stack")),
            status_code=from_union([from_none, from_int], obj.get("statusCode")),
            turn_id=from_union([from_none, from_str], obj.get("turnId")),
            url=from_union([from_none, from_str], obj.get("url")),
            retry_after_seconds=from_union([from_none, from_float], obj.get("retryAfterSeconds")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["errorType"] = from_str(self.error_type)
        result["message"] = from_str(self.message)
        if self.dlp_block is not None:
            result["dlpBlock"] = from_union([from_none, lambda x: to_enum(DlpBlockKind, x)], self.dlp_block)
        _put_optional(result, "eligibleForAutoSwitch", self.eligible_for_auto_switch, from_bool)
        _put_optional(result, "errorCode", self.error_code, from_str)
        _put_optional(result, "originatingMessageId", self.originating_message_id, from_str)
        _put_optional(result, "providerCallId", self.provider_call_id, from_str)
        _put_optional(result, "providerErrorCode", self.provider_error_code, from_str)
        _put_optional(result, "providerErrorParam", self.provider_error_param, from_str)
        _put_optional(result, "providerErrorType", self.provider_error_type, from_str)
        if self.remediation is not None:
            result["remediation"] = from_union([from_none, lambda x: to_enum(RemediationAction, x)], self.remediation)
        _put_optional(result, "serviceRequestId", self.service_request_id, from_str)
        _put_optional(result, "stack", self.stack, from_str)
        _put_optional(result, "statusCode", self.status_code, to_int)
        _put_optional(result, "turnId", self.turn_id, from_str)
        _put_optional(result, "url", self.url, from_str)
        _put_optional(result, "retryAfterSeconds", self.retry_after_seconds, to_float)
        return result


@dataclass
class SessionExtensionsAttachmentsPushedData:
    "Payload of `session.extensions.attachments_pushed` with extension-contributed attachments for the next send."
    attachments: list[Attachment]

    @staticmethod
    def from_dict(obj: Any) -> "SessionExtensionsAttachmentsPushedData":
        assert isinstance(obj, dict)
        return SessionExtensionsAttachmentsPushedData(
            attachments=from_list(_load_Attachment, obj.get("attachments")),
        )

    def to_dict(self) -> dict:
        return {"attachments": from_list(lambda x: x.to_dict(), self.attachments)}


@dataclass
class SessionExtensionsLoadedData:
    "Payload of `session.extensions_loaded` listing discovered extensions and their statuses."
    extensions: list[ExtensionsLoadedExtension]

    @staticmethod
    def from_dict(obj: Any) -> "SessionExtensionsLoadedData":
        assert isinstance(obj, dict)
        return SessionExtensionsLoadedData(
            extensions=from_list(ExtensionsLoadedExtension.from_dict, obj.get("extensions")),
        )

    def to_dict(self) -> dict:
        return {"extensions": from_list(lambda x: to_class(ExtensionsLoadedExtension, x), self.extensions)}


@dataclass
class SessionHandoffData:
    "Session handoff metadata including source, context, and repository information"
    handoff_time: datetime
    source_type: HandoffSourceType
    context: str | None = None
    host: str | None = None
    remote_session_id: str | None = None
    repository: HandoffRepository | None = None
    summary: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionHandoffData":
        assert isinstance(obj, dict)
        return SessionHandoffData(
            handoff_time=from_datetime(obj.get("handoffTime")),
            source_type=parse_enum(HandoffSourceType, obj.get("sourceType")),
            context=from_union([from_none, from_str], obj.get("context")),
            host=from_union([from_none, from_str], obj.get("host")),
            remote_session_id=from_union([from_none, from_str], obj.get("remoteSessionId")),
            repository=from_union([from_none, HandoffRepository.from_dict], obj.get("repository")),
            summary=from_union([from_none, from_str], obj.get("summary")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["handoffTime"] = to_datetime(self.handoff_time)
        result["sourceType"] = to_enum(HandoffSourceType, self.source_type)
        _put_optional(result, "context", self.context, from_str)
        _put_optional(result, "host", self.host, from_str)
        _put_optional(result, "remoteSessionId", self.remote_session_id, from_str)
        if self.repository is not None:
            result["repository"] = from_union([from_none, lambda x: to_class(HandoffRepository, x)], self.repository)
        _put_optional(result, "summary", self.summary, from_str)
        return result


@dataclass
class SessionIdleData:
    "Payload indicating the session is idle with no background agents or attached shell commands in flight"
    aborted: bool | None = None
    mode: SessionMode | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionIdleData":
        assert isinstance(obj, dict)
        return SessionIdleData(
            aborted=from_union([from_none, from_bool], obj.get("aborted")),
            mode=from_union([from_none, lambda x: parse_enum(SessionMode, x)], obj.get("mode")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        _put_optional(result, "aborted", self.aborted, from_bool)
        if self.mode is not None:
            result["mode"] = from_union([from_none, lambda x: to_enum(SessionMode, x)], self.mode)
        return result


@dataclass
class SessionIndexedSearchData:
    "Transient indexed-search status and diagnostics from the live runtime service. Never persisted or used to infer activation from session history."
    kind: SessionIndexedSearchDataKind
    added_file_count: float | None = None
    changed_file_count: float | None = None
    deleted_file_count: float | None = None
    disabled_reason: IndexedSearchDisabledReason | None = None
    eligible: bool | None = None
    error_message: str | None = None
    error_type: IndexedSearchErrorType | None = None
    exit_code: float | None = None
    file_count: float | None = None
    forced_by_env: bool | None = None
    outcome: IndexedSearchOutcome | None = None
    phase: IndexedSearchIncrementalPhase | None = None
    startup_duration_ms: float | None = None
    state: IndexedSearchState | None = None
    total_change_count: float | None = None
    total_duration_ms: float | None = None
    update_duration_ms: float | None = None
    walk_duration_ms: float | None = None
    warm_start: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionIndexedSearchData":
        assert isinstance(obj, dict)
        return SessionIndexedSearchData(
            kind=parse_enum(SessionIndexedSearchDataKind, obj.get("kind")),
            added_file_count=from_union([from_none, from_float], obj.get("addedFileCount")),
            changed_file_count=from_union([from_none, from_float], obj.get("changedFileCount")),
            deleted_file_count=from_union([from_none, from_float], obj.get("deletedFileCount")),
            disabled_reason=from_union([from_none, lambda x: parse_enum(IndexedSearchDisabledReason, x)], obj.get("disabledReason")),
            eligible=from_union([from_none, from_bool], obj.get("eligible")),
            error_message=from_union([from_none, from_str], obj.get("errorMessage")),
            error_type=from_union([from_none, lambda x: parse_enum(IndexedSearchErrorType, x)], obj.get("errorType")),
            exit_code=from_union([from_none, from_float], obj.get("exitCode")),
            file_count=from_union([from_none, from_float], obj.get("fileCount")),
            forced_by_env=from_union([from_none, from_bool], obj.get("forcedByEnv")),
            outcome=from_union([from_none, lambda x: parse_enum(IndexedSearchOutcome, x)], obj.get("outcome")),
            phase=from_union([from_none, lambda x: parse_enum(IndexedSearchIncrementalPhase, x)], obj.get("phase")),
            startup_duration_ms=from_union([from_none, from_float], obj.get("startupDurationMs")),
            state=from_union([from_none, lambda x: parse_enum(IndexedSearchState, x)], obj.get("state")),
            total_change_count=from_union([from_none, from_float], obj.get("totalChangeCount")),
            total_duration_ms=from_union([from_none, from_float], obj.get("totalDurationMs")),
            update_duration_ms=from_union([from_none, from_float], obj.get("updateDurationMs")),
            walk_duration_ms=from_union([from_none, from_float], obj.get("walkDurationMs")),
            warm_start=from_union([from_none, from_bool], obj.get("warmStart")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = to_enum(SessionIndexedSearchDataKind, self.kind)
        _put_optional(result, "addedFileCount", self.added_file_count, to_float)
        _put_optional(result, "changedFileCount", self.changed_file_count, to_float)
        _put_optional(result, "deletedFileCount", self.deleted_file_count, to_float)
        if self.disabled_reason is not None:
            result["disabledReason"] = from_union([from_none, lambda x: to_enum(IndexedSearchDisabledReason, x)], self.disabled_reason)
        _put_optional(result, "eligible", self.eligible, from_bool)
        _put_optional(result, "errorMessage", self.error_message, from_str)
        if self.error_type is not None:
            result["errorType"] = from_union([from_none, lambda x: to_enum(IndexedSearchErrorType, x)], self.error_type)
        _put_optional(result, "exitCode", self.exit_code, to_float)
        _put_optional(result, "fileCount", self.file_count, to_float)
        _put_optional(result, "forcedByEnv", self.forced_by_env, from_bool)
        if self.outcome is not None:
            result["outcome"] = from_union([from_none, lambda x: to_enum(IndexedSearchOutcome, x)], self.outcome)
        if self.phase is not None:
            result["phase"] = from_union([from_none, lambda x: to_enum(IndexedSearchIncrementalPhase, x)], self.phase)
        _put_optional(result, "startupDurationMs", self.startup_duration_ms, to_float)
        if self.state is not None:
            result["state"] = from_union([from_none, lambda x: to_enum(IndexedSearchState, x)], self.state)
        _put_optional(result, "totalChangeCount", self.total_change_count, to_float)
        _put_optional(result, "totalDurationMs", self.total_duration_ms, to_float)
        _put_optional(result, "updateDurationMs", self.update_duration_ms, to_float)
        _put_optional(result, "walkDurationMs", self.walk_duration_ms, to_float)
        _put_optional(result, "warmStart", self.warm_start, from_bool)
        return result


@dataclass
class SessionInfoData:
    "Informational message for timeline display with categorization"
    info_type: str
    message: str
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _provider_routing: Any = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _reasoning_replay_removals: list[str] | None = field(default=None, kw_only=True)
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _responses_reasoning: ResponsesReasoning | None = None
    tip: str | None = None
    url: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionInfoData":
        assert isinstance(obj, dict)
        return SessionInfoData(
            info_type=from_str(obj.get("infoType")),
            message=from_str(obj.get("message")),
            _provider_routing=obj.get("providerRouting"),
            _reasoning_replay_removals=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("reasoningReplayRemovals")),
            _responses_reasoning=from_union([from_none, ResponsesReasoning.from_dict], obj.get("responsesReasoning")),
            tip=from_union([from_none, from_str], obj.get("tip")),
            url=from_union([from_none, from_str], obj.get("url")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["infoType"] = from_str(self.info_type)
        result["message"] = from_str(self.message)
        if self._provider_routing is not None:
            result["providerRouting"] = self._provider_routing
        if self._reasoning_replay_removals is not None:
            result["reasoningReplayRemovals"] = from_union([from_none, lambda x: from_list(from_str, x)], self._reasoning_replay_removals)
        if self._responses_reasoning is not None:
            result["responsesReasoning"] = from_union([from_none, lambda x: to_class(ResponsesReasoning, x)], self._responses_reasoning)
        _put_optional(result, "tip", self.tip, from_str)
        _put_optional(result, "url", self.url, from_str)
        return result


@dataclass
class SessionJournalLinkData:
    "Links a standalone replay head to its complete preceding numbered journal archive."
    previous_file: str
    session_id: str
    version: int

    @staticmethod
    def from_dict(obj: Any) -> "SessionJournalLinkData":
        assert isinstance(obj, dict)
        return SessionJournalLinkData(
            previous_file=from_str(obj.get("previousFile")),
            session_id=from_str(obj.get("sessionId")),
            version=from_int(obj.get("version")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["previousFile"] = from_str(self.previous_file)
        result["sessionId"] = from_str(self.session_id)
        result["version"] = to_int(self.version)
        return result


@dataclass
class SessionLimitsConfig:
    "Optional session limits."
    max_ai_credits: float | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionLimitsConfig":
        assert isinstance(obj, dict)
        return SessionLimitsConfig(
            max_ai_credits=from_union([from_none, from_float], obj.get("maxAiCredits")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        _put_optional(result, "maxAiCredits", self.max_ai_credits, to_float)
        return result


@dataclass
class SessionLimitsExhaustedCompletedData:
    "Session limit exhaustion prompt completion notification."
    request_id: str
    response: SessionLimitsExhaustedResponse

    @staticmethod
    def from_dict(obj: Any) -> "SessionLimitsExhaustedCompletedData":
        assert isinstance(obj, dict)
        return SessionLimitsExhaustedCompletedData(
            request_id=from_str(obj.get("requestId")),
            response=SessionLimitsExhaustedResponse.from_dict(obj.get("response")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["requestId"] = from_str(self.request_id)
        result["response"] = to_class(SessionLimitsExhaustedResponse, self.response)
        return result


@dataclass
class SessionLimitsExhaustedRequestedData:
    "Session limit exhaustion notification requiring user action."
    max_ai_credits: float
    request_id: str
    used_ai_credits: float

    @staticmethod
    def from_dict(obj: Any) -> "SessionLimitsExhaustedRequestedData":
        assert isinstance(obj, dict)
        return SessionLimitsExhaustedRequestedData(
            max_ai_credits=from_float(obj.get("maxAiCredits")),
            request_id=from_str(obj.get("requestId")),
            used_ai_credits=from_float(obj.get("usedAiCredits")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["maxAiCredits"] = to_float(self.max_ai_credits)
        result["requestId"] = from_str(self.request_id)
        result["usedAiCredits"] = to_float(self.used_ai_credits)
        return result


@dataclass
class SessionLimitsExhaustedResponse:
    "The user's selected action for an exhausted session limit."
    action: SessionLimitsExhaustedResponseAction
    additional_ai_credits: float | None = None
    max_ai_credits: float | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionLimitsExhaustedResponse":
        assert isinstance(obj, dict)
        return SessionLimitsExhaustedResponse(
            action=parse_enum(SessionLimitsExhaustedResponseAction, obj.get("action")),
            additional_ai_credits=from_union([from_none, from_float], obj.get("additionalAiCredits")),
            max_ai_credits=from_union([from_none, from_float], obj.get("maxAiCredits")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["action"] = to_enum(SessionLimitsExhaustedResponseAction, self.action)
        _put_optional(result, "additionalAiCredits", self.additional_ai_credits, to_float)
        _put_optional(result, "maxAiCredits", self.max_ai_credits, to_float)
        return result


@dataclass
class SessionMcpServerNeedsReconnectData:
    "Payload of `session.mcp_server_needs_reconnect` identifying an MCP server whose connection must be re-established."
    server_name: str

    @staticmethod
    def from_dict(obj: Any) -> "SessionMcpServerNeedsReconnectData":
        assert isinstance(obj, dict)
        return SessionMcpServerNeedsReconnectData(
            server_name=from_str(obj.get("serverName")),
        )

    def to_dict(self) -> dict:
        return {"serverName": from_str(self.server_name)}


@dataclass
class SessionMcpServerRemovedData:
    "Payload of `session.mcp_server_removed` identifying an MCP server the graph no longer runs."
    server_name: str

    @staticmethod
    def from_dict(obj: Any) -> "SessionMcpServerRemovedData":
        assert isinstance(obj, dict)
        return SessionMcpServerRemovedData(
            server_name=from_str(obj.get("serverName")),
        )

    def to_dict(self) -> dict:
        return {"serverName": from_str(self.server_name)}


@dataclass
class SessionMcpServerStatusChangedData:
    "Payload of `session.mcp_server_status_changed` for one MCP server's status and optional failure error."
    server_name: str
    status: McpServerStatus
    config_source: str | None = None
    error: str | None = None
    error_classification: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionMcpServerStatusChangedData":
        assert isinstance(obj, dict)
        return SessionMcpServerStatusChangedData(
            server_name=from_str(obj.get("serverName")),
            status=parse_enum(McpServerStatus, obj.get("status")),
            config_source=from_union([from_none, from_str], obj.get("configSource")),
            error=from_union([from_none, from_str], obj.get("error")),
            error_classification=from_union([from_none, from_str], obj.get("errorClassification")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["serverName"] = from_str(self.server_name)
        result["status"] = to_enum(McpServerStatus, self.status)
        _put_optional(result, "configSource", self.config_source, from_str)
        _put_optional(result, "error", self.error, from_str)
        _put_optional(result, "errorClassification", self.error_classification, from_str)
        return result


@dataclass
class SessionMcpServerToolsLoadedData:
    "Payload of `session.mcp_server_tools_loaded`, emitted once per connection when an MCP server's tools first become available from tools/list or a cached snapshot. A connected server is still loading tools if this event has not fired since the server last left connected; it can precede connected when the tools come from a cached snapshot."
    server_name: str
    tool_count: int

    @staticmethod
    def from_dict(obj: Any) -> "SessionMcpServerToolsLoadedData":
        assert isinstance(obj, dict)
        return SessionMcpServerToolsLoadedData(
            server_name=from_str(obj.get("serverName")),
            tool_count=from_int(obj.get("toolCount")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["serverName"] = from_str(self.server_name)
        result["toolCount"] = to_int(self.tool_count)
        return result


@dataclass
class SessionMcpServersLoadedData:
    "Payload of `session.mcp_servers_loaded` listing MCP server status summaries."
    servers: list[McpServersLoadedServer]

    @staticmethod
    def from_dict(obj: Any) -> "SessionMcpServersLoadedData":
        assert isinstance(obj, dict)
        return SessionMcpServersLoadedData(
            servers=from_list(McpServersLoadedServer.from_dict, obj.get("servers")),
        )

    def to_dict(self) -> dict:
        return {"servers": from_list(lambda x: to_class(McpServersLoadedServer, x), self.servers)}


@dataclass
class SessionModeChangedData:
    "Agent mode change details including previous and new modes"
    new_mode: SessionMode
    previous_mode: SessionMode

    @staticmethod
    def from_dict(obj: Any) -> "SessionModeChangedData":
        assert isinstance(obj, dict)
        return SessionModeChangedData(
            new_mode=parse_enum(SessionMode, obj.get("newMode")),
            previous_mode=parse_enum(SessionMode, obj.get("previousMode")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["newMode"] = to_enum(SessionMode, self.new_mode)
        result["previousMode"] = to_enum(SessionMode, self.previous_mode)
        return result


@dataclass
class SessionModeNoticeDeliveredData:
    "Records that a mode transition notice reached the model so cache-stable mode tools can remain offered across resume."
    mode: SessionMode
    content: str | None = None
    instruction_update_persisted: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionModeNoticeDeliveredData":
        assert isinstance(obj, dict)
        return SessionModeNoticeDeliveredData(
            mode=parse_enum(SessionMode, obj.get("mode")),
            content=from_union([from_none, from_str], obj.get("content")),
            instruction_update_persisted=from_union([from_none, from_bool], obj.get("instructionUpdatePersisted")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["mode"] = to_enum(SessionMode, self.mode)
        _put_optional(result, "content", self.content, from_str)
        _put_optional(result, "instructionUpdatePersisted", self.instruction_update_persisted, from_bool)
        return result


@dataclass
class SessionModelChangeData:
    "Model change details including previous and new model identifiers"
    new_model: str
    auto_tier: AutoTier | None = None
    auto_tier_managed: bool | None = None
    cause: str | None = None
    context_tier: ContextTier | None = None
    context_tier_managed: bool | None = None
    previous_auto_tier: AutoTier | None = None
    previous_model: str | None = None
    previous_provider_id: str | None = None
    previous_reasoning_effort: str | None = None
    previous_reasoning_summary: ReasoningSummary | None = None
    previous_verbosity: Verbosity | None = None
    provider_id: str | None = None
    provider_routing: Any = None
    reasoning_effort: str | None = None
    reasoning_effort_managed: bool | None = None
    reasoning_effort_model: str | None = None
    reasoning_invalidated: bool | None = None
    reasoning_summary: ReasoningSummary | None = None
    source: ModelChangeSource | None = None
    verbosity: Verbosity | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    service_tier: ServiceTierOptions | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionModelChangeData":
        assert isinstance(obj, dict)
        return SessionModelChangeData(
            new_model=from_str(obj.get("newModel")),
            auto_tier=from_union([from_none, lambda x: parse_enum(AutoTier, x)], obj.get("autoTier")),
            auto_tier_managed=from_union([from_none, from_bool], obj.get("autoTierManaged")),
            cause=from_union([from_none, from_str], obj.get("cause")),
            context_tier=from_union([from_none, lambda x: parse_enum(ContextTier, x)], obj.get("contextTier")),
            context_tier_managed=from_union([from_none, from_bool], obj.get("contextTierManaged")),
            previous_auto_tier=from_union([from_none, lambda x: parse_enum(AutoTier, x)], obj.get("previousAutoTier")),
            previous_model=from_union([from_none, from_str], obj.get("previousModel")),
            previous_provider_id=from_union([from_none, from_str], obj.get("previousProviderId")),
            previous_reasoning_effort=from_union([from_none, from_str], obj.get("previousReasoningEffort")),
            previous_reasoning_summary=from_union([from_none, lambda x: parse_enum(ReasoningSummary, x)], obj.get("previousReasoningSummary")),
            previous_verbosity=from_union([from_none, lambda x: parse_enum(Verbosity, x)], obj.get("previousVerbosity")),
            provider_id=from_union([from_none, from_str], obj.get("providerId")),
            provider_routing=obj.get("providerRouting"),
            reasoning_effort=from_union([from_none, from_str], obj.get("reasoningEffort")),
            reasoning_effort_managed=from_union([from_none, from_bool], obj.get("reasoningEffortManaged")),
            reasoning_effort_model=from_union([from_none, from_str], obj.get("reasoningEffortModel")),
            reasoning_invalidated=from_union([from_none, from_bool], obj.get("reasoningInvalidated")),
            reasoning_summary=from_union([from_none, lambda x: parse_enum(ReasoningSummary, x)], obj.get("reasoningSummary")),
            source=from_union([from_none, lambda x: parse_enum(ModelChangeSource, x)], obj.get("source")),
            verbosity=from_union([from_none, lambda x: parse_enum(Verbosity, x)], obj.get("verbosity")),
            service_tier=from_union([from_none, ServiceTierOptions.from_dict], obj.get("serviceTier")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["newModel"] = from_str(self.new_model)
        if self.auto_tier is not None:
            result["autoTier"] = from_union([from_none, lambda x: to_enum(AutoTier, x)], self.auto_tier)
        _put_optional(result, "autoTierManaged", self.auto_tier_managed, from_bool)
        _put_optional(result, "cause", self.cause, from_str)
        if self.context_tier is not None:
            result["contextTier"] = from_union([from_none, lambda x: to_enum(ContextTier, x)], self.context_tier)
        _put_optional(result, "contextTierManaged", self.context_tier_managed, from_bool)
        if self.previous_auto_tier is not None:
            result["previousAutoTier"] = from_union([from_none, lambda x: to_enum(AutoTier, x)], self.previous_auto_tier)
        _put_optional(result, "previousModel", self.previous_model, from_str)
        _put_optional(result, "previousProviderId", self.previous_provider_id, from_str)
        _put_optional(result, "previousReasoningEffort", self.previous_reasoning_effort, from_str)
        if self.previous_reasoning_summary is not None:
            result["previousReasoningSummary"] = from_union([from_none, lambda x: to_enum(ReasoningSummary, x)], self.previous_reasoning_summary)
        if self.previous_verbosity is not None:
            result["previousVerbosity"] = from_union([from_none, lambda x: to_enum(Verbosity, x)], self.previous_verbosity)
        _put_optional(result, "providerId", self.provider_id, from_str)
        if self.provider_routing is not None:
            result["providerRouting"] = self.provider_routing
        _put_optional(result, "reasoningEffort", self.reasoning_effort, from_str)
        _put_optional(result, "reasoningEffortManaged", self.reasoning_effort_managed, from_bool)
        _put_optional(result, "reasoningEffortModel", self.reasoning_effort_model, from_str)
        _put_optional(result, "reasoningInvalidated", self.reasoning_invalidated, from_bool)
        if self.reasoning_summary is not None:
            result["reasoningSummary"] = from_union([from_none, lambda x: to_enum(ReasoningSummary, x)], self.reasoning_summary)
        if self.source is not None:
            result["source"] = from_union([from_none, lambda x: to_enum(ModelChangeSource, x)], self.source)
        if self.verbosity is not None:
            result["verbosity"] = from_union([from_none, lambda x: to_enum(Verbosity, x)], self.verbosity)
        if self.service_tier is not None:
            result["serviceTier"] = from_union([from_none, lambda x: to_class(ServiceTierOptions, x)], self.service_tier)
        return result


@dataclass
class SessionModelDeselectedData:
    "The model the user had explicitly selected is no longer available, because the host that published it withdrew it, so the session no longer has an explicit selection. The next turn resolves a default as though the user had never chosen a model. Clients should stop presenting the previous model as selected. This event is durable because resume rebuilds the selected model from the event log; without it a resumed session would restore a model its provider no longer serves. Reasoning effort, verbosity, and other session-level preferences are deliberately unchanged, because they belong to the session rather than to the model."
    previous_model: str
    reason: ModelDeselectedReason

    @staticmethod
    def from_dict(obj: Any) -> "SessionModelDeselectedData":
        assert isinstance(obj, dict)
        return SessionModelDeselectedData(
            previous_model=from_str(obj.get("previousModel")),
            reason=parse_enum(ModelDeselectedReason, obj.get("reason")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["previousModel"] = from_str(self.previous_model)
        result["reason"] = to_enum(ModelDeselectedReason, self.reason)
        return result


@dataclass
class SessionPermissionRecoveryData:
    "Authoritative snapshot of an Autopilot permission-recovery episode"
    attempts: list[PermissionRecoveryAttempt]
    episode_id: str
    max_attempts: int
    on_blocked: PermissionRecoveryOnBlocked
    reason: PermissionRecoveryReason
    status: PermissionRecoveryStatus
    owner_agent_id: str | None = None
    owner_session_id: str | None = None
    run_state: PermissionRecoveryRunState | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionPermissionRecoveryData":
        assert isinstance(obj, dict)
        return SessionPermissionRecoveryData(
            attempts=from_list(PermissionRecoveryAttempt.from_dict, obj.get("attempts")),
            episode_id=from_str(obj.get("episodeId")),
            max_attempts=from_int(obj.get("maxAttempts")),
            on_blocked=parse_enum(PermissionRecoveryOnBlocked, obj.get("onBlocked")),
            reason=parse_enum(PermissionRecoveryReason, obj.get("reason")),
            status=parse_enum(PermissionRecoveryStatus, obj.get("status")),
            owner_agent_id=from_union([from_none, from_str], obj.get("ownerAgentId")),
            owner_session_id=from_union([from_none, from_str], obj.get("ownerSessionId")),
            run_state=from_union([from_none, PermissionRecoveryRunState.from_dict], obj.get("runState")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["attempts"] = from_list(lambda x: to_class(PermissionRecoveryAttempt, x), self.attempts)
        result["episodeId"] = from_str(self.episode_id)
        result["maxAttempts"] = to_int(self.max_attempts)
        result["onBlocked"] = to_enum(PermissionRecoveryOnBlocked, self.on_blocked)
        result["reason"] = to_enum(PermissionRecoveryReason, self.reason)
        result["status"] = to_enum(PermissionRecoveryStatus, self.status)
        _put_optional(result, "ownerAgentId", self.owner_agent_id, from_str)
        _put_optional(result, "ownerSessionId", self.owner_session_id, from_str)
        if self.run_state is not None:
            result["runState"] = from_union([from_none, lambda x: to_class(PermissionRecoveryRunState, x)], self.run_state)
        return result


@dataclass
class SessionPlanChangedData:
    "Plan file operation details indicating what changed"
    operation: PlanChangedOperation

    @staticmethod
    def from_dict(obj: Any) -> "SessionPlanChangedData":
        assert isinstance(obj, dict)
        return SessionPlanChangedData(
            operation=parse_enum(PlanChangedOperation, obj.get("operation")),
        )

    def to_dict(self) -> dict:
        return {"operation": to_enum(PlanChangedOperation, self.operation)}


@dataclass
class SessionRemoteSteerableChangedData:
    "Notifies that the session's remote steering capability has changed"
    remote_steerable: bool

    @staticmethod
    def from_dict(obj: Any) -> "SessionRemoteSteerableChangedData":
        assert isinstance(obj, dict)
        return SessionRemoteSteerableChangedData(
            remote_steerable=from_bool(obj.get("remoteSteerable")),
        )

    def to_dict(self) -> dict:
        return {"remoteSteerable": from_bool(self.remote_steerable)}


@dataclass
class SessionResumeData:
    "Session resume metadata including current context and event count"
    event_count: int
    resume_time: datetime
    already_in_use: bool | None = None
    auto_tier: AutoTier | None = None
    auto_tier_managed: bool | None = None
    context: WorkingDirectoryContext | None = None
    context_tier: ContextTier | None = None
    context_tier_managed: bool | None = None
    continue_pending_work: bool | None = None
    events_file_size_bytes: int | None = None
    max_tool_turns: int | None = field(default=None, kw_only=True)
    provider_id: str | None = None
    provider_routing: Any = None
    reasoning_effort: str | None = None
    reasoning_effort_managed: bool | None = None
    reasoning_effort_model: str | None = None
    reasoning_summary: ReasoningSummary | None = None
    remote_steerable: bool | None = None
    responses_reasoning_kept: bool | None = None
    responses_reasoning_overridden: bool | None = None
    selected_model: str | None = None
    session_limits: SessionLimitsConfig | None = None
    session_was_active: bool | None = None
    verbosity: Verbosity | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    service_tier: ServiceTierOptions | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionResumeData":
        assert isinstance(obj, dict)
        return SessionResumeData(
            event_count=from_int(obj.get("eventCount")),
            resume_time=from_datetime(obj.get("resumeTime")),
            already_in_use=from_union([from_none, from_bool], obj.get("alreadyInUse")),
            auto_tier=from_union([from_none, lambda x: parse_enum(AutoTier, x)], obj.get("autoTier")),
            auto_tier_managed=from_union([from_none, from_bool], obj.get("autoTierManaged")),
            context=from_union([from_none, WorkingDirectoryContext.from_dict], obj.get("context")),
            context_tier=from_union([from_none, lambda x: parse_enum(ContextTier, x)], obj.get("contextTier")),
            context_tier_managed=from_union([from_none, from_bool], obj.get("contextTierManaged")),
            continue_pending_work=from_union([from_none, from_bool], obj.get("continuePendingWork")),
            events_file_size_bytes=from_union([from_none, from_int], obj.get("eventsFileSizeBytes")),
            max_tool_turns=from_union([from_none, from_int], obj.get("maxToolTurns")),
            provider_id=from_union([from_none, from_str], obj.get("providerId")),
            provider_routing=obj.get("providerRouting"),
            reasoning_effort=from_union([from_none, from_str], obj.get("reasoningEffort")),
            reasoning_effort_managed=from_union([from_none, from_bool], obj.get("reasoningEffortManaged")),
            reasoning_effort_model=from_union([from_none, from_str], obj.get("reasoningEffortModel")),
            reasoning_summary=from_union([from_none, lambda x: parse_enum(ReasoningSummary, x)], obj.get("reasoningSummary")),
            remote_steerable=from_union([from_none, from_bool], obj.get("remoteSteerable")),
            responses_reasoning_kept=from_union([from_none, from_bool], obj.get("responsesReasoningKept")),
            responses_reasoning_overridden=from_union([from_none, from_bool], obj.get("responsesReasoningOverridden")),
            selected_model=from_union([from_none, from_str], obj.get("selectedModel")),
            session_limits=from_union([from_none, SessionLimitsConfig.from_dict], obj.get("sessionLimits")),
            session_was_active=from_union([from_none, from_bool], obj.get("sessionWasActive")),
            verbosity=from_union([from_none, lambda x: parse_enum(Verbosity, x)], obj.get("verbosity")),
            service_tier=from_union([from_none, ServiceTierOptions.from_dict], obj.get("serviceTier")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["eventCount"] = to_int(self.event_count)
        result["resumeTime"] = to_datetime(self.resume_time)
        _put_optional(result, "alreadyInUse", self.already_in_use, from_bool)
        if self.auto_tier is not None:
            result["autoTier"] = from_union([from_none, lambda x: to_enum(AutoTier, x)], self.auto_tier)
        _put_optional(result, "autoTierManaged", self.auto_tier_managed, from_bool)
        if self.context is not None:
            result["context"] = from_union([from_none, lambda x: to_class(WorkingDirectoryContext, x)], self.context)
        if self.context_tier is not None:
            result["contextTier"] = from_union([from_none, lambda x: to_enum(ContextTier, x)], self.context_tier)
        _put_optional(result, "contextTierManaged", self.context_tier_managed, from_bool)
        _put_optional(result, "continuePendingWork", self.continue_pending_work, from_bool)
        _put_optional(result, "eventsFileSizeBytes", self.events_file_size_bytes, to_int)
        _put_optional(result, "maxToolTurns", self.max_tool_turns, to_int)
        _put_optional(result, "providerId", self.provider_id, from_str)
        if self.provider_routing is not None:
            result["providerRouting"] = self.provider_routing
        _put_optional(result, "reasoningEffort", self.reasoning_effort, from_str)
        _put_optional(result, "reasoningEffortManaged", self.reasoning_effort_managed, from_bool)
        _put_optional(result, "reasoningEffortModel", self.reasoning_effort_model, from_str)
        if self.reasoning_summary is not None:
            result["reasoningSummary"] = from_union([from_none, lambda x: to_enum(ReasoningSummary, x)], self.reasoning_summary)
        _put_optional(result, "remoteSteerable", self.remote_steerable, from_bool)
        _put_optional(result, "responsesReasoningKept", self.responses_reasoning_kept, from_bool)
        _put_optional(result, "responsesReasoningOverridden", self.responses_reasoning_overridden, from_bool)
        _put_optional(result, "selectedModel", self.selected_model, from_str)
        if self.session_limits is not None:
            result["sessionLimits"] = from_union([from_none, lambda x: to_class(SessionLimitsConfig, x)], self.session_limits)
        _put_optional(result, "sessionWasActive", self.session_was_active, from_bool)
        if self.verbosity is not None:
            result["verbosity"] = from_union([from_none, lambda x: to_enum(Verbosity, x)], self.verbosity)
        if self.service_tier is not None:
            result["serviceTier"] = from_union([from_none, lambda x: to_class(ServiceTierOptions, x)], self.service_tier)
        return result


@dataclass
class SessionSandboxStateChangedData:
    "Read-only sandbox state after a live session policy transition."
    auto_approve_bypass: bool
    config: Any
    config_source: str
    disabled_for_session: bool
    incarnation: int
    revision: int
    session_override: bool | None
    choice_revision: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionSandboxStateChangedData":
        assert isinstance(obj, dict)
        return SessionSandboxStateChangedData(
            auto_approve_bypass=from_bool(obj.get("autoApproveBypass")),
            config=obj.get("config"),
            config_source=from_str(obj.get("configSource")),
            disabled_for_session=from_bool(obj.get("disabledForSession")),
            incarnation=from_int(obj.get("incarnation")),
            revision=from_int(obj.get("revision")),
            session_override=from_union([from_none, from_bool], obj.get("sessionOverride")),
            choice_revision=from_union([from_none, from_int], obj.get("choiceRevision")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["autoApproveBypass"] = from_bool(self.auto_approve_bypass)
        result["config"] = self.config
        result["configSource"] = from_str(self.config_source)
        result["disabledForSession"] = from_bool(self.disabled_for_session)
        result["incarnation"] = to_int(self.incarnation)
        result["revision"] = to_int(self.revision)
        result["sessionOverride"] = from_union([from_none, from_bool], self.session_override)
        _put_optional(result, "choiceRevision", self.choice_revision, to_int)
        return result


@dataclass
class SessionScheduleCancelledData:
    "Scheduled prompt cancelled from the schedule manager dialog"
    id: int

    @staticmethod
    def from_dict(obj: Any) -> "SessionScheduleCancelledData":
        assert isinstance(obj, dict)
        return SessionScheduleCancelledData(
            id=from_int(obj.get("id")),
        )

    def to_dict(self) -> dict:
        return {"id": to_int(self.id)}


@dataclass
class SessionScheduleCreatedData:
    "Scheduled prompt registered via /every or /after"
    id: int
    prompt: str
    at: int | None = None
    cron: str | None = None
    display_prompt: str | None = None
    interval: timedelta | None = None
    origin: ScheduleOrigin | None = None
    recurring: bool | None = None
    self_paced: bool | None = None
    tz: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionScheduleCreatedData":
        assert isinstance(obj, dict)
        return SessionScheduleCreatedData(
            id=from_int(obj.get("id")),
            prompt=from_str(obj.get("prompt")),
            at=from_union([from_none, from_int], obj.get("at")),
            cron=from_union([from_none, from_str], obj.get("cron")),
            display_prompt=from_union([from_none, from_str], obj.get("displayPrompt")),
            interval=from_union([from_none, from_timedelta], obj.get("intervalMs")),
            origin=from_union([from_none, lambda x: parse_enum(ScheduleOrigin, x)], obj.get("origin")),
            recurring=from_union([from_none, from_bool], obj.get("recurring")),
            self_paced=from_union([from_none, from_bool], obj.get("selfPaced")),
            tz=from_union([from_none, from_str], obj.get("tz")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["id"] = to_int(self.id)
        result["prompt"] = from_str(self.prompt)
        _put_optional(result, "at", self.at, to_int)
        _put_optional(result, "cron", self.cron, from_str)
        _put_optional(result, "displayPrompt", self.display_prompt, from_str)
        _put_optional(result, "intervalMs", self.interval, to_timedelta_int)
        if self.origin is not None:
            result["origin"] = from_union([from_none, lambda x: to_enum(ScheduleOrigin, x)], self.origin)
        _put_optional(result, "recurring", self.recurring, from_bool)
        _put_optional(result, "selfPaced", self.self_paced, from_bool)
        _put_optional(result, "tz", self.tz, from_str)
        return result


@dataclass
class SessionScheduleRearmedData:
    "Self-paced schedule re-armed for its next run"
    id: int
    next_run_at: int

    @staticmethod
    def from_dict(obj: Any) -> "SessionScheduleRearmedData":
        assert isinstance(obj, dict)
        return SessionScheduleRearmedData(
            id=from_int(obj.get("id")),
            next_run_at=from_int(obj.get("nextRunAt")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["id"] = to_int(self.id)
        result["nextRunAt"] = to_int(self.next_run_at)
        return result


@dataclass
class SessionSessionLimitsChangedData:
    "Session limits update details. Null clears the limits."
    session_limits: SessionLimitsConfig | None

    @staticmethod
    def from_dict(obj: Any) -> "SessionSessionLimitsChangedData":
        assert isinstance(obj, dict)
        return SessionSessionLimitsChangedData(
            session_limits=from_union([from_none, SessionLimitsConfig.from_dict], obj.get("sessionLimits")),
        )

    def to_dict(self) -> dict:
        return {"sessionLimits": from_union([from_none, lambda x: to_class(SessionLimitsConfig, x)], self.session_limits)}


@dataclass
class SessionShutdownData:
    "Session termination metrics including usage statistics, code changes, and shutdown reason"
    code_changes: ShutdownCodeChanges
    model_metrics: dict[str, ShutdownModelMetric]
    session_start_time: int
    shutdown_type: ShutdownType
    total_api_duration: timedelta
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _accounting_snapshot: UsageGetMetricsResult | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _agent_invocation_counts: dict[str, int] | None = field(default=None, kw_only=True)
    agent_metrics: dict[str, ShutdownAgentMetric] | None = None
    conversation_tokens: int | None = None
    current_model: str | None = None
    current_tokens: int | None = None
    error_reason: str | None = None
    events_file_size_bytes: int | None = None
    provider_model_metrics: list[UsageMetricsProviderModelMetric] | None = None
    system_tokens: int | None = None
    token_details: dict[str, ShutdownTokenDetail] | None = None
    tool_definitions_tokens: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _tool_usage_request_ids: list[str] | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    total_nano_aiu: float | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _total_premium_requests: float | None = None
    usage_accounting_watermarks: dict[str, int] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionShutdownData":
        assert isinstance(obj, dict)
        return SessionShutdownData(
            code_changes=ShutdownCodeChanges.from_dict(obj.get("codeChanges")),
            model_metrics=from_dict(ShutdownModelMetric.from_dict, obj.get("modelMetrics")),
            session_start_time=from_int(obj.get("sessionStartTime")),
            shutdown_type=parse_enum(ShutdownType, obj.get("shutdownType")),
            total_api_duration=from_timedelta(obj.get("totalApiDurationMs")),
            _accounting_snapshot=from_union([from_none, UsageGetMetricsResult.from_dict], obj.get("accountingSnapshot")),
            _agent_invocation_counts=from_union([from_none, lambda x: from_dict(from_int, x)], obj.get("agentInvocationCounts")),
            agent_metrics=from_union([from_none, lambda x: from_dict(ShutdownAgentMetric.from_dict, x)], obj.get("agentMetrics")),
            conversation_tokens=from_union([from_none, from_int], obj.get("conversationTokens")),
            current_model=from_union([from_none, from_str], obj.get("currentModel")),
            current_tokens=from_union([from_none, from_int], obj.get("currentTokens")),
            error_reason=from_union([from_none, from_str], obj.get("errorReason")),
            events_file_size_bytes=from_union([from_none, from_int], obj.get("eventsFileSizeBytes")),
            provider_model_metrics=from_union([from_none, lambda x: from_list(UsageMetricsProviderModelMetric.from_dict, x)], obj.get("providerModelMetrics")),
            system_tokens=from_union([from_none, from_int], obj.get("systemTokens")),
            token_details=from_union([from_none, lambda x: from_dict(ShutdownTokenDetail.from_dict, x)], obj.get("tokenDetails")),
            tool_definitions_tokens=from_union([from_none, from_int], obj.get("toolDefinitionsTokens")),
            _tool_usage_request_ids=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("toolUsageRequestIds")),
            total_nano_aiu=from_union([from_none, from_float], obj.get("totalNanoAiu")),
            _total_premium_requests=from_union([from_none, from_float], obj.get("totalPremiumRequests")),
            usage_accounting_watermarks=from_union([from_none, lambda x: from_dict(from_int, x)], obj.get("usageAccountingWatermarks")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["codeChanges"] = to_class(ShutdownCodeChanges, self.code_changes)
        result["modelMetrics"] = from_dict(lambda x: to_class(ShutdownModelMetric, x), self.model_metrics)
        result["sessionStartTime"] = to_int(self.session_start_time)
        result["shutdownType"] = to_enum(ShutdownType, self.shutdown_type)
        result["totalApiDurationMs"] = to_timedelta_int(self.total_api_duration)
        if self._accounting_snapshot is not None:
            result["accountingSnapshot"] = from_union([from_none, lambda x: to_class(UsageGetMetricsResult, x)], self._accounting_snapshot)
        if self._agent_invocation_counts is not None:
            result["agentInvocationCounts"] = from_union([from_none, lambda x: from_dict(to_int, x)], self._agent_invocation_counts)
        if self.agent_metrics is not None:
            result["agentMetrics"] = from_union([from_none, lambda x: from_dict(lambda x: to_class(ShutdownAgentMetric, x), x)], self.agent_metrics)
        _put_optional(result, "conversationTokens", self.conversation_tokens, to_int)
        _put_optional(result, "currentModel", self.current_model, from_str)
        _put_optional(result, "currentTokens", self.current_tokens, to_int)
        _put_optional(result, "errorReason", self.error_reason, from_str)
        _put_optional(result, "eventsFileSizeBytes", self.events_file_size_bytes, to_int)
        if self.provider_model_metrics is not None:
            result["providerModelMetrics"] = from_union([from_none, lambda x: from_list(lambda x: to_class(UsageMetricsProviderModelMetric, x), x)], self.provider_model_metrics)
        _put_optional(result, "systemTokens", self.system_tokens, to_int)
        if self.token_details is not None:
            result["tokenDetails"] = from_union([from_none, lambda x: from_dict(lambda x: to_class(ShutdownTokenDetail, x), x)], self.token_details)
        _put_optional(result, "toolDefinitionsTokens", self.tool_definitions_tokens, to_int)
        if self._tool_usage_request_ids is not None:
            result["toolUsageRequestIds"] = from_union([from_none, lambda x: from_list(from_str, x)], self._tool_usage_request_ids)
        _put_optional(result, "totalNanoAiu", self.total_nano_aiu, to_float)
        _put_optional(result, "totalPremiumRequests", self._total_premium_requests, to_float)
        if self.usage_accounting_watermarks is not None:
            result["usageAccountingWatermarks"] = from_union([from_none, lambda x: from_dict(to_int, x)], self.usage_accounting_watermarks)
        return result


@dataclass
class SessionSkillsLoadedData:
    "Payload of `session.skills_loaded` listing resolved skill metadata."
    skills: list[SkillsLoadedSkill]
    errors: list[str] | None = None
    warnings: list[str] | None = None
    truncation: SkillsTruncation | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionSkillsLoadedData":
        assert isinstance(obj, dict)
        return SessionSkillsLoadedData(
            skills=from_list(SkillsLoadedSkill.from_dict, obj.get("skills")),
            errors=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("errors")),
            warnings=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("warnings")),
            truncation=from_union([from_none, SkillsTruncation.from_dict], obj.get("truncation")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["skills"] = from_list(lambda x: to_class(SkillsLoadedSkill, x), self.skills)
        if self.errors is not None:
            result["errors"] = from_union([from_none, lambda x: from_list(from_str, x)], self.errors)
        if self.warnings is not None:
            result["warnings"] = from_union([from_none, lambda x: from_list(from_str, x)], self.warnings)
        if self.truncation is not None:
            result["truncation"] = from_union([from_none, lambda x: to_class(SkillsTruncation, x)], self.truncation)
        return result


@dataclass
class SessionSnapshotRewindData:
    "Session rewind details including target event and count of removed events"
    events_removed: int
    up_to_event_id: str
    event_ids: list[str] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionSnapshotRewindData":
        assert isinstance(obj, dict)
        return SessionSnapshotRewindData(
            events_removed=from_int(obj.get("eventsRemoved")),
            up_to_event_id=from_str(obj.get("upToEventId")),
            event_ids=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("eventIds")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["eventsRemoved"] = to_int(self.events_removed)
        result["upToEventId"] = from_str(self.up_to_event_id)
        if self.event_ids is not None:
            result["eventIds"] = from_union([from_none, lambda x: from_list(from_str, x)], self.event_ids)
        return result


@dataclass
class SessionStartData:
    "Session initialization metadata including context and configuration"
    copilot_version: str
    producer: str
    session_id: str
    start_time: datetime
    version: int
    already_in_use: bool | None = None
    auto_tier: AutoTier | None = None
    auto_tier_managed: bool | None = None
    context: WorkingDirectoryContext | None = None
    context_tier: ContextTier | None = None
    context_tier_managed: bool | None = None
    detached_from_spawning_parent_session_id: str | None = None
    github_mcp_tool_config: GitHubMcpToolConfig | None = None
    max_tool_turns: int | None = field(default=None, kw_only=True)
    provider_id: str | None = None
    provider_routing: Any = None
    reasoning_effort: str | None = None
    reasoning_effort_managed: bool | None = None
    reasoning_effort_model: str | None = None
    reasoning_summary: ReasoningSummary | None = None
    remote_steerable: bool | None = None
    selected_model: str | None = None
    session_limits: SessionLimitsConfig | None = None
    verbosity: Verbosity | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    service_tier: ServiceTierOptions | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionStartData":
        assert isinstance(obj, dict)
        return SessionStartData(
            copilot_version=from_str(obj.get("copilotVersion")),
            producer=from_str(obj.get("producer")),
            session_id=from_str(obj.get("sessionId")),
            start_time=from_datetime(obj.get("startTime")),
            version=from_int(obj.get("version")),
            already_in_use=from_union([from_none, from_bool], obj.get("alreadyInUse")),
            auto_tier=from_union([from_none, lambda x: parse_enum(AutoTier, x)], obj.get("autoTier")),
            auto_tier_managed=from_union([from_none, from_bool], obj.get("autoTierManaged")),
            context=from_union([from_none, WorkingDirectoryContext.from_dict], obj.get("context")),
            context_tier=from_union([from_none, lambda x: parse_enum(ContextTier, x)], obj.get("contextTier")),
            context_tier_managed=from_union([from_none, from_bool], obj.get("contextTierManaged")),
            detached_from_spawning_parent_session_id=from_union([from_none, from_str], obj.get("detachedFromSpawningParentSessionId")),
            github_mcp_tool_config=from_union([from_none, GitHubMcpToolConfig.from_dict], obj.get("githubMcpToolConfig")),
            max_tool_turns=from_union([from_none, from_int], obj.get("maxToolTurns")),
            provider_id=from_union([from_none, from_str], obj.get("providerId")),
            provider_routing=obj.get("providerRouting"),
            reasoning_effort=from_union([from_none, from_str], obj.get("reasoningEffort")),
            reasoning_effort_managed=from_union([from_none, from_bool], obj.get("reasoningEffortManaged")),
            reasoning_effort_model=from_union([from_none, from_str], obj.get("reasoningEffortModel")),
            reasoning_summary=from_union([from_none, lambda x: parse_enum(ReasoningSummary, x)], obj.get("reasoningSummary")),
            remote_steerable=from_union([from_none, from_bool], obj.get("remoteSteerable")),
            selected_model=from_union([from_none, from_str], obj.get("selectedModel")),
            session_limits=from_union([from_none, SessionLimitsConfig.from_dict], obj.get("sessionLimits")),
            verbosity=from_union([from_none, lambda x: parse_enum(Verbosity, x)], obj.get("verbosity")),
            service_tier=from_union([from_none, ServiceTierOptions.from_dict], obj.get("serviceTier")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["copilotVersion"] = from_str(self.copilot_version)
        result["producer"] = from_str(self.producer)
        result["sessionId"] = from_str(self.session_id)
        result["startTime"] = to_datetime(self.start_time)
        result["version"] = to_int(self.version)
        _put_optional(result, "alreadyInUse", self.already_in_use, from_bool)
        if self.auto_tier is not None:
            result["autoTier"] = from_union([from_none, lambda x: to_enum(AutoTier, x)], self.auto_tier)
        _put_optional(result, "autoTierManaged", self.auto_tier_managed, from_bool)
        if self.context is not None:
            result["context"] = from_union([from_none, lambda x: to_class(WorkingDirectoryContext, x)], self.context)
        if self.context_tier is not None:
            result["contextTier"] = from_union([from_none, lambda x: to_enum(ContextTier, x)], self.context_tier)
        _put_optional(result, "contextTierManaged", self.context_tier_managed, from_bool)
        _put_optional(result, "detachedFromSpawningParentSessionId", self.detached_from_spawning_parent_session_id, from_str)
        if self.github_mcp_tool_config is not None:
            result["githubMcpToolConfig"] = from_union([from_none, lambda x: to_class(GitHubMcpToolConfig, x)], self.github_mcp_tool_config)
        _put_optional(result, "maxToolTurns", self.max_tool_turns, to_int)
        _put_optional(result, "providerId", self.provider_id, from_str)
        if self.provider_routing is not None:
            result["providerRouting"] = self.provider_routing
        _put_optional(result, "reasoningEffort", self.reasoning_effort, from_str)
        _put_optional(result, "reasoningEffortManaged", self.reasoning_effort_managed, from_bool)
        _put_optional(result, "reasoningEffortModel", self.reasoning_effort_model, from_str)
        if self.reasoning_summary is not None:
            result["reasoningSummary"] = from_union([from_none, lambda x: to_enum(ReasoningSummary, x)], self.reasoning_summary)
        _put_optional(result, "remoteSteerable", self.remote_steerable, from_bool)
        _put_optional(result, "selectedModel", self.selected_model, from_str)
        if self.session_limits is not None:
            result["sessionLimits"] = from_union([from_none, lambda x: to_class(SessionLimitsConfig, x)], self.session_limits)
        if self.verbosity is not None:
            result["verbosity"] = from_union([from_none, lambda x: to_enum(Verbosity, x)], self.verbosity)
        if self.service_tier is not None:
            result["serviceTier"] = from_union([from_none, lambda x: to_class(ServiceTierOptions, x)], self.service_tier)
        return result


@dataclass
class SessionTaskCompleteData:
    "Task completion notification with summary from the agent"
    blocked_actions: list[BlockedPermissionAction] | None = None
    blocker: TaskBlocker | None = None
    objective_id: int | None = None
    outcome: TaskCompletionOutcome | None = None
    reason: str | None = None
    success: bool | None = None
    summary: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionTaskCompleteData":
        assert isinstance(obj, dict)
        return SessionTaskCompleteData(
            blocked_actions=from_union([from_none, lambda x: from_list(BlockedPermissionAction.from_dict, x)], obj.get("blockedActions")),
            blocker=from_union([from_none, TaskBlocker.from_dict], obj.get("blocker")),
            objective_id=from_union([from_none, from_int], obj.get("objectiveId")),
            outcome=from_union([from_none, lambda x: parse_enum(TaskCompletionOutcome, x)], obj.get("outcome")),
            reason=from_union([from_none, from_str], obj.get("reason")),
            success=from_union([from_none, from_bool], obj.get("success")),
            summary=from_union([from_none, from_str], obj.get("summary")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        if self.blocked_actions is not None:
            result["blockedActions"] = from_union([from_none, lambda x: from_list(lambda x: to_class(BlockedPermissionAction, x), x)], self.blocked_actions)
        if self.blocker is not None:
            result["blocker"] = from_union([from_none, lambda x: to_class(TaskBlocker, x)], self.blocker)
        _put_optional(result, "objectiveId", self.objective_id, to_int)
        if self.outcome is not None:
            result["outcome"] = from_union([from_none, lambda x: to_enum(TaskCompletionOutcome, x)], self.outcome)
        _put_optional(result, "reason", self.reason, from_str)
        _put_optional(result, "success", self.success, from_bool)
        _put_optional(result, "summary", self.summary, from_str)
        return result


@dataclass
class SessionTitleChangedData:
    "Session title change payload containing the new display title"
    title: str

    @staticmethod
    def from_dict(obj: Any) -> "SessionTitleChangedData":
        assert isinstance(obj, dict)
        return SessionTitleChangedData(
            title=from_str(obj.get("title")),
        )

    def to_dict(self) -> dict:
        return {"title": from_str(self.title)}


@dataclass
class SessionTodosChangedData:
    "Signal-only event: the agent's todos or todo_deps table was written to. No payload — clients should call session.plan.readSqlTodosWithDependencies() to fetch the current state. Events arrive in order; clients can debounce on arrival if needed."
    @staticmethod
    def from_dict(obj: Any) -> "SessionTodosChangedData":
        assert isinstance(obj, dict)
        return SessionTodosChangedData()

    def to_dict(self) -> dict:
        return {}


@dataclass
class SessionToolsUpdatedData:
    "Payload of `session.tools_updated` identifying the model whose resolved tools were updated."
    model: str

    @staticmethod
    def from_dict(obj: Any) -> "SessionToolsUpdatedData":
        assert isinstance(obj, dict)
        return SessionToolsUpdatedData(
            model=from_str(obj.get("model")),
        )

    def to_dict(self) -> dict:
        return {"model": from_str(self.model)}


@dataclass
class SessionTruncationData:
    "Conversation truncation statistics including token counts and removed content metrics"
    messages_removed_during_truncation: int
    performed_by: str
    post_truncation_messages_length: int
    post_truncation_tokens_in_messages: int
    pre_truncation_messages_length: int
    pre_truncation_tokens_in_messages: int
    token_limit: int
    tokens_removed_during_truncation: int
    compaction_attempt_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionTruncationData":
        assert isinstance(obj, dict)
        return SessionTruncationData(
            messages_removed_during_truncation=from_int(obj.get("messagesRemovedDuringTruncation")),
            performed_by=from_str(obj.get("performedBy")),
            post_truncation_messages_length=from_int(obj.get("postTruncationMessagesLength")),
            post_truncation_tokens_in_messages=from_int(obj.get("postTruncationTokensInMessages")),
            pre_truncation_messages_length=from_int(obj.get("preTruncationMessagesLength")),
            pre_truncation_tokens_in_messages=from_int(obj.get("preTruncationTokensInMessages")),
            token_limit=from_int(obj.get("tokenLimit")),
            tokens_removed_during_truncation=from_int(obj.get("tokensRemovedDuringTruncation")),
            compaction_attempt_id=from_union([from_none, from_str], obj.get("compactionAttemptId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["messagesRemovedDuringTruncation"] = to_int(self.messages_removed_during_truncation)
        result["performedBy"] = from_str(self.performed_by)
        result["postTruncationMessagesLength"] = to_int(self.post_truncation_messages_length)
        result["postTruncationTokensInMessages"] = to_int(self.post_truncation_tokens_in_messages)
        result["preTruncationMessagesLength"] = to_int(self.pre_truncation_messages_length)
        result["preTruncationTokensInMessages"] = to_int(self.pre_truncation_tokens_in_messages)
        result["tokenLimit"] = to_int(self.token_limit)
        result["tokensRemovedDuringTruncation"] = to_int(self.tokens_removed_during_truncation)
        _put_optional(result, "compactionAttemptId", self.compaction_attempt_id, from_str)
        return result


@dataclass
class SessionUsageCheckpointData:
    "Durable session usage checkpoint for reconstructing aggregate accounting on resume"
    total_nano_aiu: float
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _accounting_snapshot: UsageGetMetricsResult | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _agent_invocation_counts: dict[str, int] | None = field(default=None, kw_only=True)
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _model_cache_state: list[_UsageCheckpointModelCacheState] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _prompt_cache_break_state: list[Any] | None = None
    provider_model_metrics: list[UsageMetricsProviderModelMetric] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _tool_usage_request_ids: list[str] | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _total_premium_requests: float | None = None
    usage_accounting_watermarks: dict[str, int] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionUsageCheckpointData":
        assert isinstance(obj, dict)
        return SessionUsageCheckpointData(
            total_nano_aiu=from_float(obj.get("totalNanoAiu")),
            _accounting_snapshot=from_union([from_none, UsageGetMetricsResult.from_dict], obj.get("accountingSnapshot")),
            _agent_invocation_counts=from_union([from_none, lambda x: from_dict(from_int, x)], obj.get("agentInvocationCounts")),
            _model_cache_state=from_union([from_none, lambda x: from_list(_UsageCheckpointModelCacheState.from_dict, x)], obj.get("modelCacheState")),
            _prompt_cache_break_state=from_union([from_none, lambda x: from_list(lambda x: x, x)], obj.get("promptCacheBreakState")),
            provider_model_metrics=from_union([from_none, lambda x: from_list(UsageMetricsProviderModelMetric.from_dict, x)], obj.get("providerModelMetrics")),
            _tool_usage_request_ids=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("toolUsageRequestIds")),
            _total_premium_requests=from_union([from_none, from_float], obj.get("totalPremiumRequests")),
            usage_accounting_watermarks=from_union([from_none, lambda x: from_dict(from_int, x)], obj.get("usageAccountingWatermarks")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["totalNanoAiu"] = to_float(self.total_nano_aiu)
        if self._accounting_snapshot is not None:
            result["accountingSnapshot"] = from_union([from_none, lambda x: to_class(UsageGetMetricsResult, x)], self._accounting_snapshot)
        if self._agent_invocation_counts is not None:
            result["agentInvocationCounts"] = from_union([from_none, lambda x: from_dict(to_int, x)], self._agent_invocation_counts)
        if self._model_cache_state is not None:
            result["modelCacheState"] = from_union([from_none, lambda x: from_list(lambda x: to_class(_UsageCheckpointModelCacheState, x), x)], self._model_cache_state)
        if self._prompt_cache_break_state is not None:
            result["promptCacheBreakState"] = from_union([from_none, lambda x: from_list(lambda x: x, x)], self._prompt_cache_break_state)
        if self.provider_model_metrics is not None:
            result["providerModelMetrics"] = from_union([from_none, lambda x: from_list(lambda x: to_class(UsageMetricsProviderModelMetric, x), x)], self.provider_model_metrics)
        if self._tool_usage_request_ids is not None:
            result["toolUsageRequestIds"] = from_union([from_none, lambda x: from_list(from_str, x)], self._tool_usage_request_ids)
        _put_optional(result, "totalPremiumRequests", self._total_premium_requests, to_float)
        if self.usage_accounting_watermarks is not None:
            result["usageAccountingWatermarks"] = from_union([from_none, lambda x: from_dict(to_int, x)], self.usage_accounting_watermarks)
        return result


@dataclass
class SessionUsageInfoData:
    "Current context window usage statistics including token and message counts"
    current_tokens: int
    messages_length: int
    token_limit: int
    conversation_tokens: int | None = None
    is_initial: bool | None = None
    system_tokens: int | None = None
    tool_definitions_tokens: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionUsageInfoData":
        assert isinstance(obj, dict)
        return SessionUsageInfoData(
            current_tokens=from_int(obj.get("currentTokens")),
            messages_length=from_int(obj.get("messagesLength")),
            token_limit=from_int(obj.get("tokenLimit")),
            conversation_tokens=from_union([from_none, from_int], obj.get("conversationTokens")),
            is_initial=from_union([from_none, from_bool], obj.get("isInitial")),
            system_tokens=from_union([from_none, from_int], obj.get("systemTokens")),
            tool_definitions_tokens=from_union([from_none, from_int], obj.get("toolDefinitionsTokens")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["currentTokens"] = to_int(self.current_tokens)
        result["messagesLength"] = to_int(self.messages_length)
        result["tokenLimit"] = to_int(self.token_limit)
        _put_optional(result, "conversationTokens", self.conversation_tokens, to_int)
        _put_optional(result, "isInitial", self.is_initial, from_bool)
        _put_optional(result, "systemTokens", self.system_tokens, to_int)
        _put_optional(result, "toolDefinitionsTokens", self.tool_definitions_tokens, to_int)
        return result


@dataclass
class SessionWarningData:
    "Warning message for timeline display with categorization"
    message: str
    warning_type: str
    originating_message_id: str | None = None
    remediation: RemediationAction | None = None
    url: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionWarningData":
        assert isinstance(obj, dict)
        return SessionWarningData(
            message=from_str(obj.get("message")),
            warning_type=from_str(obj.get("warningType")),
            originating_message_id=from_union([from_none, from_str], obj.get("originatingMessageId")),
            remediation=from_union([from_none, lambda x: parse_enum(RemediationAction, x)], obj.get("remediation")),
            url=from_union([from_none, from_str], obj.get("url")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["message"] = from_str(self.message)
        result["warningType"] = from_str(self.warning_type)
        _put_optional(result, "originatingMessageId", self.originating_message_id, from_str)
        if self.remediation is not None:
            result["remediation"] = from_union([from_none, lambda x: to_enum(RemediationAction, x)], self.remediation)
        _put_optional(result, "url", self.url, from_str)
        return result


@dataclass
class SessionWorkspaceFileChangedData:
    "Workspace file change details including path and operation type"
    operation: WorkspaceFileChangedOperation
    path: str

    @staticmethod
    def from_dict(obj: Any) -> "SessionWorkspaceFileChangedData":
        assert isinstance(obj, dict)
        return SessionWorkspaceFileChangedData(
            operation=parse_enum(WorkspaceFileChangedOperation, obj.get("operation")),
            path=from_str(obj.get("path")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["operation"] = to_enum(WorkspaceFileChangedOperation, self.operation)
        result["path"] = from_str(self.path)
        return result


@dataclass
class ShutdownAgentMetric:
    "Usage summed across invocations of one configured agent at session shutdown."
    model_metrics: dict[str, ShutdownModelMetric]
    total_api_duration: timedelta
    total_nano_aiu: float
    agent_display_name: str | None = None
    agent_name: str | None = None
    invocation_count: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ShutdownAgentMetric":
        assert isinstance(obj, dict)
        return ShutdownAgentMetric(
            model_metrics=from_dict(ShutdownModelMetric.from_dict, obj.get("modelMetrics")),
            total_api_duration=from_timedelta(obj.get("totalApiDurationMs")),
            total_nano_aiu=from_float(obj.get("totalNanoAiu")),
            agent_display_name=from_union([from_none, from_str], obj.get("agentDisplayName")),
            agent_name=from_union([from_none, from_str], obj.get("agentName")),
            invocation_count=from_union([from_none, from_int], obj.get("invocationCount")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["modelMetrics"] = from_dict(lambda x: to_class(ShutdownModelMetric, x), self.model_metrics)
        result["totalApiDurationMs"] = to_timedelta_int(self.total_api_duration)
        result["totalNanoAiu"] = to_float(self.total_nano_aiu)
        _put_optional(result, "agentDisplayName", self.agent_display_name, from_str)
        _put_optional(result, "agentName", self.agent_name, from_str)
        _put_optional(result, "invocationCount", self.invocation_count, to_int)
        return result


@dataclass
class ShutdownCodeChanges:
    "Aggregate code change metrics for the session"
    files_modified: list[str]
    lines_added: int
    lines_removed: int

    @staticmethod
    def from_dict(obj: Any) -> "ShutdownCodeChanges":
        assert isinstance(obj, dict)
        return ShutdownCodeChanges(
            files_modified=from_list(from_str, obj.get("filesModified")),
            lines_added=from_int(obj.get("linesAdded")),
            lines_removed=from_int(obj.get("linesRemoved")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["filesModified"] = from_list(from_str, self.files_modified)
        result["linesAdded"] = to_int(self.lines_added)
        result["linesRemoved"] = to_int(self.lines_removed)
        return result


@dataclass
class ShutdownModelMetric:
    "Per-model shutdown metrics with request counts, token usage, nano-AI units, and token details."
    requests: ShutdownModelMetricRequests
    usage: ShutdownModelMetricUsage
    token_details: dict[str, ShutdownModelMetricTokenDetail] | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    total_nano_aiu: float | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ShutdownModelMetric":
        assert isinstance(obj, dict)
        return ShutdownModelMetric(
            requests=ShutdownModelMetricRequests.from_dict(obj.get("requests")),
            usage=ShutdownModelMetricUsage.from_dict(obj.get("usage")),
            token_details=from_union([from_none, lambda x: from_dict(ShutdownModelMetricTokenDetail.from_dict, x)], obj.get("tokenDetails")),
            total_nano_aiu=from_union([from_none, from_float], obj.get("totalNanoAiu")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["requests"] = to_class(ShutdownModelMetricRequests, self.requests)
        result["usage"] = to_class(ShutdownModelMetricUsage, self.usage)
        if self.token_details is not None:
            result["tokenDetails"] = from_union([from_none, lambda x: from_dict(lambda x: to_class(ShutdownModelMetricTokenDetail, x), x)], self.token_details)
        _put_optional(result, "totalNanoAiu", self.total_nano_aiu, to_float)
        return result


@dataclass
class ShutdownModelMetricRequests:
    "Request count and cost metrics"
    # Experimental: this field is part of an experimental API and may change or be removed.
    cost: float | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    count: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ShutdownModelMetricRequests":
        assert isinstance(obj, dict)
        return ShutdownModelMetricRequests(
            cost=from_union([from_none, from_float], obj.get("cost")),
            count=from_union([from_none, from_int], obj.get("count")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        _put_optional(result, "cost", self.cost, to_float)
        _put_optional(result, "count", self.count, to_int)
        return result


@dataclass
class ShutdownModelMetricTokenDetail:
    "A token-type entry in a shutdown model metric, storing the accumulated token count."
    token_count: int

    @staticmethod
    def from_dict(obj: Any) -> "ShutdownModelMetricTokenDetail":
        assert isinstance(obj, dict)
        return ShutdownModelMetricTokenDetail(
            token_count=from_int(obj.get("tokenCount")),
        )

    def to_dict(self) -> dict:
        return {"tokenCount": to_int(self.token_count)}


@dataclass
class ShutdownModelMetricUsage:
    "Token usage breakdown"
    cache_read_tokens: int
    cache_write_tokens: int
    input_tokens: int
    output_tokens: int
    reasoning_tokens: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ShutdownModelMetricUsage":
        assert isinstance(obj, dict)
        return ShutdownModelMetricUsage(
            cache_read_tokens=from_int(obj.get("cacheReadTokens")),
            cache_write_tokens=from_int(obj.get("cacheWriteTokens")),
            input_tokens=from_int(obj.get("inputTokens")),
            output_tokens=from_int(obj.get("outputTokens")),
            reasoning_tokens=from_union([from_none, from_int], obj.get("reasoningTokens")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["cacheReadTokens"] = to_int(self.cache_read_tokens)
        result["cacheWriteTokens"] = to_int(self.cache_write_tokens)
        result["inputTokens"] = to_int(self.input_tokens)
        result["outputTokens"] = to_int(self.output_tokens)
        _put_optional(result, "reasoningTokens", self.reasoning_tokens, to_int)
        return result


@dataclass
class ShutdownTokenDetail:
    "A session-wide shutdown token-type entry storing the accumulated token count."
    token_count: int

    @staticmethod
    def from_dict(obj: Any) -> "ShutdownTokenDetail":
        assert isinstance(obj, dict)
        return ShutdownTokenDetail(
            token_count=from_int(obj.get("tokenCount")),
        )

    def to_dict(self) -> dict:
        return {"tokenCount": to_int(self.token_count)}


@dataclass
class SkillContextDeliveredData:
    "Exact skill context delivered to the model during a tool phase. This is not a user submission or another skill invocation."
    content: str
    source: str
    interaction_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SkillContextDeliveredData":
        assert isinstance(obj, dict)
        return SkillContextDeliveredData(
            content=from_str(obj.get("content")),
            source=from_str(obj.get("source")),
            interaction_id=from_union([from_none, from_str], obj.get("interactionId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["content"] = from_str(self.content)
        result["source"] = from_str(self.source)
        _put_optional(result, "interactionId", self.interaction_id, from_str)
        return result


@dataclass
class SkillContextDeliveredRefData:
    "Internal durable receipt that reconstructs exact model-visible skill context from earlier session content."
    content_id: str
    source: str
    interaction_id: str | None = None
    prefix: str | None = None
    suffix: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SkillContextDeliveredRefData":
        assert isinstance(obj, dict)
        return SkillContextDeliveredRefData(
            content_id=from_str(obj.get("contentId")),
            source=from_str(obj.get("source")),
            interaction_id=from_union([from_none, from_str], obj.get("interactionId")),
            prefix=from_union([from_none, from_str], obj.get("prefix")),
            suffix=from_union([from_none, from_str], obj.get("suffix")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["contentId"] = from_str(self.content_id)
        result["source"] = from_str(self.source)
        _put_optional(result, "interactionId", self.interaction_id, from_str)
        _put_optional(result, "prefix", self.prefix, from_str)
        _put_optional(result, "suffix", self.suffix, from_str)
        return result


@dataclass
class SkillInvokedData:
    "Skill invocation details including content, allowed tools, and plugin metadata"
    content: str
    name: str
    path: str
    allowed_tools: list[str] | None = None
    arguments: str | None = None
    description: str | None = None
    disable_model_invocation: bool | None = None
    invoked_at_turn: int | None = None
    mcp_meta: Any = None
    mcp_origin: Any = None
    model: str | None = None
    plugin_name: str | None = None
    plugin_version: str | None = None
    source: str | None = None
    trigger: SkillInvokedTrigger | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SkillInvokedData":
        assert isinstance(obj, dict)
        return SkillInvokedData(
            content=from_str(obj.get("content")),
            name=from_str(obj.get("name")),
            path=from_str(obj.get("path")),
            allowed_tools=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("allowedTools")),
            arguments=from_union([from_none, from_str], obj.get("arguments")),
            description=from_union([from_none, from_str], obj.get("description")),
            disable_model_invocation=from_union([from_none, from_bool], obj.get("disableModelInvocation")),
            invoked_at_turn=from_union([from_none, from_int], obj.get("invokedAtTurn")),
            mcp_meta=obj.get("mcpMeta"),
            mcp_origin=obj.get("mcpOrigin"),
            model=from_union([from_none, from_str], obj.get("model")),
            plugin_name=from_union([from_none, from_str], obj.get("pluginName")),
            plugin_version=from_union([from_none, from_str], obj.get("pluginVersion")),
            source=from_union([from_none, from_str], obj.get("source")),
            trigger=from_union([from_none, lambda x: parse_enum(SkillInvokedTrigger, x)], obj.get("trigger")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["content"] = from_str(self.content)
        result["name"] = from_str(self.name)
        result["path"] = from_str(self.path)
        if self.allowed_tools is not None:
            result["allowedTools"] = from_union([from_none, lambda x: from_list(from_str, x)], self.allowed_tools)
        _put_optional(result, "arguments", self.arguments, from_str)
        _put_optional(result, "description", self.description, from_str)
        _put_optional(result, "disableModelInvocation", self.disable_model_invocation, from_bool)
        _put_optional(result, "invokedAtTurn", self.invoked_at_turn, to_int)
        if self.mcp_meta is not None:
            result["mcpMeta"] = self.mcp_meta
        if self.mcp_origin is not None:
            result["mcpOrigin"] = self.mcp_origin
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "pluginName", self.plugin_name, from_str)
        _put_optional(result, "pluginVersion", self.plugin_version, from_str)
        _put_optional(result, "source", self.source, from_str)
        if self.trigger is not None:
            result["trigger"] = from_union([from_none, lambda x: to_enum(SkillInvokedTrigger, x)], self.trigger)
        return result


@dataclass
class SkillInvokedRefData:
    "Internal durable skill invocation receipt whose content resolves from an earlier inline skill event in the same session."
    content_id: str
    content_length: int
    name: str
    path: str
    allowed_tools: list[str] | None = None
    arguments: str | None = None
    description: str | None = None
    disable_model_invocation: bool | None = None
    invoked_at_turn: int | None = None
    mcp_meta: Any = None
    mcp_origin: Any = None
    model: str | None = None
    plugin_name: str | None = None
    plugin_version: str | None = None
    source: str | None = None
    trigger: SkillInvokedTrigger | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SkillInvokedRefData":
        assert isinstance(obj, dict)
        return SkillInvokedRefData(
            content_id=from_str(obj.get("contentId")),
            content_length=from_int(obj.get("contentLength")),
            name=from_str(obj.get("name")),
            path=from_str(obj.get("path")),
            allowed_tools=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("allowedTools")),
            arguments=from_union([from_none, from_str], obj.get("arguments")),
            description=from_union([from_none, from_str], obj.get("description")),
            disable_model_invocation=from_union([from_none, from_bool], obj.get("disableModelInvocation")),
            invoked_at_turn=from_union([from_none, from_int], obj.get("invokedAtTurn")),
            mcp_meta=obj.get("mcpMeta"),
            mcp_origin=obj.get("mcpOrigin"),
            model=from_union([from_none, from_str], obj.get("model")),
            plugin_name=from_union([from_none, from_str], obj.get("pluginName")),
            plugin_version=from_union([from_none, from_str], obj.get("pluginVersion")),
            source=from_union([from_none, from_str], obj.get("source")),
            trigger=from_union([from_none, lambda x: parse_enum(SkillInvokedTrigger, x)], obj.get("trigger")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["contentId"] = from_str(self.content_id)
        result["contentLength"] = to_int(self.content_length)
        result["name"] = from_str(self.name)
        result["path"] = from_str(self.path)
        if self.allowed_tools is not None:
            result["allowedTools"] = from_union([from_none, lambda x: from_list(from_str, x)], self.allowed_tools)
        _put_optional(result, "arguments", self.arguments, from_str)
        _put_optional(result, "description", self.description, from_str)
        _put_optional(result, "disableModelInvocation", self.disable_model_invocation, from_bool)
        _put_optional(result, "invokedAtTurn", self.invoked_at_turn, to_int)
        if self.mcp_meta is not None:
            result["mcpMeta"] = self.mcp_meta
        if self.mcp_origin is not None:
            result["mcpOrigin"] = self.mcp_origin
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "pluginName", self.plugin_name, from_str)
        _put_optional(result, "pluginVersion", self.plugin_version, from_str)
        _put_optional(result, "source", self.source, from_str)
        if self.trigger is not None:
            result["trigger"] = from_union([from_none, lambda x: to_enum(SkillInvokedTrigger, x)], self.trigger)
        return result


@dataclass
class SkillsLoadedSkill:
    "A single resolved skill in `session.skills_loaded`, including source, invocability, enabled state, path, and argument hint."
    description: str
    enabled: bool
    name: str
    source: SkillSource
    user_invocable: bool
    argument_hint: str | None = None
    command_name: str | None = None
    declared_name: str | None = None
    mcp_origin: McpSkillOrigin | None = None
    path: str | None = None
    truncated: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SkillsLoadedSkill":
        assert isinstance(obj, dict)
        return SkillsLoadedSkill(
            description=from_str(obj.get("description")),
            enabled=from_bool(obj.get("enabled")),
            name=from_str(obj.get("name")),
            source=parse_enum(SkillSource, obj.get("source")),
            user_invocable=from_bool(obj.get("userInvocable")),
            argument_hint=from_union([from_none, from_str], obj.get("argumentHint")),
            command_name=from_union([from_none, from_str], obj.get("commandName")),
            declared_name=from_union([from_none, from_str], obj.get("declaredName")),
            mcp_origin=from_union([from_none, McpSkillOrigin.from_dict], obj.get("mcpOrigin")),
            path=from_union([from_none, from_str], obj.get("path")),
            truncated=from_union([from_none, from_bool], obj.get("truncated")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["description"] = from_str(self.description)
        result["enabled"] = from_bool(self.enabled)
        result["name"] = from_str(self.name)
        result["source"] = to_enum(SkillSource, self.source)
        result["userInvocable"] = from_bool(self.user_invocable)
        _put_optional(result, "argumentHint", self.argument_hint, from_str)
        _put_optional(result, "commandName", self.command_name, from_str)
        _put_optional(result, "declaredName", self.declared_name, from_str)
        if self.mcp_origin is not None:
            result["mcpOrigin"] = from_union([from_none, lambda x: to_class(McpSkillOrigin, x)], self.mcp_origin)
        _put_optional(result, "path", self.path, from_str)
        _put_optional(result, "truncated", self.truncated, from_bool)
        return result


@dataclass
class SkillsTruncation:
    "Prompt-budget truncation summary when active model-invocable skills exceed `SKILL_CHAR_BUDGET`."
    char_budget: int
    total_chars: int
    truncated_count: int

    @staticmethod
    def from_dict(obj: Any) -> "SkillsTruncation":
        assert isinstance(obj, dict)
        return SkillsTruncation(
            char_budget=from_int(obj.get("charBudget")),
            total_chars=from_int(obj.get("totalChars")),
            truncated_count=from_int(obj.get("truncatedCount")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["charBudget"] = to_int(self.char_budget)
        result["totalChars"] = to_int(self.total_chars)
        result["truncatedCount"] = to_int(self.truncated_count)
        return result


@dataclass
class SubagentCompletedData:
    "Sub-agent completion details for successful execution"
    agent_display_name: str
    agent_name: str
    tool_call_id: str
    cancelled: bool | None = None
    configured_model_matches_actual: bool | None = None
    configured_model_preference: str | None = None
    duration: timedelta | None = None
    explicit_model_matches_preference: bool | None = None
    explicit_model_override: str | None = None
    first_dispatched_model: str | None = None
    interaction_id: str | None = None
    model: str | None = None
    model_override_reason: str | None = None
    model_selection_source: SubagentModelSelectionSource | None = None
    total_tokens: int | None = None
    total_tool_calls: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SubagentCompletedData":
        assert isinstance(obj, dict)
        return SubagentCompletedData(
            agent_display_name=from_str(obj.get("agentDisplayName")),
            agent_name=from_str(obj.get("agentName")),
            tool_call_id=from_str(obj.get("toolCallId")),
            cancelled=from_union([from_none, from_bool], obj.get("cancelled")),
            configured_model_matches_actual=from_union([from_none, from_bool], obj.get("configuredModelMatchesActual")),
            configured_model_preference=from_union([from_none, from_str], obj.get("configuredModelPreference")),
            duration=from_union([from_none, from_timedelta], obj.get("durationMs")),
            explicit_model_matches_preference=from_union([from_none, from_bool], obj.get("explicitModelMatchesPreference")),
            explicit_model_override=from_union([from_none, from_str], obj.get("explicitModelOverride")),
            first_dispatched_model=from_union([from_none, from_str], obj.get("firstDispatchedModel")),
            interaction_id=from_union([from_none, from_str], obj.get("interactionId")),
            model=from_union([from_none, from_str], obj.get("model")),
            model_override_reason=from_union([from_none, from_str], obj.get("modelOverrideReason")),
            model_selection_source=from_union([from_none, lambda x: parse_enum(SubagentModelSelectionSource, x)], obj.get("modelSelectionSource")),
            total_tokens=from_union([from_none, from_int], obj.get("totalTokens")),
            total_tool_calls=from_union([from_none, from_int], obj.get("totalToolCalls")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["agentDisplayName"] = from_str(self.agent_display_name)
        result["agentName"] = from_str(self.agent_name)
        result["toolCallId"] = from_str(self.tool_call_id)
        _put_optional(result, "cancelled", self.cancelled, from_bool)
        _put_optional(result, "configuredModelMatchesActual", self.configured_model_matches_actual, from_bool)
        _put_optional(result, "configuredModelPreference", self.configured_model_preference, from_str)
        _put_optional(result, "durationMs", self.duration, to_timedelta_int)
        _put_optional(result, "explicitModelMatchesPreference", self.explicit_model_matches_preference, from_bool)
        _put_optional(result, "explicitModelOverride", self.explicit_model_override, from_str)
        _put_optional(result, "firstDispatchedModel", self.first_dispatched_model, from_str)
        _put_optional(result, "interactionId", self.interaction_id, from_str)
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "modelOverrideReason", self.model_override_reason, from_str)
        if self.model_selection_source is not None:
            result["modelSelectionSource"] = from_union([from_none, lambda x: to_enum(SubagentModelSelectionSource, x)], self.model_selection_source)
        _put_optional(result, "totalTokens", self.total_tokens, to_int)
        _put_optional(result, "totalToolCalls", self.total_tool_calls, to_int)
        return result


@dataclass
class SubagentConfiguredData:
    "Resolved runtime configuration for a configured sub-agent"
    model: str
    multi_turn: bool
    context_tier: str | None = None
    reasoning_effort: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SubagentConfiguredData":
        assert isinstance(obj, dict)
        return SubagentConfiguredData(
            model=from_str(obj.get("model")),
            multi_turn=from_bool(obj.get("multiTurn")),
            context_tier=from_union([from_none, from_str], obj.get("contextTier")),
            reasoning_effort=from_union([from_none, from_str], obj.get("reasoningEffort")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["model"] = from_str(self.model)
        result["multiTurn"] = from_bool(self.multi_turn)
        _put_optional(result, "contextTier", self.context_tier, from_str)
        _put_optional(result, "reasoningEffort", self.reasoning_effort, from_str)
        return result


@dataclass
class SubagentDeselectedData:
    "Empty payload; the event signals that the custom agent was deselected, returning to the default agent"
    @staticmethod
    def from_dict(obj: Any) -> "SubagentDeselectedData":
        assert isinstance(obj, dict)
        return SubagentDeselectedData()

    def to_dict(self) -> dict:
        return {}


@dataclass
class SubagentFailedData:
    "Sub-agent failure details including error message and agent information"
    agent_display_name: str
    agent_name: str
    error: str
    tool_call_id: str
    configured_model_matches_actual: bool | None = None
    configured_model_preference: str | None = None
    duration: timedelta | None = None
    explicit_model_matches_preference: bool | None = None
    explicit_model_override: str | None = None
    first_dispatched_model: str | None = None
    interaction_id: str | None = None
    model: str | None = None
    model_override_reason: str | None = None
    model_selection_source: SubagentModelSelectionSource | None = None
    total_tokens: int | None = None
    total_tool_calls: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SubagentFailedData":
        assert isinstance(obj, dict)
        return SubagentFailedData(
            agent_display_name=from_str(obj.get("agentDisplayName")),
            agent_name=from_str(obj.get("agentName")),
            error=from_str(obj.get("error")),
            tool_call_id=from_str(obj.get("toolCallId")),
            configured_model_matches_actual=from_union([from_none, from_bool], obj.get("configuredModelMatchesActual")),
            configured_model_preference=from_union([from_none, from_str], obj.get("configuredModelPreference")),
            duration=from_union([from_none, from_timedelta], obj.get("durationMs")),
            explicit_model_matches_preference=from_union([from_none, from_bool], obj.get("explicitModelMatchesPreference")),
            explicit_model_override=from_union([from_none, from_str], obj.get("explicitModelOverride")),
            first_dispatched_model=from_union([from_none, from_str], obj.get("firstDispatchedModel")),
            interaction_id=from_union([from_none, from_str], obj.get("interactionId")),
            model=from_union([from_none, from_str], obj.get("model")),
            model_override_reason=from_union([from_none, from_str], obj.get("modelOverrideReason")),
            model_selection_source=from_union([from_none, lambda x: parse_enum(SubagentModelSelectionSource, x)], obj.get("modelSelectionSource")),
            total_tokens=from_union([from_none, from_int], obj.get("totalTokens")),
            total_tool_calls=from_union([from_none, from_int], obj.get("totalToolCalls")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["agentDisplayName"] = from_str(self.agent_display_name)
        result["agentName"] = from_str(self.agent_name)
        result["error"] = from_str(self.error)
        result["toolCallId"] = from_str(self.tool_call_id)
        _put_optional(result, "configuredModelMatchesActual", self.configured_model_matches_actual, from_bool)
        _put_optional(result, "configuredModelPreference", self.configured_model_preference, from_str)
        _put_optional(result, "durationMs", self.duration, to_timedelta_int)
        _put_optional(result, "explicitModelMatchesPreference", self.explicit_model_matches_preference, from_bool)
        _put_optional(result, "explicitModelOverride", self.explicit_model_override, from_str)
        _put_optional(result, "firstDispatchedModel", self.first_dispatched_model, from_str)
        _put_optional(result, "interactionId", self.interaction_id, from_str)
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "modelOverrideReason", self.model_override_reason, from_str)
        if self.model_selection_source is not None:
            result["modelSelectionSource"] = from_union([from_none, lambda x: to_enum(SubagentModelSelectionSource, x)], self.model_selection_source)
        _put_optional(result, "totalTokens", self.total_tokens, to_int)
        _put_optional(result, "totalToolCalls", self.total_tool_calls, to_int)
        return result


@dataclass
class SubagentSelectedData:
    "Custom agent selection details including name and available tools"
    agent_display_name: str
    agent_name: str
    tools: list[str] | None

    @staticmethod
    def from_dict(obj: Any) -> "SubagentSelectedData":
        assert isinstance(obj, dict)
        return SubagentSelectedData(
            agent_display_name=from_str(obj.get("agentDisplayName")),
            agent_name=from_str(obj.get("agentName")),
            tools=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("tools")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["agentDisplayName"] = from_str(self.agent_display_name)
        result["agentName"] = from_str(self.agent_name)
        result["tools"] = from_union([from_none, lambda x: from_list(from_str, x)], self.tools)
        return result


@dataclass
class SubagentStartedData:
    "Sub-agent startup details including parent tool call and agent information"
    agent_description: str
    agent_display_name: str
    agent_name: str
    tool_call_id: str
    agent_type: str | None = None
    execution_mode: str | None = None
    interaction_id: str | None = None
    model: str | None = None
    model_selection_source: SubagentModelSelectionSource | None = None
    parent_id: str | None = None
    resumable: bool | None = None
    task_model_source: SubagentTaskModelSource | None = None
    workflow_run_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SubagentStartedData":
        assert isinstance(obj, dict)
        return SubagentStartedData(
            agent_description=from_str(obj.get("agentDescription")),
            agent_display_name=from_str(obj.get("agentDisplayName")),
            agent_name=from_str(obj.get("agentName")),
            tool_call_id=from_str(obj.get("toolCallId")),
            agent_type=from_union([from_none, from_str], obj.get("agentType")),
            execution_mode=from_union([from_none, from_str], obj.get("executionMode")),
            interaction_id=from_union([from_none, from_str], obj.get("interactionId")),
            model=from_union([from_none, from_str], obj.get("model")),
            model_selection_source=from_union([from_none, lambda x: parse_enum(SubagentModelSelectionSource, x)], obj.get("modelSelectionSource")),
            parent_id=from_union([from_none, from_str], obj.get("parentId")),
            resumable=from_union([from_none, from_bool], obj.get("resumable")),
            task_model_source=from_union([from_none, lambda x: parse_enum(SubagentTaskModelSource, x)], obj.get("taskModelSource")),
            workflow_run_id=from_union([from_none, from_str], obj.get("workflowRunId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["agentDescription"] = from_str(self.agent_description)
        result["agentDisplayName"] = from_str(self.agent_display_name)
        result["agentName"] = from_str(self.agent_name)
        result["toolCallId"] = from_str(self.tool_call_id)
        _put_optional(result, "agentType", self.agent_type, from_str)
        _put_optional(result, "executionMode", self.execution_mode, from_str)
        _put_optional(result, "interactionId", self.interaction_id, from_str)
        _put_optional(result, "model", self.model, from_str)
        if self.model_selection_source is not None:
            result["modelSelectionSource"] = from_union([from_none, lambda x: to_enum(SubagentModelSelectionSource, x)], self.model_selection_source)
        _put_optional(result, "parentId", self.parent_id, from_str)
        _put_optional(result, "resumable", self.resumable, from_bool)
        if self.task_model_source is not None:
            result["taskModelSource"] = from_union([from_none, lambda x: to_enum(SubagentTaskModelSource, x)], self.task_model_source)
        _put_optional(result, "workflowRunId", self.workflow_run_id, from_str)
        return result


@dataclass
class SystemMessageContentBlock:
    "One persisted structured system-message block and its cache intent"
    content: str
    cache_breakpoint: bool | None = None
    is_static: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SystemMessageContentBlock":
        assert isinstance(obj, dict)
        return SystemMessageContentBlock(
            content=from_str(obj.get("content")),
            cache_breakpoint=from_union([from_none, from_bool], obj.get("cacheBreakpoint")),
            is_static=from_union([from_none, from_bool], obj.get("isStatic")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["content"] = from_str(self.content)
        _put_optional(result, "cacheBreakpoint", self.cache_breakpoint, from_bool)
        _put_optional(result, "isStatic", self.is_static, from_bool)
        return result


@dataclass
class SystemMessageData:
    "System/developer instruction content with role and optional template metadata"
    content: str
    role: SystemMessageRole
    content_blocks: list[SystemMessageContentBlock] | None = None
    interaction_id: str | None = None
    metadata: SystemMessageMetadata | None = None
    name: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SystemMessageData":
        assert isinstance(obj, dict)
        return SystemMessageData(
            content=from_str(obj.get("content")),
            role=parse_enum(SystemMessageRole, obj.get("role")),
            content_blocks=from_union([from_none, lambda x: from_list(SystemMessageContentBlock.from_dict, x)], obj.get("contentBlocks")),
            interaction_id=from_union([from_none, from_str], obj.get("interactionId")),
            metadata=from_union([from_none, SystemMessageMetadata.from_dict], obj.get("metadata")),
            name=from_union([from_none, from_str], obj.get("name")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["content"] = from_str(self.content)
        result["role"] = to_enum(SystemMessageRole, self.role)
        if self.content_blocks is not None:
            result["contentBlocks"] = from_union([from_none, lambda x: from_list(lambda x: to_class(SystemMessageContentBlock, x), x)], self.content_blocks)
        _put_optional(result, "interactionId", self.interaction_id, from_str)
        if self.metadata is not None:
            result["metadata"] = from_union([from_none, lambda x: to_class(SystemMessageMetadata, x)], self.metadata)
        _put_optional(result, "name", self.name, from_str)
        return result


@dataclass
class SystemMessageMetadata:
    "Metadata about the prompt template and its construction"
    prompt_version: str | None = None
    variables: dict[str, Any] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SystemMessageMetadata":
        assert isinstance(obj, dict)
        return SystemMessageMetadata(
            prompt_version=from_union([from_none, from_str], obj.get("promptVersion")),
            variables=from_union([from_none, lambda x: from_dict(lambda x: x, x)], obj.get("variables")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        _put_optional(result, "promptVersion", self.prompt_version, from_str)
        if self.variables is not None:
            result["variables"] = from_union([from_none, lambda x: from_dict(lambda x: x, x)], self.variables)
        return result


@dataclass
class SystemNotificationAgentCompleted:
    "System notification metadata for a background agent that completed or failed, including agent ID, type, status, description, and prompt."
    agent_id: str
    agent_type: str
    status: SystemNotificationAgentCompletedStatus
    type: ClassVar[str] = "agent_completed"
    description: str | None = None
    display_name: str | None = None
    prompt: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SystemNotificationAgentCompleted":
        assert isinstance(obj, dict)
        return SystemNotificationAgentCompleted(
            agent_id=from_str(obj.get("agentId")),
            agent_type=from_str(obj.get("agentType")),
            status=parse_enum(SystemNotificationAgentCompletedStatus, obj.get("status")),
            description=from_union([from_none, from_str], obj.get("description")),
            display_name=from_union([from_none, from_str], obj.get("displayName")),
            prompt=from_union([from_none, from_str], obj.get("prompt")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["agentId"] = from_str(self.agent_id)
        result["agentType"] = from_str(self.agent_type)
        result["status"] = to_enum(SystemNotificationAgentCompletedStatus, self.status)
        result["type"] = self.type
        _put_optional(result, "description", self.description, from_str)
        _put_optional(result, "displayName", self.display_name, from_str)
        _put_optional(result, "prompt", self.prompt, from_str)
        return result


@dataclass
class SystemNotificationAgentIdle:
    "System notification metadata for a background agent that became idle, including agent ID, type, and description."
    agent_id: str
    agent_type: str
    type: ClassVar[str] = "agent_idle"
    description: str | None = None
    display_name: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SystemNotificationAgentIdle":
        assert isinstance(obj, dict)
        return SystemNotificationAgentIdle(
            agent_id=from_str(obj.get("agentId")),
            agent_type=from_str(obj.get("agentType")),
            description=from_union([from_none, from_str], obj.get("description")),
            display_name=from_union([from_none, from_str], obj.get("displayName")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["agentId"] = from_str(self.agent_id)
        result["agentType"] = from_str(self.agent_type)
        result["type"] = self.type
        _put_optional(result, "description", self.description, from_str)
        _put_optional(result, "displayName", self.display_name, from_str)
        return result


@dataclass
class SystemNotificationData:
    "System-generated notification for runtime events like background task completion"
    content: str
    kind: SystemNotification
    causal_dependencies: list[str] | None = None
    responses_reasoning: ResponsesReasoning | None = None
    responses_text_format: ResponsesTextFormat | None = field(default=None, kw_only=True)

    @staticmethod
    def from_dict(obj: Any) -> "SystemNotificationData":
        assert isinstance(obj, dict)
        return SystemNotificationData(
            content=from_str(obj.get("content")),
            kind=_load_SystemNotification(obj.get("kind")),
            causal_dependencies=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("causalDependencies")),
            responses_reasoning=from_union([from_none, ResponsesReasoning.from_dict], obj.get("responsesReasoning")),
            responses_text_format=from_union([from_none, ResponsesTextFormat.from_dict], obj.get("responsesTextFormat")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["content"] = from_str(self.content)
        result["kind"] = self.kind.to_dict()
        if self.causal_dependencies is not None:
            result["causalDependencies"] = from_union([from_none, lambda x: from_list(from_str, x)], self.causal_dependencies)
        if self.responses_reasoning is not None:
            result["responsesReasoning"] = from_union([from_none, lambda x: to_class(ResponsesReasoning, x)], self.responses_reasoning)
        if self.responses_text_format is not None:
            result["responsesTextFormat"] = from_union([from_none, lambda x: to_class(ResponsesTextFormat, x)], self.responses_text_format)
        return result


@dataclass
class SystemNotificationInstructionDiscovered:
    "System notification metadata for an instruction file discovered during tool access, including source, trigger file, and tool."
    source_path: str
    trigger_file: str
    trigger_tool: str
    type: ClassVar[str] = "instruction_discovered"
    description: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SystemNotificationInstructionDiscovered":
        assert isinstance(obj, dict)
        return SystemNotificationInstructionDiscovered(
            source_path=from_str(obj.get("sourcePath")),
            trigger_file=from_str(obj.get("triggerFile")),
            trigger_tool=from_str(obj.get("triggerTool")),
            description=from_union([from_none, from_str], obj.get("description")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["sourcePath"] = from_str(self.source_path)
        result["triggerFile"] = from_str(self.trigger_file)
        result["triggerTool"] = from_str(self.trigger_tool)
        result["type"] = self.type
        _put_optional(result, "description", self.description, from_str)
        return result


@dataclass
class SystemNotificationNewInboxMessage:
    "System notification metadata for a new inbox message, including entry ID, sender details, and summary."
    entry_id: str
    sender_name: str
    sender_type: str
    summary: str
    type: ClassVar[str] = "new_inbox_message"

    @staticmethod
    def from_dict(obj: Any) -> "SystemNotificationNewInboxMessage":
        assert isinstance(obj, dict)
        return SystemNotificationNewInboxMessage(
            entry_id=from_str(obj.get("entryId")),
            sender_name=from_str(obj.get("senderName")),
            sender_type=from_str(obj.get("senderType")),
            summary=from_str(obj.get("summary")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["entryId"] = from_str(self.entry_id)
        result["senderName"] = from_str(self.sender_name)
        result["senderType"] = from_str(self.sender_type)
        result["summary"] = from_str(self.summary)
        result["type"] = self.type
        return result


@dataclass
class SystemNotificationShellCompleted:
    "System notification metadata for a shell session that completed, including shell ID, optional exit code, and description."
    shell_id: str
    type: ClassVar[str] = "shell_completed"
    description: str | None = None
    exit_code: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SystemNotificationShellCompleted":
        assert isinstance(obj, dict)
        return SystemNotificationShellCompleted(
            shell_id=from_str(obj.get("shellId")),
            description=from_union([from_none, from_str], obj.get("description")),
            exit_code=from_union([from_none, from_int], obj.get("exitCode")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["shellId"] = from_str(self.shell_id)
        result["type"] = self.type
        _put_optional(result, "description", self.description, from_str)
        _put_optional(result, "exitCode", self.exit_code, to_int)
        return result


@dataclass
class SystemNotificationShellDetachedCompleted:
    "System notification metadata for a detached shell session that completed, including shell ID and description."
    shell_id: str
    type: ClassVar[str] = "shell_detached_completed"
    description: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SystemNotificationShellDetachedCompleted":
        assert isinstance(obj, dict)
        return SystemNotificationShellDetachedCompleted(
            shell_id=from_str(obj.get("shellId")),
            description=from_union([from_none, from_str], obj.get("description")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["shellId"] = from_str(self.shell_id)
        result["type"] = self.type
        _put_optional(result, "description", self.description, from_str)
        return result


@dataclass
class SystemNotificationUnclassified:
    "System notification metadata from an external host that does not match a runtime-owned notification kind."
    type: ClassVar[str] = "unclassified"
    metadata: Any = None

    @staticmethod
    def from_dict(obj: Any) -> "SystemNotificationUnclassified":
        assert isinstance(obj, dict)
        return SystemNotificationUnclassified(
            metadata=obj.get("metadata"),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["type"] = self.type
        if self.metadata is not None:
            result["metadata"] = self.metadata
        return result


@dataclass
class SystemNotificationWorkflowCompleted:
    "System notification metadata for a workflow execution attempt that reached a terminal state."
    attempt: int
    consumed_nano_aiu: int
    consumed_subagents: int
    elapsed_ms: int
    run_id: str
    status: SystemNotificationWorkflowCompletedStatus
    type: ClassVar[str] = "workflow_completed"
    workflow_name: str
    failure: Any = None
    pause_info: SystemNotificationWorkflowPauseInfo | None = None
    result_preview: str | None = None
    retry_guidance: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SystemNotificationWorkflowCompleted":
        assert isinstance(obj, dict)
        return SystemNotificationWorkflowCompleted(
            attempt=from_int(obj.get("attempt")),
            consumed_nano_aiu=from_int(obj.get("consumedNanoAiu")),
            consumed_subagents=from_int(obj.get("consumedSubagents")),
            elapsed_ms=from_int(obj.get("elapsedMs")),
            run_id=from_str(obj.get("runId")),
            status=parse_enum(SystemNotificationWorkflowCompletedStatus, obj.get("status")),
            workflow_name=from_str(obj.get("workflowName")),
            failure=obj.get("failure"),
            pause_info=from_union([from_none, SystemNotificationWorkflowPauseInfo.from_dict], obj.get("pauseInfo")),
            result_preview=from_union([from_none, from_str], obj.get("resultPreview")),
            retry_guidance=from_union([from_none, from_str], obj.get("retryGuidance")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["attempt"] = to_int(self.attempt)
        result["consumedNanoAiu"] = to_int(self.consumed_nano_aiu)
        result["consumedSubagents"] = to_int(self.consumed_subagents)
        result["elapsedMs"] = to_int(self.elapsed_ms)
        result["runId"] = from_str(self.run_id)
        result["status"] = to_enum(SystemNotificationWorkflowCompletedStatus, self.status)
        result["type"] = self.type
        result["workflowName"] = from_str(self.workflow_name)
        if self.failure is not None:
            result["failure"] = self.failure
        if self.pause_info is not None:
            result["pauseInfo"] = from_union([from_none, lambda x: to_class(SystemNotificationWorkflowPauseInfo, x)], self.pause_info)
        _put_optional(result, "resultPreview", self.result_preview, from_str)
        _put_optional(result, "retryGuidance", self.retry_guidance, from_str)
        return result


@dataclass
class SystemNotificationWorkflowPauseInfo:
    "Durable metadata describing who initiated a workflow pause."
    type: SystemNotificationWorkflowPauseInfoType
    key: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SystemNotificationWorkflowPauseInfo":
        assert isinstance(obj, dict)
        return SystemNotificationWorkflowPauseInfo(
            type=parse_enum(SystemNotificationWorkflowPauseInfoType, obj.get("type")),
            key=from_union([from_none, from_str], obj.get("key")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["type"] = to_enum(SystemNotificationWorkflowPauseInfoType, self.type)
        _put_optional(result, "key", self.key, from_str)
        return result


@dataclass
class ToolExecutionCompleteContentAudio:
    "Audio content block with base64-encoded data"
    data: str
    mime_type: str
    type: ClassVar[str] = "audio"

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteContentAudio":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteContentAudio(
            data=from_str(obj.get("data")),
            mime_type=from_str(obj.get("mimeType")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["data"] = from_str(self.data)
        result["mimeType"] = from_str(self.mime_type)
        result["type"] = self.type
        return result


@dataclass
class ToolExecutionCompleteContentImage:
    "Image content block with base64-encoded data"
    data: str
    mime_type: str
    type: ClassVar[str] = "image"

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteContentImage":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteContentImage(
            data=from_str(obj.get("data")),
            mime_type=from_str(obj.get("mimeType")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["data"] = from_str(self.data)
        result["mimeType"] = from_str(self.mime_type)
        result["type"] = self.type
        return result


@dataclass
class ToolExecutionCompleteContentResource:
    "Embedded resource content block with inline text or binary data"
    resource: ToolExecutionCompleteContentResourceDetails
    type: ClassVar[str] = "resource"

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteContentResource":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteContentResource(
            resource=from_union([EmbeddedTextResourceContents.from_dict, EmbeddedBlobResourceContents.from_dict], obj.get("resource")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["resource"] = from_union([lambda x: to_class(EmbeddedTextResourceContents, x), lambda x: to_class(EmbeddedBlobResourceContents, x)], self.resource)
        result["type"] = self.type
        return result


@dataclass
class ToolExecutionCompleteContentResourceLink:
    "Resource link content block referencing an external resource"
    name: str
    type: ClassVar[str] = "resource_link"
    uri: str
    description: str | None = None
    icons: list[ToolExecutionCompleteContentResourceLinkIcon] | None = None
    mime_type: str | None = None
    size: int | None = None
    title: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteContentResourceLink":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteContentResourceLink(
            name=from_str(obj.get("name")),
            uri=from_str(obj.get("uri")),
            description=from_union([from_none, from_str], obj.get("description")),
            icons=from_union([from_none, lambda x: from_list(ToolExecutionCompleteContentResourceLinkIcon.from_dict, x)], obj.get("icons")),
            mime_type=from_union([from_none, from_str], obj.get("mimeType")),
            size=from_union([from_none, from_int], obj.get("size")),
            title=from_union([from_none, from_str], obj.get("title")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["name"] = from_str(self.name)
        result["type"] = self.type
        result["uri"] = from_str(self.uri)
        _put_optional(result, "description", self.description, from_str)
        if self.icons is not None:
            result["icons"] = from_union([from_none, lambda x: from_list(lambda x: to_class(ToolExecutionCompleteContentResourceLinkIcon, x), x)], self.icons)
        _put_optional(result, "mimeType", self.mime_type, from_str)
        _put_optional(result, "size", self.size, to_int)
        _put_optional(result, "title", self.title, from_str)
        return result


@dataclass
class ToolExecutionCompleteContentResourceLinkIcon:
    "Icon image for a resource"
    src: str
    mime_type: str | None = None
    sizes: list[str] | None = None
    theme: ToolExecutionCompleteContentResourceLinkIconTheme | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteContentResourceLinkIcon":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteContentResourceLinkIcon(
            src=from_str(obj.get("src")),
            mime_type=from_union([from_none, from_str], obj.get("mimeType")),
            sizes=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("sizes")),
            theme=from_union([from_none, lambda x: parse_enum(ToolExecutionCompleteContentResourceLinkIconTheme, x)], obj.get("theme")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["src"] = from_str(self.src)
        _put_optional(result, "mimeType", self.mime_type, from_str)
        if self.sizes is not None:
            result["sizes"] = from_union([from_none, lambda x: from_list(from_str, x)], self.sizes)
        if self.theme is not None:
            result["theme"] = from_union([from_none, lambda x: to_enum(ToolExecutionCompleteContentResourceLinkIconTheme, x)], self.theme)
        return result


@dataclass
class ToolExecutionCompleteContentShellExit:
    "Shell command exit metadata with optional output preview"
    exit_code: int
    shell_id: str
    type: ClassVar[str] = "shell_exit"
    cwd: str | None = None
    output_file_path: str | None = None
    output_preview: str | None = None
    output_truncated: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteContentShellExit":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteContentShellExit(
            exit_code=from_int(obj.get("exitCode")),
            shell_id=from_str(obj.get("shellId")),
            cwd=from_union([from_none, from_str], obj.get("cwd")),
            output_file_path=from_union([from_none, from_str], obj.get("outputFilePath")),
            output_preview=from_union([from_none, from_str], obj.get("outputPreview")),
            output_truncated=from_union([from_none, from_bool], obj.get("outputTruncated")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["exitCode"] = to_int(self.exit_code)
        result["shellId"] = from_str(self.shell_id)
        result["type"] = self.type
        _put_optional(result, "cwd", self.cwd, from_str)
        _put_optional(result, "outputFilePath", self.output_file_path, from_str)
        _put_optional(result, "outputPreview", self.output_preview, from_str)
        _put_optional(result, "outputTruncated", self.output_truncated, from_bool)
        return result


@dataclass
class ToolExecutionCompleteContentText:
    "Plain text content block"
    text: str
    type: ClassVar[str] = "text"

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteContentText":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteContentText(
            text=from_str(obj.get("text")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["text"] = from_str(self.text)
        result["type"] = self.type
        return result


@dataclass
class ToolExecutionCompleteData:
    "Tool execution completion results including success status, detailed output, and error information"
    success: bool
    tool_call_id: str
    causal_dependencies: list[str] | None = None
    error: ToolExecutionCompleteError | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    file_edits: list[ToolExecutionCompleteFileEdit] | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None
    interaction_id: str | None = None
    is_user_requested: bool | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    mcp_meta: Any = None
    model: str | None = None
    program_tool_call_id: str | None = field(default=None, kw_only=True)
    result: ToolExecutionCompleteResult | None = None
    rte: bool | None = None
    sandboxed: bool | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    sandbox_enforcement: ToolExecutionCompleteSandboxEnforcement | None = field(default=None, kw_only=True)
    # Experimental: this field is part of an experimental API and may change or be removed.
    shell_execution: ToolExecutionCompleteShellExecution | None = None
    tool_description: ToolExecutionCompleteToolDescription | None = None
    tool_telemetry: dict[str, Any] | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    tool_usage: ToolExecutionUsage | None = None
    turn_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteData":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteData(
            success=from_bool(obj.get("success")),
            tool_call_id=from_str(obj.get("toolCallId")),
            causal_dependencies=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("causalDependencies")),
            error=from_union([from_none, ToolExecutionCompleteError.from_dict], obj.get("error")),
            file_edits=from_union([from_none, lambda x: from_list(ToolExecutionCompleteFileEdit.from_dict, x)], obj.get("fileEdits")),
            fusion=from_union([from_none, FusionAttribution.from_dict], obj.get("fusion")),
            interaction_id=from_union([from_none, from_str], obj.get("interactionId")),
            is_user_requested=from_union([from_none, from_bool], obj.get("isUserRequested")),
            mcp_meta=obj.get("mcpMeta"),
            model=from_union([from_none, from_str], obj.get("model")),
            program_tool_call_id=from_union([from_none, from_str], obj.get("programToolCallId")),
            result=from_union([from_none, ToolExecutionCompleteResult.from_dict], obj.get("result")),
            rte=from_union([from_none, from_bool], obj.get("rte")),
            sandboxed=from_union([from_none, from_bool], obj.get("sandboxed")),
            sandbox_enforcement=from_union([from_none, ToolExecutionCompleteSandboxEnforcement.from_dict], obj.get("sandboxEnforcement")),
            shell_execution=from_union([from_none, ToolExecutionCompleteShellExecution.from_dict], obj.get("shellExecution")),
            tool_description=from_union([from_none, ToolExecutionCompleteToolDescription.from_dict], obj.get("toolDescription")),
            tool_telemetry=from_union([from_none, lambda x: from_dict(lambda x: x, x)], obj.get("toolTelemetry")),
            tool_usage=from_union([from_none, ToolExecutionUsage.from_dict], obj.get("toolUsage")),
            turn_id=from_union([from_none, from_str], obj.get("turnId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["success"] = from_bool(self.success)
        result["toolCallId"] = from_str(self.tool_call_id)
        if self.causal_dependencies is not None:
            result["causalDependencies"] = from_union([from_none, lambda x: from_list(from_str, x)], self.causal_dependencies)
        if self.error is not None:
            result["error"] = from_union([from_none, lambda x: to_class(ToolExecutionCompleteError, x)], self.error)
        if self.file_edits is not None:
            result["fileEdits"] = from_union([from_none, lambda x: from_list(lambda x: to_class(ToolExecutionCompleteFileEdit, x), x)], self.file_edits)
        if self.fusion is not None:
            result["fusion"] = from_union([from_none, lambda x: to_class(FusionAttribution, x)], self.fusion)
        _put_optional(result, "interactionId", self.interaction_id, from_str)
        _put_optional(result, "isUserRequested", self.is_user_requested, from_bool)
        if self.mcp_meta is not None:
            result["mcpMeta"] = self.mcp_meta
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "programToolCallId", self.program_tool_call_id, from_str)
        if self.result is not None:
            result["result"] = from_union([from_none, lambda x: to_class(ToolExecutionCompleteResult, x)], self.result)
        _put_optional(result, "rte", self.rte, from_bool)
        _put_optional(result, "sandboxed", self.sandboxed, from_bool)
        if self.sandbox_enforcement is not None:
            result["sandboxEnforcement"] = from_union([from_none, lambda x: to_class(ToolExecutionCompleteSandboxEnforcement, x)], self.sandbox_enforcement)
        if self.shell_execution is not None:
            result["shellExecution"] = from_union([from_none, lambda x: to_class(ToolExecutionCompleteShellExecution, x)], self.shell_execution)
        if self.tool_description is not None:
            result["toolDescription"] = from_union([from_none, lambda x: to_class(ToolExecutionCompleteToolDescription, x)], self.tool_description)
        if self.tool_telemetry is not None:
            result["toolTelemetry"] = from_union([from_none, lambda x: from_dict(lambda x: x, x)], self.tool_telemetry)
        if self.tool_usage is not None:
            result["toolUsage"] = from_union([from_none, lambda x: to_class(ToolExecutionUsage, x)], self.tool_usage)
        _put_optional(result, "turnId", self.turn_id, from_str)
        return result


@dataclass
class ToolExecutionCompleteError:
    "Error details when the tool execution failed"
    message: str
    code: str | None = None
    remediation: RemediationAction | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteError":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteError(
            message=from_str(obj.get("message")),
            code=from_union([from_none, from_str], obj.get("code")),
            remediation=from_union([from_none, lambda x: parse_enum(RemediationAction, x)], obj.get("remediation")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["message"] = from_str(self.message)
        _put_optional(result, "code", self.code, from_str)
        if self.remediation is not None:
            result["remediation"] = from_union([from_none, lambda x: to_enum(RemediationAction, x)], self.remediation)
        return result


@dataclass
class ToolExecutionCompleteResult:
    "Tool execution result on success"
    content: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    binary_results_for_llm: list[PersistedBinaryResult] | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    citable_sources: list[CitableSource] | None = None
    contents: list[ToolExecutionCompleteContent] | None = None
    detailed_content: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    mcp_meta: Any = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    mcp_result_meta: dict[str, Any] | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    sensitivity_label: SensitivityLabel | None = field(default=None, kw_only=True)
    structured_content: Any = None
    tool_references: list[str] | None = None
    ui_resource: ToolExecutionCompleteUIResource | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteResult":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteResult(
            content=from_str(obj.get("content")),
            binary_results_for_llm=from_union([from_none, lambda x: from_list(lambda x: from_union([PersistedBinaryImage.from_dict, OmittedBinaryResult.from_dict, BinaryAssetReference.from_dict], x), x)], obj.get("binaryResultsForLlm")),
            citable_sources=from_union([from_none, lambda x: from_list(CitableSource.from_dict, x)], obj.get("citableSources")),
            contents=from_union([from_none, lambda x: from_list(_load_ToolExecutionCompleteContent, x)], obj.get("contents")),
            detailed_content=from_union([from_none, from_str], obj.get("detailedContent")),
            mcp_meta=obj.get("mcpMeta"),
            mcp_result_meta=from_union([from_none, lambda x: from_dict(lambda x: x, x)], obj.get("mcpResultMeta")),
            sensitivity_label=from_union([from_none, SensitivityLabel.from_dict], obj.get("sensitivityLabel")),
            structured_content=obj.get("structuredContent"),
            tool_references=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("toolReferences")),
            ui_resource=from_union([from_none, ToolExecutionCompleteUIResource.from_dict], obj.get("uiResource")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["content"] = from_str(self.content)
        if self.binary_results_for_llm is not None:
            result["binaryResultsForLlm"] = from_union([from_none, lambda x: from_list(lambda x: from_union([lambda x: to_class(PersistedBinaryImage, x), lambda x: to_class(OmittedBinaryResult, x), lambda x: to_class(BinaryAssetReference, x)], x), x)], self.binary_results_for_llm)
        if self.citable_sources is not None:
            result["citableSources"] = from_union([from_none, lambda x: from_list(lambda x: to_class(CitableSource, x), x)], self.citable_sources)
        if self.contents is not None:
            result["contents"] = from_union([from_none, lambda x: from_list(lambda x: x.to_dict(), x)], self.contents)
        _put_optional(result, "detailedContent", self.detailed_content, from_str)
        if self.mcp_meta is not None:
            result["mcpMeta"] = self.mcp_meta
        if self.mcp_result_meta is not None:
            result["mcpResultMeta"] = from_union([from_none, lambda x: from_dict(lambda x: x, x)], self.mcp_result_meta)
        if self.sensitivity_label is not None:
            result["sensitivityLabel"] = from_union([from_none, lambda x: to_class(SensitivityLabel, x)], self.sensitivity_label)
        if self.structured_content is not None:
            result["structuredContent"] = self.structured_content
        if self.tool_references is not None:
            result["toolReferences"] = from_union([from_none, lambda x: from_list(from_str, x)], self.tool_references)
        if self.ui_resource is not None:
            result["uiResource"] = from_union([from_none, lambda x: to_class(ToolExecutionCompleteUIResource, x)], self.ui_resource)
        return result


@dataclass
class ToolExecutionCompleteToolDescription:
    "Tool definition metadata, present for MCP tools with MCP Apps support"
    name: str
    _meta: ToolExecutionCompleteToolDescriptionMeta | None = None
    description: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteToolDescription":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteToolDescription(
            name=from_str(obj.get("name")),
            _meta=from_union([from_none, ToolExecutionCompleteToolDescriptionMeta.from_dict], obj.get("_meta")),
            description=from_union([from_none, from_str], obj.get("description")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["name"] = from_str(self.name)
        if self._meta is not None:
            result["_meta"] = from_union([from_none, lambda x: to_class(ToolExecutionCompleteToolDescriptionMeta, x)], self._meta)
        _put_optional(result, "description", self.description, from_str)
        return result


@dataclass
class ToolExecutionCompleteToolDescriptionMeta:
    "MCP Apps metadata for UI resource association"
    ui: ToolExecutionCompleteToolDescriptionMetaUI | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteToolDescriptionMeta":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteToolDescriptionMeta(
            ui=from_union([from_none, ToolExecutionCompleteToolDescriptionMetaUI.from_dict], obj.get("ui")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        if self.ui is not None:
            result["ui"] = from_union([from_none, lambda x: to_class(ToolExecutionCompleteToolDescriptionMetaUI, x)], self.ui)
        return result


@dataclass
class ToolExecutionCompleteToolDescriptionMetaUI:
    "MCP Apps tool `_meta.ui` resource URI and visibility captured on `tool.execution_complete`."
    resource_uri: str | None = None
    visibility: list[ToolExecutionCompleteToolDescriptionMetaUIVisibility] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteToolDescriptionMetaUI":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteToolDescriptionMetaUI(
            resource_uri=from_union([from_none, from_str], obj.get("resourceUri")),
            visibility=from_union([from_none, lambda x: from_list(lambda x: parse_enum(ToolExecutionCompleteToolDescriptionMetaUIVisibility, x), x)], obj.get("visibility")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        _put_optional(result, "resourceUri", self.resource_uri, from_str)
        if self.visibility is not None:
            result["visibility"] = from_union([from_none, lambda x: from_list(lambda x: to_enum(ToolExecutionCompleteToolDescriptionMetaUIVisibility, x), x)], self.visibility)
        return result


@dataclass
class ToolExecutionCompleteUIResource:
    "MCP Apps UI resource content for rendering in a sandboxed iframe"
    mime_type: str
    uri: str
    _meta: ToolExecutionCompleteUIResourceMeta | None = None
    blob: str | None = None
    text: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteUIResource":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteUIResource(
            mime_type=from_str(obj.get("mimeType")),
            uri=from_str(obj.get("uri")),
            _meta=from_union([from_none, ToolExecutionCompleteUIResourceMeta.from_dict], obj.get("_meta")),
            blob=from_union([from_none, from_str], obj.get("blob")),
            text=from_union([from_none, from_str], obj.get("text")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["mimeType"] = from_str(self.mime_type)
        result["uri"] = from_str(self.uri)
        if self._meta is not None:
            result["_meta"] = from_union([from_none, lambda x: to_class(ToolExecutionCompleteUIResourceMeta, x)], self._meta)
        _put_optional(result, "blob", self.blob, from_str)
        _put_optional(result, "text", self.text, from_str)
        return result


@dataclass
class ToolExecutionCompleteUIResourceMeta:
    "Resource-level UI metadata (CSP, permissions, visual preferences)"
    ui: ToolExecutionCompleteUIResourceMetaUI | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteUIResourceMeta":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteUIResourceMeta(
            ui=from_union([from_none, ToolExecutionCompleteUIResourceMetaUI.from_dict], obj.get("ui")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        if self.ui is not None:
            result["ui"] = from_union([from_none, lambda x: to_class(ToolExecutionCompleteUIResourceMetaUI, x)], self.ui)
        return result


@dataclass
class ToolExecutionCompleteUIResourceMetaUI:
    "MCP Apps UI resource metadata for a completed tool result, including CSP, permissions, domain, and border preference."
    csp: ToolExecutionCompleteUIResourceMetaUICsp | None = None
    domain: str | None = None
    permissions: ToolExecutionCompleteUIResourceMetaUIPermissions | None = None
    prefers_border: bool | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteUIResourceMetaUI":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteUIResourceMetaUI(
            csp=from_union([from_none, ToolExecutionCompleteUIResourceMetaUICsp.from_dict], obj.get("csp")),
            domain=from_union([from_none, from_str], obj.get("domain")),
            permissions=from_union([from_none, ToolExecutionCompleteUIResourceMetaUIPermissions.from_dict], obj.get("permissions")),
            prefers_border=from_union([from_none, from_bool], obj.get("prefersBorder")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        if self.csp is not None:
            result["csp"] = from_union([from_none, lambda x: to_class(ToolExecutionCompleteUIResourceMetaUICsp, x)], self.csp)
        _put_optional(result, "domain", self.domain, from_str)
        if self.permissions is not None:
            result["permissions"] = from_union([from_none, lambda x: to_class(ToolExecutionCompleteUIResourceMetaUIPermissions, x)], self.permissions)
        _put_optional(result, "prefersBorder", self.prefers_border, from_bool)
        return result


@dataclass
class ToolExecutionCompleteUIResourceMetaUICsp:
    "CSP domain allowlists for an MCP Apps UI resource, including connect, resource, frame, and base URI domains."
    base_uri_domains: list[str] | None = None
    connect_domains: list[str] | None = None
    frame_domains: list[str] | None = None
    resource_domains: list[str] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteUIResourceMetaUICsp":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteUIResourceMetaUICsp(
            base_uri_domains=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("baseUriDomains")),
            connect_domains=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("connectDomains")),
            frame_domains=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("frameDomains")),
            resource_domains=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("resourceDomains")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        if self.base_uri_domains is not None:
            result["baseUriDomains"] = from_union([from_none, lambda x: from_list(from_str, x)], self.base_uri_domains)
        if self.connect_domains is not None:
            result["connectDomains"] = from_union([from_none, lambda x: from_list(from_str, x)], self.connect_domains)
        if self.frame_domains is not None:
            result["frameDomains"] = from_union([from_none, lambda x: from_list(from_str, x)], self.frame_domains)
        if self.resource_domains is not None:
            result["resourceDomains"] = from_union([from_none, lambda x: from_list(from_str, x)], self.resource_domains)
        return result


@dataclass
class ToolExecutionCompleteUIResourceMetaUIPermissions:
    "Browser permission metadata for an MCP Apps UI resource, including camera, microphone, geolocation, and clipboard-write."
    camera: ToolExecutionCompleteUIResourceMetaUIPermissionsCamera | None = None
    clipboard_write: ToolExecutionCompleteUIResourceMetaUIPermissionsClipboardWrite | None = None
    geolocation: ToolExecutionCompleteUIResourceMetaUIPermissionsGeolocation | None = None
    microphone: ToolExecutionCompleteUIResourceMetaUIPermissionsMicrophone | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteUIResourceMetaUIPermissions":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteUIResourceMetaUIPermissions(
            camera=from_union([from_none, ToolExecutionCompleteUIResourceMetaUIPermissionsCamera.from_dict], obj.get("camera")),
            clipboard_write=from_union([from_none, ToolExecutionCompleteUIResourceMetaUIPermissionsClipboardWrite.from_dict], obj.get("clipboardWrite")),
            geolocation=from_union([from_none, ToolExecutionCompleteUIResourceMetaUIPermissionsGeolocation.from_dict], obj.get("geolocation")),
            microphone=from_union([from_none, ToolExecutionCompleteUIResourceMetaUIPermissionsMicrophone.from_dict], obj.get("microphone")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        if self.camera is not None:
            result["camera"] = from_union([from_none, lambda x: to_class(ToolExecutionCompleteUIResourceMetaUIPermissionsCamera, x)], self.camera)
        if self.clipboard_write is not None:
            result["clipboardWrite"] = from_union([from_none, lambda x: to_class(ToolExecutionCompleteUIResourceMetaUIPermissionsClipboardWrite, x)], self.clipboard_write)
        if self.geolocation is not None:
            result["geolocation"] = from_union([from_none, lambda x: to_class(ToolExecutionCompleteUIResourceMetaUIPermissionsGeolocation, x)], self.geolocation)
        if self.microphone is not None:
            result["microphone"] = from_union([from_none, lambda x: to_class(ToolExecutionCompleteUIResourceMetaUIPermissionsMicrophone, x)], self.microphone)
        return result


@dataclass
class ToolExecutionCompleteUIResourceMetaUIPermissionsCamera:
    "Marker object for camera permission on an MCP Apps UI resource."
    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteUIResourceMetaUIPermissionsCamera":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteUIResourceMetaUIPermissionsCamera()

    def to_dict(self) -> dict:
        return {}


@dataclass
class ToolExecutionCompleteUIResourceMetaUIPermissionsClipboardWrite:
    "Marker object for clipboard-write permission on an MCP Apps UI resource."
    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteUIResourceMetaUIPermissionsClipboardWrite":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteUIResourceMetaUIPermissionsClipboardWrite()

    def to_dict(self) -> dict:
        return {}


@dataclass
class ToolExecutionCompleteUIResourceMetaUIPermissionsGeolocation:
    "Marker object for geolocation permission on an MCP Apps UI resource."
    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteUIResourceMetaUIPermissionsGeolocation":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteUIResourceMetaUIPermissionsGeolocation()

    def to_dict(self) -> dict:
        return {}


@dataclass
class ToolExecutionCompleteUIResourceMetaUIPermissionsMicrophone:
    "Marker object for microphone permission on an MCP Apps UI resource."
    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionCompleteUIResourceMetaUIPermissionsMicrophone":
        assert isinstance(obj, dict)
        return ToolExecutionCompleteUIResourceMetaUIPermissionsMicrophone()

    def to_dict(self) -> dict:
        return {}


@dataclass
class ToolExecutionProgressData:
    "Tool execution progress notification with status message"
    progress_message: str
    tool_call_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    structured_content: Any = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionProgressData":
        assert isinstance(obj, dict)
        return ToolExecutionProgressData(
            progress_message=from_str(obj.get("progressMessage")),
            tool_call_id=from_str(obj.get("toolCallId")),
            structured_content=obj.get("structuredContent"),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["progressMessage"] = from_str(self.progress_message)
        result["toolCallId"] = from_str(self.tool_call_id)
        if self.structured_content is not None:
            result["structuredContent"] = self.structured_content
        return result


@dataclass
class ToolExecutionStartData:
    "Tool execution startup details including MCP server information when applicable"
    tool_call_id: str
    tool_name: str
    arguments: Any = None
    display_verbatim: bool | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None
    mcp_config_server_name: str | None = None
    mcp_config_source: McpServerSource | None = None
    mcp_server_display_name: str | None = None
    mcp_server_name: str | None = None
    mcp_tool_name: str | None = None
    mcp_transport: McpServerTransport | None = None
    model: str | None = None
    program_tool_call_id: str | None = field(default=None, kw_only=True)
    read_only: bool | None = None
    rte: bool | None = None
    shell_tool_info: ToolExecutionStartShellToolInfo | None = None
    tool_description: ToolExecutionStartToolDescription | None = None
    tool_title: str | None = None
    turn_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionStartData":
        assert isinstance(obj, dict)
        return ToolExecutionStartData(
            tool_call_id=from_str(obj.get("toolCallId")),
            tool_name=from_str(obj.get("toolName")),
            arguments=obj.get("arguments"),
            display_verbatim=from_union([from_none, from_bool], obj.get("displayVerbatim")),
            fusion=from_union([from_none, FusionAttribution.from_dict], obj.get("fusion")),
            mcp_config_server_name=from_union([from_none, from_str], obj.get("mcpConfigServerName")),
            mcp_config_source=from_union([from_none, lambda x: parse_enum(McpServerSource, x)], obj.get("mcpConfigSource")),
            mcp_server_display_name=from_union([from_none, from_str], obj.get("mcpServerDisplayName")),
            mcp_server_name=from_union([from_none, from_str], obj.get("mcpServerName")),
            mcp_tool_name=from_union([from_none, from_str], obj.get("mcpToolName")),
            mcp_transport=from_union([from_none, lambda x: parse_enum(McpServerTransport, x)], obj.get("mcpTransport")),
            model=from_union([from_none, from_str], obj.get("model")),
            program_tool_call_id=from_union([from_none, from_str], obj.get("programToolCallId")),
            read_only=from_union([from_none, from_bool], obj.get("readOnly")),
            rte=from_union([from_none, from_bool], obj.get("rte")),
            shell_tool_info=from_union([from_none, ToolExecutionStartShellToolInfo.from_dict], obj.get("shellToolInfo")),
            tool_description=from_union([from_none, ToolExecutionStartToolDescription.from_dict], obj.get("toolDescription")),
            tool_title=from_union([from_none, from_str], obj.get("toolTitle")),
            turn_id=from_union([from_none, from_str], obj.get("turnId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["toolCallId"] = from_str(self.tool_call_id)
        result["toolName"] = from_str(self.tool_name)
        if self.arguments is not None:
            result["arguments"] = self.arguments
        _put_optional(result, "displayVerbatim", self.display_verbatim, from_bool)
        if self.fusion is not None:
            result["fusion"] = from_union([from_none, lambda x: to_class(FusionAttribution, x)], self.fusion)
        _put_optional(result, "mcpConfigServerName", self.mcp_config_server_name, from_str)
        if self.mcp_config_source is not None:
            result["mcpConfigSource"] = from_union([from_none, lambda x: to_enum(McpServerSource, x)], self.mcp_config_source)
        _put_optional(result, "mcpServerDisplayName", self.mcp_server_display_name, from_str)
        _put_optional(result, "mcpServerName", self.mcp_server_name, from_str)
        _put_optional(result, "mcpToolName", self.mcp_tool_name, from_str)
        if self.mcp_transport is not None:
            result["mcpTransport"] = from_union([from_none, lambda x: to_enum(McpServerTransport, x)], self.mcp_transport)
        _put_optional(result, "model", self.model, from_str)
        _put_optional(result, "programToolCallId", self.program_tool_call_id, from_str)
        _put_optional(result, "readOnly", self.read_only, from_bool)
        _put_optional(result, "rte", self.rte, from_bool)
        if self.shell_tool_info is not None:
            result["shellToolInfo"] = from_union([from_none, lambda x: to_class(ToolExecutionStartShellToolInfo, x)], self.shell_tool_info)
        if self.tool_description is not None:
            result["toolDescription"] = from_union([from_none, lambda x: to_class(ToolExecutionStartToolDescription, x)], self.tool_description)
        _put_optional(result, "toolTitle", self.tool_title, from_str)
        _put_optional(result, "turnId", self.turn_id, from_str)
        return result


@dataclass
class ToolExecutionStartShellToolInfo:
    "Shell-aware path hints for a shell tool's command, captured at start time so consumers can snapshot a file's pre-image before the tool runs."
    has_write_file_redirection: bool
    possible_paths: list[str]
    # Experimental: this field is part of an experimental API and may change or be removed.
    display_command: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionStartShellToolInfo":
        assert isinstance(obj, dict)
        return ToolExecutionStartShellToolInfo(
            has_write_file_redirection=from_bool(obj.get("hasWriteFileRedirection")),
            possible_paths=from_list(from_str, obj.get("possiblePaths")),
            display_command=from_union([from_none, from_str], obj.get("displayCommand")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["hasWriteFileRedirection"] = from_bool(self.has_write_file_redirection)
        result["possiblePaths"] = from_list(from_str, self.possible_paths)
        _put_optional(result, "displayCommand", self.display_command, from_str)
        return result


@dataclass
class ToolExecutionStartToolDescription:
    "Tool definition metadata, present for MCP tools with MCP Apps support"
    name: str
    _meta: ToolExecutionStartToolDescriptionMeta | None = None
    description: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionStartToolDescription":
        assert isinstance(obj, dict)
        return ToolExecutionStartToolDescription(
            name=from_str(obj.get("name")),
            _meta=from_union([from_none, ToolExecutionStartToolDescriptionMeta.from_dict], obj.get("_meta")),
            description=from_union([from_none, from_str], obj.get("description")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["name"] = from_str(self.name)
        if self._meta is not None:
            result["_meta"] = from_union([from_none, lambda x: to_class(ToolExecutionStartToolDescriptionMeta, x)], self._meta)
        _put_optional(result, "description", self.description, from_str)
        return result


@dataclass
class ToolExecutionStartToolDescriptionMeta:
    "MCP Apps metadata for UI resource association"
    ui: ToolExecutionStartToolDescriptionMetaUI | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionStartToolDescriptionMeta":
        assert isinstance(obj, dict)
        return ToolExecutionStartToolDescriptionMeta(
            ui=from_union([from_none, ToolExecutionStartToolDescriptionMetaUI.from_dict], obj.get("ui")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        if self.ui is not None:
            result["ui"] = from_union([from_none, lambda x: to_class(ToolExecutionStartToolDescriptionMetaUI, x)], self.ui)
        return result


@dataclass
class ToolExecutionStartToolDescriptionMetaUI:
    "MCP Apps tool `_meta.ui` resource URI and visibility captured on `tool.execution_start`."
    resource_uri: str | None = None
    visibility: list[ToolExecutionStartToolDescriptionMetaUIVisibility] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionStartToolDescriptionMetaUI":
        assert isinstance(obj, dict)
        return ToolExecutionStartToolDescriptionMetaUI(
            resource_uri=from_union([from_none, from_str], obj.get("resourceUri")),
            visibility=from_union([from_none, lambda x: from_list(lambda x: parse_enum(ToolExecutionStartToolDescriptionMetaUIVisibility, x), x)], obj.get("visibility")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        _put_optional(result, "resourceUri", self.resource_uri, from_str)
        if self.visibility is not None:
            result["visibility"] = from_union([from_none, lambda x: from_list(lambda x: to_enum(ToolExecutionStartToolDescriptionMetaUIVisibility, x), x)], self.visibility)
        return result


@dataclass
class ToolExecutionUsageTokenDetails:
    "Provider-reported image and text token counts, which are subsets of the corresponding total rather than additional tokens."
    image_tokens: int
    text_tokens: int

    @staticmethod
    def from_dict(obj: Any) -> "ToolExecutionUsageTokenDetails":
        assert isinstance(obj, dict)
        return ToolExecutionUsageTokenDetails(
            image_tokens=from_int(obj.get("imageTokens")),
            text_tokens=from_int(obj.get("textTokens")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["imageTokens"] = to_int(self.image_tokens)
        result["textTokens"] = to_int(self.text_tokens)
        return result


@dataclass
class ToolSearchActivatedData:
    "Persisted generic client-side tool activations restored when a session resumes."
    strategy: str
    tool_names: list[str]

    @staticmethod
    def from_dict(obj: Any) -> "ToolSearchActivatedData":
        assert isinstance(obj, dict)
        return ToolSearchActivatedData(
            strategy=from_str(obj.get("strategy")),
            tool_names=from_list(from_str, obj.get("toolNames")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["strategy"] = from_str(self.strategy)
        result["toolNames"] = from_list(from_str, self.tool_names)
        return result


@dataclass
class ToolShellOutputData:
    "Live, append-only shell output. Not persisted or replayed to late subscribers. Text is decoded and redacted per chunk; chunks need not contain complete lines."
    sequence: int
    text: str
    tool_call_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None
    stream: ToolShellOutputStream | None = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolShellOutputData":
        assert isinstance(obj, dict)
        return ToolShellOutputData(
            sequence=from_int(obj.get("sequence")),
            text=from_str(obj.get("text")),
            tool_call_id=from_str(obj.get("toolCallId")),
            fusion=from_union([from_none, FusionAttribution.from_dict], obj.get("fusion")),
            stream=from_union([from_none, lambda x: parse_enum(ToolShellOutputStream, x)], obj.get("stream")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["sequence"] = to_int(self.sequence)
        result["text"] = from_str(self.text)
        result["toolCallId"] = from_str(self.tool_call_id)
        if self.fusion is not None:
            result["fusion"] = from_union([from_none, lambda x: to_class(FusionAttribution, x)], self.fusion)
        if self.stream is not None:
            result["stream"] = from_union([from_none, lambda x: to_enum(ToolShellOutputStream, x)], self.stream)
        return result


@dataclass
class ToolTurnBudget:
    limit: int
    used: int

    @staticmethod
    def from_dict(obj: Any) -> "ToolTurnBudget":
        assert isinstance(obj, dict)
        return ToolTurnBudget(
            limit=from_int(obj.get("limit")),
            used=from_int(obj.get("used")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["limit"] = to_int(self.limit)
        result["used"] = to_int(self.used)
        return result


@dataclass
class ToolUserRequestedData:
    "User-initiated tool invocation request with tool name and arguments"
    tool_call_id: str
    tool_name: str
    arguments: Any = None

    @staticmethod
    def from_dict(obj: Any) -> "ToolUserRequestedData":
        assert isinstance(obj, dict)
        return ToolUserRequestedData(
            tool_call_id=from_str(obj.get("toolCallId")),
            tool_name=from_str(obj.get("toolName")),
            arguments=obj.get("arguments"),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["toolCallId"] = from_str(self.tool_call_id)
        result["toolName"] = from_str(self.tool_name)
        if self.arguments is not None:
            result["arguments"] = self.arguments
        return result


@dataclass
class UsageAccountingIdentity:
    "Ordered accounting identity assigned under the source session's emission lock."
    sequence: int
    source_session_id: str
    usage_id: str

    @staticmethod
    def from_dict(obj: Any) -> "UsageAccountingIdentity":
        assert isinstance(obj, dict)
        return UsageAccountingIdentity(
            sequence=from_int(obj.get("sequence")),
            source_session_id=from_str(obj.get("sourceSessionId")),
            usage_id=from_str(obj.get("usageId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["sequence"] = to_int(self.sequence)
        result["sourceSessionId"] = from_str(self.source_session_id)
        result["usageId"] = from_str(self.usage_id)
        return result


@dataclass
class _UsageCheckpointModelCacheState:
    "Internal prompt-cache expiration state for one model"
    cache_expires_at: datetime
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _cache_ttl_seconds: int
    model_id: str

    @staticmethod
    def from_dict(obj: Any) -> "_UsageCheckpointModelCacheState":
        assert isinstance(obj, dict)
        return _UsageCheckpointModelCacheState(
            cache_expires_at=from_datetime(obj.get("cacheExpiresAt")),
            _cache_ttl_seconds=from_int(obj.get("cacheTtlSeconds")),
            model_id=from_str(obj.get("modelId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["cacheExpiresAt"] = to_datetime(self.cache_expires_at)
        result["cacheTtlSeconds"] = to_int(self._cache_ttl_seconds)
        result["modelId"] = from_str(self.model_id)
        return result


@dataclass
class UsageGetMetricsResult:
    "Accumulated session usage metrics, including premium request cost, token counts, model breakdown, and code-change totals."
    code_changes: UsageMetricsCodeChanges
    last_call_input_tokens: int
    last_call_output_tokens: int
    model_metrics: dict[str, UsageMetricsModelMetric]
    session_start_time: datetime
    total_api_duration: timedelta
    total_premium_request_cost: float
    total_user_requests: int
    agent_metrics: dict[str, UsageMetricsAgentMetric] | None = None
    ai_credits_status: AiCreditsStatus | None = None
    current_model: str | None = None
    provider_model_metrics: list[UsageMetricsProviderModelMetric] | None = None
    token_details: dict[str, UsageMetricsTokenDetail] | None = None
    total_nano_aiu: float | None = None

    @staticmethod
    def from_dict(obj: Any) -> "UsageGetMetricsResult":
        assert isinstance(obj, dict)
        return UsageGetMetricsResult(
            code_changes=UsageMetricsCodeChanges.from_dict(obj.get("codeChanges")),
            last_call_input_tokens=from_int(obj.get("lastCallInputTokens")),
            last_call_output_tokens=from_int(obj.get("lastCallOutputTokens")),
            model_metrics=from_dict(UsageMetricsModelMetric.from_dict, obj.get("modelMetrics")),
            session_start_time=from_datetime(obj.get("sessionStartTime")),
            total_api_duration=from_timedelta(obj.get("totalApiDurationMs")),
            total_premium_request_cost=from_float(obj.get("totalPremiumRequestCost")),
            total_user_requests=from_int(obj.get("totalUserRequests")),
            agent_metrics=from_union([from_none, lambda x: from_dict(UsageMetricsAgentMetric.from_dict, x)], obj.get("agentMetrics")),
            ai_credits_status=from_union([from_none, lambda x: parse_enum(AiCreditsStatus, x)], obj.get("aiCreditsStatus")),
            current_model=from_union([from_none, from_str], obj.get("currentModel")),
            provider_model_metrics=from_union([from_none, lambda x: from_list(UsageMetricsProviderModelMetric.from_dict, x)], obj.get("providerModelMetrics")),
            token_details=from_union([from_none, lambda x: from_dict(UsageMetricsTokenDetail.from_dict, x)], obj.get("tokenDetails")),
            total_nano_aiu=from_union([from_none, from_float], obj.get("totalNanoAiu")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["codeChanges"] = to_class(UsageMetricsCodeChanges, self.code_changes)
        result["lastCallInputTokens"] = to_int(self.last_call_input_tokens)
        result["lastCallOutputTokens"] = to_int(self.last_call_output_tokens)
        result["modelMetrics"] = from_dict(lambda x: to_class(UsageMetricsModelMetric, x), self.model_metrics)
        result["sessionStartTime"] = to_datetime(self.session_start_time)
        result["totalApiDurationMs"] = to_timedelta_int(self.total_api_duration)
        result["totalPremiumRequestCost"] = to_float(self.total_premium_request_cost)
        result["totalUserRequests"] = to_int(self.total_user_requests)
        if self.agent_metrics is not None:
            result["agentMetrics"] = from_union([from_none, lambda x: from_dict(lambda x: to_class(UsageMetricsAgentMetric, x), x)], self.agent_metrics)
        if self.ai_credits_status is not None:
            result["aiCreditsStatus"] = from_union([from_none, lambda x: to_enum(AiCreditsStatus, x)], self.ai_credits_status)
        _put_optional(result, "currentModel", self.current_model, from_str)
        if self.provider_model_metrics is not None:
            result["providerModelMetrics"] = from_union([from_none, lambda x: from_list(lambda x: to_class(UsageMetricsProviderModelMetric, x), x)], self.provider_model_metrics)
        if self.token_details is not None:
            result["tokenDetails"] = from_union([from_none, lambda x: from_dict(lambda x: to_class(UsageMetricsTokenDetail, x), x)], self.token_details)
        _put_optional(result, "totalNanoAiu", self.total_nano_aiu, to_float)
        return result


@dataclass
class UsageMetricsAgentMetric:
    "Usage summed across invocations of one configured agent."
    model_metrics: dict[str, UsageMetricsModelMetric]
    total_api_duration: timedelta
    total_nano_aiu: float
    agent_display_name: str | None = None
    agent_name: str | None = None
    invocation_count: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "UsageMetricsAgentMetric":
        assert isinstance(obj, dict)
        return UsageMetricsAgentMetric(
            model_metrics=from_dict(UsageMetricsModelMetric.from_dict, obj.get("modelMetrics")),
            total_api_duration=from_timedelta(obj.get("totalApiDurationMs")),
            total_nano_aiu=from_float(obj.get("totalNanoAiu")),
            agent_display_name=from_union([from_none, from_str], obj.get("agentDisplayName")),
            agent_name=from_union([from_none, from_str], obj.get("agentName")),
            invocation_count=from_union([from_none, from_int], obj.get("invocationCount")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["modelMetrics"] = from_dict(lambda x: to_class(UsageMetricsModelMetric, x), self.model_metrics)
        result["totalApiDurationMs"] = to_timedelta_int(self.total_api_duration)
        result["totalNanoAiu"] = to_float(self.total_nano_aiu)
        _put_optional(result, "agentDisplayName", self.agent_display_name, from_str)
        _put_optional(result, "agentName", self.agent_name, from_str)
        _put_optional(result, "invocationCount", self.invocation_count, to_int)
        return result


@dataclass
class UsageMetricsCodeChanges:
    "Aggregated code change metrics"
    files_modified: list[str]
    files_modified_count: int
    lines_added: int
    lines_removed: int

    @staticmethod
    def from_dict(obj: Any) -> "UsageMetricsCodeChanges":
        assert isinstance(obj, dict)
        return UsageMetricsCodeChanges(
            files_modified=from_list(from_str, obj.get("filesModified")),
            files_modified_count=from_int(obj.get("filesModifiedCount")),
            lines_added=from_int(obj.get("linesAdded")),
            lines_removed=from_int(obj.get("linesRemoved")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["filesModified"] = from_list(from_str, self.files_modified)
        result["filesModifiedCount"] = to_int(self.files_modified_count)
        result["linesAdded"] = to_int(self.lines_added)
        result["linesRemoved"] = to_int(self.lines_removed)
        return result


@dataclass
class UsageMetricsModelMetric:
    "Per-model usage metrics, including request counts/costs, token usage, nano-AI units, and per-token-type details."
    requests: UsageMetricsModelMetricRequests
    usage: UsageMetricsModelMetricUsage
    ai_credits_status: AiCreditsStatus | None = None
    cache_expires_at: datetime | None = None
    token_details: dict[str, UsageMetricsModelMetricTokenDetail] | None = None
    total_nano_aiu: float | None = None

    @staticmethod
    def from_dict(obj: Any) -> "UsageMetricsModelMetric":
        assert isinstance(obj, dict)
        return UsageMetricsModelMetric(
            requests=UsageMetricsModelMetricRequests.from_dict(obj.get("requests")),
            usage=UsageMetricsModelMetricUsage.from_dict(obj.get("usage")),
            ai_credits_status=from_union([from_none, lambda x: parse_enum(AiCreditsStatus, x)], obj.get("aiCreditsStatus")),
            cache_expires_at=from_union([from_none, from_datetime], obj.get("cacheExpiresAt")),
            token_details=from_union([from_none, lambda x: from_dict(UsageMetricsModelMetricTokenDetail.from_dict, x)], obj.get("tokenDetails")),
            total_nano_aiu=from_union([from_none, from_float], obj.get("totalNanoAiu")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["requests"] = to_class(UsageMetricsModelMetricRequests, self.requests)
        result["usage"] = to_class(UsageMetricsModelMetricUsage, self.usage)
        if self.ai_credits_status is not None:
            result["aiCreditsStatus"] = from_union([from_none, lambda x: to_enum(AiCreditsStatus, x)], self.ai_credits_status)
        _put_optional(result, "cacheExpiresAt", self.cache_expires_at, to_datetime)
        if self.token_details is not None:
            result["tokenDetails"] = from_union([from_none, lambda x: from_dict(lambda x: to_class(UsageMetricsModelMetricTokenDetail, x), x)], self.token_details)
        _put_optional(result, "totalNanoAiu", self.total_nano_aiu, to_float)
        return result


@dataclass
class UsageMetricsModelMetricRequests:
    "Request count and cost metrics for this model"
    cost: float
    count: int

    @staticmethod
    def from_dict(obj: Any) -> "UsageMetricsModelMetricRequests":
        assert isinstance(obj, dict)
        return UsageMetricsModelMetricRequests(
            cost=from_float(obj.get("cost")),
            count=from_int(obj.get("count")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["cost"] = to_float(self.cost)
        result["count"] = to_int(self.count)
        return result


@dataclass
class UsageMetricsModelMetricTokenDetail:
    "Per-model token-detail entry containing the accumulated token count for one token type."
    token_count: int

    @staticmethod
    def from_dict(obj: Any) -> "UsageMetricsModelMetricTokenDetail":
        assert isinstance(obj, dict)
        return UsageMetricsModelMetricTokenDetail(
            token_count=from_int(obj.get("tokenCount")),
        )

    def to_dict(self) -> dict:
        return {"tokenCount": to_int(self.token_count)}


@dataclass
class UsageMetricsModelMetricUsage:
    "Token usage metrics for this model"
    cache_read_tokens: int
    cache_write_tokens: int
    input_tokens: int
    output_tokens: int
    reasoning_tokens: int | None = None

    @staticmethod
    def from_dict(obj: Any) -> "UsageMetricsModelMetricUsage":
        assert isinstance(obj, dict)
        return UsageMetricsModelMetricUsage(
            cache_read_tokens=from_int(obj.get("cacheReadTokens")),
            cache_write_tokens=from_int(obj.get("cacheWriteTokens")),
            input_tokens=from_int(obj.get("inputTokens")),
            output_tokens=from_int(obj.get("outputTokens")),
            reasoning_tokens=from_union([from_none, from_int], obj.get("reasoningTokens")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["cacheReadTokens"] = to_int(self.cache_read_tokens)
        result["cacheWriteTokens"] = to_int(self.cache_write_tokens)
        result["inputTokens"] = to_int(self.input_tokens)
        result["outputTokens"] = to_int(self.output_tokens)
        _put_optional(result, "reasoningTokens", self.reasoning_tokens, to_int)
        return result


@dataclass
class UsageMetricsProviderModelMetric:
    "Usage for one recorded provider and model, without merging identical model IDs across providers."
    metrics: UsageMetricsModelMetric
    model_id: str | None
    provider: ModelProviderRef | None
    model_display_name: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "UsageMetricsProviderModelMetric":
        assert isinstance(obj, dict)
        return UsageMetricsProviderModelMetric(
            metrics=UsageMetricsModelMetric.from_dict(obj.get("metrics")),
            model_id=from_union([from_none, from_str], obj.get("modelId")),
            provider=from_union([from_none, ModelProviderRef.from_dict], obj.get("provider")),
            model_display_name=from_union([from_none, from_str], obj.get("modelDisplayName")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["metrics"] = to_class(UsageMetricsModelMetric, self.metrics)
        result["modelId"] = from_union([from_none, from_str], self.model_id)
        result["provider"] = from_union([from_none, lambda x: to_class(ModelProviderRef, x)], self.provider)
        _put_optional(result, "modelDisplayName", self.model_display_name, from_str)
        return result


@dataclass
class UsageMetricsTokenDetail:
    "Session-wide token-detail entry containing the accumulated token count for one token type."
    token_count: int

    @staticmethod
    def from_dict(obj: Any) -> "UsageMetricsTokenDetail":
        assert isinstance(obj, dict)
        return UsageMetricsTokenDetail(
            token_count=from_int(obj.get("tokenCount")),
        )

    def to_dict(self) -> dict:
        return {"tokenCount": to_int(self.token_count)}


@dataclass
class UserInputCompletedData:
    "User input request completion with the user's response"
    request_id: str
    answer: str | None = None
    was_freeform: bool | None = None
    attachments: list[UserInputImageAttachment] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "UserInputCompletedData":
        assert isinstance(obj, dict)
        return UserInputCompletedData(
            request_id=from_str(obj.get("requestId")),
            answer=from_union([from_none, from_str], obj.get("answer")),
            was_freeform=from_union([from_none, from_bool], obj.get("wasFreeform")),
            attachments=from_union([from_none, lambda x: from_list(UserInputImageAttachment.from_dict, x)], obj.get("attachments")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["requestId"] = from_str(self.request_id)
        _put_optional(result, "answer", self.answer, from_str)
        _put_optional(result, "wasFreeform", self.was_freeform, from_bool)
        if self.attachments is not None:
            result["attachments"] = from_union([from_none, lambda x: from_list(lambda x: to_class(UserInputImageAttachment, x), x)], self.attachments)
        return result


@dataclass
class UserInputImageAttachment:
    "An inline image supplied in an answer to a legacy ask_user request that advertises image support."
    data: str
    mime_type: str
    type: str
    description: str | None = None
    display_name: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "UserInputImageAttachment":
        assert isinstance(obj, dict)
        return UserInputImageAttachment(
            data=from_str(obj.get("data")),
            mime_type=from_str(obj.get("mimeType")),
            type=from_str(obj.get("type")),
            description=from_union([from_none, from_str], obj.get("description")),
            display_name=from_union([from_none, from_str], obj.get("displayName")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["data"] = from_str(self.data)
        result["mimeType"] = from_str(self.mime_type)
        result["type"] = from_str(self.type)
        _put_optional(result, "description", self.description, from_str)
        _put_optional(result, "displayName", self.display_name, from_str)
        return result


@dataclass
class UserInputImageAttachmentConstraints:
    "Runtime-advertised image support for a legacy ask_user request. Absent when the request cannot accept images."
    allowed_mime_types: list[str]
    max_bytes_per_image: int
    max_count: int

    @staticmethod
    def from_dict(obj: Any) -> "UserInputImageAttachmentConstraints":
        assert isinstance(obj, dict)
        return UserInputImageAttachmentConstraints(
            allowed_mime_types=from_list(from_str, obj.get("allowedMimeTypes")),
            max_bytes_per_image=from_int(obj.get("maxBytesPerImage")),
            max_count=from_int(obj.get("maxCount")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["allowedMimeTypes"] = from_list(from_str, self.allowed_mime_types)
        result["maxBytesPerImage"] = to_int(self.max_bytes_per_image)
        result["maxCount"] = to_int(self.max_count)
        return result


@dataclass
class UserInputRequestedData:
    "User input request notification with question and optional predefined choices"
    question: str
    request_id: str
    allow_freeform: bool | None = None
    choices: list[str] | None = None
    tool_call_id: str | None = None
    image_attachment_constraints: UserInputImageAttachmentConstraints | None = None

    @staticmethod
    def from_dict(obj: Any) -> "UserInputRequestedData":
        assert isinstance(obj, dict)
        return UserInputRequestedData(
            question=from_str(obj.get("question")),
            request_id=from_str(obj.get("requestId")),
            allow_freeform=from_union([from_none, from_bool], obj.get("allowFreeform")),
            choices=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("choices")),
            tool_call_id=from_union([from_none, from_str], obj.get("toolCallId")),
            image_attachment_constraints=from_union([from_none, UserInputImageAttachmentConstraints.from_dict], obj.get("imageAttachmentConstraints")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["question"] = from_str(self.question)
        result["requestId"] = from_str(self.request_id)
        _put_optional(result, "allowFreeform", self.allow_freeform, from_bool)
        if self.choices is not None:
            result["choices"] = from_union([from_none, lambda x: from_list(from_str, x)], self.choices)
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        if self.image_attachment_constraints is not None:
            result["imageAttachmentConstraints"] = from_union([from_none, lambda x: to_class(UserInputImageAttachmentConstraints, x)], self.image_attachment_constraints)
        return result


@dataclass
class UserMessageData:
    "Payload of `user.message` with displayed and model-transformed content, attachments, source/delivery metadata, actor attribution, mode, and telemetry IDs."
    content: str
    actor_login: str | None = field(default=None, kw_only=True)
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _agent_authored: bool | None = None
    agent_mode: UserMessageAgentMode | None = None
    attachments: list[Attachment] | None = None
    causal_dependencies: list[str] | None = None
    client_turn_id: str | None = None
    delivery: UserMessageDelivery | None = None
    has_submitted_task: bool | None = None
    host_instructions_after: list[HostInstructionData] | None = field(default=None, kw_only=True)
    host_instructions_before: list[HostInstructionData] | None = field(default=None, kw_only=True)
    interaction_id: str | None = None
    is_autopilot_continuation: bool | None = None
    message_id: str | None = None
    native_document_path_fallback_paths: list[str] | None = None
    parent_agent_task_id: str | None = None
    responses_reasoning: ResponsesReasoning | None = None
    responses_text_format: ResponsesTextFormat | None = field(default=None, kw_only=True)
    source: str | None = None
    supported_native_document_mime_types: list[str] | None = None
    transformed_content: str | None = None
    turn_id: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "UserMessageData":
        assert isinstance(obj, dict)
        return UserMessageData(
            content=from_str(obj.get("content")),
            actor_login=from_union([from_none, from_str], obj.get("actorLogin")),
            _agent_authored=from_union([from_none, from_bool], obj.get("agentAuthored")),
            agent_mode=from_union([from_none, lambda x: parse_enum(UserMessageAgentMode, x)], obj.get("agentMode")),
            attachments=from_union([from_none, lambda x: from_list(_load_Attachment, x)], obj.get("attachments")),
            causal_dependencies=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("causalDependencies")),
            client_turn_id=from_union([from_none, from_str], obj.get("clientTurnId")),
            delivery=from_union([from_none, lambda x: parse_enum(UserMessageDelivery, x)], obj.get("delivery")),
            has_submitted_task=from_union([from_none, from_bool], obj.get("hasSubmittedTask")),
            host_instructions_after=from_union([from_none, lambda x: from_list(HostInstructionData.from_dict, x)], obj.get("hostInstructionsAfter")),
            host_instructions_before=from_union([from_none, lambda x: from_list(HostInstructionData.from_dict, x)], obj.get("hostInstructionsBefore")),
            interaction_id=from_union([from_none, from_str], obj.get("interactionId")),
            is_autopilot_continuation=from_union([from_none, from_bool], obj.get("isAutopilotContinuation")),
            message_id=from_union([from_none, from_str], obj.get("messageId")),
            native_document_path_fallback_paths=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("nativeDocumentPathFallbackPaths")),
            parent_agent_task_id=from_union([from_none, from_str], obj.get("parentAgentTaskId")),
            responses_reasoning=from_union([from_none, ResponsesReasoning.from_dict], obj.get("responsesReasoning")),
            responses_text_format=from_union([from_none, ResponsesTextFormat.from_dict], obj.get("responsesTextFormat")),
            source=from_union([from_none, from_str], obj.get("source")),
            supported_native_document_mime_types=from_union([from_none, lambda x: from_list(from_str, x)], obj.get("supportedNativeDocumentMimeTypes")),
            transformed_content=from_union([from_none, from_str], obj.get("transformedContent")),
            turn_id=from_union([from_none, from_str], obj.get("turnId")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["content"] = from_str(self.content)
        _put_optional(result, "actorLogin", self.actor_login, from_str)
        _put_optional(result, "agentAuthored", self._agent_authored, from_bool)
        if self.agent_mode is not None:
            result["agentMode"] = from_union([from_none, lambda x: to_enum(UserMessageAgentMode, x)], self.agent_mode)
        if self.attachments is not None:
            result["attachments"] = from_union([from_none, lambda x: from_list(lambda x: x.to_dict(), x)], self.attachments)
        if self.causal_dependencies is not None:
            result["causalDependencies"] = from_union([from_none, lambda x: from_list(from_str, x)], self.causal_dependencies)
        _put_optional(result, "clientTurnId", self.client_turn_id, from_str)
        if self.delivery is not None:
            result["delivery"] = from_union([from_none, lambda x: to_enum(UserMessageDelivery, x)], self.delivery)
        _put_optional(result, "hasSubmittedTask", self.has_submitted_task, from_bool)
        if self.host_instructions_after is not None:
            result["hostInstructionsAfter"] = from_union([from_none, lambda x: from_list(lambda x: to_class(HostInstructionData, x), x)], self.host_instructions_after)
        if self.host_instructions_before is not None:
            result["hostInstructionsBefore"] = from_union([from_none, lambda x: from_list(lambda x: to_class(HostInstructionData, x), x)], self.host_instructions_before)
        _put_optional(result, "interactionId", self.interaction_id, from_str)
        _put_optional(result, "isAutopilotContinuation", self.is_autopilot_continuation, from_bool)
        _put_optional(result, "messageId", self.message_id, from_str)
        if self.native_document_path_fallback_paths is not None:
            result["nativeDocumentPathFallbackPaths"] = from_union([from_none, lambda x: from_list(from_str, x)], self.native_document_path_fallback_paths)
        _put_optional(result, "parentAgentTaskId", self.parent_agent_task_id, from_str)
        if self.responses_reasoning is not None:
            result["responsesReasoning"] = from_union([from_none, lambda x: to_class(ResponsesReasoning, x)], self.responses_reasoning)
        if self.responses_text_format is not None:
            result["responsesTextFormat"] = from_union([from_none, lambda x: to_class(ResponsesTextFormat, x)], self.responses_text_format)
        _put_optional(result, "source", self.source, from_str)
        if self.supported_native_document_mime_types is not None:
            result["supportedNativeDocumentMimeTypes"] = from_union([from_none, lambda x: from_list(from_str, x)], self.supported_native_document_mime_types)
        _put_optional(result, "transformedContent", self.transformed_content, from_str)
        _put_optional(result, "turnId", self.turn_id, from_str)
        return result


@dataclass
class UserToolSessionApprovalCommands:
    "Session-scoped tool-approval rule for specific shell command identifiers."
    command_identifiers: list[str]
    kind: ClassVar[str] = "commands"

    @staticmethod
    def from_dict(obj: Any) -> "UserToolSessionApprovalCommands":
        assert isinstance(obj, dict)
        return UserToolSessionApprovalCommands(
            command_identifiers=from_list(from_str, obj.get("commandIdentifiers")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["commandIdentifiers"] = from_list(from_str, self.command_identifiers)
        result["kind"] = self.kind
        return result


@dataclass
class UserToolSessionApprovalCustomTool:
    "Session-scoped tool-approval rule for a custom tool, keyed by tool name."
    kind: ClassVar[str] = "custom-tool"
    tool_name: str

    @staticmethod
    def from_dict(obj: Any) -> "UserToolSessionApprovalCustomTool":
        assert isinstance(obj, dict)
        return UserToolSessionApprovalCustomTool(
            tool_name=from_str(obj.get("toolName")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        result["toolName"] = from_str(self.tool_name)
        return result


@dataclass
class UserToolSessionApprovalExtensionEnvAccess:
    "Session-scoped tool-approval rule for an extension's access to sensitive environment variables, keyed by extension name and the exact set of variable names."
    environment_variables: list[str]
    extension_name: str
    kind: ClassVar[str] = "extension-env-access"

    @staticmethod
    def from_dict(obj: Any) -> "UserToolSessionApprovalExtensionEnvAccess":
        assert isinstance(obj, dict)
        return UserToolSessionApprovalExtensionEnvAccess(
            environment_variables=from_list(from_str, obj.get("environmentVariables")),
            extension_name=from_str(obj.get("extensionName")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["environmentVariables"] = from_list(from_str, self.environment_variables)
        result["extensionName"] = from_str(self.extension_name)
        result["kind"] = self.kind
        return result


@dataclass
class UserToolSessionApprovalExtensionLaunch:
    "Reusable launch approval for one source-qualified extension identity."
    extension_name: str
    kind: ClassVar[str] = "extension-launch"

    @staticmethod
    def from_dict(obj: Any) -> "UserToolSessionApprovalExtensionLaunch":
        assert isinstance(obj, dict)
        return UserToolSessionApprovalExtensionLaunch(
            extension_name=from_str(obj.get("extensionName")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["extensionName"] = from_str(self.extension_name)
        result["kind"] = self.kind
        return result


@dataclass
class UserToolSessionApprovalExtensionManagement:
    "Session-scoped tool-approval rule for extension-management operations, optionally narrowed by operation."
    kind: ClassVar[str] = "extension-management"
    operation: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "UserToolSessionApprovalExtensionManagement":
        assert isinstance(obj, dict)
        return UserToolSessionApprovalExtensionManagement(
            operation=from_union([from_none, from_str], obj.get("operation")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        _put_optional(result, "operation", self.operation, from_str)
        return result


@dataclass
class UserToolSessionApprovalMcp:
    "Session-scoped tool-approval rule for an MCP server tool, or all tools on the server when `toolName` is null."
    kind: ClassVar[str] = "mcp"
    server_name: str
    tool_name: str | None

    @staticmethod
    def from_dict(obj: Any) -> "UserToolSessionApprovalMcp":
        assert isinstance(obj, dict)
        return UserToolSessionApprovalMcp(
            server_name=from_str(obj.get("serverName")),
            tool_name=from_union([from_none, from_str], obj.get("toolName")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        result["serverName"] = from_str(self.server_name)
        result["toolName"] = from_union([from_none, from_str], self.tool_name)
        return result


@dataclass
class UserToolSessionApprovalMemory:
    "Session-scoped tool-approval rule for writes to long-term memory."
    kind: ClassVar[str] = "memory"

    @staticmethod
    def from_dict(obj: Any) -> "UserToolSessionApprovalMemory":
        assert isinstance(obj, dict)
        return UserToolSessionApprovalMemory(
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        return result


@dataclass
class UserToolSessionApprovalRead:
    "Session-scoped tool-approval rule for read-only filesystem operations."
    kind: ClassVar[str] = "read"

    @staticmethod
    def from_dict(obj: Any) -> "UserToolSessionApprovalRead":
        assert isinstance(obj, dict)
        return UserToolSessionApprovalRead(
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        return result


@dataclass
class UserToolSessionApprovalWorkflow:
    "Session-scoped workflow approval, optionally narrowed by approval key."
    kind: ClassVar[str] = "workflow"
    approval_key: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "UserToolSessionApprovalWorkflow":
        assert isinstance(obj, dict)
        return UserToolSessionApprovalWorkflow(
            approval_key=from_union([from_none, from_str], obj.get("approvalKey")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        _put_optional(result, "approvalKey", self.approval_key, from_str)
        return result


@dataclass
class UserToolSessionApprovalWrite:
    "Session-scoped tool-approval rule for filesystem write operations."
    kind: ClassVar[str] = "write"

    @staticmethod
    def from_dict(obj: Any) -> "UserToolSessionApprovalWrite":
        assert isinstance(obj, dict)
        return UserToolSessionApprovalWrite(
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["kind"] = self.kind
        return result


@dataclass
class WorkflowPermissionPhase:
    "A declared phase shown in a workflow permission prompt."
    title: str
    detail: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "WorkflowPermissionPhase":
        assert isinstance(obj, dict)
        return WorkflowPermissionPhase(
            title=from_str(obj.get("title")),
            detail=from_union([from_none, from_str], obj.get("detail")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["title"] = from_str(self.title)
        _put_optional(result, "detail", self.detail, from_str)
        return result


@dataclass
class WorkingDirectoryContext:
    "Working directory and git context at session start"
    cwd: str
    base_commit: str | None = None
    branch: str | None = None
    git_root: str | None = None
    head_commit: str | None = None
    host_type: WorkingDirectoryContextHostType | None = None
    pending_git_context: bool | None = None
    repository: str | None = None
    repository_host: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "WorkingDirectoryContext":
        assert isinstance(obj, dict)
        return WorkingDirectoryContext(
            cwd=from_str(obj.get("cwd")),
            base_commit=from_union([from_none, from_str], obj.get("baseCommit")),
            branch=from_union([from_none, from_str], obj.get("branch")),
            git_root=from_union([from_none, from_str], obj.get("gitRoot")),
            head_commit=from_union([from_none, from_str], obj.get("headCommit")),
            host_type=from_union([from_none, lambda x: parse_enum(WorkingDirectoryContextHostType, x)], obj.get("hostType")),
            pending_git_context=from_union([from_none, from_bool], obj.get("pendingGitContext")),
            repository=from_union([from_none, from_str], obj.get("repository")),
            repository_host=from_union([from_none, from_str], obj.get("repositoryHost")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["cwd"] = from_str(self.cwd)
        _put_optional(result, "baseCommit", self.base_commit, from_str)
        _put_optional(result, "branch", self.branch, from_str)
        _put_optional(result, "gitRoot", self.git_root, from_str)
        _put_optional(result, "headCommit", self.head_commit, from_str)
        if self.host_type is not None:
            result["hostType"] = from_union([from_none, lambda x: to_enum(WorkingDirectoryContextHostType, x)], self.host_type)
        _put_optional(result, "pendingGitContext", self.pending_git_context, from_bool)
        _put_optional(result, "repository", self.repository, from_str)
        _put_optional(result, "repositoryHost", self.repository_host, from_str)
        return result


def _load_AssistedApprovalAssessment(obj: Any) -> "AssistedApprovalAssessment":
    assert isinstance(obj, dict)
    kind = obj.get("status")
    match kind:
        case "unavailable": return AssistedApprovalAssessmentUnavailable.from_dict(obj)
        case "not-run": return AssistedApprovalAssessmentNotRun.from_dict(obj)
        case "excluded": return AssistedApprovalAssessmentExcluded.from_dict(obj)
        case "completed": return AssistedApprovalAssessmentCompleted.from_dict(obj)
        case "failed": return AssistedApprovalAssessmentFailed.from_dict(obj)
        case _: raise ValueError(f"Unknown AssistedApprovalAssessment status: {kind!r}")


def _load_Attachment(obj: Any) -> "Attachment":
    assert isinstance(obj, dict)
    kind = obj.get("type")
    match kind:
        case "file": return AttachmentFile.from_dict(obj)
        case "directory": return AttachmentDirectory.from_dict(obj)
        case "selection": return AttachmentSelection.from_dict(obj)
        case "github_reference": return AttachmentGitHubReference.from_dict(obj)
        case "github_commit": return AttachmentGitHubCommit.from_dict(obj)
        case "github_release": return AttachmentGitHubRelease.from_dict(obj)
        case "github_actions_job": return AttachmentGitHubActionsJob.from_dict(obj)
        case "github_repository": return AttachmentGitHubRepository.from_dict(obj)
        case "github_file_diff": return AttachmentGitHubFileDiff.from_dict(obj)
        case "github_tree_comparison": return AttachmentGitHubTreeComparison.from_dict(obj)
        case "github_url": return AttachmentGitHubUrl.from_dict(obj)
        case "github_file": return AttachmentGitHubFile.from_dict(obj)
        case "github_snippet": return AttachmentGitHubSnippet.from_dict(obj)
        case "blob": return AttachmentBlob.from_dict(obj)
        case "extension_context": return AttachmentExtensionContext.from_dict(obj)
        case "session_reference": return AttachmentSessionReference.from_dict(obj)
        case _: raise ValueError(f"Unknown Attachment type: {kind!r}")


def _load_CitationLocation(obj: Any) -> "CitationLocation":
    assert isinstance(obj, dict)
    kind = obj.get("type")
    match kind:
        case "char": return CitationLocationChar.from_dict(obj)
        case "page": return CitationLocationPage.from_dict(obj)
        case "block": return CitationLocationBlock.from_dict(obj)
        case _: raise ValueError(f"Unknown CitationLocation type: {kind!r}")


def _load_PermissionPromptRequest(obj: Any) -> "PermissionPromptRequest":
    assert isinstance(obj, dict)
    kind = obj.get("kind")
    match kind:
        case "commands": return PermissionPromptRequestCommands.from_dict(obj)
        case "write": return PermissionPromptRequestWrite.from_dict(obj)
        case "read": return PermissionPromptRequestRead.from_dict(obj)
        case "mcp": return PermissionPromptRequestMcp.from_dict(obj)
        case "url": return PermissionPromptRequestUrl.from_dict(obj)
        case "memory": return PermissionPromptRequestMemory.from_dict(obj)
        case "custom-tool": return PermissionPromptRequestCustomTool.from_dict(obj)
        case "path": return PermissionPromptRequestPath.from_dict(obj)
        case "hook": return PermissionPromptRequestHook.from_dict(obj)
        case "extension-management": return PermissionPromptRequestExtensionManagement.from_dict(obj)
        case "workflow": return PermissionPromptRequestWorkflow.from_dict(obj)
        case "extension-launch": return PermissionPromptRequestExtensionLaunch.from_dict(obj)
        case "extension-env-access": return PermissionPromptRequestExtensionEnvAccess.from_dict(obj)
        case _: raise ValueError(f"Unknown PermissionPromptRequest kind: {kind!r}")


def _load_PermissionRequest(obj: Any) -> "PermissionRequest":
    assert isinstance(obj, dict)
    kind = obj.get("kind")
    match kind:
        case "shell": return PermissionRequestShell.from_dict(obj)
        case "write": return PermissionRequestWrite.from_dict(obj)
        case "read": return PermissionRequestRead.from_dict(obj)
        case "mcp": return PermissionRequestMcp.from_dict(obj)
        case "url": return PermissionRequestUrl.from_dict(obj)
        case "memory": return PermissionRequestMemory.from_dict(obj)
        case "custom-tool": return PermissionRequestCustomTool.from_dict(obj)
        case "hook": return PermissionRequestHook.from_dict(obj)
        case "extension-management": return PermissionRequestExtensionManagement.from_dict(obj)
        case "workflow": return PermissionRequestWorkflow.from_dict(obj)
        case "extension-launch": return PermissionRequestExtensionLaunch.from_dict(obj)
        case "extension-env-access": return PermissionRequestExtensionEnvAccess.from_dict(obj)
        case _: raise ValueError(f"Unknown PermissionRequest kind: {kind!r}")


def _load_PermissionResult(obj: Any) -> "PermissionResult":
    assert isinstance(obj, dict)
    kind = obj.get("kind")
    match kind:
        case "approved": return PermissionApproved.from_dict(obj)
        case "approved-read-only-for-session": return PermissionApprovedReadOnlyForSession.from_dict(obj)
        case "approved-for-session": return PermissionApprovedForSession.from_dict(obj)
        case "approved-for-location": return PermissionApprovedForLocation.from_dict(obj)
        case "cancelled": return PermissionCancelled.from_dict(obj)
        case "denied-by-rules": return PermissionDeniedByRules.from_dict(obj)
        case "denied-no-approval-rule-and-could-not-request-from-user": return PermissionDeniedNoApprovalRuleAndCouldNotRequestFromUser.from_dict(obj)
        case "denied-interactively-by-user": return PermissionDeniedInteractivelyByUser.from_dict(obj)
        case "denied-by-content-exclusion-policy": return PermissionDeniedByContentExclusionPolicy.from_dict(obj)
        case "denied-by-permission-request-hook": return PermissionDeniedByPermissionRequestHook.from_dict(obj)
        case _: raise ValueError(f"Unknown PermissionResult kind: {kind!r}")


def _load_SystemNotification(obj: Any) -> "SystemNotification":
    assert isinstance(obj, dict)
    kind = obj.get("type")
    match kind:
        case "agent_completed": return SystemNotificationAgentCompleted.from_dict(obj)
        case "agent_idle": return SystemNotificationAgentIdle.from_dict(obj)
        case "new_inbox_message": return SystemNotificationNewInboxMessage.from_dict(obj)
        case "shell_completed": return SystemNotificationShellCompleted.from_dict(obj)
        case "shell_detached_completed": return SystemNotificationShellDetachedCompleted.from_dict(obj)
        case "instruction_discovered": return SystemNotificationInstructionDiscovered.from_dict(obj)
        case "workflow_completed": return SystemNotificationWorkflowCompleted.from_dict(obj)
        case "unclassified": return SystemNotificationUnclassified.from_dict(obj)
        case _: raise ValueError(f"Unknown SystemNotification type: {kind!r}")


def _load_ToolExecutionCompleteContent(obj: Any) -> "ToolExecutionCompleteContent":
    assert isinstance(obj, dict)
    kind = obj.get("type")
    match kind:
        case "text": return ToolExecutionCompleteContentText.from_dict(obj)
        case "shell_exit": return ToolExecutionCompleteContentShellExit.from_dict(obj)
        case "image": return ToolExecutionCompleteContentImage.from_dict(obj)
        case "audio": return ToolExecutionCompleteContentAudio.from_dict(obj)
        case "resource_link": return ToolExecutionCompleteContentResourceLink.from_dict(obj)
        case "resource": return ToolExecutionCompleteContentResource.from_dict(obj)
        case _: raise ValueError(f"Unknown ToolExecutionCompleteContent type: {kind!r}")


def _load_UserToolSessionApproval(obj: Any) -> "UserToolSessionApproval":
    assert isinstance(obj, dict)
    kind = obj.get("kind")
    match kind:
        case "commands": return UserToolSessionApprovalCommands.from_dict(obj)
        case "read": return UserToolSessionApprovalRead.from_dict(obj)
        case "write": return UserToolSessionApprovalWrite.from_dict(obj)
        case "mcp": return UserToolSessionApprovalMcp.from_dict(obj)
        case "memory": return UserToolSessionApprovalMemory.from_dict(obj)
        case "custom-tool": return UserToolSessionApprovalCustomTool.from_dict(obj)
        case "extension-management": return UserToolSessionApprovalExtensionManagement.from_dict(obj)
        case "workflow": return UserToolSessionApprovalWorkflow.from_dict(obj)
        case "extension-launch": return UserToolSessionApprovalExtensionLaunch.from_dict(obj)
        case "extension-env-access": return UserToolSessionApprovalExtensionEnvAccess.from_dict(obj)
        case _: raise ValueError(f"Unknown UserToolSessionApproval kind: {kind!r}")


# A content block within a tool result, which may be text, terminal output, image, audio, or a resource
ToolExecutionCompleteContent = ToolExecutionCompleteContentText | ToolExecutionCompleteContentShellExit | ToolExecutionCompleteContentImage | ToolExecutionCompleteContentAudio | ToolExecutionCompleteContentResourceLink | ToolExecutionCompleteContentResource


# A model-facing binary result as persisted: full inline data, a size-omitted marker, or a deduplicated asset reference
PersistedBinaryResult = PersistedBinaryImage | OmittedBinaryResult | BinaryAssetReference


# A user message attachment — a file, directory, code selection, blob, GitHub reference, GitHub-anchored pointer, or extension-supplied context payload
Attachment = AttachmentFile | AttachmentDirectory | AttachmentSelection | AttachmentGitHubReference | AttachmentGitHubCommit | AttachmentGitHubRelease | AttachmentGitHubActionsJob | AttachmentGitHubRepository | AttachmentGitHubFileDiff | AttachmentGitHubTreeComparison | AttachmentGitHubUrl | AttachmentGitHubFile | AttachmentGitHubSnippet | AttachmentBlob | AttachmentExtensionContext | AttachmentSessionReference


# Canonical runtime-owned Assisted Permissions assessment for one permission request. This assessment is advisory; `permission.completed` remains the authoritative final permission decision.
AssistedApprovalAssessment = AssistedApprovalAssessmentUnavailable | AssistedApprovalAssessmentNotRun | AssistedApprovalAssessmentExcluded | AssistedApprovalAssessmentCompleted | AssistedApprovalAssessmentFailed


# Derived user-facing permission prompt details for UI consumers
PermissionPromptRequest = PermissionPromptRequestCommands | PermissionPromptRequestWrite | PermissionPromptRequestRead | PermissionPromptRequestMcp | PermissionPromptRequestUrl | PermissionPromptRequestMemory | PermissionPromptRequestCustomTool | PermissionPromptRequestPath | PermissionPromptRequestHook | PermissionPromptRequestExtensionManagement | PermissionPromptRequestWorkflow | PermissionPromptRequestExtensionLaunch | PermissionPromptRequestExtensionEnvAccess


# Details of the permission being requested
PermissionRequest = PermissionRequestShell | PermissionRequestWrite | PermissionRequestRead | PermissionRequestMcp | PermissionRequestUrl | PermissionRequestMemory | PermissionRequestCustomTool | PermissionRequestHook | PermissionRequestExtensionManagement | PermissionRequestWorkflow | PermissionRequestExtensionLaunch | PermissionRequestExtensionEnvAccess


# Location within a cited source (character, page, or content-block range) that supports a span.
CitationLocation = CitationLocationChar | CitationLocationPage | CitationLocationBlock


# Structured metadata identifying what triggered this notification
SystemNotification = SystemNotificationAgentCompleted | SystemNotificationAgentIdle | SystemNotificationNewInboxMessage | SystemNotificationShellCompleted | SystemNotificationShellDetachedCompleted | SystemNotificationInstructionDiscovered | SystemNotificationWorkflowCompleted | SystemNotificationUnclassified


# The approval to add as a session-scoped rule
UserToolSessionApproval = UserToolSessionApprovalCommands | UserToolSessionApprovalRead | UserToolSessionApprovalWrite | UserToolSessionApprovalMcp | UserToolSessionApprovalMemory | UserToolSessionApprovalCustomTool | UserToolSessionApprovalExtensionManagement | UserToolSessionApprovalWorkflow | UserToolSessionApprovalExtensionLaunch | UserToolSessionApprovalExtensionEnvAccess


# The embedded resource contents, either text or base64-encoded binary
ToolExecutionCompleteContentResourceDetails = EmbeddedTextResourceContents | EmbeddedBlobResourceContents


# The result of the permission request
PermissionResult = PermissionApproved | PermissionApprovedReadOnlyForSession | PermissionApprovedForSession | PermissionApprovedForLocation | PermissionCancelled | PermissionDeniedByRules | PermissionDeniedNoApprovalRuleAndCouldNotRequestFromUser | PermissionDeniedInteractivelyByUser | PermissionDeniedByContentExclusionPolicy | PermissionDeniedByPermissionRequestHook


# Experimental: this enum is part of an experimental API and may change or be removed.
class AssistedApprovalCompletedRecommendation(Enum):
    "Usable verdict returned by the Assisted Permissions judge."
    # The judge recommends automatic approval.
    APPROVE = "approve"
    # The judge requires an explicit permission decision.
    REQUIRE_APPROVAL = "requireApproval"


# Experimental: this enum is part of an experimental API and may change or be removed.
class AssistedApprovalJudgeFailureReason(Enum):
    "Why the assisted-approval judge produced no usable recommendation. Present only alongside an `error` recommendation, where the human-readable reason is a fixed string and therefore cannot distinguish these cases. Intended to make a judge failure reportable by a consumer that has no access to the host's logs."
    # The judge model call exceeded its deadline.
    TIMEOUT = "timeout"
    # The judge model call was cancelled before it returned.
    ABORT = "abort"
    # The judge model call completed but returned no content.
    EMPTY_RESPONSE = "empty_response"
    # The judge model call failed (for example a transport, authentication, or rate-limit error).
    MODEL_ERROR = "model_error"
    # The judge model replied, but the reply carried no ALLOW/DENY verdict.
    PARSE_ERROR = "parse_error"


# Experimental: this enum is part of an experimental API and may change or be removed.
class AssistedApprovalRecommendation(Enum):
    "Outcome of the assisted-approval safety judge for a permission request. Present only in assisted mode; its absence means the judge did not evaluate the request."
    # The judge evaluated the request and recommends automatically approving it.
    APPROVE = "approve"
    # The judge evaluated the request and does not recommend automatically approving it; explicit approval is required. Whether that means prompting, denying, or something else is the consumer's decision.
    REQUIRE_APPROVAL = "requireApproval"
    # Assisted mode is enabled, but this request category is never automatically approvable (for example, sandbox-bypass requests), so the judge was not consulted.
    EXCLUDED = "excluded"
    # The judge was consulted but did not return a usable recommendation, so the request requires explicit approval.
    ERROR = "error"


# Experimental: this enum is part of an experimental API and may change or be removed.
class CitationProvider(Enum):
    "The system that produced a citation."
    # Citation produced by an Anthropic (Claude) model response.
    ANTHROPIC = "anthropic"
    # Citation produced by an OpenAI model response.
    OPENAI = "openai"
    # Citation synthesized client-side by the runtime from tool output.
    CLIENT = "client"


# Experimental: this enum is part of an experimental API and may change or be removed.
class FusionConversationScope(Enum):
    "Conversation scope in which a HydraFusion phase executes."
    # Canonical root conversation history.
    ROOT = "root"
    # Isolated read-only review history that does not enter the root conversation.
    REVIEW = "review"


# Experimental: this enum is part of an experimental API and may change or be removed.
class FusionFollowUpAction(Enum):
    "Server-recommended routing behavior for a later HydraFusion turn."
    # Reuse the durable primary model without routing.
    REUSE_PRIMARY = "reuse_primary"
    # Request a new routing decision.
    REROUTE = "reroute"


# Experimental: this enum is part of an experimental API and may change or be removed.
class FusionPattern(Enum):
    "Validated HydraFusion execution pattern."
    # Run one primary solver phase.
    SINGLE = "single"
    # Run a primary phase, a judge, and an optional repair.
    CASCADE = "cascade"
    # Run a primary draft, a read-only critique, and a revision.
    CRITIQUE = "critique"


# Experimental: this enum is part of an experimental API and may change or be removed.
class FusionPhaseActivityKind(Enum):
    "Content-safe activity observed while a HydraFusion phase is running."
    # The provider produced additional private output bytes.
    MODEL_OUTPUT = "model_output"
    # A tool began executing inside the phase.
    TOOL_STARTED = "tool_started"
    # A tool finished executing inside the phase.
    TOOL_COMPLETED = "tool_completed"


# Experimental: this enum is part of an experimental API and may change or be removed.
class FusionPhaseKind(Enum):
    "HydraFusion phase kind."
    # Primary solver phase.
    PRIMARY = "primary"
    # Read-only cascade judge phase.
    JUDGE = "judge"
    # Cascade repair phase.
    REPAIR = "repair"
    # Initial critique-pattern draft phase.
    DRAFT = "draft"
    # Read-only critique phase.
    CRITIC = "critic"
    # Critique-pattern revision phase.
    REVISION = "revision"
    # Follow-up phase continuing from the resolved model.
    FOLLOW_UP = "follow_up"


# Experimental: this enum is part of an experimental API and may change or be removed.
class FusionPhaseStatus(Enum):
    "Durable outcome status of a HydraFusion phase."
    # The phase completed successfully.
    SUCCEEDED = "succeeded"
    # The phase failed.
    FAILED = "failed"
    # The phase was cancelled.
    CANCELLED = "cancelled"


# Experimental: this enum is part of an experimental API and may change or be removed.
class _FusionProjectionMode(Enum):
    "How a durable phase checkpoint contributes its exact message to canonical root history."
    # Append the exact root message immediately.
    APPEND = "append"
    # Hold a terminal message outside canonical history until the final commit selects it.
    STAGED = "staged"
    # Do not project the checkpoint into root history.
    NONE = "none"


# Experimental: this enum is part of an experimental API and may change or be removed.
class FusionTurnKind(Enum):
    "Kind of turn for which HydraFusion routing is running."
    # A user-message turn.
    USER = "user"
    # A conversation-compaction turn.
    COMPACTION = "compaction"


# Experimental: this enum is part of an experimental API and may change or be removed.
class ManagedPluginProgressPhase(Enum):
    "Current phase of organization-required plugin preparation."
    # Managed settings are still resolving before plugin preparation can be planned.
    INITIALIZING = "initializing"
    # Required plugin content is being installed.
    INSTALLING = "installing"
    # Installed required plugin content is being updated.
    UPDATING = "updating"
    # Managed plugin preparation has completed.
    COMPLETE = "complete"


# Experimental: this enum is part of an experimental API and may change or be removed.
class ModelProviderKind(Enum):
    "The neutral kind of a model provider — the model analog of `AccountKind`. A model provider is the live, entitled source a model came from; central code never branches on this beyond a single dispatch."
    # GitHub Copilot / CAPI models, spawned by a github-resolving account that holds a Copilot seat.
    COPILOT = "copilot"
    # Microsoft 365 Copilot (Loki) inference models, spawned by a resolvable Entra-derived Loki account.
    LOKI = "loki"


# Experimental: this enum is part of an experimental API and may change or be removed.
class NextActionSuggestionKind(Enum):
    "What a Next Action Prediction suggestion is for."
    # The user's next message, for the empty input or a pending question.
    REPLY = "reply"
    # A correction for the running agent.
    STEER = "steer"


# Experimental: this enum is part of an experimental API and may change or be removed.
class PermissionMessageAuthorizationPolarity(Enum):
    "Direction stored in a historical extractor claim. Current runtimes do not apply it."
    # Historical claim recorded as a grant.
    GRANT = "grant"
    # Historical claim recorded as a denial.
    DENIAL = "denial"


# Experimental: this enum is part of an experimental API and may change or be removed.
class PermissionMode(Enum):
    "Permission mode for the session."
    # Permission requests follow the normal approval flow.
    MANUAL = "manual"
    # Permission requests include an LLM safety recommendation; clients may automatically approve requests judged acceptable.
    ASSISTED = "assisted"
    # Tool, path, and URL permission requests are automatically approved.
    ALLOW_ALL = "allow-all"


# Experimental: this enum is part of an experimental API and may change or be removed.
class PermissionRecommendation(Enum):
    "Advisory recommendation the runtime attaches to a permission request whose origin it can vouch for by construction. Unlike the auto-approval judge this does not depend on auto mode and does not evaluate what the tool call does; its absence simply means the runtime has no opinion and the request follows the host's normal approval flow."
    # The runtime vouches for the request's origin and recommends approving it without prompting. The host still owns the decision and may deny it; deny rules, managed policy, and the auto-approval safety judge all outrank this recommendation.
    APPROVE = "approve"


# Experimental: this enum is part of an experimental API and may change or be removed.
class SensitivityLabelOutcome(Enum):
    "How the provider resolved the sensitivity label for one model request"
    # The request inherited the sensitivity label carried in `label`.
    INHERITED = "inherited"
    # The request's sources carried no sensitivity labels.
    NO_SOURCE_LABELS = "no_source_labels"
    # The request's sources were labeled, but no label applies to the request.
    NO_APPLICABLE_LABEL = "no_applicable_label"
    # The provider could not determine the label; `failure` may describe why.
    INDETERMINATE = "indeterminate"


# Experimental: this enum is part of an experimental API and may change or be removed.
class ToolExecutionCompleteFileEditKind(Enum):
    "Kind of file mutation committed by a built-in editing tool."
    # A file was created.
    CREATE = "create"
    # A file was written by an edit operation.
    EDIT = "edit"
    # A file was deleted.
    DELETE = "delete"

    @classmethod
    def _missing_(cls, value: object) -> "ToolExecutionCompleteFileEditKind | None":
        if not isinstance(value, str):
            return None
        member = object.__new__(cls)
        member._name_ = "UNKNOWN"
        member._value_ = value
        return cls._value2member_map_.setdefault(value, member)


# Experimental: this enum is part of an experimental API and may change or be removed.
class UIEphemeralQueryPhase(Enum):
    "Lifecycle phase for a Rust-owned ephemeral query stream."
    # The ephemeral query stream has begun.
    STARTED = "started"
    # A partial result chunk was produced by the stream.
    CHUNK = "chunk"
    # The ephemeral query stream finished successfully.
    COMPLETED = "completed"
    # The ephemeral query stream ended with an error.
    FAILED = "failed"
    # The ephemeral query stream was cancelled before completing.
    ABORTED = "aborted"


class AbortReason(Enum):
    "Finite reason code describing why the current turn was aborted"
    # The local user requested the abort, for example by pressing Ctrl+C in the CLI.
    USER_INITIATED = "user_initiated"
    # A remote command requested the abort.
    REMOTE_COMMAND = "remote_command"
    # An MCP server delivered a user.abort notification.
    USER_ABORT = "user_abort"
    # Autopilot stopped the run because the active objective reached its user-set --max-ai-credits limit.
    AUTOPILOT_CREDIT_LIMIT = "autopilot_credit_limit"


class AgentInterruptedActivity(Enum):
    "What the agent was doing when the user interrupted it."
    # A request to the model was open.
    MODEL_CALL = "model_call"
    # The turn was sleeping between retry attempts.
    RETRY_BACKOFF = "retry_backoff"
    # One or more tools were executing.
    TOOL_CALL = "tool_call"
    # Background sub-agents were running while the main loop was idle.
    BACKGROUND_AGENT = "background_agent"


class AgentInterruptedCancelPhase(Enum):
    "Where the interruption landed relative to the first streamed token."
    # No output had been produced when the request was cancelled.
    PRE_FIRST_TOKEN = "pre_first_token"
    # The response was already streaming when the request was cancelled.
    MID_STREAM = "mid_stream"


class AgentModelPolicy(Enum):
    "Whether configured models are advisory preferences or required constraints"
    # Treat the authored models as advisory preferences that callers may override.
    PREFERRED = "preferred"
    # Require subagent execution to use one of the authored models.
    REQUIRED = "required"


class AiCreditsStatus(Enum):
    "Whether the accumulated numeric AI-credit subtotal covers the observed calls."
    # Every observed call supplied an AI-credit amount, including an explicit zero.
    COMPLETE = "complete"
    # Some calls supplied amounts and some did not; the numeric value is only a reported subtotal.
    PARTIAL = "partial"
    # No AI-credit amount was reported for the observed calls. Numeric zero is not a zero-cost claim.
    UNAVAILABLE = "unavailable"


class AssistantMessageToolRequestCallerType(Enum):
    "Hosted program caller type"
    PROGRAM = "program"


class AssistantMessageToolRequestType(Enum):
    "Tool call type: \"function\" for standard tool calls, \"custom\" for grammar-based tool calls. Defaults to \"function\" when absent."
    # Standard function-style tool call.
    FUNCTION = "function"
    # Custom grammar-based tool call.
    CUSTOM = "custom"


class AssistantUsageApiEndpoint(Enum):
    "API endpoint used for this model call, matching CAPI supported_endpoints vocabulary"
    # Chat Completions API endpoint.
    CHAT_COMPLETIONS = "/chat/completions"
    # Anthropic Messages API endpoint.
    V1_MESSAGES = "/v1/messages"
    # Responses API endpoint.
    RESPONSES = "/responses"
    # WebSocket Responses API endpoint.
    WS_RESPONSES = "ws:/responses"
    # Gemini Interactions API endpoint.
    INTERACTIONS = "/interactions"


class AssistantUsageTransport(Enum):
    "Transport used for a successful model call"
    # HTTP transport, including SSE streams.
    HTTP = "http"
    # WebSocket transport.
    WEBSOCKET = "websocket"


class AttachmentGitHubReferenceType(Enum):
    "Type of GitHub reference"
    # GitHub issue reference.
    ISSUE = "issue"
    # GitHub pull request reference.
    PR = "pr"
    # GitHub discussion reference.
    DISCUSSION = "discussion"


class AutoModeResolvedReasoningBucket(Enum):
    "Coarse request-difficulty bucket for UX explainability"
    # The request looks low-reasoning; a lighter model is appropriate.
    LOW = "low"
    # The request needs a moderate amount of reasoning.
    MEDIUM = "medium"
    # The request looks high-reasoning; a stronger model is appropriate.
    HIGH = "high"


class AutoModeSwitchResponse(Enum):
    "The user's auto-mode-switch choice"
    # Switch models for this request.
    YES = "yes"
    # Switch models now and keep using the replacement automatically.
    YES_ALWAYS = "yes_always"
    # Do not switch models.
    NO = "no"


class AutoTier(Enum):
    "Extensible routing preference for the virtual `auto` model. New identifiers must be advertised and enabled by the provider. `fast` is an integrator-only latency preset."
    # Optimize for efficiency.
    EFFICIENCY = "efficiency"
    # Balance efficiency and intelligence.
    BALANCE = "balance"
    # Optimize for intelligence.
    INTELLIGENCE = "intelligence"
    # Integrator-only preset that optimizes for latency.
    FAST = "fast"

    @classmethod
    def _missing_(cls, value: object):
        if not isinstance(value, str):
            return None
        member = object.__new__(cls)
        member._name_ = None
        member._value_ = value
        return cls._value2member_map_.setdefault(value, member)


class AutoTierSwitchFailureReason(Enum):
    "Terminal reason an Auto preference activation failed."
    # The candidate model was rejected by model policy.
    POLICY_REJECTED = "policy_rejected"
    # The Auto routing request failed or returned an unusable response.
    REQUEST_FAILED = "request_failed"
    # The runtime could not prepare the Auto routing request.
    SETUP_FAILED = "setup_failed"
    # The provider does not support Auto routing.
    UNSUPPORTED = "unsupported"


class AutopilotObjectiveChangedOperation(Enum):
    "The type of operation performed on the autopilot objective state file"
    # Autopilot objective state file was created for a new objective.
    CREATE = "create"
    # Autopilot objective state file was updated for an existing objective.
    UPDATE = "update"
    # Autopilot objective state file was deleted or cleared.
    DELETE = "delete"


class AutopilotObjectiveChangedStatus(Enum):
    "Current autopilot objective status, if one exists"
    # Objective is active and can drive autopilot continuations.
    ACTIVE = "active"
    # Objective is paused and will not drive autopilot continuations.
    PAUSED = "paused"
    # Legacy objective state indicating the previous continuation cap was reached.
    CAP_REACHED = "cap_reached"
    # Objective was completed by the agent.
    COMPLETED = "completed"


class BinaryAssetReferenceType(Enum):
    "Binary result type discriminator. Use \"image\" for images and \"resource\" for other binary data."
    # Binary image data.
    IMAGE = "image"
    # Other binary resource data.
    RESOURCE = "resource"


class BinaryAssetType(Enum):
    "Binary asset type discriminator. Use \"image\" for images and \"resource\" otherwise."
    # Binary image data.
    IMAGE = "image"
    # Other binary resource data.
    RESOURCE = "resource"


class CompactionTrigger(Enum):
    "What initiated a conversation compaction"
    # Background compaction started automatically because context utilization crossed the background threshold.
    THRESHOLD = "threshold"
    # Compaction forced by a context-limit model response (e.g. HTTP 413) before retrying the request.
    CONTEXT_LIMIT_RETRY = "context_limit_retry"
    # User-requested compaction, e.g. the /compact command or the history.compact API.
    MANUAL = "manual"
    # Emergency compaction triggered by high process memory usage.
    MEMORY_PRESSURE = "memory_pressure"
    # Compaction requested while switching to a model with a smaller context window, including a HydraFusion turn's routed root model.
    MODEL_SWITCH = "model_switch"


class CompletionReceiptStopReason(Enum):
    "Runtime reason the completion decision was accepted."
    # The model reached a natural terminal response.
    NATURAL = "natural"
    # A terminal tool ended the interaction.
    TERMINAL_TOOL = "terminal_tool"
    # The configured agentStop continuation limit was reached.
    AGENT_STOP_BLOCK_LIMIT = "agent_stop_block_limit"


class CompletionReceiptToolStatus(Enum):
    "Structured terminal status from a tool completion event."
    # The tool completed successfully.
    SUCCESS = "success"
    # The tool failed without a more specific structured status.
    FAILURE = "failure"
    # The tool exceeded its time budget.
    TIMEOUT = "timeout"
    # The user rejected the tool call.
    REJECTED = "rejected"
    # The permissions service denied the tool call.
    DENIED = "denied"


class ContextTier(Enum):
    "Allowed values for the `ContextTier` enumeration."
    # Default context tier with standard context window size.
    DEFAULT = "default"
    # Extended context tier with a larger context window.
    LONG_CONTEXT = "long_context"


class DlpBlockKind(Enum):
    "Data loss prevention (DLP) block reported by the model provider's exact error code. Resending the same conversation is blocked again; rewind to the user.message whose messageId equals the error's originatingMessageId."
    # The provider's DLP policy blocked the prompt (provider code `prompt_dlp_blocked`).
    PROMPT_DLP_BLOCKED = "prompt_dlp_blocked"
    # The provider blocked restricted content included inline in the request (provider code `inline_restricted`).
    INLINE_RESTRICTED = "inline_restricted"


class ElicitationCompletedAction(Enum):
    "The user action: \"accept\" (submitted form), \"decline\" (explicitly refused), or \"cancel\" (dismissed)"
    # The user submitted the requested form.
    ACCEPT = "accept"
    # The user explicitly declined the request.
    DECLINE = "decline"
    # The user dismissed the request.
    CANCEL = "cancel"


class ElicitationRequestedMode(Enum):
    "Elicitation mode; \"form\" for structured input, \"url\" for browser-based. Defaults to \"form\" when absent."
    # Structured form-based elicitation.
    FORM = "form"
    # Browser URL-based elicitation.
    URL = "url"


class ExitPlanModeAction(Enum):
    "Exit plan mode action"
    # Exit plan mode without starting implementation.
    EXIT_ONLY = "exit_only"
    # Exit plan mode and continue in interactive mode.
    INTERACTIVE = "interactive"
    # Exit plan mode and continue autonomously.
    AUTOPILOT = "autopilot"
    # Exit plan mode and continue with parallel autonomous workers.
    AUTOPILOT_FLEET = "autopilot_fleet"


class ExtensionsLoadedExtensionSource(Enum):
    "Extension provenance"
    # Extension discovered from the current project.
    PROJECT = "project"
    # Extension discovered from the user's extension directory.
    USER = "user"
    # Extension contributed by an installed plugin.
    PLUGIN = "plugin"
    # Extension discovered from the current session's state directory.
    SESSION = "session"
    # Standalone extension supplied by the SDK host through extensionPaths.
    EXPLICIT = "explicit"


class ExtensionsLoadedExtensionStatus(Enum):
    "Current status: running, dormant, disabled, failed, or starting"
    # The extension process is running.
    RUNNING = "running"
    # The extension is enabled and discoverable but not yet requested.
    DORMANT = "dormant"
    # The extension is installed but disabled.
    DISABLED = "disabled"
    # The extension failed to start or crashed.
    FAILED = "failed"
    # The extension process is starting.
    STARTING = "starting"


class FusionFeedbackReason(Enum):
    "User-initiated change that prompted Fusion feedback."
    # The user switched from Fusion to a concrete model.
    LEFT_FUSION = "left_fusion"
    # The user changed Fusion tiers.
    SWITCHED_TIER = "switched_tier"


class FusionFeedbackResponse(Enum):
    "User's rating of the Fusion experience."
    # The experience was good.
    POSITIVE = "positive"
    # The experience was bad.
    NEGATIVE = "negative"


class HandoffSourceType(Enum):
    "Origin type of the session being handed off"
    # The handoff originated from a remote session.
    REMOTE = "remote"
    # The handoff originated from a local session.
    LOCAL = "local"


class HostInstructionRole(Enum):
    "Model-facing role of an instruction supplied by the owning host."
    # System instruction supplied by the owning host.
    SYSTEM = "system"
    # Developer instruction supplied by the owning host.
    DEVELOPER = "developer"


class HumanResponseActor(Enum):
    "Controlled provenance for a typed runtime response. Only `human_response`, minted by a trusted direct-interaction ingress, is human authorization evidence."
    # A built-in trusted client submitted the response after direct human interaction.
    HUMAN_RESPONSE = "human_response"
    # A host or SDK automation submitted the response without direct human interaction.
    HOST_AUTOMATION = "host_automation"
    # The response came through a legacy or otherwise unattributed ingress.
    UNKNOWN = "unknown"


class HumanResponseAskUserAction(Enum):
    "How the person refused a built-in `ask_user` question instead of answering it."
    # The person explicitly declined the question.
    DECLINE = "decline"
    # The person dismissed the question.
    CANCEL = "cancel"


class HumanResponseRecordedResponseResponseKind(Enum):
    "Exact runtime-owned question or reviewed plan paired with the typed response that settled it. A refusal records the question without an answer and never grants authority. discriminator"
    ASK_USER = "ask_user"
    USER_INPUT = "user_input"
    EXIT_PLAN_MODE = "exit_plan_mode"


class IndexedSearchDisabledReason(Enum):
    "Configuration, policy, or workspace condition that disabled indexed search."
    # Indexed search was explicitly disabled by the environment.
    USE_TGREP_FALSE = "use_tgrep_false"
    # Search uses the external ripgrep binary instead of bundled search.
    USE_BUILTIN_RIPGREP_FALSE = "use_builtin_ripgrep_false"
    # Organization policy disables indexed search.
    ORGANIZATION = "organization"
    # Authentication has not resolved organization policy.
    ORGANIZATION_POLICY_AUTH_PENDING = "organization_policy_auth_pending"
    # Organization policy could not be determined.
    ORGANIZATION_POLICY_UNKNOWN = "organization_policy_unknown"
    # The workspace uses a virtualized or network filesystem.
    VIRTUAL_FILESYSTEM = "virtual_filesystem"
    # The workspace is inside a Windows cloud-sync root.
    CLOUD_SYNC_ROOT = "cloud_sync_root"
    # The Windows cloud-sync safety check failed.
    CLOUD_SYNC_DETECTION_FAILED = "cloud_sync_detection_failed"
    # The workspace is not available on the runtime's local filesystem.
    WORKSPACE_NOT_LOCAL = "workspace_not_local"
    # Another process holds the machine-wide indexed-search server slot.
    SERVER_LIMIT = "server_limit"
    # The workspace is a filesystem or network-share root.
    FILESYSTEM_ROOT = "filesystem_root"
    # The workspace is the user's home directory.
    HOME_DIRECTORY = "home_directory"
    # The user's home directory could not be determined.
    HOME_DIRECTORY_DETECTION_FAILED = "home_directory_detection_failed"


class IndexedSearchErrorType(Enum):
    "Category of an indexed-search server failure."
    # The indexed-search server could not be spawned.
    SPAWN_ERROR = "spawn_error"
    # The indexed-search server exited unexpectedly.
    UNEXPECTED_EXIT = "unexpected_exit"
    # The indexed-search server was terminated by a signal.
    KILLED_BY_SIGNAL = "killed_by_signal"


class IndexedSearchIncrementalPhase(Enum):
    "Phase of an incremental indexed-search update."
    # A workspace scan found changes to index.
    CHANGES_DETECTED = "changes_detected"
    # The incremental index update completed.
    UPDATED = "updated"


class IndexedSearchOutcome(Enum):
    "Result of an indexed-search startup attempt."
    # A new indexed-search server was started.
    STARTED = "started"
    # The repository has too few files for automatic indexing.
    SKIPPED_BELOW_THRESHOLD = "skipped_below_threshold"
    # No Git repository was found and indexing was not forced.
    SKIPPED_NO_GITROOT = "skipped_no_gitroot"
    # Configuration, policy, or workspace safety disabled indexing.
    SKIPPED_DISABLED = "skipped_disabled"
    # An existing indexed-search server was reused.
    REUSED_EXISTING = "reused_existing"
    # The startup attempt failed.
    FAILED = "failed"


class IndexedSearchState(Enum):
    "Live indexed-search state for this session activation, never inferred from persisted history."
    # Indexed search is not active for this session.
    DISABLED = "disabled"
    # Indexed-search startup is in progress.
    STARTING = "starting"
    # The indexed-search server started successfully; its index may still be warming.
    ENABLED = "enabled"
    # The indexed-search server and its index are ready.
    READY = "ready"
    # Indexed-search startup or the active server failed.
    FAILED = "failed"


class InstructionUpdateAuthority(Enum):
    "Authority responsible for an instruction update"
    # The runtime generated the instruction.
    RUNTIME = "runtime"
    # The SDK host supplied the instruction.
    HOST = "host"
    # Managed policy supplied the instruction.
    MANAGED_POLICY = "managedPolicy"


class InstructionUpdateBoundary(Enum):
    "Earliest legal insertion boundary for an instruction update"
    # Insert after the current tool-result run and before the next model request.
    AFTER_TOOL_RESULTS = "afterToolResults"
    # Insert immediately before the next model request at a provider-legal boundary.
    NEXT_MODEL_REQUEST = "nextModelRequest"


class InstructionUpdateFallback(Enum):
    "Deterministic behavior when the active provider cannot represent the requested update"
    # Rebuild the leading system prompt rather than silently dropping the update.
    REBUILD_SYSTEM_PROMPT = "rebuildSystemPrompt"
    # Reject the update without changing authoritative instructions.
    REJECT = "reject"


class InstructionUpdateLifetime(Enum):
    "How long an instruction update remains authoritative"
    # Persists in event order across replay, resume, rewind, fork, and compaction.
    PERSISTENT = "persistent"
    # Applies only to the current turn and is not restored from durable history.
    TURN = "turn"


class ManagedSettingsEnforcedAction(Enum):
    "The category of runtime action that enterprise managed settings governed (blocked or capped)"
    # An attempt to enter a permission mode governed by managed policy was refused or capped. The `setting` and `escalation` fields identify whether this was bypass permissions or Assisted Permissions.
    BYPASS_PERMISSIONS_BLOCKED = "bypass_permissions_blocked"


class ManagedSettingsEnforcedEscalation(Enum):
    "For a `bypass_permissions_blocked` action, which permission-mode or escalation primitive was refused"
    # Full allow-all permissions — automatically approving tools, paths, and URLs.
    ALLOW_ALL = "allow_all"
    # Automatic approval of all tool permission requests.
    APPROVE_ALL = "approve_all"
    # Assisted Permissions — uses an LLM review to reduce prompts, distinct from allow-all and not a hard security boundary.
    ASSISTED_APPROVAL = "assisted_approval"
    # Unrestricted filesystem access outside the session's allowed directories.
    UNRESTRICTED_PATHS = "unrestricted_paths"
    # Unrestricted URL fetch access.
    UNRESTRICTED_URLS = "unrestricted_urls"
    # A server-wide MCP "Always Allow" (or `--allow-tool <server>`) blanket that would auto-approve every tool from an MCP server. Capped to per-tool approval; each tool still prompts.
    SERVER_WIDE_MCP_APPROVAL = "server_wide_mcp_approval"


class ManagedSettingsResolvedSource(Enum):
    "Summary of which managed-settings channels contributed to the effective session policy. Use the per-channel booleans for exact provenance."
    # Only the server/account channel contributed.
    SERVER = "server"
    # Only the device MDM/plist/registry/file channel contributed.
    DEVICE = "device"
    # Only session-local SDK-host injection contributed.
    CLIENT = "client"
    # A policy helper registered by device or server policy contributed. Device registration takes priority when present.
    POLICY_HELPER = "policyHelper"
    # More than one channel contributed. Ordinary keys resolve device over server over policy helper per key, while permissions compose restrictively across all present layers.
    MIXED = "mixed"
    # No managed policy is in force (no channel contributed).
    NONE = "none"


class McpHeadersRefreshCompletedOutcome(Enum):
    "How the pending MCP headers refresh request resolved."
    # The host supplied dynamic headers.
    HEADERS = "headers"
    # The host responded with no dynamic headers.
    NONE = "none"
    # The host credential broker rejected or failed the refresh.
    ERROR = "error"
    # No response arrived within the bounded window.
    TIMEOUT = "timeout"


class McpHeadersRefreshRequiredReason(Enum):
    "Why dynamic headers are being requested."
    # The transport is making its first dynamic header request for this server.
    STARTUP = "startup"
    # The previously cached dynamic headers expired.
    TTL_EXPIRED = "ttl-expired"
    # The server returned 401 and stale dynamic headers were invalidated.
    AUTH_FAILED = "auth-failed"


class McpOauthCompletionOutcome(Enum):
    "How the pending MCP OAuth request was completed"
    # The request completed with a token-backed OAuth provider.
    TOKEN = "token"
    # The request completed without an OAuth provider.
    CANCELLED = "cancelled"


class McpOauthRecoveryCompletedOutcome(Enum):
    "Terminal outcome of the original authorization reservation, including reconnect"
    # Credentials were renewed and the server reconnected.
    SUCCEEDED = "succeeded"
    # The recovery was cancelled before it completed.
    CANCELLED = "cancelled"
    # Credential renewal or reconnect failed, or the server was dropped.
    FAILED = "failed"


class McpOauthRequestReason(Enum):
    "Reason the runtime is requesting host-provided MCP OAuth credentials"
    # Initial credentials are required before connecting to the MCP server.
    INITIAL = "initial"
    # The current host-provided credential was rejected and a replacement is requested.
    REFRESH = "refresh"
    # The server requires a new host authorization flow before continuing.
    REAUTH = "reauth"
    # The server requires a credential with additional scope or audience.
    UPSCOPE = "upscope"


class McpServerSource(Enum):
    "Configuration source: user, workspace, plugin, builtin, managed, or account"
    # Server configured in the user's global MCP configuration.
    USER = "user"
    # Server configured by the current workspace.
    WORKSPACE = "workspace"
    # Server contributed by an installed plugin.
    PLUGIN = "plugin"
    # Server bundled with the runtime.
    BUILTIN = "builtin"
    # Server supplied by a trusted host-managed catalog.
    MANAGED = "managed"
    # Server contributed by a signed-in account; enablement and organization policy still apply.
    ACCOUNT = "account"


class McpServerStatus(Enum):
    "Connection status: connected, failed, needs-auth, pending, disabled, stopped, or not_configured"
    # The server is connected and available.
    CONNECTED = "connected"
    # The server failed to connect or initialize.
    FAILED = "failed"
    # The server requires authentication before it can connect.
    NEEDS_AUTH = "needs-auth"
    # The server connection is still being established.
    PENDING = "pending"
    # The server is configured but disabled.
    DISABLED = "disabled"
    # The server is not running: it may not have started yet, may have been explicitly stopped, or may be quarantined by restrictive managed policy. It can be restarted on demand when policy permits.
    STOPPED = "stopped"
    # The server is not configured for this session.
    NOT_CONFIGURED = "not_configured"


class McpServerTransport(Enum):
    "Transport mechanism: stdio, http, sse (deprecated), or memory (in-process MCP server)"
    # Server communicates over stdio with a local child process.
    STDIO = "stdio"
    # Server communicates over streamable HTTP.
    HTTP = "http"
    # Server communicates over Server-Sent Events (deprecated).
    SSE = "sse"
    # Server is backed by an in-memory runtime implementation.
    MEMORY = "memory"


class ModelCallFailureBadRequestKind(Enum):
    "For HTTP 400 failures only: whether the response carried a structured CAPI error envelope (structured_error, a deterministic validation failure) or no error body (bodyless, the transient gateway/proxy signature). Absent for non-400 failures."
    # The 400 response carried no error body (transient gateway/proxy signature).
    BODYLESS = "bodyless"
    # The 400 response carried a structured CAPI error envelope (deterministic validation failure).
    STRUCTURED_ERROR = "structured_error"


class ModelCallFailureKind(Enum):
    "Boundary that produced a model call failure"
    # The provider returned an API error response.
    API = "api"
    # The request transport failed before a usable API response completed.
    TRANSPORT = "transport"


class ModelCallFailureSource(Enum):
    "Where the failed model call originated"
    # Model call from the top-level agent.
    TOP_LEVEL = "top_level"
    # Model call from a sub-agent.
    SUBAGENT = "subagent"
    # Model call from MCP sampling.
    MCP_SAMPLING = "mcp_sampling"


class ModelCallFailureTransport(Enum):
    "Transport used for a failed model call"
    # HTTP transport, including SSE streams.
    HTTP = "http"
    # WebSocket transport.
    WEBSOCKET = "websocket"


class ModelCallFinalResult(Enum):
    "Final bounded result of one logical model operation after its internal retry loop settles"
    # The final attempt succeeded.
    SUCCESS = "success"
    # The final attempt failed with HTTP 400.
    HTTP_400 = "http_400"
    # The final attempt failed with HTTP 413.
    HTTP_413 = "http_413"
    # The final attempt failed with HTTP 429.
    HTTP_429 = "http_429"
    # The final attempt failed with another HTTP 4xx status.
    HTTP_4XX = "http_4xx"
    # The final attempt failed with an HTTP 5xx status.
    HTTP_5XX = "http_5xx"
    # The final attempt failed in the request transport.
    TRANSPORT_ERROR = "transport_error"
    # The final attempt failed without another bounded classification.
    OTHER_ERROR = "other_error"


class ModelCallFinishedOutcome(Enum):
    "Final outcome of one logical model dispatch after response acceptance processing"
    # The provider response was accepted for continued agent processing.
    SUCCESS = "success"
    # The dispatch ended with a provider or transport error.
    ERROR = "error"
    # The dispatch was cancelled before an accepted response was produced.
    CANCELLED = "cancelled"
    # The provider response was rejected during post-response acceptance processing.
    REJECTED = "rejected"


class _ModelCallProductStateError(Enum):
    "Bounded product-state failure classified before telemetry projection."
    # A Responses input item belongs to a different transport connection.
    INPUT_ITEM_CONNECTION_MISMATCH = "input_item_connection_mismatch"


class ModelCallRequestBodyCompressionFallback(Enum):
    "How the runtime fell back to an uncompressed request body after a compressed body was rejected"
    # A compressed body was rejected with HTTP 400 or 415 and this outcome comes from the single uncompressed resend.
    RETRIED = "retried"
    # Request body compression was already turned off for the session by an earlier rejection, so the body was sent uncompressed.
    DISABLED = "disabled"


class ModelCallRequestBodyEncoding(Enum):
    "Content-Encoding applied to the request body sent on the wire"
    # The request body was sent uncompressed (including every WebSocket request).
    IDENTITY = "identity"
    # The request body was sent gzip-compressed.
    GZIP = "gzip"
    # The request body was sent zstd-compressed.
    ZSTD = "zstd"


class ModelCallWebSocketFallbackErrorKind(Enum):
    "Normalized cause of the WebSocket failure that triggered the HTTP fallback"
    # DNS resolution of the WebSocket host failed.
    DNS = "dns"
    # The TLS handshake or a TLS record failed.
    TLS = "tls"
    # A WebSocket connect or read timed out.
    TIMEOUT = "timeout"
    # The peer refused the TCP connection.
    CONNECTION_REFUSED = "connection_refused"
    # The connection was reset, aborted, or ended mid-stream without a close.
    CONNECTION_RESET = "connection_reset"
    # The peer closed the WebSocket.
    CLOSED_BY_PEER = "closed_by_peer"
    # The runtime closed the WebSocket itself.
    CLOSED_LOCALLY = "closed_locally"
    # The socket was already closed before it was used.
    NOT_CONNECTED = "not_connected"
    # The upgrade or request was rejected with an HTTP status.
    HTTP_STATUS = "http_status"
    # A WebSocket protocol violation or an undecodable frame.
    PROTOCOL = "protocol"
    # The WebSocket request could not be built.
    CONFIGURATION = "configuration"
    # A failure that maps onto none of the other kinds.
    OTHER = "other"


class ModelCallWebSocketFallbackReason(Enum):
    "Why a WebSocket-capable model call was carried by the HTTP fallback"
    # The WebSocket connection could not be established.
    CONNECT_FAILED = "connect_failed"
    # No usable WebSocket connection was available for the request.
    CONNECTION_UNAVAILABLE = "connection_unavailable"
    # Sending the request over the WebSocket failed.
    SEND_FAILED = "send_failed"
    # The WebSocket returned a retryable API error.
    API_ERROR = "api_error"
    # The WebSocket transport failed before any output reached the consumer.
    TRANSPORT_FAILED = "transport_failed"


class ModelChangeSource(Enum):
    "Origin of an effective session model change."
    # The user selected a model directly with `/model <id>`.
    MODEL_COMMAND = "model_command"
    # The user selected the model with `/settings`.
    SETTINGS_COMMAND = "settings_command"
    # The user selected the model with the `/config` alias.
    CONFIG_COMMAND = "config_command"
    # The user selected the model in the model picker, including the picker opened by bare `/model`.
    MODEL_PICKER = "model_picker"
    # Organization-managed settings selected the model.
    MANAGED_SETTINGS = "managed_settings"
    # Repository settings selected the model.
    REPO_SETTINGS = "repo_settings"
    # Startup model resolution selected the model.
    STARTUP = "startup"
    # Selecting an agent selected its configured model.
    AGENT = "agent"
    # Entering, leaving, or reconfiguring plan mode selected the model.
    PLAN_MODE = "plan_mode"
    # The runtime selected the model automatically, such as rate-limit recovery or refusal fallback.
    AUTOMATIC = "automatic"
    # The user selected the promoted model from the changeboarding card or its keyboard shortcut.
    CHANGEBOARDING_SHORTCUT = "changeboarding_shortcut"
    # An SDK or RPC caller selected the model.
    SDK = "sdk"
    # The user accepted a CAPI-issued Auto tier recommendation.
    AUTO_TIER_RECOMMENDATION = "auto_tier_recommendation"


class ModelDeselectedReason(Enum):
    "Why the session no longer has an explicitly selected model."
    # A host-managed provider snapshot no longer publishes the selected model.
    PROVIDER_WITHDRAWN = "provider_withdrawn"


class OmittedBinaryOmittedReason(Enum):
    "Why the binary data is absent: it exceeded the inline size limit, its asset was unavailable, or its image format was unsupported"
    # Bytes exceeded the session's inline size limit.
    TOO_LARGE = "too_large"
    # The referenced binary asset could not be found (e.g. a truncated log).
    ASSET_UNAVAILABLE = "asset_unavailable"
    # The image format or MIME label is not accepted by the model.
    UNSUPPORTED_FORMAT = "unsupported_format"


class OmittedBinaryType(Enum):
    "Binary result type discriminator. Use \"image\" for images and \"resource\" for other binary data."
    # Binary image data.
    IMAGE = "image"
    # Other binary resource data.
    RESOURCE = "resource"


class PermissionApprovalEvaluationEvaluationStage(Enum):
    "Stage that produced this attribution."
    # The attribution stage is unknown.
    UNKNOWN = "unknown"
    # The request resolved before assisted-approval evaluation.
    NOT_REACHED = "not_reached"
    # A runtime gate skipped the judge.
    PRE_JUDGE = "pre_judge"
    # The judge interface produced the evaluation.
    JUDGE = "judge"
    # A cached recommendation or another request's outcome was reused.
    REUSE = "reuse"


class PermissionApprovalEvaluationJudgeStatus(Enum):
    "Status of the local judge interface, not proof of a model network call."
    # No authoritative attribution is available.
    UNKNOWN = "unknown"
    # This evaluation did not invoke the judge interface.
    NOT_CALLED = "not_called"
    # The judge interface returned a usable verdict.
    COMPLETED = "completed"
    # The judge interface returned an error.
    FAILED = "failed"
    # This evaluation reused a cached recommendation.
    CACHED = "cached"
    # This request inherited another decision without local judge attribution.
    INHERITED = "inherited"


class PermissionApprovalEvaluationReasonCode(Enum):
    "Machine-readable runtime gate reason, never a command, path or human rationale."
    # Attribution is missing or outside the supported vocabulary.
    UNKNOWN = "unknown"
    # The request resolved before assisted-approval evaluation.
    NOT_REACHED = "not-reached"
    # Assisted approval was inactive for this request.
    INACTIVE = "inactive"
    # The judge was skipped because authorization extraction could not safely establish a complete recent history.
    AUTHORIZATION_HISTORY_INCOMPLETE = "authorization-history-incomplete"
    # Managed policy required a human decision.
    MANAGED_APPROVAL_REQUIRED = "managed-approval-required"
    # An extension capability grant required explicit user consent.
    EXTENSION_PERMISSION_ACCESS = "extension-permission-access"
    # The request asked to bypass sandbox restrictions.
    SANDBOX_BYPASS = "sandbox-bypass"
    # An action field exceeded the judge input limit.
    ACTION_TOO_LONG = "action-too-long"
    # The action would grant login or privilege to whoever holds a key, which always requires explicit approval.
    CREDENTIAL_MINTING = "credential-minting"
    # An automation started the turn, and the command would use a live credential from a credential store, which requires explicit approval.
    CREDENTIAL_EXPOSURE = "credential-exposure"
    # The script path was not authorized for inspection.
    PATH_NOT_AUTHORIZED = "path-not-authorized"
    # A code source was excluded from review by content exclusion policy.
    CONTENT_EXCLUDED = "content-excluded"
    # The script working directory was invalid.
    INVALID_WORKING_DIRECTORY = "invalid-working-directory"
    # The script snapshot could not be read.
    UNREADABLE = "unreadable"
    # The script path was not a regular file.
    NOT_REGULAR_FILE = "not-regular-file"
    # The script snapshot exceeded the size limit.
    TOO_LARGE = "too-large"
    # The script snapshot was not UTF-8.
    NON_UTF8 = "non-utf8"
    # The script interpreter could not be inspected.
    INTERPRETER_UNAVAILABLE = "interpreter-unavailable"
    # The interpreter snapshot exceeded the size limit.
    INTERPRETER_TOO_LARGE = "interpreter-too-large"
    # The shell environment could not be reviewed.
    SHELL_ENVIRONMENT_UNREVIEWABLE = "shell-environment-unreviewable"
    # A script path could not be represented for review.
    UNREPRESENTABLE_PATH = "unrepresentable-path"
    # An interpreter wrapped a script that could not be reviewed.
    INTERPRETER_WRAPPED_SCRIPT = "interpreter-wrapped-script"
    # The script invocation could not be reviewed.
    UNREVIEWABLE_SCRIPT_INVOCATION = "unreviewable-script-invocation"
    # The script argument binding could not be reviewed.
    ARGUMENT_BINDING_UNREVIEWABLE = "argument-binding-unreviewable"
    # The shell command could not be analyzed for execution evidence.
    UNSUPPORTED_COMMAND_SHAPE = "unsupported-command-shape"
    # The shell command used a code source that cannot be bound for review.
    UNSUPPORTED_SOURCE = "unsupported-source"
    # The shell command used a code source computed at run time.
    DYNAMIC_SOURCE = "dynamic-source"
    # The shell command referenced more code sources than can be reviewed.
    TOO_MANY_SOURCES = "too-many-sources"
    # A code-bearing executable could not be inspected.
    EXECUTABLE_UNAVAILABLE = "executable-unavailable"
    # A code-bearing executable exceeded the binding size limit.
    EXECUTABLE_TOO_LARGE = "executable-too-large"
    # The script review metadata was malformed.
    MALFORMED_SCRIPT_ACTION_REVIEW = "malformed-script-action-review"
    # The script snapshot manifest was malformed.
    MALFORMED_SCRIPT_ACTION_MANIFEST = "malformed-script-action-manifest"
    # Script review was unavailable.
    UNAVAILABLE = "unavailable"
    # The judge interface returned a usable verdict.
    JUDGE_VERDICT = "judge-verdict"
    # The judge interface returned an error.
    JUDGE_ERROR = "judge-error"
    # The fully assembled judge request exceeded the selected model's input capacity after reserving output headroom.
    JUDGE_CONTEXT_TOO_LARGE = "judge-context-too-large"
    # The request inherited an outcome from another decision.
    INHERITED = "inherited"

    @classmethod
    def _missing_(cls, value: object) -> "PermissionApprovalEvaluationReasonCode | None":
        return cls.UNKNOWN if isinstance(value, str) else None


class PermissionDecisionSource(Enum):
    "Controlled reason or actor responsible for a permission response."
    # The response followed the assisted-approval judge recommendation.
    ASSISTED_APPROVAL = "assisted_approval"
    # A human supplied the response through an interactive prompt.
    HUMAN_RESPONSE = "human_response"
    # The host applied a standing policy or override rather than a judge recommendation or human decision.
    HOST_POLICY = "host_policy"
    # The host denied the request because no interactive user response was available.
    UNATTENDED_FALLBACK = "unattended_fallback"
    # Historical compatibility value for sessions created while authorization carry-forward was executable. Current runtimes do not produce this source.
    AUTHORIZATION_CARRY_FORWARD = "authorization_carry_forward"


class PermissionPromptRequestPathAccessKind(Enum):
    "Underlying permission kind that needs path approval"
    # Read access to a filesystem path.
    READ = "read"
    # Shell command access involving a filesystem path.
    SHELL = "shell"
    # Write access to a filesystem path.
    WRITE = "write"


class PermissionRecoveryAttemptDisposition(Enum):
    "Runtime handling applied to a recovery attempt"
    # The request was denied without prompting so the agent could try an alternative.
    DEFERRED = "deferred"
    # The request was surfaced to an interactive responder.
    PROMPTED = "prompted"
    # The interactive responder approved the request.
    APPROVED = "approved"
    # The interactive responder denied the request or became unavailable.
    DENIED = "denied"
    # The request exhausted unattended recovery and produced a blocked outcome.
    BLOCKED = "blocked"
    # A tool call succeeded as an equivalent alternative.
    SUCCEEDED = "succeeded"


class PermissionRecoveryAttemptReason(Enum):
    "Controlled reason for an individual attempt disposition"
    # The attempt required permission that Assisted Permissions could not grant.
    PERMISSION_REQUIRED = "permission_required"
    # The request repeated an earlier attempt.
    REPEATED_ATTEMPT = "repeated_attempt"
    # The request exceeded the bounded number of distinct attempts.
    ATTEMPTS_EXHAUSTED = "attempts_exhausted"
    # The interactive responder approved the request.
    PERMISSION_APPROVED = "permission_approved"
    # The interactive responder denied the request.
    PERMISSION_DENIED = "permission_denied"
    # The interactive responder became unavailable.
    RESPONDER_UNAVAILABLE = "responder_unavailable"
    # The tool call succeeded without the blocked permission.
    EQUIVALENT_ALTERNATIVE_SUCCEEDED = "equivalent_alternative_succeeded"


class PermissionRecoveryAttemptRelation(Enum):
    "Relationship of an attempt to earlier permission requests"
    # The first denied permission request in the episode.
    INITIAL = "initial"
    # A request equivalent to an earlier attempt.
    RETRY = "retry"
    # A distinct request or a successful alternative tool call.
    ALTERNATIVE = "alternative"


class PermissionRecoveryOnBlocked(Enum):
    "Action selected when autonomous recovery cannot continue"
    # Surface the existing permission prompt to a response-capable client.
    ASK = "ask"
    # Return a structured unsuccessful blocked outcome because no responder is available.
    FAIL = "fail"


class PermissionRecoveryReason(Enum):
    "Controlled reason for a permission-recovery episode transition"
    # An action required permission that Assisted Permissions could not grant.
    PERMISSION_REQUIRED = "permission_required"
    # The agent repeated an equivalent permission request instead of making progress.
    REPEATED_ATTEMPT = "repeated_attempt"
    # The bounded number of distinct permission attempts was exhausted.
    ATTEMPTS_EXHAUSTED = "attempts_exhausted"
    # A responder approved the escalated permission request.
    PERMISSION_APPROVED = "permission_approved"
    # A responder denied the escalated permission request.
    PERMISSION_DENIED = "permission_denied"
    # The response-capable client became unavailable while escalation was pending.
    RESPONDER_UNAVAILABLE = "responder_unavailable"
    # A later tool call succeeded without requiring the blocked permission.
    EQUIVALENT_ALTERNATIVE_SUCCEEDED = "equivalent_alternative_succeeded"


class PermissionRecoveryStatus(Enum):
    "Lifecycle state of a permission-recovery episode"
    # Autopilot may try a bounded equivalent alternative.
    RECOVERING = "recovering"
    # An interactive permission response is required.
    AWAITING_APPROVAL = "awaiting_approval"
    # The episode ended through approval or a successful equivalent alternative.
    RESOLVED = "resolved"
    # No autonomous path remains and the task requires intervention.
    BLOCKED = "blocked"


class PermissionRequestMemoryAction(Enum):
    "Whether this is a store or vote memory operation"
    # Store a new memory.
    STORE = "store"
    # Vote on an existing memory.
    VOTE = "vote"


class PermissionRequestMemoryDirection(Enum):
    "Vote direction (vote only)"
    # Vote that the memory is useful or accurate.
    UPVOTE = "upvote"
    # Vote that the memory is incorrect or outdated.
    DOWNVOTE = "downvote"


class PermissionRequestMemoryScope(Enum):
    "Scope of a stored memory."
    # Store the memory for the current repository.
    REPOSITORY = "repository"
    # Store the memory for the current user.
    USER = "user"


class PermissionSandboxPathGrantAccess(Enum):
    "Access a sandbox path grant confers"
    # Read access: the path is added to readonlyPaths.
    READ = "read"
    # Read and write access: the path is added to readwritePaths.
    READ_WRITE = "readWrite"


class PersistedBinaryImageType(Enum):
    "Binary result type discriminator. Use \"image\" for images and \"resource\" for other binary data."
    # Binary image data.
    IMAGE = "image"
    # Other binary resource data.
    RESOURCE = "resource"


class PlanChangedOperation(Enum):
    "The type of operation performed on the plan file"
    # The plan file was created.
    CREATE = "create"
    # The plan file was updated.
    UPDATE = "update"
    # The plan file was deleted.
    DELETE = "delete"


class ProviderMonthlyUsageScope(Enum):
    "Identity scope of a monthly usage reading."
    # Consumption of the authenticated user within the parent observation's service and returned cycle.
    USER = "user"
    # The service did not establish a recognized usage scope.
    UNKNOWN = "unknown"


class ProviderMonthlyUsageState(Enum):
    "Availability of a service's monthly consumption reading."
    # The service reported a usable consumption reading, including an explicit zero.
    AVAILABLE = "available"
    # The service found no usage policy; no consumption amount is known.
    NO_POLICY = "no_policy"
    # The read failed or its data could not be used; consumption is unknown.
    UNAVAILABLE = "unavailable"
    # The service reported an unrecognized usage state.
    UNKNOWN = "unknown"


class ProviderQuotaAccessState(Enum):
    "Access policy reported by the quota service."
    # Access is allowed.
    ALLOWED = "allowed"
    # Access is denied.
    DENIED = "denied"
    # Quota is not required for this access.
    NOT_REQUIRED = "not_required"
    # The service did not supply a recognized access state.
    UNKNOWN = "unknown"
    # Client-only compatibility placeholder when acquisitionStatus is unavailable or failed; not an observed service verdict.
    UNAVAILABLE = "unavailable"


class ProviderQuotaAcquisitionStatus(Enum):
    "Acquisition state, independent of the service's business access/capacity verdict."
    # A service quota observation was received.
    SUCCEEDED = "succeeded"
    # No service snapshot is available for this caller or surface.
    UNAVAILABLE = "unavailable"
    # Acquisition failed; inspect httpStatus/acquisitionError without inferring a business verdict.
    FAILED = "failed"


class ProviderQuotaCapacityState(Enum):
    "Capacity is independent of whether a numeric balance was supplied."
    # Capacity is available.
    AVAILABLE = "available"
    # The service explicitly reports exhaustion.
    EXHAUSTED = "exhausted"
    # The reported entitlement is unlimited.
    UNLIMITED = "unlimited"
    # No billable quota is required.
    NOT_REQUIRED = "not_required"
    # The service reports that capacity is not applicable.
    NOT_APPLICABLE = "not_applicable"
    # No recognized capacity state was supplied.
    UNKNOWN = "unknown"
    # Client-only compatibility placeholder when acquisitionStatus is unavailable or failed; not an observed service verdict.
    UNAVAILABLE = "unavailable"


class ProviderQuotaObservationKind(Enum):
    "Timing and purpose of a provider quota observation."
    # An explicit account read; consumption may still be subject to service aggregation delay.
    ACCOUNT_SNAPSHOT = "account_snapshot"
    # A verdict attached before an inference response. May be cached; never a post-charge balance.
    ADMISSION_STATE = "admission_state"


class ProviderQuotaQuantityKind(Enum):
    "Interpretation permitted for independently reported quantities."
    # Quantities form an authoritative available-of-entitled budget suitable for percentage presentation.
    AUTHORITATIVE_BUDGET = "authoritative_budget"
    # Raw advisory quantities; do not infer permission, usage percentage, reset cadence, or post-charge balance.
    ADVISORY_BALANCE = "advisory_balance"
    # No quantity measurement, as with admission-only response headers.
    NONE = "none"


class ProviderQuotaUnit(Enum):
    "Units explicitly reported by a quota provider."
    # AI credits, not tokens or currency.
    AI_CREDITS = "ai_credits"
    # Requests charged against an entitlement.
    REQUESTS = "requests"
    # Model tokens.
    TOKENS = "tokens"
    # The observation does not establish a quantity unit.
    UNKNOWN = "unknown"


class ReasoningSummary(Enum):
    "Reasoning summary mode used for model calls, if applicable (e.g. \"none\", \"concise\", \"detailed\")"
    # Do not request reasoning summaries from the model.
    NONE = "none"
    # Request a concise summary of the model's reasoning.
    CONCISE = "concise"
    # Request a detailed summary of the model's reasoning.
    DETAILED = "detailed"


class RecommendedAutoTier(Enum):
    "Enabled Auto preferences that Copilot API can recommend."
    # Optimize for efficiency.
    EFFICIENCY = "efficiency"
    # Balance efficiency and intelligence.
    BALANCE = "balance"
    # Optimize for intelligence.
    INTELLIGENCE = "intelligence"

    @classmethod
    def _missing_(cls, value: object):
        if not isinstance(value, str):
            return None
        member = object.__new__(cls)
        member._name_ = None
        member._value_ = value
        return cls._value2member_map_.setdefault(value, member)


class RemediationAction(Enum):
    "What the user must do to recover from a failure, named as an action rather than as one client's affordance. The runtime cannot know which affordance a client offers — a slash command, a settings pane, a link — so the accompanying message stays host-agnostic and each client renders its own copy from this value. Absent when the runtime knows of no action the user can take."
    # Authenticate again with the Copilot backend. The current credential is absent, expired, or rejected.
    SIGN_IN = "sign_in"
    # Authenticate as a different account. The current account exists but lacks access to the requested resource.
    SWITCH_ACCOUNT = "switch_account"
    # Inspect which account is currently authenticated before deciding what to change.
    SHOW_ACCOUNT = "show_account"
    # Review or widen the sandbox policy. The blocked path or host is named by the accompanying message or by the tool result the action arrived with.
    REVIEW_SANDBOX_POLICY = "review_sandbox_policy"
    # Permit outbound network access in the sandbox policy.
    ALLOW_SANDBOX_OUTBOUND = "allow_sandbox_outbound"
    # Discard conversation history back through the blocked request before continuing.
    REWIND_CONVERSATION = "rewind_conversation"


class SandboxAttestation(Enum):
    "Runtime observation backing an enforcement-state or denial claim. Absent on `enforcement_state` when no observation backs the state."
    # A containment backend accepted and applied the spawn request.
    SPAWN_SUCCEEDED = "spawn_succeeded"
    # The spawn was refused for lack of a usable containment backend.
    UNSUPPORTED = "unsupported"
    # A runtime-owned policy check ran and returned a verdict. Attests the check, not that the caller honoured it.
    BUILTIN_POLICY_CHECKED = "builtin_policy_checked"


class SandboxBackend(Enum):
    "Process-containment backend selected for the host platform"
    # Apple Seatbelt process sandbox.
    SEATBELT = "seatbelt"
    # Linux Bubblewrap process sandbox.
    BUBBLEWRAP = "bubblewrap"
    # Windows ProcessContainer sandbox.
    PROCESS_CONTAINER = "process_container"
    # No supported process-containment backend is available.
    UNSUPPORTED = "unsupported"


class SandboxBypassSource(Enum):
    "Where a request to run outside the process sandbox originated. Orthogonal to the outcome: the same verdict means a different thing depending on where the request came from."
    # No longer produced. The model could once ask for a bypass in the tool call itself; no tool exposes that parameter now. Retained so historical events still deserialize.
    MODEL_REQUESTED = "model_requested"
    # The runtime raised the prompt itself — either after a sandboxed attempt looked blocked, or before a run the sandbox cannot enforce at all, such as a detached command — and a person answered it. In the second case nothing had executed when the decision was made.
    USER_PROMPTED = "user_prompted"
    # The runtime raised the prompt itself — after a sandboxed attempt looked blocked, or before a run it cannot enforce — but the permission flow produced no confirmed human answer. This includes unavailable or unreadable prompts, cancellation, and automated rule, hook, or content-exclusion denials.
    PROMPT_UNAVAILABLE = "prompt_unavailable"


class SandboxControl(Enum):
    "Customer-controllable sandbox governance area"
    # Process containment and sandbox spawn behavior.
    PROCESS = "process"
    # Filesystem read, write, and deny policy.
    FILESYSTEM = "filesystem"
    # Outbound and local-network access policy.
    NETWORK = "network"
    # Selection of the sandbox or built-in enforcement route.
    ROUTING = "routing"
    # Decisions to run outside the process sandbox, whether requested by the model or resolved by a person.
    BYPASS = "bypass"
    # Credential and keychain capability injection.
    CREDENTIALS = "credentials"
    # Host-platform and backend support behavior.
    PLATFORM = "platform"


class SandboxDecisionDataKind(Enum):
    "Payload of `sandbox.decision`, a bounded governance record of what the process sandbox was configured to do and whether it took effect. Discriminated by `kind`. discriminator"
    POLICY_RESOLVED = "policy_resolved"
    SPAWN_COMPLETED = "spawn_completed"
    ENFORCEMENT_STATE = "enforcement_state"
    ACCESS_DENIED = "access_denied"
    ACCESS_RECORDED = "access_recorded"
    BYPASS_DECIDED = "bypass_decided"
    PERMISSIVE_RETRY_DECIDED = "permissive_retry_decided"
    PERMISSIVE_RETRY_COMPLETED = "permissive_retry_completed"


class SandboxDegradationReason(Enum):
    "Finite reason why sandbox enforcement is weaker than configured"
    # The selected backend cannot enforce per-path deny rules.
    DENIED_PATHS_UNSUPPORTED = "denied_paths_unsupported"
    # The host platform has no supported process-containment backend.
    UNSUPPORTED_PLATFORM = "unsupported_platform"


class SandboxDenialClass(Enum):
    "Bounded class of access an enforcement check refused. Raw resources, commands, and process names accompany it only when content capture is enabled; diagnostic text and matched rules are never exported."
    # A read was refused because the effective policy does not grant it.
    FILESYSTEM_READ = "filesystem_read"
    # A write was refused. Distinct from `filesystem_read` because a read-only grant denies writes to a path it otherwise permits.
    FILESYSTEM_WRITE = "filesystem_write"
    # A process could not start because the sandbox refused a required process-scoped resource. Currently emitted for the Windows MSYS `BaseNamedObjects` fork failure confirmed by learning-mode capture.
    PROCESS_STARTUP = "process_startup"
    # Windows registry access was refused and correlated with capture evidence.
    REGISTRY_ACCESS = "registry_access"
    # Windows ALPC or RPC access was refused and correlated with capture evidence.
    IPC_ACCESS = "ipc_access"
    # Access to another Windows process was refused and correlated with capture evidence.
    PROCESS_ACCESS = "process_access"
    # Windows job-object access was refused and correlated with capture evidence.
    JOB_ACCESS = "job_access"
    # Windows UI-handle access was refused and correlated with capture evidence.
    UI_ACCESS = "ui_access"
    # Windows service-control-manager access was refused and correlated with capture evidence.
    SERVICE_ACCESS = "service_access"
    # An outbound connection was refused by `network.allowOutbound`.
    NETWORK_OUTBOUND = "network_outbound"
    # A connection to a local or loopback destination was refused by `network.allowLocalNetwork`.
    NETWORK_LOCAL = "network_local"
    # A destination was refused by the sandbox host allow/deny rules.
    NETWORK_HOST = "network_host"
    # The sandbox's denial capture recorded a refusal its record does not attribute to a more specific control: an unclassified resource (registry, COM, section object) or an AppContainer capability with no network meaning. Deliberately generic — the capture proves the denial happened, and naming a narrower class than the record supports would be a guess.
    OTHER_ACCESS = "other_access"


class SandboxDenialConfidence(Enum):
    "How strong the evidence behind a denial is. A denial the sandbox itself recorded is a fact; one inferred from a command's output text is a judgement, and an analysis that cannot tell them apart will treat a false positive as enforcement."
    # The sandbox's own denial capture recorded the refused access. The strongest evidence available: the kernel observed it, not the runtime.
    CAPTURED = "captured"
    # The command named a path that the effective policy independently denies. No capture confirmed it, but the policy did.
    POLICY_CORROBORATED = "policy_corroborated"
    # The failure carried a fingerprint the sandbox itself emits, so the sandbox is known to have refused something even though the resource was not confirmed.
    SANDBOX_REPORTED = "sandbox_reported"
    # Classified from the command's own output text alone. The weakest evidence: a command that merely prints sandbox-like wording reaches this level.
    OUTPUT_CLASSIFIED = "output_classified"


class SandboxEnforcementPoint(Enum):
    "Runtime boundary that enforced or routed a sandbox decision"
    # Shell command process containment.
    SHELL = "shell"
    # Built-in filesystem policy enforcement.
    BUILTIN_FILESYSTEM = "builtin_filesystem"
    # Search-tool sandbox or policy enforcement.
    SEARCH = "search"
    # Web-fetch network policy enforcement.
    WEB_FETCH = "web_fetch"
    # Model Context Protocol server routing.
    MCP = "mcp"
    # Language server process routing.
    LSP = "lsp"


class SandboxManagedControl(Enum):
    "Sandbox control whose value the enterprise-managed policy decided"
    # The managed policy forced the sandbox on.
    ENABLED = "enabled"
    # The managed policy forbade per-command sandbox bypass.
    ALLOW_BYPASS = "allow_bypass"


class SandboxOutcome(Enum):
    "Finite result of a sandbox decision. Each `SandboxDecisionData` variant uses a disjoint subset: `policy_resolved` is `resolved | degraded`, `spawn_completed` and `permissive_retry_completed` are `succeeded | failed`, `enforcement_state` is `engaged | inactive | failed`, `access_denied` is `denied`, `access_recorded` is `allowed`, and escalation decisions are `approved | declined`."
    # The sandbox policy resolved successfully. Describes configuration only and makes no claim that a backend engaged.
    RESOLVED = "resolved"
    # No sandbox governed the workload.
    INACTIVE = "inactive"
    # A runtime-owned containment backend accepted the workload. Evidence of engagement, not of verified containment for the workload's lifetime.
    ENGAGED = "engaged"
    # The sandbox operation completed successfully.
    SUCCEEDED = "succeeded"
    # The sandbox operation failed.
    FAILED = "failed"
    # The sandbox is active with one or more controls weakened by platform limitations or an explicitly selected relaxed mode.
    DEGRADED = "degraded"
    # An enforcement check refused the requested access.
    DENIED = "denied"
    # A request to run outside the process sandbox was granted.
    APPROVED = "approved"
    # A request to run outside the process sandbox was not granted.
    DECLINED = "declined"
    # Permissive learning mode recorded an access the enforced policy would have refused, and allowed it.
    ALLOWED = "allowed"


class SandboxPermissiveSource(Enum):
    "Why a sandboxed run recorded and allowed its process-container access checks instead of enforcing them."
    # A person approved the permissive retry for this command after a sandboxed attempt was blocked.
    APPROVED_RETRY = "approved_retry"
    # Device-managed policy (`sandbox.learningMode: "allow"`) starts sandboxed shell commands in permissive learning mode.
    POLICY = "policy"


class SandboxPlatform(Enum):
    "Host operating-system family used for sandbox enforcement"
    # Apple macOS host.
    MACOS = "macos"
    # Linux host.
    LINUX = "linux"
    # Microsoft Windows host.
    WINDOWS = "windows"
    # Host platform outside the explicitly supported families.
    OTHER = "other"


class SandboxPolicySource(Enum):
    "Origin of the effective sandbox policy"
    # Runtime default sandbox policy.
    DEFAULT_POLICY = "default_policy"
    # User-configured sandbox policy merged with runtime-required grants.
    USER_POLICY = "user_policy"


class SandboxProxyMode(Enum):
    "Bounded classification of effective sandbox proxy routing"
    # No sandbox proxy is configured.
    NONE = "none"
    # Traffic routes through a loopback proxy.
    LOOPBACK = "loopback"
    # Traffic routes through a non-loopback proxy endpoint.
    EXTERNAL = "external"


class ScheduleOrigin(Enum):
    "Who created the schedule: `user` (an explicit user action such as `/every` or `/after`) or `model` (the agent via the `manage_schedule` tool). Gates whether a scheduled skill that opted out of model invocation may fire: only user-created schedules may."
    # The schedule was created by an explicit user action, such as `/every` or `/after`.
    USER = "user"
    # The schedule was created by the agent via the `manage_schedule` tool.
    MODEL = "model"


class ServiceTier(Enum):
    "Extensible model service tier. A tier the runtime does not recognize is kept as the session preference, but requests use the standard tier and the session emits a `service_tier_unsupported` warning."
    # The standard service tier.
    DEFAULT = "default"
    # Lower-priority processing that can take longer to start and complete. Used only when the resolved model advertises `flex` in `supportedServiceTiers`.
    FLEX = "flex"

    @classmethod
    def _missing_(cls, value: object):
        if not isinstance(value, str):
            return None
        member = object.__new__(cls)
        member._name_ = None
        member._value_ = value
        return cls._value2member_map_.setdefault(value, member)


class SessionIndexedSearchDataKind(Enum):
    "Transient indexed-search status and diagnostics from the live runtime service. Never persisted or used to infer activation from session history. discriminator"
    STATUS = "status"
    STARTUP = "startup"
    SERVER_ERROR = "server_error"
    INCREMENTAL = "incremental"


class SessionLimitsExhaustedResponseAction(Enum):
    "User action selected for an exhausted session limit."
    # Increase the current max by an exact AI Credits amount.
    ADD = "add"
    # Set a new absolute max AI Credits value.
    SET = "set"
    # Remove the current session limit.
    UNSET = "unset"
    # Leave the limit unchanged and cancel the blocked model request.
    CANCEL = "cancel"


class SessionMode(Enum):
    "The session mode the agent is operating in"
    # The agent is responding interactively to the user.
    INTERACTIVE = "interactive"
    # The agent is preparing a plan before making changes.
    PLAN = "plan"
    # The agent is working autonomously toward task completion.
    AUTOPILOT = "autopilot"


class ShutdownType(Enum):
    "Whether the session ended normally (\"routine\") or due to a crash/fatal error (\"error\")"
    # The session ended normally.
    ROUTINE = "routine"
    # The session ended because of a crash or fatal error.
    ERROR = "error"


class SkillInvokedTrigger(Enum):
    "What triggered the skill invocation: `user-invoked` (explicit user action, such as via a slash command or UI affordance), `agent-invoked` (agent requested the skill), or `context-load` (loaded as part of another context, such as preloading skills configured on a custom agent or subagent)"
    # Skill invocation requested explicitly by the user, such as via a slash command or UI affordance.
    USER_INVOKED = "user-invoked"
    # Skill invocation requested by the agent.
    AGENT_INVOKED = "agent-invoked"
    # Skill content loaded as part of another context, such as a configured custom agent or subagent.
    CONTEXT_LOAD = "context-load"


class SkillSource(Enum):
    "Source location type (e.g., project, personal-copilot, plugin, builtin, sdk, mcp)"
    # Skill defined in the current project's skill directories.
    PROJECT = "project"
    # Skill discovered from a parent directory in the current workspace tree.
    INHERITED = "inherited"
    # Skill defined in the user's Copilot skill directory.
    PERSONAL_COPILOT = "personal-copilot"
    # Skill defined in the user's personal agents skill directory.
    PERSONAL_AGENTS = "personal-agents"
    # Skill provided by an installed plugin.
    PLUGIN = "plugin"
    # Skill loaded from a configured custom skill directory.
    CUSTOM = "custom"
    # Skill bundled with the runtime.
    BUILTIN = "builtin"
    # Pathless skill supplied lazily by an SDK skill provider.
    SDK = "sdk"
    # Pathless skill discovered from an MCP server through the skills extension.
    MCP = "mcp"


class SubagentModelSelectionSource(Enum):
    "Authority or runtime mechanism responsible for sub-agent model selection."
    # Explicit model supplied by the parent agent on the task call and selected for dispatch.
    EXPLICIT_OVERRIDE = "explicit_override"
    # Required model policy configured for the sub-agent.
    CONFIGURED_REQUIRED = "configured_required"
    # Non-required model preference configured for the sub-agent.
    CONFIGURED_PREFERENCE = "configured_preference"
    # Complementary-model default selected for the sub-agent.
    COMPLEMENTARY_DEFAULT = "complementary_default"
    # Model inherited from the parent session.
    SESSION_INHERITANCE = "session_inheritance"
    # Default model declared by the agent definition.
    AGENT_DEFINITION_DEFAULT = "agent_definition_default"
    # Runtime policy, Auto mode, or an experiment selected the model.
    RUNTIME_POLICY = "runtime_policy"


class SubagentTaskModelSource(Enum):
    "Where the model input for a task-tool sub-agent came from."
    # The spawning agent supplied the task tool's model argument.
    TASK_ARGUMENT = "task_argument"
    # The task omitted a model and the per-sub-agent settings entry supplied a concrete one.
    SUBAGENT_CONFIGURATION = "subagent_configuration"
    # The task omitted a model and the user-defined custom agent's definition supplied one.
    CUSTOM_AGENT_DEFINITION = "custom_agent_definition"
    # Neither the task call, the per-sub-agent settings entry, nor a custom agent definition supplied a model.
    UNSET = "unset"


class SystemMessageRole(Enum):
    "Message role: \"system\" for system prompts, \"developer\" for developer-injected instructions"
    # System prompt message.
    SYSTEM = "system"
    # Developer instruction message.
    DEVELOPER = "developer"


class SystemNotificationAgentCompletedStatus(Enum):
    "Whether the agent completed successfully or failed"
    # The agent completed successfully.
    COMPLETED = "completed"
    # The agent failed.
    FAILED = "failed"


class SystemNotificationWorkflowCompletedStatus(Enum):
    "Terminal status reached by a workflow execution attempt."
    # The workflow completed successfully.
    COMPLETED = "completed"
    # The workflow was halted.
    HALTED = "halted"
    # The workflow attempt paused intentionally.
    PAUSED = "paused"
    # The workflow was cancelled.
    CANCELLED = "cancelled"
    # The workflow failed.
    ERROR = "error"


class SystemNotificationWorkflowPauseInfoType(Enum):
    "Durable metadata describing who initiated a workflow pause. discriminator"
    USER = "user"
    CHECKPOINT = "checkpoint"


class TaskBlockerKind(Enum):
    "Category of structured task blocker"
    # Autopilot permission recovery requires intervention or has no safe autonomous path.
    PERMISSION_RECOVERY = "permission_recovery"


class TaskBlockerReason(Enum):
    "Controlled reason that a task is blocked by permission recovery"
    # A required action is waiting on or could not obtain permission.
    PERMISSION_REQUIRED = "permission_required"
    # The agent repeated an equivalent denied permission request.
    REPEATED_ATTEMPT = "repeated_attempt"
    # The bounded autonomous attempts for one permission-recovery episode were exhausted.
    ATTEMPTS_EXHAUSTED = "attempts_exhausted"
    # Historical compatibility value for a recovery resolved by permission approval; new task blockers do not emit it.
    PERMISSION_APPROVED = "permission_approved"
    # A responder denied the escalated permission request.
    PERMISSION_DENIED = "permission_denied"
    # No response-capable client remained available for the permission request.
    RESPONDER_UNAVAILABLE = "responder_unavailable"
    # Historical compatibility value for a recovery resolved by an equivalent permitted alternative; new task blockers do not emit it.
    EQUIVALENT_ALTERNATIVE_SUCCEEDED = "equivalent_alternative_succeeded"
    # The epoch-wide consecutive-block or rolling denial-rate limit was reached.
    PERMISSION_RECOVERY_RUN_LIMIT = "permission_recovery_run_limit"


class TaskCompletionOutcome(Enum):
    "Semantic result of evaluating a task completion request"
    # The completion request was accepted and the objective is complete.
    COMPLETED = "completed"
    # The completion request was rejected because more work or validation remains.
    CONTINUE = "continue"
    # Completion cannot proceed without intervention; the active objective is paused when one is identified.
    BLOCKED = "blocked"


class ToolExecutionCompleteContentResourceLinkIconTheme(Enum):
    "Theme variant this icon is intended for"
    # Icon intended for light themes.
    LIGHT = "light"
    # Icon intended for dark themes.
    DARK = "dark"


class ToolExecutionCompleteToolDescriptionMetaUIVisibility(Enum):
    "Allowed values for the `ToolExecutionCompleteToolDescriptionMetaUIVisibility` enumeration."
    # Tool is callable by the model (LLM tool surface)
    MODEL = "model"
    # Tool is callable by the MCP App view (iframe) via session.mcp.apps.callTool
    APP = "app"


class ToolExecutionStartToolDescriptionMetaUIVisibility(Enum):
    "Allowed values for the `ToolExecutionStartToolDescriptionMetaUIVisibility` enumeration."
    # Tool is callable by the model (LLM tool surface)
    MODEL = "model"
    # Tool is callable by the MCP App view (iframe) via session.mcp.apps.callTool
    APP = "app"


class ToolShellOutputStream(Enum):
    "Shell output source. Terminal output has no separate stdout/stderr attribution."
    # Output from the shell command's standard output stream. This is the default when stream is omitted.
    STDOUT = "stdout"
    # Output from the shell command's standard error stream.
    STDERR = "stderr"
    # Inherently merged output that cannot be attributed separately to stdout or stderr.
    TERMINAL = "terminal"


class UserMessageAgentMode(Enum):
    "The agent mode that was active when this message was sent"
    # The agent is responding interactively to the user.
    INTERACTIVE = "interactive"
    # The agent is preparing a plan before making changes.
    PLAN = "plan"
    # The agent is working autonomously toward task completion.
    AUTOPILOT = "autopilot"
    # The agent is in shell-focused UI mode.
    SHELL = "shell"


class UserMessageDelivery(Enum):
    "How this user message was delivered to the agentic loop, relative to whether the loop was already running. This is the timing axis only; the message's origin (human vs. system/command/schedule/skill/etc.) is carried separately by `source`. A system-injected message has a delivery too — e.g. a background-task notification waking an idle agent is `idle`, the same mechanism as a human starting a fresh turn."
    # Delivered while the loop was idle; starts its own run immediately (a human's fresh turn, or a system notification waking an idle agent).
    IDLE = "idle"
    # Injected into the current in-flight run while the agent was busy (immediate mode).
    STEERING = "steering"
    # Enqueued while the agent was busy; processed as its own run afterward.
    QUEUED = "queued"


class Verbosity(Enum):
    "Output verbosity level used for supported model calls (e.g. \"low\", \"medium\", \"high\")"
    # A terse response was requested.
    LOW = "low"
    # A medium amount of response detail was requested.
    MEDIUM = "medium"
    # A more detailed response was requested.
    HIGH = "high"


class WorkflowPermissionOperation(Enum):
    "Operation gated by a workflow permission request."
    # Running a registered workflow, which spends subagents, active time, and AI credits under the approved limits.
    RUN = "run"
    # Authoring a workflow, which writes JavaScript into a session-scoped extension and loads it.
    AUTHOR = "author"


class WorkflowRunSettledStatus(Enum):
    "Terminal status a workflow run committed. A settled run is never `pending` or `running`, so those two members of the run-status domain are deliberately absent."
    # The workflow body resolved and its result was committed.
    COMPLETED = "completed"
    # The run was stopped by a limit, an approval refusal or another policy decision.
    HALTED = "halted"
    # The attempt paused intentionally while preserving resumable run state.
    PAUSED = "paused"
    # The run was cancelled by its caller or by session disposal.
    CANCELLED = "cancelled"
    # The run failed, with `failureType` carrying the class when it has one.
    ERROR = "error"


class WorkingDirectoryContextHostType(Enum):
    "Hosting platform type of the repository (github or ado)"
    # Repository is hosted on GitHub.
    GITHUB = "github"
    # Repository is hosted on Azure DevOps.
    ADO = "ado"


class WorkspaceFileChangedOperation(Enum):
    "Whether the file was newly created or updated"
    # The workspace file was created.
    CREATE = "create"
    # The workspace file was updated.
    UPDATE = "update"


SessionEventData = SessionSandboxStateChangedData | IdeConnectionChangedData | IdeSelectionChangedData | IdeAddFileReferenceData | IdeElicitationCompleteData | SessionJournalLinkData | SessionStartData | SessionResumeData | SessionRemoteSteerableChangedData | SessionErrorData | SessionIdleData | SessionAutopilotStoppedData | SessionTitleChangedData | SessionScheduleCreatedData | SessionScheduleCancelledData | SessionScheduleRearmedData | SessionAutopilotObjectiveChangedData | SessionInfoData | SessionIndexedSearchData | SessionWarningData | SessionModelChangeData | SessionServiceTierChangedData | SessionModelDeselectedData | SessionAutoTierRecommendationData | SessionFeedbackNudgeData | SessionFusionFeedbackRequestedData | SessionFusionFeedbackCompletedData | SessionFusionFeedbackDetailSubmittedData | SessionAutoTierSwitchFailedData | SessionModeChangedData | SessionModeNoticeDeliveredData | SessionSessionLimitsChangedData | SessionPermissionsChangedData | SessionPlanChangedData | SessionTodosChangedData | SessionWorkspaceFileChangedData | SessionHandoffData | SessionTruncationData | SessionSnapshotRewindData | SessionShutdownData | SessionUsageCheckpointData | SessionQuotaObservationData | SessionSensitivityLabelObservationData | SessionContextChangedData | SessionUsageInfoData | SessionContextClearedData | SessionCompactionStartData | SessionCompactionSummarizedData | SessionCompactionCompleteData | SessionTaskCompleteData | SessionCompletionReceiptData | SessionFusionRouteStartedData | SessionFusionRouteFailedData | SessionFusionResolvedData | SessionFusionCompletedData | SessionPermissionRecoveryData | UserMessageData | PendingMessagesModifiedData | AssistantTurnStartData | AssistantTurnRetryData | AssistantServiceTierWaitData | AgentInterruptedData | AssistantIntentData | AssistantFusionPhaseStartedData | AssistantFusionPhaseActivityData | AssistantFusionPhaseCompletedData | AssistantFusionPhaseFailedData | AssistantServerToolProgressData | AssistantReasoningData | AssistantReasoningDeltaData | AssistantToolCallDeltaData | AssistantStreamingDeltaData | AssistantMessageData | AssistantMessageStartData | AssistantMessageDeltaData | AssistantTurnEndData | AssistantIdleData | AssistantUsageData | PromptCacheBreakData | ModelCallFailureData | ModelCallFinalResultData | ModelCallFinishedData | ModelCallStartData | AbortData | ToolUserRequestedData | ToolExecutionStartData | ToolShellOutputData | ToolExecutionProgressData | ToolExecutionCompleteData | ToolSearchActivatedData | SkillInvokedData | SkillInvokedRefData | SkillContextDeliveredData | SkillContextDeliveredRefData | SandboxDecisionData | SubagentStartedData | SubagentConfiguredData | SubagentCompletedData | SubagentFailedData | SubagentSelectedData | SubagentDeselectedData | HookStartData | HookEndData | HookProgressData | SessionBinaryAssetData | SystemMessageData | InstructionUpdateData | SystemNotificationData | PermissionRequestedData | PermissionCompletedData | PermissionCarriedForwardData | PermissionMessageAuthorizationData | PermissionMessageAuthorizationReadData | PermissionMessageAuthorizationDegradedData | PermissionAssentDetectedData | PermissionContextualAuthorizationData | UserInputRequestedData | UserInputCompletedData | ElicitationRequestedData | ElicitationCompletedData | SamplingRequestedData | SamplingCompletedData | McpOauthRequiredData | McpOauthCompletedData | McpOauthRecoveryCompletedData | McpHeadersRefreshRequiredData | McpHeadersRefreshCompletedData | SessionCustomNotificationData | UiEphemeralQueryData | ExternalToolRequestedData | ExternalToolCompletedData | CommandQueuedData | CommandExecuteData | CommandCompletedData | AutoModeSwitchRequestedData | AutoModeSwitchCompletedData | AutoModeRecoveryConsentRequestedData | AutoModeRecoveryConsentCompletedData | AutoModeRecoveryOutcomeData | SessionLimitsExhaustedRequestedData | SessionLimitsExhaustedCompletedData | SessionAutoModeResolvedData | SessionEscalatedData | SessionEscalationResetData | SessionManagedPluginProgressData | SessionManagedSettingsResolvedData | SessionManagedSettingsEnforcedData | CommandsChangedData | CapabilitiesChangedData | ExitPlanModeRequestedData | ExitPlanModeCompletedData | HumanResponseRecordedData | SessionToolsUpdatedData | SessionBackgroundTasksChangedData | WorkflowRunUpdatedData | WorkflowRunStartedData | WorkflowRunSettledData | SessionSkillsLoadedData | SessionCustomAgentsUpdatedData | SessionMcpServersLoadedData | SessionMcpServerStatusChangedData | SessionMcpServerToolsLoadedData | SessionMcpServerRemovedData | SessionMcpServerNeedsReconnectData | McpToolsListChangedData | McpResourcesListChangedData | McpPromptsListChangedData | SessionExtensionsLoadedData | SessionCanvasOpenedData | SessionCanvasRegistryChangedData | SessionCanvasClosedData | SessionCanvasUnavailableData | SessionCanvasRecordedData | SessionCanvasRemovedData | SessionExtensionsAttachmentsPushedData | McpAppToolCallCompleteData | NextActionPredictionChangedData | RawSessionEventData | Data


_EVENT_DATA_TYPES: dict[SessionEventType, type[SessionEventData]] = {
    SessionEventType.SESSION_SANDBOX_STATE_CHANGED: SessionSandboxStateChangedData,
    SessionEventType.IDE_CONNECTION_CHANGED: IdeConnectionChangedData,
    SessionEventType.IDE_SELECTION_CHANGED: IdeSelectionChangedData,
    SessionEventType.IDE_ADD_FILE_REFERENCE: IdeAddFileReferenceData,
    SessionEventType.IDE_ELICITATION_COMPLETE: IdeElicitationCompleteData,
    SessionEventType.SESSION_JOURNAL_LINK: SessionJournalLinkData,
    SessionEventType.SESSION_START: SessionStartData,
    SessionEventType.SESSION_RESUME: SessionResumeData,
    SessionEventType.SESSION_REMOTE_STEERABLE_CHANGED: SessionRemoteSteerableChangedData,
    SessionEventType.SESSION_ERROR: SessionErrorData,
    SessionEventType.SESSION_IDLE: SessionIdleData,
    SessionEventType.SESSION_AUTOPILOT_STOPPED: SessionAutopilotStoppedData,
    SessionEventType.SESSION_TITLE_CHANGED: SessionTitleChangedData,
    SessionEventType.SESSION_SCHEDULE_CREATED: SessionScheduleCreatedData,
    SessionEventType.SESSION_SCHEDULE_CANCELLED: SessionScheduleCancelledData,
    SessionEventType.SESSION_SCHEDULE_REARMED: SessionScheduleRearmedData,
    SessionEventType.SESSION_AUTOPILOT_OBJECTIVE_CHANGED: SessionAutopilotObjectiveChangedData,
    SessionEventType.SESSION_INFO: SessionInfoData,
    SessionEventType.SESSION_INDEXED_SEARCH: SessionIndexedSearchData,
    SessionEventType.SESSION_WARNING: SessionWarningData,
    SessionEventType.SESSION_MODEL_CHANGE: SessionModelChangeData,
    SessionEventType.SESSION_SERVICE_TIER_CHANGED: SessionServiceTierChangedData,
    SessionEventType.SESSION_MODEL_DESELECTED: SessionModelDeselectedData,
    SessionEventType.SESSION_AUTO_TIER_RECOMMENDATION: SessionAutoTierRecommendationData,
    SessionEventType.SESSION_FEEDBACK_NUDGE: SessionFeedbackNudgeData,
    SessionEventType.SESSION_FUSION_FEEDBACK_REQUESTED: SessionFusionFeedbackRequestedData,
    SessionEventType.SESSION_FUSION_FEEDBACK_COMPLETED: SessionFusionFeedbackCompletedData,
    SessionEventType.SESSION_FUSION_FEEDBACK_DETAIL_SUBMITTED: SessionFusionFeedbackDetailSubmittedData,
    SessionEventType.SESSION_AUTO_TIER_SWITCH_FAILED: SessionAutoTierSwitchFailedData,
    SessionEventType.SESSION_MODE_CHANGED: SessionModeChangedData,
    SessionEventType.SESSION_MODE_NOTICE_DELIVERED: SessionModeNoticeDeliveredData,
    SessionEventType.SESSION_SESSION_LIMITS_CHANGED: SessionSessionLimitsChangedData,
    SessionEventType.SESSION_PERMISSIONS_CHANGED: SessionPermissionsChangedData,
    SessionEventType.SESSION_PLAN_CHANGED: SessionPlanChangedData,
    SessionEventType.SESSION_TODOS_CHANGED: SessionTodosChangedData,
    SessionEventType.SESSION_WORKSPACE_FILE_CHANGED: SessionWorkspaceFileChangedData,
    SessionEventType.SESSION_HANDOFF: SessionHandoffData,
    SessionEventType.SESSION_TRUNCATION: SessionTruncationData,
    SessionEventType.SESSION_SNAPSHOT_REWIND: SessionSnapshotRewindData,
    SessionEventType.SESSION_SHUTDOWN: SessionShutdownData,
    SessionEventType.SESSION_USAGE_CHECKPOINT: SessionUsageCheckpointData,
    SessionEventType.SESSION_QUOTA_OBSERVATION: SessionQuotaObservationData,
    SessionEventType.SESSION_SENSITIVITY_LABEL_OBSERVATION: SessionSensitivityLabelObservationData,
    SessionEventType.SESSION_CONTEXT_CHANGED: SessionContextChangedData,
    SessionEventType.SESSION_USAGE_INFO: SessionUsageInfoData,
    SessionEventType.SESSION_CONTEXT_CLEARED: SessionContextClearedData,
    SessionEventType.SESSION_COMPACTION_START: SessionCompactionStartData,
    SessionEventType.SESSION_COMPACTION_SUMMARIZED: SessionCompactionSummarizedData,
    SessionEventType.SESSION_COMPACTION_COMPLETE: SessionCompactionCompleteData,
    SessionEventType.SESSION_TASK_COMPLETE: SessionTaskCompleteData,
    SessionEventType.SESSION_COMPLETION_RECEIPT: SessionCompletionReceiptData,
    SessionEventType.SESSION_FUSION_ROUTE_STARTED: SessionFusionRouteStartedData,
    SessionEventType.SESSION_FUSION_ROUTE_FAILED: SessionFusionRouteFailedData,
    SessionEventType.SESSION_FUSION_RESOLVED: SessionFusionResolvedData,
    SessionEventType.SESSION_FUSION_COMPLETED: SessionFusionCompletedData,
    SessionEventType.SESSION_PERMISSION_RECOVERY: SessionPermissionRecoveryData,
    SessionEventType.USER_MESSAGE: UserMessageData,
    SessionEventType.PENDING_MESSAGES_MODIFIED: PendingMessagesModifiedData,
    SessionEventType.ASSISTANT_TURN_START: AssistantTurnStartData,
    SessionEventType.ASSISTANT_TURN_RETRY: AssistantTurnRetryData,
    SessionEventType.ASSISTANT_SERVICE_TIER_WAIT: AssistantServiceTierWaitData,
    SessionEventType.AGENT_INTERRUPTED: AgentInterruptedData,
    SessionEventType.ASSISTANT_INTENT: AssistantIntentData,
    SessionEventType.ASSISTANT_FUSION_PHASE_STARTED: AssistantFusionPhaseStartedData,
    SessionEventType.ASSISTANT_FUSION_PHASE_ACTIVITY: AssistantFusionPhaseActivityData,
    SessionEventType.ASSISTANT_FUSION_PHASE_COMPLETED: AssistantFusionPhaseCompletedData,
    SessionEventType.ASSISTANT_FUSION_PHASE_FAILED: AssistantFusionPhaseFailedData,
    SessionEventType.ASSISTANT_SERVER_TOOL_PROGRESS: AssistantServerToolProgressData,
    SessionEventType.ASSISTANT_REASONING: AssistantReasoningData,
    SessionEventType.ASSISTANT_REASONING_DELTA: AssistantReasoningDeltaData,
    SessionEventType.ASSISTANT_TOOL_CALL_DELTA: AssistantToolCallDeltaData,
    SessionEventType.ASSISTANT_STREAMING_DELTA: AssistantStreamingDeltaData,
    SessionEventType.ASSISTANT_MESSAGE: AssistantMessageData,
    SessionEventType.ASSISTANT_MESSAGE_START: AssistantMessageStartData,
    SessionEventType.ASSISTANT_MESSAGE_DELTA: AssistantMessageDeltaData,
    SessionEventType.ASSISTANT_TURN_END: AssistantTurnEndData,
    SessionEventType.ASSISTANT_IDLE: AssistantIdleData,
    SessionEventType.ASSISTANT_USAGE: AssistantUsageData,
    SessionEventType.PROMPT_CACHE_BREAK: PromptCacheBreakData,
    SessionEventType.MODEL_CALL_FAILURE: ModelCallFailureData,
    SessionEventType.MODEL_CALL_FINAL_RESULT: ModelCallFinalResultData,
    SessionEventType.MODEL_CALL_FINISHED: ModelCallFinishedData,
    SessionEventType.MODEL_CALL_START: ModelCallStartData,
    SessionEventType.ABORT: AbortData,
    SessionEventType.TOOL_USER_REQUESTED: ToolUserRequestedData,
    SessionEventType.TOOL_EXECUTION_START: ToolExecutionStartData,
    SessionEventType.TOOL_SHELL_OUTPUT: ToolShellOutputData,
    SessionEventType.TOOL_EXECUTION_PROGRESS: ToolExecutionProgressData,
    SessionEventType.TOOL_EXECUTION_COMPLETE: ToolExecutionCompleteData,
    SessionEventType.TOOL_SEARCH_ACTIVATED: ToolSearchActivatedData,
    SessionEventType.SKILL_INVOKED: SkillInvokedData,
    SessionEventType.SKILL_INVOKED_REF: SkillInvokedRefData,
    SessionEventType.SKILL_CONTEXT_DELIVERED: SkillContextDeliveredData,
    SessionEventType.SKILL_CONTEXT_DELIVERED_REF: SkillContextDeliveredRefData,
    SessionEventType.SANDBOX_DECISION: SandboxDecisionData,
    SessionEventType.SUBAGENT_STARTED: SubagentStartedData,
    SessionEventType.SUBAGENT_CONFIGURED: SubagentConfiguredData,
    SessionEventType.SUBAGENT_COMPLETED: SubagentCompletedData,
    SessionEventType.SUBAGENT_FAILED: SubagentFailedData,
    SessionEventType.SUBAGENT_SELECTED: SubagentSelectedData,
    SessionEventType.SUBAGENT_DESELECTED: SubagentDeselectedData,
    SessionEventType.HOOK_START: HookStartData,
    SessionEventType.HOOK_END: HookEndData,
    SessionEventType.HOOK_PROGRESS: HookProgressData,
    SessionEventType.SESSION_BINARY_ASSET: SessionBinaryAssetData,
    SessionEventType.SYSTEM_MESSAGE: SystemMessageData,
    SessionEventType.INSTRUCTION_UPDATE: InstructionUpdateData,
    SessionEventType.SYSTEM_NOTIFICATION: SystemNotificationData,
    SessionEventType.PERMISSION_REQUESTED: PermissionRequestedData,
    SessionEventType.PERMISSION_COMPLETED: PermissionCompletedData,
    SessionEventType.PERMISSION_CARRIED_FORWARD: PermissionCarriedForwardData,
    SessionEventType.PERMISSION_MESSAGE_AUTHORIZATION: PermissionMessageAuthorizationData,
    SessionEventType.PERMISSION_MESSAGE_AUTHORIZATION_READ: PermissionMessageAuthorizationReadData,
    SessionEventType.PERMISSION_MESSAGE_AUTHORIZATION_DEGRADED: PermissionMessageAuthorizationDegradedData,
    SessionEventType.PERMISSION_ASSENT_DETECTED: PermissionAssentDetectedData,
    SessionEventType.PERMISSION_CONTEXTUAL_AUTHORIZATION: PermissionContextualAuthorizationData,
    SessionEventType.USER_INPUT_REQUESTED: UserInputRequestedData,
    SessionEventType.USER_INPUT_COMPLETED: UserInputCompletedData,
    SessionEventType.ELICITATION_REQUESTED: ElicitationRequestedData,
    SessionEventType.ELICITATION_COMPLETED: ElicitationCompletedData,
    SessionEventType.SAMPLING_REQUESTED: SamplingRequestedData,
    SessionEventType.SAMPLING_COMPLETED: SamplingCompletedData,
    SessionEventType.MCP_OAUTH_REQUIRED: McpOauthRequiredData,
    SessionEventType.MCP_OAUTH_COMPLETED: McpOauthCompletedData,
    SessionEventType.MCP_OAUTH_RECOVERY_COMPLETED: McpOauthRecoveryCompletedData,
    SessionEventType.MCP_HEADERS_REFRESH_REQUIRED: McpHeadersRefreshRequiredData,
    SessionEventType.MCP_HEADERS_REFRESH_COMPLETED: McpHeadersRefreshCompletedData,
    SessionEventType.SESSION_CUSTOM_NOTIFICATION: SessionCustomNotificationData,
    SessionEventType.UI_EPHEMERAL_QUERY: UiEphemeralQueryData,
    SessionEventType.EXTERNAL_TOOL_REQUESTED: ExternalToolRequestedData,
    SessionEventType.EXTERNAL_TOOL_COMPLETED: ExternalToolCompletedData,
    SessionEventType.COMMAND_QUEUED: CommandQueuedData,
    SessionEventType.COMMAND_EXECUTE: CommandExecuteData,
    SessionEventType.COMMAND_COMPLETED: CommandCompletedData,
    SessionEventType.AUTO_MODE_SWITCH_REQUESTED: AutoModeSwitchRequestedData,
    SessionEventType.AUTO_MODE_SWITCH_COMPLETED: AutoModeSwitchCompletedData,
    SessionEventType.AUTO_MODE_RECOVERY_CONSENT_REQUESTED: AutoModeRecoveryConsentRequestedData,
    SessionEventType.AUTO_MODE_RECOVERY_CONSENT_COMPLETED: AutoModeRecoveryConsentCompletedData,
    SessionEventType.AUTO_MODE_RECOVERY_OUTCOME: AutoModeRecoveryOutcomeData,
    SessionEventType.SESSION_LIMITS_EXHAUSTED_REQUESTED: SessionLimitsExhaustedRequestedData,
    SessionEventType.SESSION_LIMITS_EXHAUSTED_COMPLETED: SessionLimitsExhaustedCompletedData,
    SessionEventType.SESSION_AUTO_MODE_RESOLVED: SessionAutoModeResolvedData,
    SessionEventType.SESSION_ESCALATED: SessionEscalatedData,
    SessionEventType.SESSION_ESCALATION_RESET: SessionEscalationResetData,
    SessionEventType.SESSION_MANAGED_PLUGIN_PROGRESS: SessionManagedPluginProgressData,
    SessionEventType.SESSION_MANAGED_SETTINGS_RESOLVED: SessionManagedSettingsResolvedData,
    SessionEventType.SESSION_MANAGED_SETTINGS_ENFORCED: SessionManagedSettingsEnforcedData,
    SessionEventType.COMMANDS_CHANGED: CommandsChangedData,
    SessionEventType.CAPABILITIES_CHANGED: CapabilitiesChangedData,
    SessionEventType.EXIT_PLAN_MODE_REQUESTED: ExitPlanModeRequestedData,
    SessionEventType.EXIT_PLAN_MODE_COMPLETED: ExitPlanModeCompletedData,
    SessionEventType.HUMAN_RESPONSE_RECORDED: HumanResponseRecordedData,
    SessionEventType.SESSION_TOOLS_UPDATED: SessionToolsUpdatedData,
    SessionEventType.SESSION_BACKGROUND_TASKS_CHANGED: SessionBackgroundTasksChangedData,
    SessionEventType.WORKFLOW_RUN_UPDATED: WorkflowRunUpdatedData,
    SessionEventType.WORKFLOW_RUN_STARTED: WorkflowRunStartedData,
    SessionEventType.WORKFLOW_RUN_SETTLED: WorkflowRunSettledData,
    SessionEventType.SESSION_SKILLS_LOADED: SessionSkillsLoadedData,
    SessionEventType.SESSION_CUSTOM_AGENTS_UPDATED: SessionCustomAgentsUpdatedData,
    SessionEventType.SESSION_MCP_SERVERS_LOADED: SessionMcpServersLoadedData,
    SessionEventType.SESSION_MCP_SERVER_STATUS_CHANGED: SessionMcpServerStatusChangedData,
    SessionEventType.SESSION_MCP_SERVER_TOOLS_LOADED: SessionMcpServerToolsLoadedData,
    SessionEventType.SESSION_MCP_SERVER_REMOVED: SessionMcpServerRemovedData,
    SessionEventType.SESSION_MCP_SERVER_NEEDS_RECONNECT: SessionMcpServerNeedsReconnectData,
    SessionEventType.MCP_TOOLS_LIST_CHANGED: McpToolsListChangedData,
    SessionEventType.MCP_RESOURCES_LIST_CHANGED: McpResourcesListChangedData,
    SessionEventType.MCP_PROMPTS_LIST_CHANGED: McpPromptsListChangedData,
    SessionEventType.SESSION_EXTENSIONS_LOADED: SessionExtensionsLoadedData,
    SessionEventType.SESSION_CANVAS_OPENED: SessionCanvasOpenedData,
    SessionEventType.SESSION_CANVAS_REGISTRY_CHANGED: SessionCanvasRegistryChangedData,
    SessionEventType.SESSION_CANVAS_CLOSED: SessionCanvasClosedData,
    SessionEventType.SESSION_CANVAS_UNAVAILABLE: SessionCanvasUnavailableData,
    SessionEventType.SESSION_CANVAS_RECORDED: SessionCanvasRecordedData,
    SessionEventType.SESSION_CANVAS_REMOVED: SessionCanvasRemovedData,
    SessionEventType.SESSION_EXTENSIONS_ATTACHMENTS_PUSHED: SessionExtensionsAttachmentsPushedData,
    SessionEventType.MCP_APP_TOOL_CALL_COMPLETE: McpAppToolCallCompleteData,
    SessionEventType.NEXT_ACTION_PREDICTION_CHANGED: NextActionPredictionChangedData,
}


@dataclass
class SessionEvent:
    data: SessionEventData
    id: UUID
    timestamp: datetime
    type: SessionEventType
    agent_id: str | None = None
    checkpoint: bool | None = None
    ephemeral: bool | None = None
    occurred_at: datetime | None = field(default=None, kw_only=True)
    parent_id: UUID | None = None
    raw_type: str | None = None

    @staticmethod
    def from_dict(obj: Any) -> "SessionEvent":
        assert isinstance(obj, dict)
        raw_type = from_str(obj.get("type"))
        event_type = SessionEventType(raw_type)
        agent_id = from_union([from_none, from_str], obj.get("agentId"))
        checkpoint = from_union([from_none, from_bool], obj.get("checkpoint"))
        ephemeral = from_union([from_none, from_bool], obj.get("ephemeral"))
        id = from_uuid(obj.get("id"))
        occurred_at = from_union([from_none, from_datetime], obj.get("occurredAt"))
        parent_id = from_union([from_none, from_uuid], obj.get("parentId"))
        timestamp = from_datetime(obj.get("timestamp"))
        data_obj = obj.get("data")
        data = _EVENT_DATA_TYPES.get(event_type, RawSessionEventData).from_dict(data_obj)
        return SessionEvent(
            data=data,
            id=id,
            timestamp=timestamp,
            type=event_type,
            agent_id=agent_id,
            checkpoint=checkpoint,
            ephemeral=ephemeral,
            occurred_at=occurred_at,
            parent_id=parent_id,
            raw_type=raw_type if event_type == SessionEventType.UNKNOWN else None,
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["data"] = self.data.to_dict()
        result["id"] = to_uuid(self.id)
        result["timestamp"] = to_datetime(self.timestamp)
        result["type"] = self.raw_type if self.type == SessionEventType.UNKNOWN and self.raw_type is not None else to_enum(SessionEventType, self.type)
        _put_optional(result, "agentId", self.agent_id, from_str)
        _put_optional(result, "checkpoint", self.checkpoint, from_bool)
        _put_optional(result, "ephemeral", self.ephemeral, from_bool)
        _put_optional(result, "occurredAt", self.occurred_at, to_datetime)
        result["parentId"] = from_union([from_none, to_uuid], self.parent_id)
        return result


def session_event_from_dict(s: Any) -> SessionEvent:
    return SessionEvent.from_dict(s)


def session_event_to_dict(x: SessionEvent) -> Any:
    return x.to_dict()

__all__ = [
    "AbortData",
    "AbortReason",
    "AgentInterruptedActivity",
    "AgentInterruptedCancelPhase",
    "AgentInterruptedData",
    "AgentModelPolicy",
    "AiCreditsStatus",
    "AssistantFusionPhaseActivityData",
    "AssistantFusionPhaseCompletedData",
    "AssistantFusionPhaseFailedData",
    "AssistantFusionPhaseStartedData",
    "AssistantIdleData",
    "AssistantIntentData",
    "AssistantMessageData",
    "AssistantMessageDeltaData",
    "AssistantMessageReasoningBlocks",
    "AssistantMessageServerTools",
    "AssistantMessageStartData",
    "AssistantMessageToolRequest",
    "AssistantMessageToolRequestCaller",
    "AssistantMessageToolRequestCallerType",
    "AssistantMessageToolRequestType",
    "AssistantReasoningData",
    "AssistantReasoningDeltaData",
    "AssistantServerToolProgressData",
    "AssistantServiceTierWaitData",
    "AssistantStreamingDeltaData",
    "AssistantToolCallDeltaData",
    "AssistantTurnEndData",
    "AssistantTurnRetryData",
    "AssistantTurnStartData",
    "AssistantUsageApiEndpoint",
    "AssistantUsageCopilotUsage",
    "AssistantUsageCopilotUsageTokenDetail",
    "AssistantUsageData",
    "AssistantUsageTransport",
    "AssistedApprovalAssessment",
    "AssistedApprovalAssessmentCompleted",
    "AssistedApprovalAssessmentExcluded",
    "AssistedApprovalAssessmentFailed",
    "AssistedApprovalAssessmentNotRun",
    "AssistedApprovalAssessmentUnavailable",
    "AssistedApprovalCompletedRecommendation",
    "AssistedApprovalJudgeFailureReason",
    "AssistedApprovalRecommendation",
    "Attachment",
    "AttachmentBlob",
    "AttachmentDirectory",
    "AttachmentExtensionContext",
    "AttachmentFile",
    "AttachmentFileLineRange",
    "AttachmentGitHubActionsJob",
    "AttachmentGitHubCommit",
    "AttachmentGitHubFile",
    "AttachmentGitHubFileDiff",
    "AttachmentGitHubFileDiffSide",
    "AttachmentGitHubReference",
    "AttachmentGitHubReferenceType",
    "AttachmentGitHubRelease",
    "AttachmentGitHubRepository",
    "AttachmentGitHubSnippet",
    "AttachmentGitHubTreeComparison",
    "AttachmentGitHubTreeComparisonSide",
    "AttachmentGitHubUrl",
    "AttachmentSelection",
    "AttachmentSelectionDetails",
    "AttachmentSelectionDetailsEnd",
    "AttachmentSelectionDetailsStart",
    "AttachmentSessionReference",
    "AutoModeRecoveryConsentCompletedData",
    "AutoModeRecoveryConsentRequestedData",
    "AutoModeRecoveryOutcomeData",
    "AutoModeResolvedReasoningBucket",
    "AutoModeSwitchCompletedData",
    "AutoModeSwitchRequestedData",
    "AutoModeSwitchResponse",
    "AutoTier",
    "AutoTierSwitchFailureReason",
    "AutopilotObjectiveChangedOperation",
    "AutopilotObjectiveChangedStatus",
    "BinaryAssetReference",
    "BinaryAssetReferenceType",
    "BinaryAssetType",
    "BlockedPermissionAction",
    "CanvasRegistryChangedCanvas",
    "CanvasRegistryChangedCanvasAction",
    "CapabilitiesChangedData",
    "CapabilitiesChangedUI",
    "CitableSource",
    "CitationLocation",
    "CitationLocationBlock",
    "CitationLocationChar",
    "CitationLocationPage",
    "CitationProvider",
    "CitationReference",
    "CitationSource",
    "CitationSpan",
    "Citations",
    "CommandCompletedData",
    "CommandExecuteData",
    "CommandQueuedData",
    "CommandsChangedCommand",
    "CommandsChangedData",
    "CompactionCompleteCompactionTokensUsed",
    "CompactionCompleteCompactionTokensUsedCopilotUsageTokenDetail",
    "CompactionTrigger",
    "CompletionReceiptEventRange",
    "CompletionReceiptFinalTool",
    "CompletionReceiptStopReason",
    "CompletionReceiptToolStatus",
    "ContextTier",
    "CustomAgentsUpdatedAgent",
    "Data",
    "DlpBlockKind",
    "ElicitationCompletedAction",
    "ElicitationCompletedData",
    "ElicitationRequestedData",
    "ElicitationRequestedMode",
    "ElicitationRequestedSchema",
    "EmbeddedBlobResourceContents",
    "EmbeddedTextResourceContents",
    "EscalationAvailability",
    "EscalationTarget",
    "EscalationTargetStep",
    "ExitPlanModeAction",
    "ExitPlanModeCompletedData",
    "ExitPlanModeRequestedData",
    "ExtensionsLoadedExtension",
    "ExtensionsLoadedExtensionSource",
    "ExtensionsLoadedExtensionStatus",
    "ExternalToolCompletedData",
    "ExternalToolRequestedData",
    "FusionAttribution",
    "FusionConversationScope",
    "FusionCritic",
    "FusionFeedbackReason",
    "FusionFeedbackResponse",
    "FusionFollowUpAction",
    "FusionFollowUpRecommendation",
    "FusionPattern",
    "FusionPhaseActivityKind",
    "FusionPhaseKind",
    "FusionPhasePlanStep",
    "FusionPhaseStatus",
    "FusionPhaseUsage",
    "FusionScores",
    "FusionTurnKind",
    "GitHubMcpToolConfig",
    "GitHubRepoRef",
    "HandoffRepository",
    "HandoffSourceType",
    "HeaderEntry",
    "HookEndData",
    "HookEndError",
    "HookProgressData",
    "HookStartData",
    "HostInstructionData",
    "HostInstructionRole",
    "HumanResponseActor",
    "HumanResponseAskUserAction",
    "HumanResponseRecordedData",
    "HumanResponseRecordedResponse",
    "HumanResponseRecordedResponseResponseKind",
    "IdeAddFileReferenceData",
    "IdeConnectedInfo",
    "IdeConnectionChangedData",
    "IdeElicitationCompleteData",
    "IdeFileReference",
    "IdePosition",
    "IdeRange",
    "IdeSelection",
    "IdeSelectionChangedData",
    "IdeSelectionRange",
    "IndexedSearchDisabledReason",
    "IndexedSearchErrorType",
    "IndexedSearchIncrementalPhase",
    "IndexedSearchOutcome",
    "IndexedSearchState",
    "InstructionUpdateAuthority",
    "InstructionUpdateBoundary",
    "InstructionUpdateData",
    "InstructionUpdateFallback",
    "InstructionUpdateLifetime",
    "ManagedPermissionsContext",
    "ManagedPluginProgressPhase",
    "ManagedSettingsEnforcedAction",
    "ManagedSettingsEnforcedEscalation",
    "ManagedSettingsResolvedSource",
    "McpAppToolCallCompleteData",
    "McpAppToolCallCompleteError",
    "McpAppToolCallCompleteToolMeta",
    "McpAppToolCallCompleteToolMetaUI",
    "McpHeadersRefreshCompletedData",
    "McpHeadersRefreshCompletedOutcome",
    "McpHeadersRefreshRequiredData",
    "McpHeadersRefreshRequiredReason",
    "McpOauthCompletedData",
    "McpOauthCompletionOutcome",
    "McpOauthHttpResponse",
    "McpOauthRecoveryCompletedData",
    "McpOauthRecoveryCompletedOutcome",
    "McpOauthRequestReason",
    "McpOauthRequiredData",
    "McpOauthRequiredStaticClientConfig",
    "McpOauthWWWAuthenticateParams",
    "McpPromptsListChangedData",
    "McpResourcesListChangedData",
    "McpServerMetadata",
    "McpServerSource",
    "McpServerStatus",
    "McpServerTransport",
    "McpServersLoadedServer",
    "McpSkillOrigin",
    "McpToolsListChangedData",
    "ModelCallFailureBadRequestKind",
    "ModelCallFailureData",
    "ModelCallFailureKind",
    "ModelCallFailureRequestFingerprint",
    "ModelCallFailureSource",
    "ModelCallFailureTransport",
    "ModelCallFinalResult",
    "ModelCallFinalResultData",
    "ModelCallFinishedData",
    "ModelCallFinishedOutcome",
    "ModelCallRequestBodyCompressionFallback",
    "ModelCallRequestBodyEncoding",
    "ModelCallStartData",
    "ModelCallWebSocketFallbackErrorKind",
    "ModelCallWebSocketFallbackReason",
    "ModelChangeSource",
    "ModelDeselectedReason",
    "ModelProviderKind",
    "ModelProviderRef",
    "NextActionPredictionChangedData",
    "NextActionSuggestion",
    "NextActionSuggestionAnswerField",
    "NextActionSuggestionAnswers",
    "NextActionSuggestionContinues",
    "NextActionSuggestionKind",
    "OmittedBinaryOmittedReason",
    "OmittedBinaryResult",
    "OmittedBinaryType",
    "PendingMessagesModifiedData",
    "PermissionApprovalEvaluation",
    "PermissionApprovalEvaluationEvaluationStage",
    "PermissionApprovalEvaluationJudgeStatus",
    "PermissionApprovalEvaluationReasonCode",
    "PermissionApprovalPolicy",
    "PermissionApproved",
    "PermissionApprovedForLocation",
    "PermissionApprovedForSession",
    "PermissionApprovedReadOnlyForSession",
    "PermissionAssentDetectedData",
    "PermissionAssistedApproval",
    "PermissionCancelled",
    "PermissionCarriedForwardData",
    "PermissionCompletedData",
    "PermissionContextualAuthorizationData",
    "PermissionDecisionSource",
    "PermissionDeniedByContentExclusionPolicy",
    "PermissionDeniedByPermissionRequestHook",
    "PermissionDeniedByRules",
    "PermissionDeniedInteractivelyByUser",
    "PermissionDeniedNoApprovalRuleAndCouldNotRequestFromUser",
    "PermissionMessageAuthorizationData",
    "PermissionMessageAuthorizationDegradedData",
    "PermissionMessageAuthorizationPolarity",
    "PermissionMessageAuthorizationReadData",
    "PermissionMode",
    "PermissionPromptRequest",
    "PermissionPromptRequestCommands",
    "PermissionPromptRequestCustomTool",
    "PermissionPromptRequestExtensionEnvAccess",
    "PermissionPromptRequestExtensionLaunch",
    "PermissionPromptRequestExtensionManagement",
    "PermissionPromptRequestHook",
    "PermissionPromptRequestMcp",
    "PermissionPromptRequestMemory",
    "PermissionPromptRequestPath",
    "PermissionPromptRequestPathAccessKind",
    "PermissionPromptRequestRead",
    "PermissionPromptRequestUrl",
    "PermissionPromptRequestWorkflow",
    "PermissionPromptRequestWrite",
    "PermissionRecommendation",
    "PermissionRecoveryAttempt",
    "PermissionRecoveryAttemptDisposition",
    "PermissionRecoveryAttemptReason",
    "PermissionRecoveryAttemptRelation",
    "PermissionRecoveryData",
    "PermissionRecoveryOnBlocked",
    "PermissionRecoveryReason",
    "PermissionRecoveryRunState",
    "PermissionRecoveryStatus",
    "PermissionRequest",
    "PermissionRequestCustomTool",
    "PermissionRequestExtensionEnvAccess",
    "PermissionRequestExtensionLaunch",
    "PermissionRequestExtensionManagement",
    "PermissionRequestHook",
    "PermissionRequestMcp",
    "PermissionRequestMemory",
    "PermissionRequestMemoryAction",
    "PermissionRequestMemoryDirection",
    "PermissionRequestMemoryScope",
    "PermissionRequestRead",
    "PermissionRequestShell",
    "PermissionRequestShellCommand",
    "PermissionRequestShellCommandSegment",
    "PermissionRequestShellPossibleUrl",
    "PermissionRequestUrl",
    "PermissionRequestWorkflow",
    "PermissionRequestWrite",
    "PermissionRequestedData",
    "PermissionResult",
    "PermissionRule",
    "PermissionSandboxPathGrant",
    "PermissionSandboxPathGrantAccess",
    "PermissionWriteFileContent",
    "PermissionWriteFileEdit",
    "PersistedBinaryImage",
    "PersistedBinaryImageType",
    "PersistedBinaryResult",
    "PlanChangedOperation",
    "PolicyHelperCapabilities",
    "PolicyHelperDiagnostic",
    "PolicyHelperFailure",
    "PolicyHelperFailureDetail",
    "PolicyHelperHelpLink",
    "PromptCacheBreakData",
    "ProviderMonthlyUsage",
    "ProviderMonthlyUsageScope",
    "ProviderMonthlyUsageState",
    "ProviderQuotaAccessState",
    "ProviderQuotaAcquisitionStatus",
    "ProviderQuotaBudgetMetadata",
    "ProviderQuotaCapacityState",
    "ProviderQuotaObservationKind",
    "ProviderQuotaQuantityKind",
    "ProviderQuotaState",
    "ProviderQuotaUnit",
    "RawSessionEventData",
    "ReasoningSummary",
    "RecommendedAutoTier",
    "RemediationAction",
    "ResponsesReasoning",
    "ResponsesTextFormat",
    "SamplingCompletedData",
    "SamplingRequestedData",
    "SandboxAttestation",
    "SandboxBackend",
    "SandboxBypassSource",
    "SandboxControl",
    "SandboxDecisionData",
    "SandboxDecisionDataKind",
    "SandboxDegradationReason",
    "SandboxDenialClass",
    "SandboxDenialConfidence",
    "SandboxEnforcementPoint",
    "SandboxFilesystemPolicyDetails",
    "SandboxManagedControl",
    "SandboxOutcome",
    "SandboxPermissiveSource",
    "SandboxPlatform",
    "SandboxPolicySource",
    "SandboxProxyMode",
    "ScheduleOrigin",
    "SensitivityLabel",
    "SensitivityLabelFailure",
    "SensitivityLabelOutcome",
    "ServiceTier",
    "ServiceTierOptions",
    "SessionAutoModeResolvedData",
    "SessionAutoTierRecommendationData",
    "SessionAutoTierSwitchFailedData",
    "SessionAutopilotObjectiveChangedData",
    "SessionAutopilotStoppedData",
    "SessionBackgroundTasksChangedData",
    "SessionBinaryAssetData",
    "SessionCanvasClosedData",
    "SessionCanvasOpenedData",
    "SessionCanvasRecordedData",
    "SessionCanvasRegistryChangedData",
    "SessionCanvasRemovedData",
    "SessionCanvasUnavailableData",
    "SessionCompactionCompleteData",
    "SessionCompactionStartData",
    "SessionCompactionSummarizedData",
    "SessionCompletionReceiptData",
    "SessionContextChangedData",
    "SessionContextClearedData",
    "SessionCustomAgentsUpdatedData",
    "SessionCustomNotificationData",
    "SessionErrorData",
    "SessionEscalatedData",
    "SessionEscalationResetData",
    "SessionEvent",
    "SessionEventData",
    "SessionEventType",
    "SessionExtensionsAttachmentsPushedData",
    "SessionExtensionsLoadedData",
    "SessionFeedbackNudgeData",
    "SessionFusionCompletedData",
    "SessionFusionFeedbackCompletedData",
    "SessionFusionFeedbackDetailSubmittedData",
    "SessionFusionFeedbackRequestedData",
    "SessionFusionResolvedData",
    "SessionFusionRouteFailedData",
    "SessionFusionRouteStartedData",
    "SessionHandoffData",
    "SessionIdleData",
    "SessionIndexedSearchData",
    "SessionIndexedSearchDataKind",
    "SessionInfoData",
    "SessionJournalLinkData",
    "SessionLimitsConfig",
    "SessionLimitsExhaustedCompletedData",
    "SessionLimitsExhaustedRequestedData",
    "SessionLimitsExhaustedResponse",
    "SessionLimitsExhaustedResponseAction",
    "SessionManagedPluginProgressData",
    "SessionManagedSettingsEnforcedData",
    "SessionManagedSettingsResolvedData",
    "SessionMcpServerNeedsReconnectData",
    "SessionMcpServerRemovedData",
    "SessionMcpServerStatusChangedData",
    "SessionMcpServerToolsLoadedData",
    "SessionMcpServersLoadedData",
    "SessionMode",
    "SessionModeChangedData",
    "SessionModeNoticeDeliveredData",
    "SessionModelChangeData",
    "SessionModelDeselectedData",
    "SessionPermissionRecoveryData",
    "SessionPermissionsChangedData",
    "SessionPlanChangedData",
    "SessionQuotaObservationData",
    "SessionRemoteSteerableChangedData",
    "SessionResumeData",
    "SessionSandboxStateChangedData",
    "SessionScheduleCancelledData",
    "SessionScheduleCreatedData",
    "SessionScheduleRearmedData",
    "SessionSensitivityLabelObservationData",
    "SessionServiceTierChangedData",
    "SessionSessionLimitsChangedData",
    "SessionShutdownData",
    "SessionSkillsLoadedData",
    "SessionSnapshotRewindData",
    "SessionStartData",
    "SessionTaskCompleteData",
    "SessionTitleChangedData",
    "SessionTodosChangedData",
    "SessionToolsUpdatedData",
    "SessionTruncationData",
    "SessionUsageCheckpointData",
    "SessionUsageInfoData",
    "SessionWarningData",
    "SessionWorkspaceFileChangedData",
    "ShutdownAgentMetric",
    "ShutdownCodeChanges",
    "ShutdownModelMetric",
    "ShutdownModelMetricRequests",
    "ShutdownModelMetricTokenDetail",
    "ShutdownModelMetricUsage",
    "ShutdownTokenDetail",
    "ShutdownType",
    "SkillContextDeliveredData",
    "SkillContextDeliveredRefData",
    "SkillInvokedData",
    "SkillInvokedRefData",
    "SkillInvokedTrigger",
    "SkillSource",
    "SkillsLoadedSkill",
    "SkillsTruncation",
    "SubagentCompletedData",
    "SubagentConfiguredData",
    "SubagentDeselectedData",
    "SubagentFailedData",
    "SubagentModelSelectionSource",
    "SubagentSelectedData",
    "SubagentStartedData",
    "SubagentTaskModelSource",
    "SystemMessageContentBlock",
    "SystemMessageData",
    "SystemMessageMetadata",
    "SystemMessageRole",
    "SystemNotification",
    "SystemNotificationAgentCompleted",
    "SystemNotificationAgentCompletedStatus",
    "SystemNotificationAgentIdle",
    "SystemNotificationData",
    "SystemNotificationInstructionDiscovered",
    "SystemNotificationNewInboxMessage",
    "SystemNotificationShellCompleted",
    "SystemNotificationShellDetachedCompleted",
    "SystemNotificationUnclassified",
    "SystemNotificationWorkflowCompleted",
    "SystemNotificationWorkflowCompletedStatus",
    "SystemNotificationWorkflowPauseInfo",
    "SystemNotificationWorkflowPauseInfoType",
    "TaskBlocker",
    "TaskBlockerKind",
    "TaskBlockerReason",
    "TaskCompletionOutcome",
    "ToolExecutionCompleteContent",
    "ToolExecutionCompleteContentAudio",
    "ToolExecutionCompleteContentImage",
    "ToolExecutionCompleteContentResource",
    "ToolExecutionCompleteContentResourceDetails",
    "ToolExecutionCompleteContentResourceLink",
    "ToolExecutionCompleteContentResourceLinkIcon",
    "ToolExecutionCompleteContentResourceLinkIconTheme",
    "ToolExecutionCompleteContentShellExit",
    "ToolExecutionCompleteContentText",
    "ToolExecutionCompleteData",
    "ToolExecutionCompleteError",
    "ToolExecutionCompleteFileEdit",
    "ToolExecutionCompleteFileEditKind",
    "ToolExecutionCompleteResult",
    "ToolExecutionCompleteSandboxEnforcement",
    "ToolExecutionCompleteShellExecution",
    "ToolExecutionCompleteToolDescription",
    "ToolExecutionCompleteToolDescriptionMeta",
    "ToolExecutionCompleteToolDescriptionMetaUI",
    "ToolExecutionCompleteToolDescriptionMetaUIVisibility",
    "ToolExecutionCompleteUIResource",
    "ToolExecutionCompleteUIResourceMeta",
    "ToolExecutionCompleteUIResourceMetaUI",
    "ToolExecutionCompleteUIResourceMetaUICsp",
    "ToolExecutionCompleteUIResourceMetaUIPermissions",
    "ToolExecutionCompleteUIResourceMetaUIPermissionsCamera",
    "ToolExecutionCompleteUIResourceMetaUIPermissionsClipboardWrite",
    "ToolExecutionCompleteUIResourceMetaUIPermissionsGeolocation",
    "ToolExecutionCompleteUIResourceMetaUIPermissionsMicrophone",
    "ToolExecutionProgressData",
    "ToolExecutionStartData",
    "ToolExecutionStartShellToolInfo",
    "ToolExecutionStartToolDescription",
    "ToolExecutionStartToolDescriptionMeta",
    "ToolExecutionStartToolDescriptionMetaUI",
    "ToolExecutionStartToolDescriptionMetaUIVisibility",
    "ToolExecutionUsage",
    "ToolExecutionUsageTokenDetails",
    "ToolSearchActivatedData",
    "ToolShellOutputData",
    "ToolShellOutputStream",
    "ToolTurnBudget",
    "ToolUserRequestedData",
    "UIEphemeralQueryPhase",
    "UiEphemeralQueryData",
    "UsageAccountingIdentity",
    "UsageGetMetricsResult",
    "UsageMetricsAgentMetric",
    "UsageMetricsCodeChanges",
    "UsageMetricsModelMetric",
    "UsageMetricsModelMetricRequests",
    "UsageMetricsModelMetricTokenDetail",
    "UsageMetricsModelMetricUsage",
    "UsageMetricsProviderModelMetric",
    "UsageMetricsTokenDetail",
    "UserInputCompletedData",
    "UserInputImageAttachment",
    "UserInputImageAttachmentConstraints",
    "UserInputRequestedData",
    "UserMessageAgentMode",
    "UserMessageData",
    "UserMessageDelivery",
    "UserToolSessionApproval",
    "UserToolSessionApprovalCommands",
    "UserToolSessionApprovalCustomTool",
    "UserToolSessionApprovalExtensionEnvAccess",
    "UserToolSessionApprovalExtensionLaunch",
    "UserToolSessionApprovalExtensionManagement",
    "UserToolSessionApprovalMcp",
    "UserToolSessionApprovalMemory",
    "UserToolSessionApprovalRead",
    "UserToolSessionApprovalWorkflow",
    "UserToolSessionApprovalWrite",
    "Verbosity",
    "WorkflowPermissionOperation",
    "WorkflowPermissionPhase",
    "WorkflowRunSettledData",
    "WorkflowRunSettledStatus",
    "WorkflowRunStartedData",
    "WorkflowRunUpdatedData",
    "WorkingDirectoryContext",
    "WorkingDirectoryContextHostType",
    "WorkspaceFileChangedOperation",
    "session_event_from_dict",
    "session_event_to_dict",
]
