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
from typing import Any, ClassVar, TYPE_CHECKING, TypeVar, cast, dataclass_transform
from uuid import UUID

import dateutil.parser
import dateutil.tz

T = TypeVar("T")
EnumT = TypeVar("EnumT", bound=Enum)


_Convert = Callable[[Any], Any]
_Field = tuple[str, str, bool, _Convert | None, _Convert]
_records: list[type] = []


def _required(key: str, name: str, read: _Convert, write: _Convert | None = None) -> _Field:
    return key, name, True, read, read if write is None else write


def _omittable(key: str, name: str, read: _Convert, write: _Convert | None = None) -> _Field:
    return key, name, False, read, read if write is None else write


def _nullable(convert: _Convert) -> _Convert:
    return lambda value: from_union([from_none, convert], value)


def _optional(key: str, name: str, read: _Convert, write: _Convert | None = None) -> _Field:
    return _omittable(key, name, _nullable(read), None if write is None else _nullable(write))


if TYPE_CHECKING:
    from typing import Generic

    class _Record(Generic[T]):
        @staticmethod
        def from_dict(obj: Any) -> T: ...
        def to_dict(self) -> dict: ...
else:
    # Describe the decorator to type checkers without adding a runtime base.
    class _Record:
        def __class_getitem__(cls, name: str) -> type:
            return object


@dataclass_transform(field_specifiers=(field,))
def _record(cls: type[T]) -> type[T]:
    cls = dataclass(cls)
    _records.append(cls)

    def from_dict(obj: Any) -> T:
        assert isinstance(obj, dict)
        return cls(**{name: read(obj.get(key)) for key, name, _, read, _ in _fields[cls] if read is not None})

    def to_dict(self) -> dict:
        result = {}
        for key, name, required, _, write in _fields[cls]:
            value = getattr(self, name)
            if required or value is not None:
                result[key] = write(value)
        return result

    # Keep the methods importable by name for pickle and inspection.
    from_dict.__qualname__ = cls.__qualname__ + ".from_dict"
    from_dict.__annotations__["return"] = repr(cls.__name__)
    to_dict.__qualname__ = cls.__qualname__ + ".to_dict"
    setattr(cls, "from_dict", staticmethod(from_dict))
    setattr(cls, "to_dict", to_dict)
    return cls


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
@_record
class AssistantFusionPhaseActivityData(_Record["AssistantFusionPhaseActivityData"]):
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


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class AssistantFusionPhaseCompletedData(_Record["AssistantFusionPhaseCompletedData"]):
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


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class AssistantFusionPhaseFailedData(_Record["AssistantFusionPhaseFailedData"]):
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


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class AssistantFusionPhaseStartedData(_Record["AssistantFusionPhaseStartedData"]):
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


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class AssistantMessageReasoningBlocks(_Record["AssistantMessageReasoningBlocks"]):
    "Neutral provider-tagged reasoning content blocks preserved verbatim for round-tripping"
    provider: str
    blocks: list[Any] | None = None
    ordered_blocks: list[Any] | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class AssistantMessageServerTools(_Record["AssistantMessageServerTools"]):
    "Neutral provider-tagged server-side tool-use payload (tool search, advisor) for verbatim round-tripping"
    provider: str
    advisor_model: str | None = None
    function_call_namespaces: dict[str, str] | None = None
    items: list[Any] | None = None
    raw_content_blocks: list[Any] | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class AssistedApprovalAssessmentCompleted(_Record["AssistedApprovalAssessmentCompleted"]):
    "The Assisted Permissions judge returned a usable verdict."
    recommendation: AssistedApprovalCompletedRecommendation
    status: ClassVar[str] = "completed"
    rationale: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class AssistedApprovalAssessmentExcluded(_Record["AssistedApprovalAssessmentExcluded"]):
    "A deterministic runtime or policy gate prevented automatic approval without consulting the judge."
    reason: str
    status: ClassVar[str] = "excluded"


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class AssistedApprovalAssessmentFailed(_Record["AssistedApprovalAssessmentFailed"]):
    "The judge path produced no usable verdict."
    reason: str
    status: ClassVar[str] = "failed"
    message: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class AssistedApprovalAssessmentNotRun(_Record["AssistedApprovalAssessmentNotRun"]):
    "The request did not reach the Assisted Permissions judge."
    reason: str
    status: ClassVar[str] = "not-run"


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class AssistedApprovalAssessmentUnavailable(_Record["AssistedApprovalAssessmentUnavailable"]):
    "No trusted Assisted Permissions assessment is available, including for historical events."
    status: ClassVar[str] = "unavailable"


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class AttachmentSessionReference(_Record["AttachmentSessionReference"]):
    "An ID-bound reference to an eligible live session. Supplies identity context only, without sending a message, reading history, or granting permission."
    session_id: str
    type: ClassVar[str] = "session_reference"
    display_name: str | None = None
    mention_index: int | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class BinaryAssetReference(_Record["BinaryAssetReference"]):
    "A reference to binary data persisted once on a session.binary_asset event and shared by id"
    asset_id: str
    byte_length: int
    mime_type: str
    type: BinaryAssetReferenceType
    description: str | None = None
    metadata: dict[str, Any] | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class BlockedPermissionAction(_Record["BlockedPermissionAction"]):
    "Privacy-safe reference to a permission-protected action that remains blocked for the current Autopilot epoch"
    episode_id: str
    permission_kind: str
    recovery_reason: PermissionRecoveryReason
    tool_call_id: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class CanvasRegistryChangedCanvas(_Record["CanvasRegistryChangedCanvas"]):
    "A single canvas declaration in `session.canvas.registry_changed`, including provider IDs, display metadata, input schema, and actions."
    canvas_id: str
    description: str
    display_name: str
    extension_id: str
    actions: list[CanvasRegistryChangedCanvasAction] | None = None
    extension_name: str | None = None
    icon: str | None = None
    input_schema: Any = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class CanvasRegistryChangedCanvasAction(_Record["CanvasRegistryChangedCanvasAction"]):
    "A single action within a canvas declaration, with its name, optional description, and optional input schema."
    name: str
    description: str | None = None
    input_schema: Any = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class CitableSource(_Record["CitableSource"]):
    "A source supplied by a tool that should be made available to the model as citable content."
    content: str
    id: str
    path: str | None = None
    title: str | None = None
    url: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class CitationLocationBlock(_Record["CitationLocationBlock"]):
    "A content-block range within a structured source document."
    end_block: int
    start_block: int
    type: ClassVar[str] = "block"


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class CitationLocationChar(_Record["CitationLocationChar"]):
    "A character range within the source's text content."
    end_index: int
    start_index: int
    type: ClassVar[str] = "char"


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class CitationLocationPage(_Record["CitationLocationPage"]):
    "A page range within a paginated source document."
    end_page: int
    start_page: int
    type: ClassVar[str] = "page"


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class CitationReference(_Record["CitationReference"]):
    "A single citation occurrence linking a span of generated text to a supporting source."
    source_id: str
    cited_text: str | None = None
    location: CitationLocation | None = None
    provider_metadata: Any = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class CitationSource(_Record["CitationSource"]):
    "A source that backs one or more cited spans in the assistant's response."
    id: str
    provider: CitationProvider
    path: str | None = None
    title: str | None = None
    url: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class CitationSpan(_Record["CitationSpan"]):
    "A contiguous span of generated assistant text and the source references that support it."
    end_index: int
    references: list[CitationReference]
    start_index: int


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class Citations(_Record["Citations"]):
    "Provider-agnostic citations linking spans of the assistant's response to their supporting sources."
    sources: list[CitationSource]
    spans: list[CitationSpan]


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class EscalationAvailability(_Record["EscalationAvailability"]):
    "Whether the user can escalate the current Auto or Fusion turn to a stronger pre-minted model or plan."
    available: bool
    target: EscalationTarget | None = None
    unavailable_reason: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class EscalationTarget(_Record["EscalationTarget"]):
    "Validated model or Fusion workflow plan that escalation targets."
    model_id: str
    pattern: str | None = None
    reasoning_effort: str | None = None
    steps: list[EscalationTargetStep] | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class EscalationTargetStep(_Record["EscalationTargetStep"]):
    "A planned step in a multi-model Fusion escalation target."
    model_id: str
    role: str
    reasoning_effort: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class FusionAttribution(_Record["FusionAttribution"]):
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


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class FusionCritic(_Record["FusionCritic"]):
    # Experimental: this field is part of an experimental API and may change or be removed.
    model: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    phase_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    reasoning_effort: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class FusionFollowUpRecommendation(_Record["FusionFollowUpRecommendation"]):
    "Durable server recommendation for subsequent HydraFusion turns."
    compaction_turn: FusionFollowUpAction
    user_turn: FusionFollowUpAction


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class FusionPhasePlanStep(_Record["FusionPhasePlanStep"]):
    "Presentation-neutral phase planned for a HydraFusion turn."
    conditional: bool
    kind: FusionPhaseKind
    role: str
    scope: FusionConversationScope


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class FusionPhaseUsage(_Record["FusionPhaseUsage"]):
    "Aggregate concrete-model usage for one HydraFusion phase."
    cached_tokens: int
    input_tokens: int
    output_tokens: int
    request_count: int
    total_nano_aiu: float
    cache_write_tokens: int | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class FusionScores(_Record["FusionScores"]):
    "Validated HydraFusion routing capability scores."
    code_gen: float
    debugging: float
    reasoning: float
    tool_use: float


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class _FusionStagedTerminal(_Record["_FusionStagedTerminal"]):
    "Internal durable terminal request staged by a HydraFusion phase until an idempotent final commit selects it."
    arguments: str
    assistant_message: Any
    phase_id: str
    tool_call_id: str
    tool_name: str


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class ModelProviderRef(_Record["ModelProviderRef"]):
    "A neutral reference to the model provider that produced a model: an opaque id, a human-readable label, and the provider kind. Carried on each enumerated Model so consumers can group by provider without reaching into a provider-shaped internal type."
    id: str
    kind: ModelProviderKind
    label: str


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class NextActionPredictionChangedData(_Record["NextActionPredictionChangedData"]):
    "Current memory-only suggestions; keep the snapshot with the highest (epoch, revision)."
    epoch: int
    revision: int
    suggestions: list[NextActionSuggestion]


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class NextActionSuggestion(_Record["NextActionSuggestion"]):
    "One open Next Action Prediction suggestion: the user's next message (`reply`) or a correction for the running agent (`steer`)."
    id: str
    kind: NextActionSuggestionKind
    text: str
    answers: NextActionSuggestionAnswers | None = None
    applied: bool | None = None
    continues: NextActionSuggestionContinues | None = None
    external_instruction: bool | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class NextActionSuggestionAnswerField(_Record["NextActionSuggestionAnswerField"]):
    "A suggested answer to one question (one page) of a pending request."
    field: str | None = None
    selected_options: list[str] | None = None
    text: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class NextActionSuggestionAnswers(_Record["NextActionSuggestionAnswers"]):
    "Suggested answers for a pending question, one per page of the request."
    fields: list[NextActionSuggestionAnswerField]
    request_id: str


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class NextActionSuggestionContinues(_Record["NextActionSuggestionContinues"]):
    "The unsent input text a suggestion continues."
    input_id: str
    version: int


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class OmittedBinaryResult(_Record["OmittedBinaryResult"]):
    "A binary result whose data was omitted from persistence due to the inline size limit"
    byte_length: int
    mime_type: str
    omitted_reason: OmittedBinaryOmittedReason
    type: OmittedBinaryType
    description: str | None = None
    metadata: dict[str, Any] | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class PermissionAssentDetectedData(_Record["PermissionAssentDetectedData"]):
    "Historical decode-only contextual-assent marker. Current runtimes do not project it into the conversation or permission flow."
    # Experimental: this field is part of an experimental API and may change or be removed.
    request_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    turn_index: int


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class PermissionAssistedApproval(_Record["PermissionAssistedApproval"]):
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


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class PermissionCarriedForwardData(_Record["PermissionCarriedForwardData"]):
    "Historical decode-only receipt from the retired Assisted Permissions authorization extractor. Current runtimes ignore it for permission decisions."
    # Experimental: this field is part of an experimental API and may change or be removed.
    decision_source: PermissionDecisionSource
    # Experimental: this field is part of an experimental API and may change or be removed.
    record_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    request_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    tool_call_id: str


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class PermissionContextualAuthorizationData(_Record["PermissionContextualAuthorizationData"]):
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


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class PermissionMessageAuthorizationData(_Record["PermissionMessageAuthorizationData"]):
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


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class PermissionMessageAuthorizationDegradedData(_Record["PermissionMessageAuthorizationDegradedData"]):
    "Historical decode-only degradation marker from the retired extractor. Current runtimes ignore it for permission decisions."
    # Experimental: this field is part of an experimental API and may change or be removed.
    turn_index: int


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class PermissionMessageAuthorizationReadData(_Record["PermissionMessageAuthorizationReadData"]):
    "Historical decode-only extractor progress marker. Current runtimes do not run or resume extraction from it."
    # Experimental: this field is part of an experimental API and may change or be removed.
    turn_index: int
    # Experimental: this field is part of an experimental API and may change or be removed.
    activates_extraction: bool | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class PermissionRecoveryRunState(_Record["PermissionRecoveryRunState"]):
    "Replay-safe epoch counters for Autopilot Assisted Permissions recovery"
    consecutive_blocked_episodes: int
    terminal_outcome_claimed: bool
    total_denial_dispositions: int
    permission_recovery_terminal_claimed: bool | None = None
    recent_outcomes: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class PermissionSandboxPathGrant(_Record["PermissionSandboxPathGrant"]):
    "A sandbox filesystem policy edit that would let a blocked operation run inside the sandbox instead of outside it. Offered only on a sandbox escalation request whose denial adding this path lifts, and only when managed policy permits the grant. A host accepts it with session.sandbox.grantPathForRequest, which adds the path to the session's sandbox policy and re-runs the operation sandboxed. A host that persists sandbox settings must save the optional policy spelling when present; otherwise it must escape every literal `$` in the concrete path as `$$` before saving that path."
    access: PermissionSandboxPathGrantAccess
    path: str
    denied_path: str | None = None
    persisted_path: str | None = None
    removed_readonly_paths: list[str] | None = None
    rerun_may_repeat_side_effects: bool | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SensitivityLabel(_Record["SensitivityLabel"]):
    "A Microsoft Purview sensitivity label, as applied to a model request or reported by a tool result or extension attachment."
    id: str
    name: str
    color: str | None = None
    is_encrypted: bool | None = None
    tooltip: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SensitivityLabelFailure(_Record["SensitivityLabelFailure"]):
    "Why the provider could not determine a sensitivity label."
    category: str
    retryable: bool
    status: int | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class ServiceTierOptions(_Record["ServiceTierOptions"]):
    "Service tier preference for the session's model requests. The preference persists across model switches and resume. `flex` applies only to requests whose resolved model advertises it in `supportedServiceTiers`; other requests use the standard tier and the session emits a `service_tier_unsupported` warning when the effective tier changes. Auxiliary requests such as compaction and title generation always use the standard tier."
    tier: ServiceTier
    timeout_seconds: int | None = None
    fallback_tier: ServiceTier | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionAutoModeResolvedData(_Record["SessionAutoModeResolvedData"]):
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


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionAutoTierRecommendationData(_Record["SessionAutoTierRecommendationData"]):
    "Live-only Auto preference recommendation from Copilot API after a successful Auto model call."
    recommended_auto_tier: RecommendedAutoTier


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionCanvasClosedData(_Record["SessionCanvasClosedData"]):
    "Payload of `session.canvas.closed` with the closed canvas instance ID, provider ID, and canvas ID."
    canvas_id: str
    extension_id: str
    instance_id: str


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionCanvasOpenedData(_Record["SessionCanvasOpenedData"]):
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


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionCanvasRecordedData(_Record["SessionCanvasRecordedData"]):
    "Durable record that a canvas instance is open, used to restore open canvases on cold session resume. Intentionally omits the transient url and availability."
    canvas_id: str
    extension_id: str
    instance_id: str
    input: Any = None
    title: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionCanvasRegistryChangedData(_Record["SessionCanvasRegistryChangedData"]):
    "Payload of `session.canvas.registry_changed` listing the canvas declarations currently available."
    canvases: list[CanvasRegistryChangedCanvas]


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionCanvasRemovedData(_Record["SessionCanvasRemovedData"]):
    "Durable record that a canvas instance was closed, superseding a prior instance_recorded during resume replay."
    canvas_id: str
    extension_id: str
    instance_id: str


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionCanvasUnavailableData(_Record["SessionCanvasUnavailableData"]):
    "Transient signal that an open canvas instance's provider has dropped (for example the extension is reloading mid-session). The host should keep the panel mounted and surface a reconnecting affordance rather than tearing it down; a subsequent `session.canvas.opened` for the same instanceId clears the affordance once the provider reconnects with a fresh url. Ephemeral and never persisted, so it is never replayed on cold resume."
    canvas_id: str
    extension_id: str
    instance_id: str


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionCompletionReceiptData(_Record["SessionCompletionReceiptData"]):
    "Behavior-neutral record of structured runtime facts present when an agent completion decision is accepted."
    attempt: int
    event_range: CompletionReceiptEventRange
    failed_tool_count: int
    schema_version: int
    source_event_id: str
    stop_reason: CompletionReceiptStopReason
    successful_tool_count: int
    final_tool: CompletionReceiptFinalTool | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionEscalatedData(_Record["SessionEscalatedData"]):
    "Durable record emitted when the user escalates a turn to a stronger model or Fusion plan (Escalate & Fix). Replayed on resume to preserve multi-turn stickiness until `session.escalation_reset` or a model switch."
    from_model: str
    target: EscalationTarget
    hydra_scores: dict[str, float] | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionEscalationResetData(_Record["SessionEscalationResetData"]):
    "Durable record emitted when sticky user-triggered model escalation is cleared (for example by an explicit reset or a manual model/tier switch)."
    reason: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionFeedbackNudgeData(_Record["SessionFeedbackNudgeData"]):
    "Live-only suggestion that the host invite the user to share the session as feedback, emitted at most once per session when online-eval signals show the user is clearly frustrated. The runtime also caps it per user across sessions and hosts (once every 30 days, 7 for staff), so hosts can show it as received."
    abort_count: int
    failed_task_count: int
    frustrated_message_count: int
    model_switch_count: int


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionFusionCompletedData(_Record["SessionFusionCompletedData"]):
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


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionFusionFeedbackCompletedData(_Record["SessionFusionFeedbackCompletedData"]):
    "Live-only accepted rating with the original request's authoritative context."
    reason: FusionFeedbackReason
    request_id: str
    response: FusionFeedbackResponse
    auto_tier: str | None = None
    model_change_event_id: str | None = None
    new_model: str | None = None
    previous_auto_tier: str | None = None
    resolved_model: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionFusionFeedbackDetailSubmittedData(_Record["SessionFusionFeedbackDetailSubmittedData"]):
    "Live-only written detail for an accepted negative rating; never persisted or replayed."
    detail: str
    reason: FusionFeedbackReason
    request_id: str
    auto_tier: str | None = None
    model_change_event_id: str | None = None
    new_model: str | None = None
    previous_auto_tier: str | None = None
    resolved_model: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionFusionFeedbackRequestedData(_Record["SessionFusionFeedbackRequestedData"]):
    "Live-only invitation to rate Fusion, not evidence that a client displayed it."
    reason: FusionFeedbackReason
    request_id: str
    auto_tier: str | None = None
    model_change_event_id: str | None = None
    new_model: str | None = None
    previous_auto_tier: str | None = None
    resolved_model: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionFusionResolvedData(_Record["SessionFusionResolvedData"]):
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


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionFusionRouteFailedData(_Record["SessionFusionRouteFailedData"]):
    "Experimental durable HydraFusion routing failure and the deterministic concrete fallback selected for the turn."
    attempt_id: str
    fallback_model: str
    policy: str
    reason: str
    synthetic_model: str
    error_message: str | None = None
    fusion_id: str | None = None
    routing_latency_ms: float | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionFusionRouteStartedData(_Record["SessionFusionRouteStartedData"]):
    "Experimental transient signal that HydraFusion routing has started for an eligible turn."
    attempt_id: str
    turn_kind: FusionTurnKind
    policy: str | None = None
    synthetic_model: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionManagedPluginProgressData(_Record["SessionManagedPluginProgressData"]):
    "Experimental transient presentation-neutral progress for organization-required plugin preparation. Clients should localize the phase copy and display plugin specs without translating them."
    phase: ManagedPluginProgressPhase
    plugin_specs: list[str]


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionManagedSettingsEnforcedData(_Record["SessionManagedSettingsEnforcedData"]):
    "Runtime enforcement of enterprise managed settings: fires when the session blocks or caps a runtime action because enterprise policy governs it, so SDK clients can explain *why* an action was governed. Unlike `session.managed_settings_resolved` (which reports *what* is managed), this reports a concrete governed action — e.g. a user or host tried to turn on bypass permissions or Assisted Permissions while the corresponding policy disables it. Emitted live (not persisted to the session event log) on user/host-initiated attempts only, never for silent policy application. Marked experimental while the managed-settings surface stabilizes."
    action: ManagedSettingsEnforcedAction
    fail_closed: bool
    message: str
    setting: str
    escalation: ManagedSettingsEnforcedEscalation | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionManagedSettingsResolvedData(_Record["SessionManagedSettingsResolvedData"]):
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


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionPermissionsChangedData(_Record["SessionPermissionsChangedData"]):
    "Permission-mode transition details."
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval_model: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    mode: PermissionMode | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    previous_mode: PermissionMode | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionSensitivityLabelObservationData(_Record["SessionSensitivityLabelObservationData"]):
    "A provider-reported sensitivity label observation for one model request. Each observation describes only its own request; it neither sets nor clears a session-level label."
    outcome: SensitivityLabelOutcome
    provider: ModelProviderRef
    turn_id: str
    failure: SensitivityLabelFailure | None = None
    interaction_id: str | None = None
    label: SensitivityLabel | None = None
    request_id: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class SessionServiceTierChangedData(_Record["SessionServiceTierChangedData"]):
    "The session service-tier preference changed. This durable event restores the preference on resume."
    service_tier: ServiceTierOptions


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class TaskBlocker(_Record["TaskBlocker"]):
    "Structured reason that the task cannot continue without intervention"
    kind: TaskBlockerKind
    permission_recovery: PermissionRecoveryData
    reason: TaskBlockerReason
    resumable: bool


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class ToolExecutionCompleteFileEdit(_Record["ToolExecutionCompleteFileEdit"]):
    "A file mutation that was actually committed by a built-in file editing tool."
    kind: ToolExecutionCompleteFileEditKind
    path: str


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class ToolExecutionCompleteSandboxEnforcement(_Record["ToolExecutionCompleteSandboxEnforcement"]):
    "Experimental. What this tool call reported to the session's sandbox decision stream, counted when each decision was handed to the emitter. A missing count means zero. Carries no command, path, resource or identifier."
    decision_count: int
    denied_count: int | None = None
    engaged_count: int | None = None
    failed_count: int | None = None
    inactive_count: int | None = None
    outcome_observed: bool | None = None
    permissive_count: int | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class ToolExecutionCompleteShellExecution(_Record["ToolExecutionCompleteShellExecution"]):
    "Experimental shell completion facts retained independently of the full tool result."
    exit_code: int


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class ToolExecutionUsage(_Record["ToolExecutionUsage"]):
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


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class UiEphemeralQueryData(_Record["UiEphemeralQueryData"]):
    "Ordered output and terminal state for a transient query that does not modify conversation history."
    phase: UIEphemeralQueryPhase
    request_id: str
    answer: str | None = None
    chunk: str | None = None
    error: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class WorkflowRunSettledData(_Record["WorkflowRunSettledData"]):
    "Ephemeral signal that a workflow run reached a terminal status."
    consumed_nano_aiu: int
    consumed_subagents: int
    elapsed_ms: int
    run_id: str
    status: WorkflowRunSettledStatus
    failure_type: str | None = None


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class WorkflowRunStartedData(_Record["WorkflowRunStartedData"]):
    "Ephemeral signal that a workflow run attempt began executing."
    attempt: int
    run_id: str
    workflow_name: str


# Experimental: this type is part of an experimental API and may change or be removed.
@_record
class WorkflowRunUpdatedData(_Record["WorkflowRunUpdatedData"]):
    "Ephemeral invalidation signal for a changed workflow run."
    revision: int
    run_id: str


@_record
class AbortData(_Record["AbortData"]):
    "Turn abort information including the reason for termination"
    reason: AbortReason
    originating_message_id: str | None = None


@_record
class AgentInterruptedData(_Record["AgentInterruptedData"]):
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


@_record
class AssistantIdleData(_Record["AssistantIdleData"]):
    "Payload emitted whenever the main agent's processing loop goes idle, including while related background work (running agents or in-flight attached shell commands) is still pending and the session-level idle event is therefore deferred"
    aborted: bool | None = None


@_record
class AssistantIntentData(_Record["AssistantIntentData"]):
    "Agent intent description for current activity or plan"
    intent: str


@_record
class AssistantMessageData(_Record["AssistantMessageData"]):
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


@_record
class AssistantMessageDeltaData(_Record["AssistantMessageDeltaData"]):
    "Streaming assistant message delta for incremental response updates"
    delta_content: str
    message_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None


@_record
class AssistantMessageStartData(_Record["AssistantMessageStartData"]):
    "Streaming assistant message start metadata"
    message_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None
    phase: str | None = None


@_record
class AssistantMessageToolRequest(_Record["AssistantMessageToolRequest"]):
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


@_record
class AssistantMessageToolRequestCaller(_Record["AssistantMessageToolRequestCaller"]):
    "Hosted program that requested this client tool call"
    caller_id: str
    type: AssistantMessageToolRequestCallerType


@_record
class AssistantReasoningData(_Record["AssistantReasoningData"]):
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


@_record
class AssistantReasoningDeltaData(_Record["AssistantReasoningDeltaData"]):
    "Streaming reasoning delta for incremental extended thinking updates"
    delta_content: str
    reasoning_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None


@_record
class AssistantServerToolProgressData(_Record["AssistantServerToolProgressData"]):
    "Live progress signal for a provider-hosted server tool (e.g. hosted web search) while it runs, before the finalized serverTools envelope lands on the terminal assistant.message"
    kind: str
    output_index: int
    status: str


@_record
class AssistantServiceTierWaitData(_Record["AssistantServiceTierWaitData"]):
    "An ephemeral wait before retrying a model request after a service-tier capacity refusal. This event is experimental and is not persisted."
    attempt: int
    remaining_budget_seconds: float
    retry_after_seconds: float
    service_tier: str
    turn_id: str
    discarded_message_ids: list[str] | None = None
    discarded_reasoning_ids: list[str] | None = None
    model: str | None = None


@_record
class AssistantStreamingDeltaData(_Record["AssistantStreamingDeltaData"]):
    "Streaming response progress with cumulative byte count"
    total_response_size_bytes: int


@_record
class AssistantToolCallDeltaData(_Record["AssistantToolCallDeltaData"]):
    "Streaming tool-call input delta for incremental tool-call updates"
    input_delta: str
    tool_call_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None
    tool_name: str | None = None
    tool_type: AssistantMessageToolRequestType | None = None


@_record
class AssistantTurnEndData(_Record["AssistantTurnEndData"]):
    "Turn completion metadata including the turn identifier"
    turn_id: str
    model: str | None = None
    parent_tool_call_id: str | None = None


@_record
class AssistantTurnRetryData(_Record["AssistantTurnRetryData"]):
    "Metadata for an additional model inference attempt within an existing assistant turn"
    turn_id: str
    model: str | None = None
    reason: str | None = None


@_record
class AssistantTurnStartData(_Record["AssistantTurnStartData"]):
    "Turn initialization metadata including identifier and interaction tracking"
    turn_id: str
    agent_mode: SessionMode | None = None
    interaction_id: str | None = None
    model: str | None = None
    parent_tool_call_id: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _tool_turn_budget: ToolTurnBudget | None = field(default=None, kw_only=True)


@_record
class AssistantUsageCopilotUsage(_Record["AssistantUsageCopilotUsage"]):
    "Per-request cost and usage data from the CAPI copilot_usage response field"
    total_nano_aiu: float
    model: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _token_details: list[AssistantUsageCopilotUsageTokenDetail] | None = None


@_record
class AssistantUsageCopilotUsageTokenDetail(_Record["AssistantUsageCopilotUsageTokenDetail"]):
    "Token usage detail for a single billing category"
    batch_size: int
    cost_per_batch: int
    token_count: int
    token_type: str
    model: str | None = None


@_record
class AssistantUsageData(_Record["AssistantUsageData"]):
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
    quota: Quota | None = field(default=None, kw_only=True)
    # Deprecated: use quota.meters for allowances or quota.details.snapshots for GitHub Copilot budgets. This map contains only this response's Copilot snapshots.
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _quota_snapshots: dict[str, _AssistantUsageQuotaSnapshot] | None = None
    reasoning_effort: str | None = None
    reasoning_summary: ReasoningSummary | None = None
    reasoning_tokens: int | None = None
    recovered_by: str | None = field(default=None, kw_only=True)
    recovery_path: str | None = field(default=None, kw_only=True)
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


@_record
class _AssistantUsageQuotaSnapshot(_Record["_AssistantUsageQuotaSnapshot"]):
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


@_record
class AttachmentBlob(_Record["AttachmentBlob"]):
    "Blob attachment with inline base64-encoded data"
    mime_type: str
    type: ClassVar[str] = "blob"
    asset_id: str | None = None
    byte_length: int | None = None
    data: str | None = None
    display_name: str | None = None
    omitted_reason: OmittedBinaryOmittedReason | None = None


@_record
class AttachmentDirectory(_Record["AttachmentDirectory"]):
    "Directory attachment"
    display_name: str
    path: str
    type: ClassVar[str] = "directory"
    tagged_files_entry: str | None = None


@_record
class AttachmentExtensionContext(_Record["AttachmentExtensionContext"]):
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


@_record
class AttachmentFile(_Record["AttachmentFile"]):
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


@_record
class AttachmentFileLineRange(_Record["AttachmentFileLineRange"]):
    "Optional line range to scope the attachment to a specific section of the file"
    end: int
    start: int


@_record
class AttachmentGitHubActionsJob(_Record["AttachmentGitHubActionsJob"]):
    "Pointer to a GitHub Actions job."
    job_id: int
    job_name: str
    repo: GitHubRepoRef
    type: ClassVar[str] = "github_actions_job"
    url: str
    workflow_name: str
    conclusion: str | None = None


@_record
class AttachmentGitHubCommit(_Record["AttachmentGitHubCommit"]):
    "Pointer to a GitHub commit."
    message: str
    oid: str
    repo: GitHubRepoRef
    type: ClassVar[str] = "github_commit"
    url: str


@_record
class AttachmentGitHubFile(_Record["AttachmentGitHubFile"]):
    "Pointer to a file in a GitHub repository at a specific ref."
    path: str
    ref: str
    repo: GitHubRepoRef
    type: ClassVar[str] = "github_file"
    url: str


@_record
class AttachmentGitHubFileDiff(_Record["AttachmentGitHubFileDiff"]):
    "Pointer to a single-file diff. At least one of `head` and `base` must be present."
    type: ClassVar[str] = "github_file_diff"
    url: str
    base: AttachmentGitHubFileDiffSide | None = None
    head: AttachmentGitHubFileDiffSide | None = None


@_record
class AttachmentGitHubFileDiffSide(_Record["AttachmentGitHubFileDiffSide"]):
    "One side of a file diff (head or base)"
    path: str
    ref: str
    repo: GitHubRepoRef


@_record
class AttachmentGitHubReference(_Record["AttachmentGitHubReference"]):
    "GitHub issue, pull request, or discussion reference"
    number: int
    reference_type: AttachmentGitHubReferenceType
    state: str
    title: str
    type: ClassVar[str] = "github_reference"
    url: str


@_record
class AttachmentGitHubRelease(_Record["AttachmentGitHubRelease"]):
    "Pointer to a GitHub release."
    name: str
    repo: GitHubRepoRef
    tag_name: str
    type: ClassVar[str] = "github_release"
    url: str


@_record
class AttachmentGitHubRepository(_Record["AttachmentGitHubRepository"]):
    "Pointer to a GitHub repository."
    repo: GitHubRepoRef
    type: ClassVar[str] = "github_repository"
    url: str
    description: str | None = None
    ref: str | None = None


@_record
class AttachmentGitHubSnippet(_Record["AttachmentGitHubSnippet"]):
    "Pointer to a line range inside a file in a GitHub repository."
    line_range: AttachmentFileLineRange
    path: str
    ref: str
    repo: GitHubRepoRef
    type: ClassVar[str] = "github_snippet"
    url: str


@_record
class AttachmentGitHubTreeComparison(_Record["AttachmentGitHubTreeComparison"]):
    "Pointer to a comparison between two git revisions."
    base: AttachmentGitHubTreeComparisonSide
    head: AttachmentGitHubTreeComparisonSide
    type: ClassVar[str] = "github_tree_comparison"
    url: str


@_record
class AttachmentGitHubTreeComparisonSide(_Record["AttachmentGitHubTreeComparisonSide"]):
    "One side of a tree comparison (head or base)"
    repo: GitHubRepoRef
    revision: str


@_record
class AttachmentGitHubUrl(_Record["AttachmentGitHubUrl"]):
    "Generic GitHub URL reference."
    type: ClassVar[str] = "github_url"
    url: str


@_record
class AttachmentSelection(_Record["AttachmentSelection"]):
    "Code selection attachment from an editor"
    display_name: str
    file_path: str
    selection: AttachmentSelectionDetails
    text: str
    type: ClassVar[str] = "selection"


@_record
class AttachmentSelectionDetails(_Record["AttachmentSelectionDetails"]):
    "Position range of the selection within the file"
    end: AttachmentSelectionDetailsEnd
    start: AttachmentSelectionDetailsStart


@_record
class AttachmentSelectionDetailsEnd(_Record["AttachmentSelectionDetailsEnd"]):
    "End position of the selection"
    character: int
    line: int


@_record
class AttachmentSelectionDetailsStart(_Record["AttachmentSelectionDetailsStart"]):
    "Start position of the selection"
    character: int
    line: int


@_record
class AutoModeRecoveryConsentCompletedData(_Record["AutoModeRecoveryConsentCompletedData"]):
    "Recovery consent offer closed; clients must dismiss its UI. Completion does not imply consent or recovery success. Events belong to the originating live session; resume can invalidate an offer without this event."
    reason: str
    request_id: str
    response: AutoModeSwitchResponse | None = None


@_record
class AutoModeRecoveryConsentRequestedData(_Record["AutoModeRecoveryConsentRequestedData"]):
    "Recovery consent for a still-active request. Respond using session.ui.handlePendingAutoModeSwitch. The offer has no timer. Entering Autopilot before recovery admission withdraws it. Dismiss it on auto_mode_recovery_consent.completed or on session resume, rebuild, or disconnect; resume can invalidate it without a completed event."
    allow_always: bool
    error_code: str
    original_model: str
    request_id: str
    interaction_id: str | None = None
    originating_message_id: str | None = None
    retry_after_seconds: float | None = None


@_record
class AutoModeRecoveryOutcomeData(_Record["AutoModeRecoveryOutcomeData"]):
    "Authoritative final outcome of an active-request Auto recovery episode, not a retry-start notification or manual response regeneration. Normal response/error and session completion signals still settle the logical request."
    auto_mode_recovery_admitted: bool
    error_code: str
    original_model: str
    request_id: str
    status: str


@_record
class AutoModeSwitchCompletedData(_Record["AutoModeSwitchCompletedData"]):
    "Auto mode switch completion notification"
    request_id: str
    response: AutoModeSwitchResponse


@_record
class AutoModeSwitchRequestedData(_Record["AutoModeSwitchRequestedData"]):
    "Auto mode switch request notification requiring user approval"
    request_id: str
    error_code: str | None = None
    retry_after_seconds: int | None = None


@_record
class CapabilitiesChangedData(_Record["CapabilitiesChangedData"]):
    "Session capability change notification"
    ui: CapabilitiesChangedUI | None = None


@_record
class CapabilitiesChangedUI(_Record["CapabilitiesChangedUI"]):
    "UI capability changes"
    auto_mode_recovery: bool | None = None
    canvases: bool | None = None
    elicitation: bool | None = None
    mcp_apps: bool | None = None


@_record
class CommandCompletedData(_Record["CommandCompletedData"]):
    "Queued command completion notification signaling UI dismissal"
    request_id: str


@_record
class CommandExecuteData(_Record["CommandExecuteData"]):
    "Registered command dispatch request routed to the owning client"
    args: str
    command: str
    command_name: str
    request_id: str


@_record
class CommandQueuedData(_Record["CommandQueuedData"]):
    "Queued slash command dispatch request for client execution"
    command: str
    request_id: str
    scheduled: bool | None = None


@_record
class CommandsChangedCommand(_Record["CommandsChangedCommand"]):
    "A single slash command available in the session, as listed by the `commands.changed` event."
    name: str
    description: str | None = None


@_record
class CommandsChangedData(_Record["CommandsChangedData"]):
    "Session command list change notification, for SDK command registration or built-in command availability; `session.commands.list` returns the full list"
    commands: list[CommandsChangedCommand]


@_record
class _CompactionCompleteAttemptMetrics(_Record["_CompactionCompleteAttemptMetrics"]):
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


@_record
class CompactionCompleteCompactionTokensUsed(_Record["CompactionCompleteCompactionTokensUsed"]):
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


@_record
class _CompactionCompleteCompactionTokensUsedCopilotUsage(_Record["_CompactionCompleteCompactionTokensUsedCopilotUsage"]):
    "Per-request cost and usage data from the CAPI copilot_usage response field"
    total_nano_aiu: float
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _model: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _token_details: list[CompactionCompleteCompactionTokensUsedCopilotUsageTokenDetail] | None = None


@_record
class CompactionCompleteCompactionTokensUsedCopilotUsageTokenDetail(_Record["CompactionCompleteCompactionTokensUsedCopilotUsageTokenDetail"]):
    "Token usage detail for a single billing category"
    batch_size: int
    cost_per_batch: int
    token_count: int
    token_type: str
    model: str | None = None


@_record
class _CompactionCompleteFailureDiagnostics(_Record["_CompactionCompleteFailureDiagnostics"]):
    "Evidence about the summarizer's latest model call when a compaction failed. Every value is a string so that new values stay readable by older runtimes."
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _finish_reason: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _last_attempt_failure_reason: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _provider_error_code: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _transport_error_kind: str | None = None


@_record
class _CompactionCompleteSummarizerProgress(_Record["_CompactionCompleteSummarizerProgress"]):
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


@_record
class CompletionReceiptEventRange(_Record["CompletionReceiptEventRange"]):
    "Inclusive durable event range summarized by a completion receipt."
    end_event_id: str
    start_event_id: str


@_record
class CompletionReceiptFinalTool(_Record["CompletionReceiptFinalTool"]):
    "Final structured tool completion in the covered event range."
    status: CompletionReceiptToolStatus
    tool_call_id: str
    exit_code: int | None = None
    tool_name: str | None = None


@_record
class CopilotQuotaSnapshot(_Record["CopilotQuotaSnapshot"]):
    "GitHub Copilot budget, usage, and reset information for one quota."
    entitlement_requests: float
    is_unlimited_entitlement: bool
    overage: float
    overage_allowed_with_exhausted_quota: bool
    remaining_percentage: float
    usage_allowed_with_exhausted_quota: bool
    used_requests: float
    has_quota: bool | None = None
    overage_entitlement: float | None = None
    reset_date_epoch_ms: float | None = None
    reset_date_estimated: bool | None = None
    token_based_billing: bool | None = None


@_record
class CustomAgentsUpdatedAgent(_Record["CustomAgentsUpdatedAgent"]):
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


@_record
class ElicitationCompletedData(_Record["ElicitationCompletedData"]):
    "Elicitation request completion with the user's response"
    request_id: str
    action: ElicitationCompletedAction | None = None
    content: dict[str, Any] | None = None
    _meta: dict[str, Any] | None = None


@_record
class ElicitationRequestedData(_Record["ElicitationRequestedData"]):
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


@_record
class ElicitationRequestedSchema(_Record["ElicitationRequestedSchema"]):
    "JSON Schema describing the form fields to present to the user (form mode only)"
    properties: dict[str, Any]
    type: str
    required: list[str] | None = None


@_record
class EmbeddedBlobResourceContents(_Record["EmbeddedBlobResourceContents"]):
    "Embedded binary resource contents identified by a URI, with an optional MIME type and a base64-encoded blob."
    blob: str
    uri: str
    mime_type: str | None = None


@_record
class EmbeddedTextResourceContents(_Record["EmbeddedTextResourceContents"]):
    "Embedded text resource contents identified by a URI, with an optional MIME type and a text payload."
    text: str
    uri: str
    mime_type: str | None = None


@_record
class ExitPlanModeCompletedData(_Record["ExitPlanModeCompletedData"]):
    "Plan mode exit completion with the user's approval decision and optional feedback"
    request_id: str
    approved: bool | None = None
    auto_approve_edits: bool | None = None
    feedback: str | None = None
    selected_action: ExitPlanModeAction | None = None


@_record
class ExitPlanModeRequestedData(_Record["ExitPlanModeRequestedData"]):
    "Plan approval request with plan content and available user actions"
    actions: list[ExitPlanModeAction]
    plan_content: str
    recommended_action: ExitPlanModeAction
    request_id: str
    summary: str
    model: str | None = None


@_record
class ExtensionsLoadedExtension(_Record["ExtensionsLoadedExtension"]):
    "A single extension discovered by `session.extensions_loaded`, including qualified ID, source, and current status."
    id: str
    name: str
    source: ExtensionsLoadedExtensionSource
    status: ExtensionsLoadedExtensionStatus


@_record
class ExternalToolCompletedData(_Record["ExternalToolCompletedData"]):
    "External tool completion notification signaling UI dismissal"
    request_id: str


@_record
class ExternalToolRequestedData(_Record["ExternalToolRequestedData"]):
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


@_record
class GitHubMcpToolConfig(_Record["GitHubMcpToolConfig"]):
    "Per-session configuration for the built-in GitHub MCP server"
    additional_tools: list[str] | None = None
    additional_toolsets: list[str] | None = None
    enable_all_tools: bool | None = None
    enable_insiders_mode: bool | None = None


@_record
class GitHubRepoRef(_Record["GitHubRepoRef"]):
    "Pointer to a GitHub repository."
    name: str
    owner: str
    id: int | None = None


@_record
class HandoffRepository(_Record["HandoffRepository"]):
    "Repository context for the handed-off session"
    name: str
    owner: str
    branch: str | None = None


@_record
class HeaderEntry(_Record["HeaderEntry"]):
    "Single HTTP header entry as a name/value pair."
    name: str
    value: str


@_record
class HookEndData(_Record["HookEndData"]):
    "Hook invocation completion details including output, success status, and error information"
    hook_invocation_id: str
    hook_type: str
    success: bool
    error: HookEndError | None = None
    output: Any = None
    parent_tool_call_id: str | None = None


@_record
class HookEndError(_Record["HookEndError"]):
    "Error details when the hook failed"
    message: str
    source: str | None = None
    stack: str | None = None


@_record
class HookProgressData(_Record["HookProgressData"]):
    "Ephemeral progress update from a running hook process"
    message: str
    temporary: bool | None = None


@_record
class HookStartData(_Record["HookStartData"]):
    "Hook invocation start details including type and input data"
    hook_invocation_id: str
    hook_type: str
    input: Any = None
    parent_tool_call_id: str | None = None


@_record
class HostInstructionData(_Record["HostInstructionData"]):
    "A stored instruction supplied by the owning host. It is not a user message or fixed session policy."
    content: str
    message_id: str
    role: HostInstructionRole


@_record
class HumanResponseRecordedData(_Record["HumanResponseRecordedData"]):
    "Durable request-correlated evidence for a typed response to a runtime-owned question or plan review."
    actor: HumanResponseActor
    request_id: str
    response: HumanResponseRecordedResponse
    tool_call_id: str | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    predicted: bool | None = None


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
        _put_optional(result, "action", self.action, lambda x: to_enum(HumanResponseAskUserAction, x))
        _put_optional(result, "actions", self.actions, lambda x: from_list(lambda x: to_enum(ExitPlanModeAction, x), x))
        _put_optional(result, "allowFreeform", self.allow_freeform, from_bool)
        _put_optional(result, "answer", self.answer, from_str)
        _put_optional(result, "approved", self.approved, from_bool)
        _put_optional(result, "autoApproveEdits", self.auto_approve_edits, from_bool)
        _put_optional(result, "choices", self.choices, lambda x: from_list(from_str, x))
        _put_optional(result, "content", self.content, lambda x: from_dict(lambda x: x, x))
        _put_optional(result, "dismissed", self.dismissed, from_bool)
        _put_optional(result, "feedback", self.feedback, from_str)
        _put_optional(result, "message", self.message, from_str)
        _put_optional(result, "planContent", self.plan_content, from_str)
        _put_optional(result, "question", self.question, from_str)
        _put_optional(result, "recommendedAction", self.recommended_action, lambda x: to_enum(ExitPlanModeAction, x))
        _put_optional(result, "requestedSchema", self.requested_schema, lambda x: to_class(ElicitationRequestedSchema, x))
        _put_optional(result, "selectedAction", self.selected_action, lambda x: to_enum(ExitPlanModeAction, x))
        _put_optional(result, "summary", self.summary, from_str)
        _put_optional(result, "wasFreeform", self.was_freeform, from_bool)
        return result


@_record
class IdeAddFileReferenceData(_Record["IdeAddFileReferenceData"]):
    "An IDE request to attach a file or selection to the composer."
    reference: IdeFileReference


@_record
class IdeConnectedInfo(_Record["IdeConnectedInfo"]):
    "An IDE connection on the runtime host."
    ide_name: str
    lock_file_path: str
    pid: int
    server_name: str
    workspace_folder: str


@_record
class IdeConnectionChangedData(_Record["IdeConnectionChangedData"]):
    "Live IDE state. This state never restores a connection from session history."
    connected_ide: IdeConnectedInfo | None = None
    retained_ide: IdeConnectedInfo | None = None
    selection: IdeSelection | None = None


@_record
class IdeElicitationCompleteData(_Record["IdeElicitationCompleteData"]):
    "An IDE elicitation completion notification."
    elicitation_id: str


@_record
class IdeFileReference(_Record["IdeFileReference"]):
    "A validated IDE request to attach a file or selected text."
    file_path: str
    file_url: str
    selected_text: str | None
    selection: IdeRange | None


@_record
class IdePosition(_Record["IdePosition"]):
    "A zero-based location in an IDE document."
    character: float
    line: float


@_record
class IdeRange(_Record["IdeRange"]):
    "The endpoints of an IDE file reference."
    end: IdePosition
    start: IdePosition


@_record
class IdeSelection(_Record["IdeSelection"]):
    "A validated live IDE selection."
    file_path: str
    file_url: str
    selection: IdeSelectionRange
    text: str
    current: bool | None = None


@_record
class IdeSelectionChangedData(_Record["IdeSelectionChangedData"]):
    "A validated selection from the live IDE, or an explicit clear."
    selection: IdeSelection | None


@_record
class IdeSelectionRange(_Record["IdeSelectionRange"]):
    "The active selection range in an IDE document."
    end: IdePosition
    is_empty: bool
    start: IdePosition


@_record
class InstructionUpdateData(_Record["InstructionUpdateData"]):
    "An authoritative developer-instruction update. Event order defines instruction order. Persistent updates are durable and restore across replay, resume, rewind, fork, and compaction; turn-scoped updates must be emitted with ephemeral=true and are never restored."
    authority: InstructionUpdateAuthority
    boundary: InstructionUpdateBoundary
    content: str
    fallback: InstructionUpdateFallback
    lifetime: InstructionUpdateLifetime
    name: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _post_initial: bool | None = None


@_record
class M365QuotaSnapshot(_Record["M365QuotaSnapshot"]):
    "Microsoft 365 Copilot enterprise quota and monthly AI credit usage. Omitted or null quantities are unknown."
    access_state: str | None = None
    available_quantity: int | None = None
    capacity_state: str | None = None
    consumed_quantity: float | None = None
    entitled_quantity: int | None = None
    has_quota: bool | None = None
    reason: str | None = None
    service: str | None = None
    source: str | None = None
    usage_cycle_start: str | None = None
    usage_queried_at: str | None = None
    usage_reset_on: str | None = None
    usage_scope: str | None = None
    usage_state: str | None = None
    usage_unit: str | None = None


@_record
class ManagedPermissionsContext(_Record["ManagedPermissionsContext"]):
    "Reusable managed permission evaluation context. Treat permissions as runtime-owned policy data and retain it verbatim; it includes source-aware composition metadata. This is a snapshot, not a capability or approval token; only use contexts obtained from trusted policy sources."
    fail_closed: bool
    permissions: Any = None


@_record
class McpAppToolCallCompleteData(_Record["McpAppToolCallCompleteData"]):
    "MCP App view called a tool on a connected MCP server (SEP-1865)"
    duration_ms: float
    server_name: str
    success: bool
    tool_name: str
    arguments: dict[str, Any] | None = None
    error: McpAppToolCallCompleteError | None = None
    result: dict[str, Any] | None = None
    tool_meta: McpAppToolCallCompleteToolMeta | None = None


@_record
class McpAppToolCallCompleteError(_Record["McpAppToolCallCompleteError"]):
    "Set when the underlying tools/call threw an error before returning a CallToolResult"
    message: str


@_record
class McpAppToolCallCompleteToolMeta(_Record["McpAppToolCallCompleteToolMeta"]):
    "The tool's `_meta.ui` block at the time of the call, so consumers can decide whether to forward the result to the model without re-listing tools."
    ui: McpAppToolCallCompleteToolMetaUI | None = None


@_record
class McpAppToolCallCompleteToolMetaUI(_Record["McpAppToolCallCompleteToolMetaUI"]):
    "MCP App tool `_meta.ui` resource URI and SEP-1865 visibility captured with an `mcp_app.tool_call_complete` result."
    resource_uri: str | None = None
    visibility: list[str] | None = None


@_record
class McpHeadersRefreshCompletedData(_Record["McpHeadersRefreshCompletedData"]):
    "MCP headers refresh request completion notification"
    outcome: McpHeadersRefreshCompletedOutcome
    request_id: str


@_record
class McpHeadersRefreshRequiredData(_Record["McpHeadersRefreshRequiredData"]):
    "Dynamic headers refresh request for a remote MCP server"
    reason: McpHeadersRefreshRequiredReason
    request_id: str
    server_name: str
    server_url: str


@_record
class McpOauthCompletedData(_Record["McpOauthCompletedData"]):
    "MCP OAuth request completion notification"
    outcome: McpOauthCompletionOutcome
    request_id: str


@_record
class McpOauthHttpResponse(_Record["McpOauthHttpResponse"]):
    "Raw HTTP response details from the OAuth auth challenge, as observed by the runtime."
    headers: list[HeaderEntry]
    status_code: int
    body: str | None = None


@_record
class McpOauthRecoveryCompletedData(_Record["McpOauthRecoveryCompletedData"]):
    "Terminal outcome of a runtime-owned MCP OAuth recovery accepted through a runtimeRefresh handoff"
    outcome: McpOauthRecoveryCompletedOutcome
    request_id: str
    server_name: str


@_record
class McpOauthRequiredData(_Record["McpOauthRequiredData"]):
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


@_record
class McpOauthRequiredStaticClientConfig(_Record["McpOauthRequiredStaticClientConfig"]):
    "Static OAuth client configuration, if the server specifies one"
    client_id: str
    client_secret: str | None = None
    grant_type: str | None = None
    public_client: bool | None = None
    scope: str | None = None


@_record
class McpOauthWWWAuthenticateParams(_Record["McpOauthWWWAuthenticateParams"]):
    "OAuth WWW-Authenticate parameters parsed from an MCP auth challenge"
    error: str | None = None
    resource_metadata_url: str | None = None
    scope: str | None = None


@_record
class McpPromptsListChangedData(_Record["McpPromptsListChangedData"]):
    "Payload identifying the MCP server associated with a list change."
    server_name: str


@_record
class McpResourcesListChangedData(_Record["McpResourcesListChangedData"]):
    "Payload identifying the MCP server associated with a list change."
    server_name: str


@_record
class McpServerMetadata(_Record["McpServerMetadata"]):
    "Server-advertised metadata learned through modern discovery or legacy initialization."
    instructions: str | None


@_record
class McpServersLoadedServer(_Record["McpServersLoadedServer"]):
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


@_record
class McpSkillOrigin(_Record["McpSkillOrigin"]):
    "Public MCP skill provenance. The server name and resource URI address session.mcp.resources.read without invoking the skill; they do not grant permission or identify a durable server registration."
    server_name: str
    uri: str


@_record
class McpToolsListChangedData(_Record["McpToolsListChangedData"]):
    "Payload identifying the MCP server associated with a list change."
    server_name: str


@_record
class ModelCallFailureData(_Record["ModelCallFailureData"]):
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
    quota: Quota | None = field(default=None, kw_only=True)
    # Deprecated: use quota.meters for allowances or quota.details.snapshots for GitHub Copilot budgets. This map contains only this response's Copilot snapshots.
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _quota_snapshots: dict[str, _AssistantUsageQuotaSnapshot] | None = None
    reasoning_effort: str | None = None
    recovered_by: str | None = field(default=None, kw_only=True)
    recovery_path: str | None = field(default=None, kw_only=True)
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
    transport_http_error_reason: str | None = field(default=None, kw_only=True)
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


@_record
class ModelCallFailureRequestFingerprint(_Record["ModelCallFailureRequestFingerprint"]):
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


@_record
class ModelCallFinalResultData(_Record["ModelCallFinalResultData"]):
    "Internal telemetry result for one logical model operation after all orchestrator-owned retries settle"
    model: str
    result: ModelCallFinalResult
    is_byok: bool | None = None


@_record
class ModelCallFinishedData(_Record["ModelCallFinishedData"]):
    "Final lifecycle outcome for one logical model dispatch. A logical dispatch may include internal reconnect or fallback work, so event count is not provider HTTP-request count."
    dispatch_duration: timedelta
    edit_classifier_version: int
    outcome: ModelCallFinishedOutcome
    turn_id: str
    contains_built_in_file_edit_request: bool | None = None
    interaction_id: str | None = None


@_record
class ModelCallStartData(_Record["ModelCallStartData"]):
    "Model API dispatch metadata for internal telemetry"
    turn_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None
    model: str | None = None
    parent_tool_call_id: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _previous_response_id: str | None = None


@_record
class PendingMessagesModifiedData(_Record["PendingMessagesModifiedData"]):
    "Empty payload; the event signals that the pending message queue has changed"


@_record
class PermissionApprovalEvaluation(_Record["PermissionApprovalEvaluation"]):
    "Bounded runtime attribution, independent of free-text rationale. Telemetry revalidates this vocabulary before standard collection."
    evaluation_stage: PermissionApprovalEvaluationEvaluationStage
    judge_status: PermissionApprovalEvaluationJudgeStatus
    reason_code: PermissionApprovalEvaluationReasonCode
    judge_attempted: bool | None = None


@_record
class PermissionApprovalPolicy(_Record["PermissionApprovalPolicy"]):
    "Runtime-computed approval policy for a permission request, stating which non-human approval paths policy permits. When both fields are false, a human decision is required."
    can_accept_assisted_approval: bool
    host_auto_approval_allowed: bool


@_record
class PermissionApproved(_Record["PermissionApproved"]):
    "Permission response variant indicating the request was approved without persisting an approval rule."
    kind: ClassVar[str] = "approved"
    managed_approval_handled: bool | None = None


@_record
class PermissionApprovedForLocation(_Record["PermissionApprovedForLocation"]):
    "Permission response variant that approves a request and persists the provided approval to a project location key."
    approval: UserToolSessionApproval
    kind: ClassVar[str] = "approved-for-location"
    location_key: str
    managed_approval_handled: bool | None = None


@_record
class PermissionApprovedForSession(_Record["PermissionApprovedForSession"]):
    "Permission response variant that approves a request and remembers the provided approval for the rest of the session."
    approval: UserToolSessionApproval
    kind: ClassVar[str] = "approved-for-session"
    managed_approval_handled: bool | None = None


@_record
class PermissionApprovedReadOnlyForSession(_Record["PermissionApprovedReadOnlyForSession"]):
    "Permission response variant that approves a request and records file-tool read authority for specific directories in this logical session."
    directories: list[str]
    kind: ClassVar[str] = "approved-read-only-for-session"


@_record
class PermissionCancelled(_Record["PermissionCancelled"]):
    "Permission response variant indicating the request was cancelled before use, with an optional reason."
    kind: ClassVar[str] = "cancelled"
    reason: str | None = None


@_record
class PermissionCompletedData(_Record["PermissionCompletedData"]):
    "Permission request completion notification signaling UI dismissal"
    request_id: str
    result: PermissionResult
    blocker: TaskBlocker | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    decision_source: PermissionDecisionSource | None = None
    recovery_episode_id: str | None = None
    tool_call_id: str | None = None


@_record
class PermissionDeniedByContentExclusionPolicy(_Record["PermissionDeniedByContentExclusionPolicy"]):
    "Permission response variant denying a path under content exclusion policy, with the path and message."
    kind: ClassVar[str] = "denied-by-content-exclusion-policy"
    message: str
    path: str


@_record
class PermissionDeniedByPermissionRequestHook(_Record["PermissionDeniedByPermissionRequestHook"]):
    "Permission response variant denied by a permission-request hook, with optional message and interrupt flag."
    kind: ClassVar[str] = "denied-by-permission-request-hook"
    interrupt: bool | None = None
    message: str | None = None


@_record
class PermissionDeniedByRules(_Record["PermissionDeniedByRules"]):
    "Permission response variant denied because matching approval rules explicitly blocked the request."
    kind: ClassVar[str] = "denied-by-rules"
    rules: list[PermissionRule]


@_record
class PermissionDeniedInteractivelyByUser(_Record["PermissionDeniedInteractivelyByUser"]):
    "Permission response variant for a rejection given in answer to a permission prompt, with optional feedback and force-reject flag. A person or an automated responder, such as the Assisted Permissions judge or a host policy, may have given it; the completion's `decisionSource` says which."
    kind: ClassVar[str] = "denied-interactively-by-user"
    feedback: str | None = None
    force_reject: bool | None = None


@_record
class PermissionDeniedNoApprovalRuleAndCouldNotRequestFromUser(_Record["PermissionDeniedNoApprovalRuleAndCouldNotRequestFromUser"]):
    "Permission response variant denied because no approval rule matched and user confirmation was unavailable."
    kind: ClassVar[str] = "denied-no-approval-rule-and-could-not-request-from-user"


@_record
class PermissionPromptRequestCommands(_Record["PermissionPromptRequestCommands"]):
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


@_record
class PermissionPromptRequestCustomTool(_Record["PermissionPromptRequestCustomTool"]):
    "Custom tool invocation permission prompt"
    kind: ClassVar[str] = "custom-tool"
    tool_description: str
    tool_name: str
    args: Any = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    tool_call_id: str | None = None


@_record
class PermissionPromptRequestExtensionEnvAccess(_Record["PermissionPromptRequestExtensionEnvAccess"]):
    "Extension sensitive environment variable access prompt"
    environment_variables: list[str]
    extension_name: str
    kind: ClassVar[str] = "extension-env-access"
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    tool_call_id: str | None = None


@_record
class PermissionPromptRequestExtensionLaunch(_Record["PermissionPromptRequestExtensionLaunch"]):
    "Approval to run extension code and access the session before its process starts."
    extension_name: str
    kind: ClassVar[str] = "extension-launch"
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    capabilities: list[str] | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    remembered_consent: bool | None = field(default=None, kw_only=True)
    tool_call_id: str | None = None


@_record
class PermissionPromptRequestExtensionManagement(_Record["PermissionPromptRequestExtensionManagement"]):
    "Extension management permission prompt"
    kind: ClassVar[str] = "extension-management"
    operation: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    extension_name: str | None = None
    tool_call_id: str | None = None


@_record
class PermissionPromptRequestHook(_Record["PermissionPromptRequestHook"]):
    "Hook confirmation permission prompt"
    kind: ClassVar[str] = "hook"
    tool_name: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    assisted_approval: PermissionAssistedApproval | None = None
    hook_message: str | None = None
    tool_args: Any = None
    tool_call_id: str | None = None


@_record
class PermissionPromptRequestMcp(_Record["PermissionPromptRequestMcp"]):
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


@_record
class PermissionPromptRequestMemory(_Record["PermissionPromptRequestMemory"]):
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


@_record
class PermissionPromptRequestPath(_Record["PermissionPromptRequestPath"]):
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


@_record
class PermissionPromptRequestRead(_Record["PermissionPromptRequestRead"]):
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


@_record
class PermissionPromptRequestUrl(_Record["PermissionPromptRequestUrl"]):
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


@_record
class PermissionPromptRequestWorkflow(_Record["PermissionPromptRequestWorkflow"]):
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


@_record
class PermissionPromptRequestWrite(_Record["PermissionPromptRequestWrite"]):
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


@_record
class PermissionRecoveryAttempt(_Record["PermissionRecoveryAttempt"]):
    attempt_id: str
    disposition: PermissionRecoveryAttemptDisposition
    ordinal: int
    permission_kind: str
    reason: PermissionRecoveryAttemptReason
    relation: PermissionRecoveryAttemptRelation
    request_fingerprint: str
    review_incomplete: bool | None = None
    tool_call_id: str | None = None


@_record
class PermissionRecoveryData(_Record["PermissionRecoveryData"]):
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


@_record
class PermissionRequestCustomTool(_Record["PermissionRequestCustomTool"]):
    "Custom tool invocation permission request"
    kind: ClassVar[str] = "custom-tool"
    tool_description: str
    tool_name: str
    args: Any = None
    managed_approval_required: bool | None = None
    skip_permission: bool | None = None
    tool_call_id: str | None = None


@_record
class PermissionRequestExtensionEnvAccess(_Record["PermissionRequestExtensionEnvAccess"]):
    "Extension sensitive environment variable access request"
    environment_variables: list[str]
    extension_name: str
    kind: ClassVar[str] = "extension-env-access"
    managed_approval_required: bool | None = None
    tool_call_id: str | None = None


@_record
class PermissionRequestExtensionLaunch(_Record["PermissionRequestExtensionLaunch"]):
    "Request approval before starting an extension process."
    extension_name: str
    kind: ClassVar[str] = "extension-launch"
    capabilities: list[str] | None = None
    managed_approval_required: bool | None = None
    tool_call_id: str | None = None


@_record
class PermissionRequestExtensionManagement(_Record["PermissionRequestExtensionManagement"]):
    "Extension management permission request"
    kind: ClassVar[str] = "extension-management"
    operation: str
    extension_name: str | None = None
    managed_approval_required: bool | None = None
    tool_call_id: str | None = None


@_record
class PermissionRequestHook(_Record["PermissionRequestHook"]):
    "Hook confirmation permission request"
    kind: ClassVar[str] = "hook"
    tool_name: str
    hook_message: str | None = None
    managed_approval_required: bool | None = None
    tool_args: Any = None
    tool_call_id: str | None = None


@_record
class PermissionRequestMcp(_Record["PermissionRequestMcp"]):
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


@_record
class PermissionRequestMemory(_Record["PermissionRequestMemory"]):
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


@_record
class PermissionRequestRead(_Record["PermissionRequestRead"]):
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


@_record
class PermissionRequestShell(_Record["PermissionRequestShell"]):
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


@_record
class PermissionRequestShellCommand(_Record["PermissionRequestShellCommand"]):
    "A parsed command identifier in a shell permission request, including whether it is read-only."
    identifier: str
    read_only: bool


@_record
class PermissionRequestShellCommandSegment(_Record["PermissionRequestShellCommandSegment"]):
    "A parsed shell command segment used for argument-aware managed policy matching."
    full_command_text: str
    identifier: str


@_record
class PermissionRequestShellPossibleUrl(_Record["PermissionRequestShellPossibleUrl"]):
    "A URL that may be accessed by a command in a shell permission request."
    url: str


@_record
class PermissionRequestUrl(_Record["PermissionRequestUrl"]):
    "URL access permission request"
    intention: str
    kind: ClassVar[str] = "url"
    url: str
    managed_approval_required: bool | None = None
    redirected_from: str | None = None
    request_sandbox_bypass: bool | None = None
    request_sandbox_bypass_reason: str | None = None
    tool_call_id: str | None = None


@_record
class PermissionRequestWorkflow(_Record["PermissionRequestWorkflow"]):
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


@_record
class PermissionRequestWrite(_Record["PermissionRequestWrite"]):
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


@_record
class PermissionRequestedData(_Record["PermissionRequestedData"]):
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


@_record
class PermissionRule(_Record["PermissionRule"]):
    "A permission approval or denial rule matched against a tool request, identified by a rule kind with an optional argument value."
    argument: str | None
    kind: str


@_record
class PermissionWriteFileContent(_Record["PermissionWriteFileContent"]):
    "A named, complete UTF-8 text snapshot for a pending file operation."
    content: str
    path: str


@_record
class PermissionWriteFileEdit(_Record["PermissionWriteFileEdit"]):
    "Complete text snapshots for one proposed file change. At least one side is present. Different before and after paths describe a move."
    after: PermissionWriteFileContent | None = None
    before: PermissionWriteFileContent | None = None


@_record
class PersistedBinaryImage(_Record["PersistedBinaryImage"]):
    "Binary result returned by a tool for the model"
    data: str
    mime_type: str
    type: PersistedBinaryImageType
    description: str | None = None
    metadata: dict[str, Any] | None = None


@_record
class PolicyHelperCapabilities(_Record["PolicyHelperCapabilities"]):
    "Policy Helper failure and recovery features implemented by this runtime. Capability presence, not absence of an optional failure, determines whether a client may rely on these contracts."
    recheck: bool
    structured_failure: bool
    diagnostics: bool | None = None


@_record
class PolicyHelperDiagnostic(_Record["PolicyHelperDiagnostic"]):
    "One user-facing notice a Policy Helper reported with a successful result. Diagnostics never change which managed settings apply. Helper-authored text and links are bounded but untrusted; render text as plain text and keep it and links out of host logs, mirrors, and telemetry. Never execute it or add it to model context."
    code: str
    message: str
    help_link: PolicyHelperHelpLink | None = None
    remediation: str | None = None
    severity: str | None = None


@_record
class PolicyHelperFailure(_Record["PolicyHelperFailure"]):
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


@_record
class PolicyHelperFailureDetail(_Record["PolicyHelperFailureDetail"]):
    "One bounded field-specific finding reported by a Policy Helper. The path is a helper-defined logical configuration path, not necessarily a filesystem path."
    message: str
    path: str | None = None


@_record
class PolicyHelperHelpLink(_Record["PolicyHelperHelpLink"]):
    "An explicit bounded absolute HTTP(S) destination supplied by a Policy Helper. The runtime validates but never fetches, previews, resolves redirects for, or opens it; clients must sanitize it again before navigation."
    url: str
    label: str | None = None


@_record
class PromptCacheBreakData(_Record["PromptCacheBreakData"]):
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


@_record
class Quota(_Record["Quota"]):
    "Current account quota, including the latest available readings from the provider."
    meters: list[QuotaMeter]
    details: QuotaDetails | None = None


@dataclass
class QuotaDetails:
    "Quota information specific to the selected account's provider."
    provider: QuotaDetailsProvider
    acquisition_error: str | None = None
    acquisition_status: M365QuotaAcquisitionStatus | None = None
    admission: M365QuotaSnapshot | None = None
    http_status: int | None = None
    provider_id: str | None = None
    snapshot: M365QuotaSnapshot | None = None
    snapshots: dict[str, CopilotQuotaSnapshot] | None = None

    @staticmethod
    def from_dict(obj: Any) -> "QuotaDetails":
        assert isinstance(obj, dict)
        return QuotaDetails(
            provider=parse_enum(QuotaDetailsProvider, obj.get("provider")),
            acquisition_error=from_union([from_none, from_str], obj.get("acquisitionError")),
            acquisition_status=from_union([from_none, lambda x: parse_enum(M365QuotaAcquisitionStatus, x)], obj.get("acquisitionStatus")),
            admission=from_union([from_none, M365QuotaSnapshot.from_dict], obj.get("admission")),
            http_status=from_union([from_none, from_int], obj.get("httpStatus")),
            provider_id=from_union([from_none, from_str], obj.get("providerId")),
            snapshot=from_union([from_none, M365QuotaSnapshot.from_dict], obj.get("snapshot")),
            snapshots=from_union([from_none, lambda x: from_dict(CopilotQuotaSnapshot.from_dict, x)], obj.get("snapshots")),
        )

    def to_dict(self) -> dict:
        result: dict = {}
        result["provider"] = to_enum(QuotaDetailsProvider, self.provider)
        _put_optional(result, "acquisitionError", self.acquisition_error, from_str)
        _put_optional(result, "acquisitionStatus", self.acquisition_status, lambda x: to_enum(M365QuotaAcquisitionStatus, x))
        _put_optional(result, "admission", self.admission, lambda x: to_class(M365QuotaSnapshot, x))
        _put_optional(result, "httpStatus", self.http_status, to_int)
        _put_optional(result, "providerId", self.provider_id, from_str)
        _put_optional(result, "snapshot", self.snapshot, lambda x: to_class(M365QuotaSnapshot, x))
        _put_optional(result, "snapshots", self.snapshots, lambda x: from_dict(lambda x: to_class(CopilotQuotaSnapshot, x), x))
        return result


@_record
class QuotaMeter(_Record["QuotaMeter"]):
    "One provider-reported allowance, independent of whether the service permits access."
    id: str
    percent_remaining: float | None
    unlimited: bool
    resets_at: str | None = None
    window_display_name: str | None = None
    window_duration: str | None = None


@_record
class ResponsesReasoning(_Record["ResponsesReasoning"]):
    "Original request-level and effective conversation reasoning effort for a provider history boundary; the historical type name is retained for compatibility"
    effort: str
    initial_effort: str
    model: str


@_record
class ResponsesTextFormat(_Record["ResponsesTextFormat"]):
    "Original request-level and effective output format for a provider history boundary, in the session.send responseFormat shape; an absent format is plain text"
    format: Any = None
    initial_format: Any = None


@_record
class SamplingCompletedData(_Record["SamplingCompletedData"]):
    "Sampling request completion notification signaling UI dismissal"
    request_id: str


@_record
class SamplingRequestedData(_Record["SamplingRequestedData"]):
    "Sampling request from an MCP server; contains the server name and a requestId for correlation"
    mcp_request_id: Any
    request_id: str
    server_name: str
    server_display_name: str | None = None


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
        _put_optional(result, "attestation", self.attestation, lambda x: to_enum(SandboxAttestation, x))
        _put_optional(result, "backend", self.backend, lambda x: to_enum(SandboxBackend, x))
        _put_optional(result, "command", self.command, from_str)
        _put_optional(result, "confidence", self.confidence, lambda x: to_enum(SandboxDenialConfidence, x))
        _put_optional(result, "degradationReason", self.degradation_reason, lambda x: to_enum(SandboxDegradationReason, x))
        _put_optional(result, "denialClass", self.denial_class, lambda x: to_enum(SandboxDenialClass, x))
        _put_optional(result, "deniedPathsCount", self.denied_paths_count, to_int)
        _put_optional(result, "deniedResource", self.denied_resource, from_str)
        _put_optional(result, "durationMs", self.duration_ms, to_float)
        _put_optional(result, "effectiveFilesystemPolicy", self.effective_filesystem_policy, lambda x: to_class(SandboxFilesystemPolicyDetails, x))
        _put_optional(result, "ghAuth", self.gh_auth, from_bool)
        _put_optional(result, "gitAuth", self.git_auth, from_bool)
        _put_optional(result, "keychainAccess", self.keychain_access, from_bool)
        _put_optional(result, "managedControls", self.managed_controls, lambda x: from_list(lambda x: to_enum(SandboxManagedControl, x), x))
        _put_optional(result, "permissiveSource", self.permissive_source, lambda x: to_enum(SandboxPermissiveSource, x))
        _put_optional(result, "policySource", self.policy_source, lambda x: to_enum(SandboxPolicySource, x))
        _put_optional(result, "processName", self.process_name, from_str)
        _put_optional(result, "proxyMode", self.proxy_mode, lambda x: to_enum(SandboxProxyMode, x))
        _put_optional(result, "readonlyPathsCount", self.readonly_paths_count, to_int)
        _put_optional(result, "readwritePathsCount", self.readwrite_paths_count, to_int)
        _put_optional(result, "source", self.source, lambda x: to_enum(SandboxBypassSource, x))
        _put_optional(result, "toolCallId", self.tool_call_id, from_str)
        return result


@_record
class SandboxFilesystemPolicyDetails(_Record["SandboxFilesystemPolicyDetails"]):
    "Effective sandbox filesystem rules, in policy order. Only populated when content capture is enabled, since these are real host paths."
    denied_paths: list[str]
    readonly_paths: list[str]
    readwrite_paths: list[str]


@_record
class SessionAutoTierSwitchFailedData(_Record["SessionAutoTierSwitchFailedData"]):
    "A transient Auto preference failure emitted when the runtime cannot mint or accept a usable model and token pair. The previously effective preference remains active, so SDK clients can surface a non-blocking failure without changing their committed-tier state. This event is ephemeral and is not persisted or replayed on resume."
    reason: AutoTierSwitchFailureReason
    requested_auto_tier: AutoTier | None
    effective_auto_tier: AutoTier | None = None


@_record
class SessionAutopilotObjectiveChangedData(_Record["SessionAutopilotObjectiveChangedData"]):
    "Autopilot objective state file operation details indicating what changed"
    operation: AutopilotObjectiveChangedOperation
    id: int | None = None
    status: AutopilotObjectiveChangedStatus | None = None


@_record
class SessionAutopilotStoppedData(_Record["SessionAutopilotStoppedData"]):
    "The runtime has stopped continuing one Autopilot request. Attached background work may remain active; this is not session-wide idle."
    reason: str
    request_id: str | None = None


@_record
class SessionBackgroundTasksChangedData(_Record["SessionBackgroundTasksChangedData"]):
    "Empty payload for `session.background_tasks_changed`, indicating background task state changed."


@_record
class SessionBinaryAssetData(_Record["SessionBinaryAssetData"]):
    "Canonical bytes for a content-addressed binary asset shared by reference across events"
    asset_id: str
    byte_length: int
    data: str
    mime_type: str
    type: BinaryAssetType
    description: str | None = None
    metadata: dict[str, Any] | None = None


@_record
class SessionCompactionCompleteData(_Record["SessionCompactionCompleteData"]):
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


@_record
class SessionCompactionStartData(_Record["SessionCompactionStartData"]):
    "Context window breakdown at the start of LLM-powered conversation compaction"
    compaction_attempt_id: str | None = None
    conversation_tokens: int | None = None
    current_tokens: int | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _execution: str | None = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _input_collapsed: bool | None = None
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


@_record
class SessionCompactionSummarizedData(_Record["SessionCompactionSummarizedData"]):
    "A background compaction's summarizer settled; its summary is not applied to the conversation yet. The matching session.compaction_complete follows once it is applied (or discarded) and remains authoritative."
    apply_pending: bool
    compaction_attempt_id: str
    execution: str
    outcome: str
    success: bool
    error: str | None = None
    failure_reason: str | None = None


@_record
class SessionContextChangedData(_Record["SessionContextChangedData"]):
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


@_record
class SessionContextClearedData(_Record["SessionContextClearedData"]):
    "Context-cleared details emitted when the conversation is cleared (the session.history.clearContext RPC, or the runtime starting a fresh context window)"
    messages_cleared: int
    initial_message: str | None = None


@_record
class SessionCustomAgentsUpdatedData(_Record["SessionCustomAgentsUpdatedData"]):
    "Payload of `session.custom_agents_updated` with loaded custom agents plus non-fatal warnings and fatal errors."
    agents: list[CustomAgentsUpdatedAgent]
    errors: list[str]
    warnings: list[str]


@_record
class SessionCustomNotificationData(_Record["SessionCustomNotificationData"]):
    "Opaque custom notification data. Consumers may branch on source and name, but payload semantics are source-defined."
    name: str
    payload: Any
    source: str
    subject: dict[str, str] | None = None
    version: int | None = None


@_record
class SessionErrorData(_Record["SessionErrorData"]):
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


@_record
class SessionExtensionsAttachmentsPushedData(_Record["SessionExtensionsAttachmentsPushedData"]):
    "Payload of `session.extensions.attachments_pushed` with extension-contributed attachments for the next send."
    attachments: list[Attachment]


@_record
class SessionExtensionsLoadedData(_Record["SessionExtensionsLoadedData"]):
    "Payload of `session.extensions_loaded` listing discovered extensions and their statuses."
    extensions: list[ExtensionsLoadedExtension]


@_record
class SessionHandoffData(_Record["SessionHandoffData"]):
    "Session handoff metadata including source, context, and repository information"
    handoff_time: datetime
    source_type: HandoffSourceType
    context: str | None = None
    host: str | None = None
    remote_session_id: str | None = None
    repository: HandoffRepository | None = None
    summary: str | None = None


@_record
class SessionIdleData(_Record["SessionIdleData"]):
    "Payload indicating the session is idle with no background agents or attached shell commands in flight"
    aborted: bool | None = None
    mode: SessionMode | None = None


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
        _put_optional(result, "disabledReason", self.disabled_reason, lambda x: to_enum(IndexedSearchDisabledReason, x))
        _put_optional(result, "eligible", self.eligible, from_bool)
        _put_optional(result, "errorMessage", self.error_message, from_str)
        _put_optional(result, "errorType", self.error_type, lambda x: to_enum(IndexedSearchErrorType, x))
        _put_optional(result, "exitCode", self.exit_code, to_float)
        _put_optional(result, "fileCount", self.file_count, to_float)
        _put_optional(result, "forcedByEnv", self.forced_by_env, from_bool)
        _put_optional(result, "outcome", self.outcome, lambda x: to_enum(IndexedSearchOutcome, x))
        _put_optional(result, "phase", self.phase, lambda x: to_enum(IndexedSearchIncrementalPhase, x))
        _put_optional(result, "startupDurationMs", self.startup_duration_ms, to_float)
        _put_optional(result, "state", self.state, lambda x: to_enum(IndexedSearchState, x))
        _put_optional(result, "totalChangeCount", self.total_change_count, to_float)
        _put_optional(result, "totalDurationMs", self.total_duration_ms, to_float)
        _put_optional(result, "updateDurationMs", self.update_duration_ms, to_float)
        _put_optional(result, "walkDurationMs", self.walk_duration_ms, to_float)
        _put_optional(result, "warmStart", self.warm_start, from_bool)
        return result


@_record
class SessionInfoData(_Record["SessionInfoData"]):
    "Informational message for timeline display with categorization"
    info_type: str
    message: str
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _fusion_next_decision: str | None = field(default=None, kw_only=True)
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _fusion_next_tool_call_id: str | None = field(default=None, kw_only=True)
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _provider_routing: Any = None
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _reasoning_replay_removals: list[str] | None = field(default=None, kw_only=True)
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _responses_reasoning: ResponsesReasoning | None = None
    tip: str | None = None
    url: str | None = None


@_record
class SessionJournalLinkData(_Record["SessionJournalLinkData"]):
    "Links a standalone replay head to its complete preceding numbered journal archive."
    previous_file: str
    session_id: str
    version: int


@_record
class SessionLimitsConfig(_Record["SessionLimitsConfig"]):
    "Optional session limits."
    max_ai_credits: float | None = None


@_record
class SessionLimitsExhaustedCompletedData(_Record["SessionLimitsExhaustedCompletedData"]):
    "Session limit exhaustion prompt completion notification."
    request_id: str
    response: SessionLimitsExhaustedResponse


@_record
class SessionLimitsExhaustedRequestedData(_Record["SessionLimitsExhaustedRequestedData"]):
    "Session limit exhaustion notification requiring user action."
    max_ai_credits: float
    request_id: str
    used_ai_credits: float


@_record
class SessionLimitsExhaustedResponse(_Record["SessionLimitsExhaustedResponse"]):
    "The user's selected action for an exhausted session limit."
    action: SessionLimitsExhaustedResponseAction
    additional_ai_credits: float | None = None
    max_ai_credits: float | None = None


@_record
class SessionMcpServerNeedsReconnectData(_Record["SessionMcpServerNeedsReconnectData"]):
    "Payload of `session.mcp_server_needs_reconnect` identifying an MCP server whose connection must be re-established."
    server_name: str


@_record
class SessionMcpServerRemovedData(_Record["SessionMcpServerRemovedData"]):
    "Payload of `session.mcp_server_removed` identifying an MCP server the graph no longer runs."
    server_name: str


@_record
class SessionMcpServerStatusChangedData(_Record["SessionMcpServerStatusChangedData"]):
    "Payload of `session.mcp_server_status_changed` for one MCP server's status and optional failure error."
    server_name: str
    status: McpServerStatus
    config_source: str | None = None
    error: str | None = None
    error_classification: str | None = None


@_record
class SessionMcpServerToolsLoadedData(_Record["SessionMcpServerToolsLoadedData"]):
    "Payload of `session.mcp_server_tools_loaded`, emitted once per connection when an MCP server's tools first become available from tools/list or a cached snapshot. A connected server is still loading tools if this event has not fired since the server last left connected; it can precede connected when the tools come from a cached snapshot."
    server_name: str
    tool_count: int


@_record
class SessionMcpServersLoadedData(_Record["SessionMcpServersLoadedData"]):
    "Payload of `session.mcp_servers_loaded` listing MCP server status summaries."
    servers: list[McpServersLoadedServer]


@_record
class SessionModeChangedData(_Record["SessionModeChangedData"]):
    "Agent mode change details including previous and new modes"
    new_mode: SessionMode
    previous_mode: SessionMode


@_record
class SessionModeNoticeDeliveredData(_Record["SessionModeNoticeDeliveredData"]):
    "Records that a mode transition notice reached the model so cache-stable mode tools can remain offered across resume."
    mode: SessionMode
    content: str | None = None
    instruction_update_persisted: bool | None = None


@_record
class SessionModelChangeData(_Record["SessionModelChangeData"]):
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


@_record
class SessionModelDeselectedData(_Record["SessionModelDeselectedData"]):
    "The model the user had explicitly selected is no longer available, because the host that published it withdrew it, so the session no longer has an explicit selection. The next turn resolves a default as though the user had never chosen a model. Clients should stop presenting the previous model as selected. This event is durable because resume rebuilds the selected model from the event log; without it a resumed session would restore a model its provider no longer serves. Reasoning effort, verbosity, and other session-level preferences are deliberately unchanged, because they belong to the session rather than to the model."
    previous_model: str
    reason: ModelDeselectedReason


@_record
class SessionPermissionRecoveryData(_Record["SessionPermissionRecoveryData"]):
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


@_record
class SessionPlanChangedData(_Record["SessionPlanChangedData"]):
    "Plan file operation details indicating what changed"
    operation: PlanChangedOperation


@_record
class SessionRemoteSteerableChangedData(_Record["SessionRemoteSteerableChangedData"]):
    "Notifies that the session's remote steering capability has changed"
    remote_steerable: bool


@_record
class SessionResumeData(_Record["SessionResumeData"]):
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


@_record
class SessionSandboxStateChangedData(_Record["SessionSandboxStateChangedData"]):
    "Read-only sandbox state after a live session policy transition."
    auto_approve_bypass: bool
    config: Any
    config_source: str
    disabled_for_session: bool
    incarnation: int
    revision: int
    session_override: bool | None
    choice_revision: int | None = None


@_record
class SessionScheduleCancelledData(_Record["SessionScheduleCancelledData"]):
    "Scheduled prompt cancelled from the schedule manager dialog"
    id: int


@_record
class SessionScheduleCreatedData(_Record["SessionScheduleCreatedData"]):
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


@_record
class SessionScheduleRearmedData(_Record["SessionScheduleRearmedData"]):
    "Self-paced schedule re-armed for its next run"
    id: int
    next_run_at: int


@_record
class SessionSessionLimitsChangedData(_Record["SessionSessionLimitsChangedData"]):
    "Session limits update details. Null clears the limits."
    session_limits: SessionLimitsConfig | None


@_record
class SessionShutdownData(_Record["SessionShutdownData"]):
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


@_record
class SessionSkillsLoadedData(_Record["SessionSkillsLoadedData"]):
    "Payload of `session.skills_loaded` listing resolved skill metadata."
    skills: list[SkillsLoadedSkill]
    errors: list[str] | None = None
    warnings: list[str] | None = None
    truncation: SkillsTruncation | None = None


@_record
class SessionSnapshotRewindData(_Record["SessionSnapshotRewindData"]):
    "Session rewind details including target event and count of removed events"
    events_removed: int
    up_to_event_id: str
    event_ids: list[str] | None = None


@_record
class SessionStartData(_Record["SessionStartData"]):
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


@_record
class SessionTaskCompleteData(_Record["SessionTaskCompleteData"]):
    "Task completion notification with summary from the agent"
    blocked_actions: list[BlockedPermissionAction] | None = None
    blocker: TaskBlocker | None = None
    objective_id: int | None = None
    outcome: TaskCompletionOutcome | None = None
    reason: str | None = None
    success: bool | None = None
    summary: str | None = None


@_record
class SessionTitleChangedData(_Record["SessionTitleChangedData"]):
    "Session title change payload containing the new display title"
    title: str


@_record
class SessionTodosChangedData(_Record["SessionTodosChangedData"]):
    "Signal-only event: the agent's todos or todo_deps table was written to. No payload — clients should call session.plan.readSqlTodosWithDependencies() to fetch the current state. Events arrive in order; clients can debounce on arrival if needed."


@_record
class SessionToolsUpdatedData(_Record["SessionToolsUpdatedData"]):
    "Payload of `session.tools_updated` identifying the model whose resolved tools were updated."
    model: str


@_record
class SessionTruncationData(_Record["SessionTruncationData"]):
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


@_record
class SessionUsageCheckpointData(_Record["SessionUsageCheckpointData"]):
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


@_record
class SessionUsageInfoData(_Record["SessionUsageInfoData"]):
    "Current context window usage statistics including token and message counts"
    current_tokens: int
    messages_length: int
    token_limit: int
    conversation_tokens: int | None = None
    is_initial: bool | None = None
    system_tokens: int | None = None
    tool_definitions_tokens: int | None = None


@_record
class SessionWarningData(_Record["SessionWarningData"]):
    "Warning message for timeline display with categorization"
    message: str
    warning_type: str
    originating_message_id: str | None = None
    remediation: RemediationAction | None = None
    url: str | None = None


@_record
class SessionWorkspaceFileChangedData(_Record["SessionWorkspaceFileChangedData"]):
    "Workspace file change details including path and operation type"
    operation: WorkspaceFileChangedOperation
    path: str


@_record
class ShutdownAgentMetric(_Record["ShutdownAgentMetric"]):
    "Usage summed across invocations of one configured agent at session shutdown."
    model_metrics: dict[str, ShutdownModelMetric]
    total_api_duration: timedelta
    total_nano_aiu: float
    agent_display_name: str | None = None
    agent_name: str | None = None
    invocation_count: int | None = None


@_record
class ShutdownCodeChanges(_Record["ShutdownCodeChanges"]):
    "Aggregate code change metrics for the session"
    files_modified: list[str]
    lines_added: int
    lines_removed: int


@_record
class ShutdownModelMetric(_Record["ShutdownModelMetric"]):
    "Per-model shutdown metrics with request counts, token usage, nano-AI units, and token details."
    requests: ShutdownModelMetricRequests
    usage: ShutdownModelMetricUsage
    token_details: dict[str, ShutdownModelMetricTokenDetail] | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    total_nano_aiu: float | None = None


@_record
class ShutdownModelMetricRequests(_Record["ShutdownModelMetricRequests"]):
    "Request count and cost metrics"
    # Experimental: this field is part of an experimental API and may change or be removed.
    cost: float | None = None
    # Experimental: this field is part of an experimental API and may change or be removed.
    count: int | None = None


@_record
class ShutdownModelMetricTokenDetail(_Record["ShutdownModelMetricTokenDetail"]):
    "A token-type entry in a shutdown model metric, storing the accumulated token count."
    token_count: int


@_record
class ShutdownModelMetricUsage(_Record["ShutdownModelMetricUsage"]):
    "Token usage breakdown"
    cache_read_tokens: int
    cache_write_tokens: int
    input_tokens: int
    output_tokens: int
    reasoning_tokens: int | None = None


@_record
class ShutdownTokenDetail(_Record["ShutdownTokenDetail"]):
    "A session-wide shutdown token-type entry storing the accumulated token count."
    token_count: int


@_record
class SkillContextDeliveredData(_Record["SkillContextDeliveredData"]):
    "Exact skill context delivered to the model during a tool phase. This is not a user submission or another skill invocation."
    content: str
    source: str
    interaction_id: str | None = None


@_record
class SkillContextDeliveredRefData(_Record["SkillContextDeliveredRefData"]):
    "Internal durable receipt that reconstructs exact model-visible skill context from earlier session content."
    content_id: str
    source: str
    interaction_id: str | None = None
    prefix: str | None = None
    suffix: str | None = None


@_record
class SkillInvokedData(_Record["SkillInvokedData"]):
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


@_record
class SkillInvokedRefData(_Record["SkillInvokedRefData"]):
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


@_record
class SkillsLoadedSkill(_Record["SkillsLoadedSkill"]):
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


@_record
class SkillsTruncation(_Record["SkillsTruncation"]):
    "Prompt-budget truncation summary when active model-invocable skills exceed `SKILL_CHAR_BUDGET`."
    char_budget: int
    total_chars: int
    truncated_count: int


@_record
class SubagentCompletedData(_Record["SubagentCompletedData"]):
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


@_record
class SubagentConfiguredData(_Record["SubagentConfiguredData"]):
    "Resolved runtime configuration for a configured sub-agent"
    model: str
    multi_turn: bool
    context_tier: str | None = None
    reasoning_effort: str | None = None


@_record
class SubagentDeselectedData(_Record["SubagentDeselectedData"]):
    "Empty payload; the event signals that the custom agent was deselected, returning to the default agent"


@_record
class SubagentFailedData(_Record["SubagentFailedData"]):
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


@_record
class SubagentSelectedData(_Record["SubagentSelectedData"]):
    "Custom agent selection details including name and available tools"
    agent_display_name: str
    agent_name: str
    tools: list[str] | None


@_record
class SubagentStartedData(_Record["SubagentStartedData"]):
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


@_record
class SystemMessageContentBlock(_Record["SystemMessageContentBlock"]):
    "One persisted structured system-message block and its cache intent"
    content: str
    cache_breakpoint: bool | None = None
    is_static: bool | None = None


@_record
class SystemMessageData(_Record["SystemMessageData"]):
    "System/developer instruction content with role and optional template metadata"
    content: str
    role: SystemMessageRole
    content_blocks: list[SystemMessageContentBlock] | None = None
    interaction_id: str | None = None
    metadata: SystemMessageMetadata | None = None
    name: str | None = None


@_record
class SystemMessageMetadata(_Record["SystemMessageMetadata"]):
    "Metadata about the prompt template and its construction"
    prompt_version: str | None = None
    variables: dict[str, Any] | None = None


@_record
class SystemNotificationAgentCompleted(_Record["SystemNotificationAgentCompleted"]):
    "System notification metadata for a background agent that completed or failed, including agent ID, type, status, description, and prompt."
    agent_id: str
    agent_type: str
    status: SystemNotificationAgentCompletedStatus
    type: ClassVar[str] = "agent_completed"
    description: str | None = None
    display_name: str | None = None
    prompt: str | None = None


@_record
class SystemNotificationAgentIdle(_Record["SystemNotificationAgentIdle"]):
    "System notification metadata for a background agent that became idle, including agent ID, type, and description."
    agent_id: str
    agent_type: str
    type: ClassVar[str] = "agent_idle"
    description: str | None = None
    display_name: str | None = None


@_record
class SystemNotificationData(_Record["SystemNotificationData"]):
    "System-generated notification for runtime events like background task completion"
    content: str
    kind: SystemNotification
    causal_dependencies: list[str] | None = None
    responses_reasoning: ResponsesReasoning | None = None
    responses_text_format: ResponsesTextFormat | None = field(default=None, kw_only=True)


@_record
class SystemNotificationInstructionDiscovered(_Record["SystemNotificationInstructionDiscovered"]):
    "System notification metadata for an instruction file discovered during tool access, including source, trigger file, and tool."
    source_path: str
    trigger_file: str
    trigger_tool: str
    type: ClassVar[str] = "instruction_discovered"
    description: str | None = None


@_record
class SystemNotificationNewInboxMessage(_Record["SystemNotificationNewInboxMessage"]):
    "System notification metadata for a new inbox message, including entry ID, sender details, and summary."
    entry_id: str
    sender_name: str
    sender_type: str
    summary: str
    type: ClassVar[str] = "new_inbox_message"


@_record
class SystemNotificationShellCompleted(_Record["SystemNotificationShellCompleted"]):
    "System notification metadata for a shell session that completed, including shell ID, optional exit code, and description."
    shell_id: str
    type: ClassVar[str] = "shell_completed"
    description: str | None = None
    exit_code: int | None = None


@_record
class SystemNotificationShellDetachedCompleted(_Record["SystemNotificationShellDetachedCompleted"]):
    "System notification metadata for a detached shell session that completed, including shell ID and description."
    shell_id: str
    type: ClassVar[str] = "shell_detached_completed"
    description: str | None = None


@_record
class SystemNotificationUnclassified(_Record["SystemNotificationUnclassified"]):
    "System notification metadata from an external host that does not match a runtime-owned notification kind."
    type: ClassVar[str] = "unclassified"
    metadata: Any = None


@_record
class SystemNotificationWorkflowCompleted(_Record["SystemNotificationWorkflowCompleted"]):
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


@_record
class ToolExecutionCompleteContentAudio(_Record["ToolExecutionCompleteContentAudio"]):
    "Audio content block with base64-encoded data"
    data: str
    mime_type: str
    type: ClassVar[str] = "audio"


@_record
class ToolExecutionCompleteContentImage(_Record["ToolExecutionCompleteContentImage"]):
    "Image content block with base64-encoded data"
    data: str
    mime_type: str
    type: ClassVar[str] = "image"


@_record
class ToolExecutionCompleteContentResource(_Record["ToolExecutionCompleteContentResource"]):
    "Embedded resource content block with inline text or binary data"
    resource: ToolExecutionCompleteContentResourceDetails
    type: ClassVar[str] = "resource"


@_record
class ToolExecutionCompleteContentResourceLink(_Record["ToolExecutionCompleteContentResourceLink"]):
    "Resource link content block referencing an external resource"
    name: str
    type: ClassVar[str] = "resource_link"
    uri: str
    description: str | None = None
    icons: list[ToolExecutionCompleteContentResourceLinkIcon] | None = None
    mime_type: str | None = None
    size: int | None = None
    title: str | None = None


@_record
class ToolExecutionCompleteContentResourceLinkIcon(_Record["ToolExecutionCompleteContentResourceLinkIcon"]):
    "Icon image for a resource"
    src: str
    mime_type: str | None = None
    sizes: list[str] | None = None
    theme: ToolExecutionCompleteContentResourceLinkIconTheme | None = None


@_record
class ToolExecutionCompleteContentShellExit(_Record["ToolExecutionCompleteContentShellExit"]):
    "Shell command exit metadata with optional output preview"
    exit_code: int
    shell_id: str
    type: ClassVar[str] = "shell_exit"
    cwd: str | None = None
    output_file_path: str | None = None
    output_preview: str | None = None
    output_truncated: bool | None = None


@_record
class ToolExecutionCompleteContentText(_Record["ToolExecutionCompleteContentText"]):
    "Plain text content block"
    text: str
    type: ClassVar[str] = "text"


@_record
class ToolExecutionCompleteData(_Record["ToolExecutionCompleteData"]):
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


@_record
class ToolExecutionCompleteError(_Record["ToolExecutionCompleteError"]):
    "Error details when the tool execution failed"
    message: str
    code: str | None = None
    remediation: RemediationAction | None = None


@_record
class ToolExecutionCompleteResult(_Record["ToolExecutionCompleteResult"]):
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


@_record
class ToolExecutionCompleteToolDescription(_Record["ToolExecutionCompleteToolDescription"]):
    "Tool definition metadata, present for MCP tools with MCP Apps support"
    name: str
    _meta: ToolExecutionCompleteToolDescriptionMeta | None = None
    description: str | None = None


@_record
class ToolExecutionCompleteToolDescriptionMeta(_Record["ToolExecutionCompleteToolDescriptionMeta"]):
    "MCP Apps metadata for UI resource association"
    ui: ToolExecutionCompleteToolDescriptionMetaUI | None = None


@_record
class ToolExecutionCompleteToolDescriptionMetaUI(_Record["ToolExecutionCompleteToolDescriptionMetaUI"]):
    "MCP Apps tool `_meta.ui` resource URI and visibility captured on `tool.execution_complete`."
    resource_uri: str | None = None
    visibility: list[ToolExecutionCompleteToolDescriptionMetaUIVisibility] | None = None


@_record
class ToolExecutionCompleteUIResource(_Record["ToolExecutionCompleteUIResource"]):
    "MCP Apps UI resource content for rendering in a sandboxed iframe"
    mime_type: str
    uri: str
    _meta: ToolExecutionCompleteUIResourceMeta | None = None
    blob: str | None = None
    text: str | None = None


@_record
class ToolExecutionCompleteUIResourceMeta(_Record["ToolExecutionCompleteUIResourceMeta"]):
    "Resource-level UI metadata (CSP, permissions, visual preferences)"
    ui: ToolExecutionCompleteUIResourceMetaUI | None = None


@_record
class ToolExecutionCompleteUIResourceMetaUI(_Record["ToolExecutionCompleteUIResourceMetaUI"]):
    "MCP Apps UI resource metadata for a completed tool result, including CSP, permissions, domain, and border preference."
    csp: ToolExecutionCompleteUIResourceMetaUICsp | None = None
    domain: str | None = None
    permissions: ToolExecutionCompleteUIResourceMetaUIPermissions | None = None
    prefers_border: bool | None = None


@_record
class ToolExecutionCompleteUIResourceMetaUICsp(_Record["ToolExecutionCompleteUIResourceMetaUICsp"]):
    "CSP domain allowlists for an MCP Apps UI resource, including connect, resource, frame, and base URI domains."
    base_uri_domains: list[str] | None = None
    connect_domains: list[str] | None = None
    frame_domains: list[str] | None = None
    resource_domains: list[str] | None = None


@_record
class ToolExecutionCompleteUIResourceMetaUIPermissions(_Record["ToolExecutionCompleteUIResourceMetaUIPermissions"]):
    "Browser permission metadata for an MCP Apps UI resource, including camera, microphone, geolocation, and clipboard-write."
    camera: ToolExecutionCompleteUIResourceMetaUIPermissionsCamera | None = None
    clipboard_write: ToolExecutionCompleteUIResourceMetaUIPermissionsClipboardWrite | None = None
    geolocation: ToolExecutionCompleteUIResourceMetaUIPermissionsGeolocation | None = None
    microphone: ToolExecutionCompleteUIResourceMetaUIPermissionsMicrophone | None = None


@_record
class ToolExecutionCompleteUIResourceMetaUIPermissionsCamera(_Record["ToolExecutionCompleteUIResourceMetaUIPermissionsCamera"]):
    "Marker object for camera permission on an MCP Apps UI resource."


@_record
class ToolExecutionCompleteUIResourceMetaUIPermissionsClipboardWrite(_Record["ToolExecutionCompleteUIResourceMetaUIPermissionsClipboardWrite"]):
    "Marker object for clipboard-write permission on an MCP Apps UI resource."


@_record
class ToolExecutionCompleteUIResourceMetaUIPermissionsGeolocation(_Record["ToolExecutionCompleteUIResourceMetaUIPermissionsGeolocation"]):
    "Marker object for geolocation permission on an MCP Apps UI resource."


@_record
class ToolExecutionCompleteUIResourceMetaUIPermissionsMicrophone(_Record["ToolExecutionCompleteUIResourceMetaUIPermissionsMicrophone"]):
    "Marker object for microphone permission on an MCP Apps UI resource."


@_record
class ToolExecutionProgressData(_Record["ToolExecutionProgressData"]):
    "Tool execution progress notification with status message"
    progress_message: str
    tool_call_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    structured_content: Any = None


@_record
class ToolExecutionStartData(_Record["ToolExecutionStartData"]):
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


@_record
class ToolExecutionStartShellToolInfo(_Record["ToolExecutionStartShellToolInfo"]):
    "Shell-aware path hints for a shell tool's command, captured at start time so consumers can snapshot a file's pre-image before the tool runs."
    has_write_file_redirection: bool
    possible_paths: list[str]
    # Experimental: this field is part of an experimental API and may change or be removed.
    display_command: str | None = None


@_record
class ToolExecutionStartToolDescription(_Record["ToolExecutionStartToolDescription"]):
    "Tool definition metadata, present for MCP tools with MCP Apps support"
    name: str
    _meta: ToolExecutionStartToolDescriptionMeta | None = None
    description: str | None = None


@_record
class ToolExecutionStartToolDescriptionMeta(_Record["ToolExecutionStartToolDescriptionMeta"]):
    "MCP Apps metadata for UI resource association"
    ui: ToolExecutionStartToolDescriptionMetaUI | None = None


@_record
class ToolExecutionStartToolDescriptionMetaUI(_Record["ToolExecutionStartToolDescriptionMetaUI"]):
    "MCP Apps tool `_meta.ui` resource URI and visibility captured on `tool.execution_start`."
    resource_uri: str | None = None
    visibility: list[ToolExecutionStartToolDescriptionMetaUIVisibility] | None = None


@_record
class ToolExecutionUsageTokenDetails(_Record["ToolExecutionUsageTokenDetails"]):
    "Provider-reported image and text token counts, which are subsets of the corresponding total rather than additional tokens."
    image_tokens: int
    text_tokens: int


@_record
class ToolSearchActivatedData(_Record["ToolSearchActivatedData"]):
    "Persisted generic client-side tool activations restored when a session resumes."
    strategy: str
    tool_names: list[str]


@_record
class ToolShellOutputData(_Record["ToolShellOutputData"]):
    "Live, append-only shell output. Not persisted or replayed to late subscribers. Text is decoded and redacted per chunk; chunks need not contain complete lines."
    sequence: int
    text: str
    tool_call_id: str
    # Experimental: this field is part of an experimental API and may change or be removed.
    fusion: FusionAttribution | None = None
    stream: ToolShellOutputStream | None = None


@_record
class ToolTurnBudget(_Record["ToolTurnBudget"]):
    limit: int
    used: int


@_record
class ToolUserRequestedData(_Record["ToolUserRequestedData"]):
    "User-initiated tool invocation request with tool name and arguments"
    tool_call_id: str
    tool_name: str
    arguments: Any = None


@_record
class UsageAccountingIdentity(_Record["UsageAccountingIdentity"]):
    "Ordered accounting identity assigned under the source session's emission lock."
    sequence: int
    source_session_id: str
    usage_id: str


@_record
class _UsageCheckpointModelCacheState(_Record["_UsageCheckpointModelCacheState"]):
    "Internal prompt-cache expiration state for one model"
    cache_expires_at: datetime
    # Internal: this field is an internal SDK API and is not part of the public surface.
    _cache_ttl_seconds: int
    model_id: str


@_record
class UsageGetMetricsResult(_Record["UsageGetMetricsResult"]):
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


@_record
class UsageMetricsAgentMetric(_Record["UsageMetricsAgentMetric"]):
    "Usage summed across invocations of one configured agent."
    model_metrics: dict[str, UsageMetricsModelMetric]
    total_api_duration: timedelta
    total_nano_aiu: float
    agent_display_name: str | None = None
    agent_name: str | None = None
    invocation_count: int | None = None


@_record
class UsageMetricsCodeChanges(_Record["UsageMetricsCodeChanges"]):
    "Aggregated code change metrics"
    files_modified: list[str]
    files_modified_count: int
    lines_added: int
    lines_removed: int


@_record
class UsageMetricsModelMetric(_Record["UsageMetricsModelMetric"]):
    "Per-model usage metrics, including request counts/costs, token usage, nano-AI units, and per-token-type details."
    requests: UsageMetricsModelMetricRequests
    usage: UsageMetricsModelMetricUsage
    ai_credits_status: AiCreditsStatus | None = None
    cache_expires_at: datetime | None = None
    token_details: dict[str, UsageMetricsModelMetricTokenDetail] | None = None
    total_nano_aiu: float | None = None


@_record
class UsageMetricsModelMetricRequests(_Record["UsageMetricsModelMetricRequests"]):
    "Request count and cost metrics for this model"
    cost: float
    count: int


@_record
class UsageMetricsModelMetricTokenDetail(_Record["UsageMetricsModelMetricTokenDetail"]):
    "Per-model token-detail entry containing the accumulated token count for one token type."
    token_count: int


@_record
class UsageMetricsModelMetricUsage(_Record["UsageMetricsModelMetricUsage"]):
    "Token usage metrics for this model"
    cache_read_tokens: int
    cache_write_tokens: int
    input_tokens: int
    output_tokens: int
    reasoning_tokens: int | None = None


@_record
class UsageMetricsProviderModelMetric(_Record["UsageMetricsProviderModelMetric"]):
    "Usage for one recorded provider and model, without merging identical model IDs across providers."
    metrics: UsageMetricsModelMetric
    model_id: str | None
    provider: ModelProviderRef | None
    model_display_name: str | None = None


@_record
class UsageMetricsTokenDetail(_Record["UsageMetricsTokenDetail"]):
    "Session-wide token-detail entry containing the accumulated token count for one token type."
    token_count: int


@_record
class UserInputCompletedData(_Record["UserInputCompletedData"]):
    "User input request completion with the user's response"
    request_id: str
    answer: str | None = None
    was_freeform: bool | None = None
    attachments: list[UserInputImageAttachment] | None = None


@_record
class UserInputImageAttachment(_Record["UserInputImageAttachment"]):
    "An inline image supplied in an answer to a legacy ask_user request that advertises image support."
    data: str
    mime_type: str
    type: str
    description: str | None = None
    display_name: str | None = None


@_record
class UserInputImageAttachmentConstraints(_Record["UserInputImageAttachmentConstraints"]):
    "Runtime-advertised image support for a legacy ask_user request. Absent when the request cannot accept images."
    allowed_mime_types: list[str]
    max_bytes_per_image: int
    max_count: int


@_record
class UserInputRequestedData(_Record["UserInputRequestedData"]):
    "User input request notification with question and optional predefined choices"
    question: str
    request_id: str
    allow_freeform: bool | None = None
    choices: list[str] | None = None
    tool_call_id: str | None = None
    image_attachment_constraints: UserInputImageAttachmentConstraints | None = None


@_record
class UserMessageData(_Record["UserMessageData"]):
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


@_record
class UserToolSessionApprovalCommands(_Record["UserToolSessionApprovalCommands"]):
    "Session-scoped tool-approval rule for specific shell command identifiers."
    command_identifiers: list[str]
    kind: ClassVar[str] = "commands"


@_record
class UserToolSessionApprovalCustomTool(_Record["UserToolSessionApprovalCustomTool"]):
    "Session-scoped tool-approval rule for a custom tool, keyed by tool name."
    kind: ClassVar[str] = "custom-tool"
    tool_name: str


@_record
class UserToolSessionApprovalExtensionEnvAccess(_Record["UserToolSessionApprovalExtensionEnvAccess"]):
    "Session-scoped tool-approval rule for an extension's access to sensitive environment variables, keyed by extension name and the exact set of variable names."
    environment_variables: list[str]
    extension_name: str
    kind: ClassVar[str] = "extension-env-access"


@_record
class UserToolSessionApprovalExtensionLaunch(_Record["UserToolSessionApprovalExtensionLaunch"]):
    "Reusable launch approval for one source-qualified extension identity."
    extension_name: str
    kind: ClassVar[str] = "extension-launch"


@_record
class UserToolSessionApprovalExtensionManagement(_Record["UserToolSessionApprovalExtensionManagement"]):
    "Session-scoped tool-approval rule for extension-management operations, optionally narrowed by operation."
    kind: ClassVar[str] = "extension-management"
    operation: str | None = None


@_record
class UserToolSessionApprovalMcp(_Record["UserToolSessionApprovalMcp"]):
    "Session-scoped tool-approval rule for an MCP server tool, or all tools on the server when `toolName` is null."
    kind: ClassVar[str] = "mcp"
    server_name: str
    tool_name: str | None


@_record
class UserToolSessionApprovalMemory(_Record["UserToolSessionApprovalMemory"]):
    "Session-scoped tool-approval rule for writes to long-term memory."
    kind: ClassVar[str] = "memory"


@_record
class UserToolSessionApprovalRead(_Record["UserToolSessionApprovalRead"]):
    "Session-scoped tool-approval rule for read-only filesystem operations."
    kind: ClassVar[str] = "read"


@_record
class UserToolSessionApprovalWorkflow(_Record["UserToolSessionApprovalWorkflow"]):
    "Session-scoped workflow approval, optionally narrowed by approval key."
    kind: ClassVar[str] = "workflow"
    approval_key: str | None = None


@_record
class UserToolSessionApprovalWrite(_Record["UserToolSessionApprovalWrite"]):
    "Session-scoped tool-approval rule for filesystem write operations."
    kind: ClassVar[str] = "write"


@_record
class WorkflowPermissionPhase(_Record["WorkflowPermissionPhase"]):
    "A declared phase shown in a workflow permission prompt."
    title: str
    detail: str | None = None


@_record
class WorkingDirectoryContext(_Record["WorkingDirectoryContext"]):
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


class M365QuotaAcquisitionStatus(Enum):
    "Outcome of the quota request, independent of the service's access and capacity decisions."
    # A service quota observation was received.
    SUCCEEDED = "succeeded"
    # No service snapshot is available for this caller or surface.
    UNAVAILABLE = "unavailable"
    # Acquisition failed; inspect httpStatus/acquisitionError without inferring a business verdict.
    FAILED = "failed"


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


class QuotaDetailsProvider(Enum):
    "Quota information specific to the selected account's provider. discriminator"
    COPILOT = "copilot"
    M365 = "m365"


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


SessionEventData = SessionSandboxStateChangedData | IdeConnectionChangedData | IdeSelectionChangedData | IdeAddFileReferenceData | IdeElicitationCompleteData | SessionJournalLinkData | SessionStartData | SessionResumeData | SessionRemoteSteerableChangedData | SessionErrorData | SessionIdleData | SessionAutopilotStoppedData | SessionTitleChangedData | SessionScheduleCreatedData | SessionScheduleCancelledData | SessionScheduleRearmedData | SessionAutopilotObjectiveChangedData | SessionInfoData | SessionIndexedSearchData | SessionWarningData | SessionModelChangeData | SessionServiceTierChangedData | SessionModelDeselectedData | SessionAutoTierRecommendationData | SessionFeedbackNudgeData | SessionFusionFeedbackRequestedData | SessionFusionFeedbackCompletedData | SessionFusionFeedbackDetailSubmittedData | SessionAutoTierSwitchFailedData | SessionModeChangedData | SessionModeNoticeDeliveredData | SessionSessionLimitsChangedData | SessionPermissionsChangedData | SessionPlanChangedData | SessionTodosChangedData | SessionWorkspaceFileChangedData | SessionHandoffData | SessionTruncationData | SessionSnapshotRewindData | SessionShutdownData | SessionUsageCheckpointData | SessionSensitivityLabelObservationData | SessionContextChangedData | SessionUsageInfoData | SessionContextClearedData | SessionCompactionStartData | SessionCompactionSummarizedData | SessionCompactionCompleteData | SessionTaskCompleteData | SessionCompletionReceiptData | SessionFusionRouteStartedData | SessionFusionRouteFailedData | SessionFusionResolvedData | SessionFusionCompletedData | SessionPermissionRecoveryData | UserMessageData | PendingMessagesModifiedData | AssistantTurnStartData | AssistantTurnRetryData | AssistantServiceTierWaitData | AgentInterruptedData | AssistantIntentData | AssistantFusionPhaseStartedData | AssistantFusionPhaseActivityData | AssistantFusionPhaseCompletedData | AssistantFusionPhaseFailedData | AssistantServerToolProgressData | AssistantReasoningData | AssistantReasoningDeltaData | AssistantToolCallDeltaData | AssistantStreamingDeltaData | AssistantMessageData | AssistantMessageStartData | AssistantMessageDeltaData | AssistantTurnEndData | AssistantIdleData | AssistantUsageData | PromptCacheBreakData | ModelCallFailureData | ModelCallFinalResultData | ModelCallFinishedData | ModelCallStartData | AbortData | ToolUserRequestedData | ToolExecutionStartData | ToolShellOutputData | ToolExecutionProgressData | ToolExecutionCompleteData | ToolSearchActivatedData | SkillInvokedData | SkillInvokedRefData | SkillContextDeliveredData | SkillContextDeliveredRefData | SandboxDecisionData | SubagentStartedData | SubagentConfiguredData | SubagentCompletedData | SubagentFailedData | SubagentSelectedData | SubagentDeselectedData | HookStartData | HookEndData | HookProgressData | SessionBinaryAssetData | SystemMessageData | InstructionUpdateData | SystemNotificationData | PermissionRequestedData | PermissionCompletedData | PermissionCarriedForwardData | PermissionMessageAuthorizationData | PermissionMessageAuthorizationReadData | PermissionMessageAuthorizationDegradedData | PermissionAssentDetectedData | PermissionContextualAuthorizationData | UserInputRequestedData | UserInputCompletedData | ElicitationRequestedData | ElicitationCompletedData | SamplingRequestedData | SamplingCompletedData | McpOauthRequiredData | McpOauthCompletedData | McpOauthRecoveryCompletedData | McpHeadersRefreshRequiredData | McpHeadersRefreshCompletedData | SessionCustomNotificationData | UiEphemeralQueryData | ExternalToolRequestedData | ExternalToolCompletedData | CommandQueuedData | CommandExecuteData | CommandCompletedData | AutoModeSwitchRequestedData | AutoModeSwitchCompletedData | AutoModeRecoveryConsentRequestedData | AutoModeRecoveryConsentCompletedData | AutoModeRecoveryOutcomeData | SessionLimitsExhaustedRequestedData | SessionLimitsExhaustedCompletedData | SessionAutoModeResolvedData | SessionEscalatedData | SessionEscalationResetData | SessionManagedPluginProgressData | SessionManagedSettingsResolvedData | SessionManagedSettingsEnforcedData | CommandsChangedData | CapabilitiesChangedData | ExitPlanModeRequestedData | ExitPlanModeCompletedData | HumanResponseRecordedData | SessionToolsUpdatedData | SessionBackgroundTasksChangedData | WorkflowRunUpdatedData | WorkflowRunStartedData | WorkflowRunSettledData | SessionSkillsLoadedData | SessionCustomAgentsUpdatedData | SessionMcpServersLoadedData | SessionMcpServerStatusChangedData | SessionMcpServerToolsLoadedData | SessionMcpServerRemovedData | SessionMcpServerNeedsReconnectData | McpToolsListChangedData | McpResourcesListChangedData | McpPromptsListChangedData | SessionExtensionsLoadedData | SessionCanvasOpenedData | SessionCanvasRegistryChangedData | SessionCanvasClosedData | SessionCanvasUnavailableData | SessionCanvasRecordedData | SessionCanvasRemovedData | SessionExtensionsAttachmentsPushedData | McpAppToolCallCompleteData | NextActionPredictionChangedData | RawSessionEventData | Data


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


def _record_fields() -> dict[type, tuple[_Field, ...]]:
    standard = {
        "str": (from_str,),
        "bool": (from_bool,),
        "int": (from_int, to_int,),
        "float": (from_float, to_float,),
        "list[str]": (lambda x: from_list(from_str, x),),
        "list[Any]": (lambda x: from_list(lambda x: x, x),),
        "dict[str, str]": (lambda x: from_dict(from_str, x),),
        "dict[str, bool]": (lambda x: from_dict(from_bool, x),),
        "Any": (lambda x: x,),
    }
    overrides: dict[tuple[type, str], _Field] = {}

    def override(cls: type, spec: _Field) -> None:
        overrides[cls, spec[1]] = spec

    override(SessionSandboxStateChangedData, _required("sessionOverride", "session_override", lambda x: from_union([from_none, from_bool], x)))
    override(IdeSelectionChangedData, _required("selection", "selection", lambda x: from_union([from_none, IdeSelection.from_dict], x), lambda x: from_union([from_none, lambda x: to_class(IdeSelection, x)], x)))
    override(IdeFileReference, _required("selectedText", "selected_text", lambda x: from_union([from_none, from_str], x)))
    override(IdeFileReference, _required("selection", "selection", lambda x: from_union([from_none, IdeRange.from_dict], x), lambda x: from_union([from_none, lambda x: to_class(IdeRange, x)], x)))
    override(SessionStartData, _required("startTime", "start_time", from_datetime, to_datetime))
    override(SessionStartData, _omittable("providerRouting", "provider_routing", lambda x: x))
    override(SessionResumeData, _required("resumeTime", "resume_time", from_datetime, to_datetime))
    override(SessionResumeData, _omittable("providerRouting", "provider_routing", lambda x: x))
    override(SessionScheduleCreatedData, _optional("intervalMs", "interval", from_timedelta, to_timedelta_int))
    override(SessionInfoData, _optional("fusionNextDecision", "_fusion_next_decision", from_str))
    override(SessionInfoData, _optional("fusionNextToolCallId", "_fusion_next_tool_call_id", from_str))
    override(SessionInfoData, _omittable("providerRouting", "_provider_routing", lambda x: x))
    override(SessionInfoData, _optional("reasoningReplayRemovals", "_reasoning_replay_removals", lambda x: from_list(from_str, x)))
    override(SessionInfoData, _optional("responsesReasoning", "_responses_reasoning", ResponsesReasoning.from_dict, lambda x: to_class(ResponsesReasoning, x)))
    override(SessionModelChangeData, _omittable("providerRouting", "provider_routing", lambda x: x))
    override(SessionAutoTierSwitchFailedData, _required("requestedAutoTier", "requested_auto_tier", lambda x: from_union([from_none, lambda x: parse_enum(AutoTier, x)], x), lambda x: from_union([from_none, lambda x: to_enum(AutoTier, x)], x)))
    override(SessionSessionLimitsChangedData, _required("sessionLimits", "session_limits", lambda x: from_union([from_none, SessionLimitsConfig.from_dict], x), lambda x: from_union([from_none, lambda x: to_class(SessionLimitsConfig, x)], x)))
    override(SessionHandoffData, _required("handoffTime", "handoff_time", from_datetime, to_datetime))
    override(ShutdownModelMetric, _optional("tokenDetails", "token_details", lambda x: from_dict(ShutdownModelMetricTokenDetail.from_dict, x), lambda x: from_dict(lambda x: to_class(ShutdownModelMetricTokenDetail, x), x)))
    override(UsageMetricsModelMetric, _optional("cacheExpiresAt", "cache_expires_at", from_datetime, to_datetime))
    override(UsageMetricsModelMetric, _optional("tokenDetails", "token_details", lambda x: from_dict(UsageMetricsModelMetricTokenDetail.from_dict, x), lambda x: from_dict(lambda x: to_class(UsageMetricsModelMetricTokenDetail, x), x)))
    override(UsageMetricsAgentMetric, _required("modelMetrics", "model_metrics", lambda x: from_dict(UsageMetricsModelMetric.from_dict, x), lambda x: from_dict(lambda x: to_class(UsageMetricsModelMetric, x), x)))
    override(UsageMetricsAgentMetric, _required("totalApiDurationMs", "total_api_duration", from_timedelta, to_timedelta_int))
    override(UsageMetricsProviderModelMetric, _required("modelId", "model_id", lambda x: from_union([from_none, from_str], x)))
    override(UsageMetricsProviderModelMetric, _required("provider", "provider", lambda x: from_union([from_none, ModelProviderRef.from_dict], x), lambda x: from_union([from_none, lambda x: to_class(ModelProviderRef, x)], x)))
    override(UsageGetMetricsResult, _required("modelMetrics", "model_metrics", lambda x: from_dict(UsageMetricsModelMetric.from_dict, x), lambda x: from_dict(lambda x: to_class(UsageMetricsModelMetric, x), x)))
    override(UsageGetMetricsResult, _required("sessionStartTime", "session_start_time", from_datetime, to_datetime))
    override(UsageGetMetricsResult, _required("totalApiDurationMs", "total_api_duration", from_timedelta, to_timedelta_int))
    override(UsageGetMetricsResult, _optional("agentMetrics", "agent_metrics", lambda x: from_dict(UsageMetricsAgentMetric.from_dict, x), lambda x: from_dict(lambda x: to_class(UsageMetricsAgentMetric, x), x)))
    override(UsageGetMetricsResult, _optional("tokenDetails", "token_details", lambda x: from_dict(UsageMetricsTokenDetail.from_dict, x), lambda x: from_dict(lambda x: to_class(UsageMetricsTokenDetail, x), x)))
    override(ShutdownAgentMetric, _required("modelMetrics", "model_metrics", lambda x: from_dict(ShutdownModelMetric.from_dict, x), lambda x: from_dict(lambda x: to_class(ShutdownModelMetric, x), x)))
    override(ShutdownAgentMetric, _required("totalApiDurationMs", "total_api_duration", from_timedelta, to_timedelta_int))
    override(SessionShutdownData, _required("modelMetrics", "model_metrics", lambda x: from_dict(ShutdownModelMetric.from_dict, x), lambda x: from_dict(lambda x: to_class(ShutdownModelMetric, x), x)))
    override(SessionShutdownData, _required("totalApiDurationMs", "total_api_duration", from_timedelta, to_timedelta_int))
    override(SessionShutdownData, _optional("accountingSnapshot", "_accounting_snapshot", UsageGetMetricsResult.from_dict, lambda x: to_class(UsageGetMetricsResult, x)))
    override(SessionShutdownData, _optional("agentInvocationCounts", "_agent_invocation_counts", lambda x: from_dict(from_int, x), lambda x: from_dict(to_int, x)))
    override(SessionShutdownData, _optional("agentMetrics", "agent_metrics", lambda x: from_dict(ShutdownAgentMetric.from_dict, x), lambda x: from_dict(lambda x: to_class(ShutdownAgentMetric, x), x)))
    override(SessionShutdownData, _optional("tokenDetails", "token_details", lambda x: from_dict(ShutdownTokenDetail.from_dict, x), lambda x: from_dict(lambda x: to_class(ShutdownTokenDetail, x), x)))
    override(SessionShutdownData, _optional("toolUsageRequestIds", "_tool_usage_request_ids", lambda x: from_list(from_str, x)))
    override(SessionShutdownData, _optional("totalPremiumRequests", "_total_premium_requests", from_float, to_float))
    override(SessionShutdownData, _optional("usageAccountingWatermarks", "usage_accounting_watermarks", lambda x: from_dict(from_int, x), lambda x: from_dict(to_int, x)))
    override(_UsageCheckpointModelCacheState, _required("cacheExpiresAt", "cache_expires_at", from_datetime, to_datetime))
    override(_UsageCheckpointModelCacheState, _required("cacheTtlSeconds", "_cache_ttl_seconds", from_int, to_int))
    override(SessionUsageCheckpointData, _optional("accountingSnapshot", "_accounting_snapshot", UsageGetMetricsResult.from_dict, lambda x: to_class(UsageGetMetricsResult, x)))
    override(SessionUsageCheckpointData, _optional("agentInvocationCounts", "_agent_invocation_counts", lambda x: from_dict(from_int, x), lambda x: from_dict(to_int, x)))
    override(SessionUsageCheckpointData, _optional("modelCacheState", "_model_cache_state", lambda x: from_list(_UsageCheckpointModelCacheState.from_dict, x), lambda x: from_list(lambda x: to_class(_UsageCheckpointModelCacheState, x), x)))
    override(SessionUsageCheckpointData, _optional("promptCacheBreakState", "_prompt_cache_break_state", lambda x: from_list(lambda x: x, x)))
    override(SessionUsageCheckpointData, _optional("toolUsageRequestIds", "_tool_usage_request_ids", lambda x: from_list(from_str, x)))
    override(SessionUsageCheckpointData, _optional("totalPremiumRequests", "_total_premium_requests", from_float, to_float))
    override(SessionUsageCheckpointData, _optional("usageAccountingWatermarks", "usage_accounting_watermarks", lambda x: from_dict(from_int, x), lambda x: from_dict(to_int, x)))
    override(SessionCompactionStartData, _optional("execution", "_execution", from_str))
    override(SessionCompactionStartData, _optional("inputCollapsed", "_input_collapsed", from_bool))
    override(SessionCompactionStartData, _optional("rejectedRequestTokens", "_rejected_request_tokens", from_int, to_int))
    override(SessionCompactionStartData, _optional("rejectionKind", "_rejection_kind", from_str))
    override(SessionCompactionStartData, _optional("retainedInputMessages", "_retained_input_messages", from_int, to_int))
    override(_CompactionCompleteAttemptMetrics, _required("durationMs", "_duration", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteAttemptMetrics, _optional("admissionInputTokens", "_admission_input_tokens", from_float, to_float))
    override(_CompactionCompleteAttemptMetrics, _optional("admissionLimitTokens", "_admission_limit_tokens", from_float, to_float))
    override(_CompactionCompleteAttemptMetrics, _optional("admissionOutputReserveTokens", "_admission_output_reserve_tokens", from_float, to_float))
    override(_CompactionCompleteAttemptMetrics, _optional("applyDelayMs", "_apply_delay", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteAttemptMetrics, _optional("blockingWaitMs", "_blocking_wait", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteAttemptMetrics, _optional("cancelledRequestCount", "_cancelled_request_count", from_int, to_int))
    override(_CompactionCompleteAttemptMetrics, _optional("capacityRefreshOutcome", "_capacity_refresh_outcome", from_str))
    override(_CompactionCompleteAttemptMetrics, _optional("capacitySource", "_capacity_source", from_str))
    override(_CompactionCompleteAttemptMetrics, _optional("contextLimitOmittedToolOutputs", "_context_limit_omitted_tool_outputs", from_int, to_int))
    override(_CompactionCompleteAttemptMetrics, _optional("contextLimitShrinkCount", "_context_limit_shrink_count", from_int, to_int))
    override(_CompactionCompleteAttemptMetrics, _optional("deadlineLimitMs", "_deadline_limit", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteAttemptMetrics, _optional("deadlineOvershootMs", "_deadline_overshoot", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteAttemptMetrics, _optional("deadlinePolicy", "_deadline_policy", from_str))
    override(_CompactionCompleteAttemptMetrics, _optional("dispatchWaitMs", "_dispatch_wait", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteAttemptMetrics, _optional("failedRequestCount", "_failed_request_count", from_int, to_int))
    override(_CompactionCompleteAttemptMetrics, _optional("failedRequestInputTokensEstimate", "_failed_request_input_tokens_estimate", from_int, to_int))
    override(_CompactionCompleteAttemptMetrics, _optional("failureOperation", "_failure_operation", from_str))
    override(_CompactionCompleteAttemptMetrics, _optional("inferredContextLimitTokens", "_inferred_context_limit_tokens", from_float, to_float))
    override(_CompactionCompleteAttemptMetrics, _optional("lastRetryAfterMs", "_last_retry_after", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteAttemptMetrics, _optional("maxOutputTokens", "_max_output_tokens", from_float, to_float))
    override(_CompactionCompleteAttemptMetrics, _optional("requestedReasoningEffort", "_requested_reasoning_effort", from_str))
    override(_CompactionCompleteAttemptMetrics, _optional("retryWaitMs", "_retry_wait", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteAttemptMetrics, _optional("shrinkRemovedAttachments", "_shrink_removed_attachments", from_int, to_int))
    override(_CompactionCompleteAttemptMetrics, _optional("shrinkStrippedReasoning", "_shrink_stripped_reasoning", from_int, to_int))
    override(_CompactionCompleteAttemptMetrics, _optional("summarizerReasoningEffort", "_summarizer_reasoning_effort", from_str))
    override(_CompactionCompleteAttemptMetrics, _optional("summarizerSetupStage", "_summarizer_setup_stage", from_str))
    override(_CompactionCompleteAttemptMetrics, _optional("suspendedMs", "_suspended", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteAttemptMetrics, _optional("triggerThreshold", "_trigger_threshold", from_float, to_float))
    override(_CompactionCompleteCompactionTokensUsedCopilotUsage, _optional("model", "_model", from_str))
    override(_CompactionCompleteCompactionTokensUsedCopilotUsage, _optional("tokenDetails", "_token_details", lambda x: from_list(CompactionCompleteCompactionTokensUsedCopilotUsageTokenDetail.from_dict, x), lambda x: from_list(lambda x: to_class(CompactionCompleteCompactionTokensUsedCopilotUsageTokenDetail, x), x)))
    override(CompactionCompleteCompactionTokensUsed, _optional("copilotUsage", "_copilot_usage", _CompactionCompleteCompactionTokensUsedCopilotUsage.from_dict, lambda x: to_class(_CompactionCompleteCompactionTokensUsedCopilotUsage, x)))
    override(CompactionCompleteCompactionTokensUsed, _optional("duration", "duration", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteFailureDiagnostics, _optional("finishReason", "_finish_reason", from_str))
    override(_CompactionCompleteFailureDiagnostics, _optional("lastAttemptFailureReason", "_last_attempt_failure_reason", from_str))
    override(_CompactionCompleteFailureDiagnostics, _optional("providerErrorCode", "_provider_error_code", from_str))
    override(_CompactionCompleteFailureDiagnostics, _optional("transportErrorKind", "_transport_error_kind", from_str))
    override(_CompactionCompleteSummarizerProgress, _required("attemptCount", "_attempt_count", from_int, to_int))
    override(_CompactionCompleteSummarizerProgress, _required("durationMs", "_duration", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteSummarizerProgress, _required("outputEventCount", "_output_event_count", from_int, to_int))
    override(_CompactionCompleteSummarizerProgress, _required("streamEventCount", "_stream_event_count", from_int, to_int))
    override(_CompactionCompleteSummarizerProgress, _optional("answerChars", "_answer_chars", from_int, to_int))
    override(_CompactionCompleteSummarizerProgress, _optional("attemptAgeMs", "_attempt_age", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteSummarizerProgress, _optional("attemptSettled", "_attempt_settled", from_bool))
    override(_CompactionCompleteSummarizerProgress, _optional("idleMs", "_idle", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteSummarizerProgress, _optional("inputShrunk", "_input_shrunk", from_bool))
    override(_CompactionCompleteSummarizerProgress, _optional("inputTokensEstimate", "_input_tokens_estimate", from_int, to_int))
    override(_CompactionCompleteSummarizerProgress, _optional("maxOutputGapAfterAnswerMs", "_max_output_gap_after_answer", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteSummarizerProgress, _optional("maxOutputGapBeforeAnswerMs", "_max_output_gap_before_answer", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteSummarizerProgress, _optional("maxStreamEventGapMs", "_max_stream_event_gap", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteSummarizerProgress, _optional("reasoningChars", "_reasoning_chars", from_int, to_int))
    override(_CompactionCompleteSummarizerProgress, _optional("sinceLastOutputMs", "_since_last_output", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteSummarizerProgress, _optional("timeToFirstAnswerOutputMs", "_time_to_first_answer_output", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteSummarizerProgress, _optional("timeToFirstOutputMs", "_time_to_first_output", from_timedelta, to_timedelta_int))
    override(_CompactionCompleteSummarizerProgress, _optional("timeToFirstTokenMs", "_time_to_first_token", from_timedelta, to_timedelta_int))
    override(SessionCompactionCompleteData, _optional("activeWorkflowSummary", "_active_workflow_summary", from_str))
    override(SessionCompactionCompleteData, _optional("attemptMetrics", "_attempt_metrics", _CompactionCompleteAttemptMetrics.from_dict, lambda x: to_class(_CompactionCompleteAttemptMetrics, x)))
    override(SessionCompactionCompleteData, _optional("clientRequestId", "_client_request_id", from_str))
    override(SessionCompactionCompleteData, _optional("execution", "_execution", from_str))
    override(SessionCompactionCompleteData, _optional("failureDiagnostics", "_failure_diagnostics", _CompactionCompleteFailureDiagnostics.from_dict, lambda x: to_class(_CompactionCompleteFailureDiagnostics, x)))
    override(SessionCompactionCompleteData, _optional("reasoningPruned", "_reasoning_pruned", from_bool))
    override(SessionCompactionCompleteData, _optional("summarizerProgress", "_summarizer_progress", _CompactionCompleteSummarizerProgress.from_dict, lambda x: to_class(_CompactionCompleteSummarizerProgress, x)))
    override(SessionFusionResolvedData, _required("secondaryModel", "secondary_model", lambda x: from_union([from_none, from_str], x)))
    override(SessionFusionCompletedData, _required("degradedReason", "degraded_reason", lambda x: from_union([from_none, from_str], x)))
    override(SessionFusionCompletedData, _required("finalSourceModel", "final_source_model", lambda x: from_union([from_none, from_str], x)))
    override(SessionFusionCompletedData, _required("finalSourcePhaseId", "final_source_phase_id", lambda x: from_union([from_none, from_str], x)))
    override(AttachmentExtensionContext, _required("capturedAt", "captured_at", from_datetime, to_datetime))
    override(AttachmentExtensionContext, _omittable("payload", "payload", lambda x: x))
    override(ResponsesTextFormat, _omittable("format", "format", lambda x: x))
    override(ResponsesTextFormat, _omittable("initialFormat", "initial_format", lambda x: x))
    override(UserMessageData, _optional("agentAuthored", "_agent_authored", from_bool))
    override(UserMessageData, _optional("attachments", "attachments", lambda x: from_list(_load_Attachment, x), lambda x: from_list(lambda x: x.to_dict(), x)))
    override(AssistantTurnStartData, _optional("toolTurnBudget", "_tool_turn_budget", ToolTurnBudget.from_dict, lambda x: to_class(ToolTurnBudget, x)))
    override(AgentInterruptedData, _required("elapsedMs", "elapsed", from_timedelta, to_timedelta))
    override(AgentInterruptedData, _optional("outputTtftMs", "output_ttft", from_timedelta, to_timedelta))
    override(AssistantFusionPhaseCompletedData, _required("verdict", "verdict", lambda x: from_union([from_none, from_str], x)))
    override(AssistantFusionPhaseCompletedData, _omittable("projectionMessage", "_projection_message", lambda x: x))
    override(AssistantFusionPhaseCompletedData, _optional("projectionMode", "_projection_mode", lambda x: parse_enum(_FusionProjectionMode, x), lambda x: to_enum(_FusionProjectionMode, x)))
    override(AssistantFusionPhaseCompletedData, _optional("stagedTerminal", "_staged_terminal", _FusionStagedTerminal.from_dict, lambda x: to_class(_FusionStagedTerminal, x)))
    override(CitationReference, _optional("location", "location", _load_CitationLocation, lambda x: x.to_dict()))
    override(CitationReference, _omittable("providerMetadata", "provider_metadata", lambda x: x))
    override(AssistantMessageToolRequest, _omittable("arguments", "arguments", lambda x: x))
    override(AssistantUsageCopilotUsage, _optional("tokenDetails", "_token_details", lambda x: from_list(AssistantUsageCopilotUsageTokenDetail.from_dict, x), lambda x: from_list(lambda x: to_class(AssistantUsageCopilotUsageTokenDetail, x), x)))
    override(QuotaMeter, _required("percentRemaining", "percent_remaining", lambda x: from_union([from_none, from_float], x), lambda x: from_union([from_none, to_float], x)))
    override(Quota, _optional("details", "details", QuotaDetails.from_dict, lambda x: to_class(QuotaDetails, x)))
    override(_AssistantUsageQuotaSnapshot, _required("entitlementRequests", "_entitlement_requests", from_int, to_int))
    override(_AssistantUsageQuotaSnapshot, _required("isUnlimitedEntitlement", "_is_unlimited_entitlement", from_bool))
    override(_AssistantUsageQuotaSnapshot, _required("overage", "_overage", from_float, to_float))
    override(_AssistantUsageQuotaSnapshot, _required("overageAllowedWithExhaustedQuota", "_overage_allowed_with_exhausted_quota", from_bool))
    override(_AssistantUsageQuotaSnapshot, _required("remainingPercentage", "_remaining_percentage", from_float, to_float))
    override(_AssistantUsageQuotaSnapshot, _required("usageAllowedWithExhaustedQuota", "_usage_allowed_with_exhausted_quota", from_bool))
    override(_AssistantUsageQuotaSnapshot, _required("usedRequests", "_used_requests", from_int, to_int))
    override(_AssistantUsageQuotaSnapshot, _optional("hasQuota", "_has_quota", from_bool))
    override(_AssistantUsageQuotaSnapshot, _optional("overageEntitlement", "_overage_entitlement", from_float, to_float))
    override(_AssistantUsageQuotaSnapshot, _optional("resetDate", "_reset_date", from_datetime, to_datetime))
    override(_AssistantUsageQuotaSnapshot, _optional("tokenBasedBilling", "_token_based_billing", from_bool))
    override(AssistantUsageData, _optional("afterResume", "_after_resume", from_bool))
    override(AssistantUsageData, _optional("attemptIndex", "_attempt_index", from_int, to_int))
    override(AssistantUsageData, _optional("availableToolCount", "_available_tool_count", from_int, to_int))
    override(AssistantUsageData, _optional("cacheDetailsReported", "_cache_details_reported", from_bool))
    override(AssistantUsageData, _optional("cacheExpiresAt", "cache_expires_at", from_datetime, to_datetime))
    override(AssistantUsageData, _optional("cachePolicyTtlSeconds", "_cache_policy_ttl_seconds", from_int, to_int))
    override(AssistantUsageData, _optional("cacheTtlSeconds", "_cache_ttl_seconds", from_int, to_int))
    override(AssistantUsageData, _optional("customToolCallCount", "_custom_tool_call_count", from_int, to_int))
    override(AssistantUsageData, _optional("duration", "duration", from_timedelta, to_timedelta_int))
    override(AssistantUsageData, _optional("frontierSource", "_frontier_source", from_str))
    override(AssistantUsageData, _optional("instructionUpdateDeliveryId", "_instruction_update_delivery_id", from_str))
    override(AssistantUsageData, _optional("instructionUpdateLatestEventId", "_instruction_update_latest_event_id", from_str))
    override(AssistantUsageData, _optional("interTokenLatencyMs", "inter_token_latency", from_timedelta, to_timedelta))
    override(AssistantUsageData, _optional("logicalRequestId", "_logical_request_id", from_str))
    override(AssistantUsageData, _optional("numToolCalls", "_num_tool_calls", from_int, to_int))
    override(AssistantUsageData, _optional("orphanToolCallCount", "_orphan_tool_call_count", from_int, to_int))
    override(AssistantUsageData, _optional("outputTtftMs", "output_ttft", from_timedelta, to_timedelta))
    override(AssistantUsageData, _optional("promptCacheCreditsBucket", "_prompt_cache_credits_bucket", from_str))
    override(AssistantUsageData, _optional("promptCacheTtlReason", "_prompt_cache_ttl_reason", from_str))
    override(AssistantUsageData, _optional("providerType", "_provider_type", from_str))
    override(AssistantUsageData, _optional("quotaSnapshots", "_quota_snapshots", lambda x: from_dict(_AssistantUsageQuotaSnapshot.from_dict, x), lambda x: from_dict(lambda x: to_class(_AssistantUsageQuotaSnapshot, x), x)))
    override(AssistantUsageData, _optional("resumeGeneration", "_resume_generation", from_str))
    override(AssistantUsageData, _optional("retryIndex", "_retry_index", from_int, to_int))
    override(AssistantUsageData, _optional("routedAutoTier", "_routed_auto_tier", from_str))
    override(AssistantUsageData, _optional("thinkingDroppedBlocks", "_thinking_dropped_blocks", from_int, to_int))
    override(AssistantUsageData, _optional("thinkingDroppedReasons", "_thinking_dropped_reasons", lambda x: from_list(from_str, x)))
    override(AssistantUsageData, _optional("timeToFirstTokenMs", "time_to_first_token", from_timedelta, to_timedelta))
    override(AssistantUsageData, _optional("toolCounts", "_tool_counts", lambda x: from_dict(from_int, x), lambda x: from_dict(to_int, x)))
    override(AssistantUsageData, _optional("toolTokenCount", "_tool_token_count", from_int, to_int))
    override(AssistantUsageData, _optional("unmatchedToolResultCount", "_unmatched_tool_result_count", from_int, to_int))
    override(AssistantUsageData, _optional("websocketFallbackAfterMs", "websocket_fallback_after", from_timedelta, to_timedelta_int))
    override(PromptCacheBreakData, _omittable("afterRequest", "_after_request", lambda x: x))
    override(PromptCacheBreakData, _optional("agentName", "_agent_name", from_str))
    override(PromptCacheBreakData, _omittable("beforeRequest", "_before_request", lambda x: x))
    override(PromptCacheBreakData, _optional("cacheConfigChangedFields", "_cache_config_changed_fields", lambda x: from_list(from_str, x)))
    override(PromptCacheBreakData, _optional("excessTokens", "_excess_tokens", from_int, to_int))
    override(PromptCacheBreakData, _optional("modelFrom", "_model_from", from_str))
    override(PromptCacheBreakData, _optional("modelTo", "_model_to", from_str))
    override(PromptCacheBreakData, _optional("rewriteChangedFields", "_rewrite_changed_fields", lambda x: from_list(from_str, x)))
    override(PromptCacheBreakData, _optional("rewriteExplainsShortfall", "_rewrite_explains_shortfall", from_bool))
    override(PromptCacheBreakData, _optional("rewriteIndexExact", "_rewrite_index_exact", from_bool))
    override(PromptCacheBreakData, _optional("rewriteIndexLowerBound", "_rewrite_index_lower_bound", from_int, to_int))
    override(PromptCacheBreakData, _optional("rewriteIsInsertion", "_rewrite_is_insertion", from_bool))
    override(PromptCacheBreakData, _optional("rewriteMessageIndex", "_rewrite_message_index", from_int, to_int))
    override(PromptCacheBreakData, _optional("rewritePartKinds", "_rewrite_part_kinds", lambda x: from_list(from_str, x)))
    override(PromptCacheBreakData, _optional("rewritePreviousPartKinds", "_rewrite_previous_part_kinds", lambda x: from_list(from_str, x)))
    override(PromptCacheBreakData, _optional("rewriteRole", "_rewrite_role", from_str))
    override(PromptCacheBreakData, _optional("rewriteShape", "_rewrite_shape", from_str))
    override(PromptCacheBreakData, _optional("rewriteSource", "_rewrite_source", lambda x: from_list(from_str, x)))
    override(PromptCacheBreakData, _optional("rewriteTokenOffset", "_rewrite_token_offset", from_int, to_int))
    override(PromptCacheBreakData, _optional("systemSegmentsChanged", "_system_segments_changed", lambda x: from_list(from_str, x)))
    override(PromptCacheBreakData, _optional("toolsAdded", "_tools_added", lambda x: from_list(from_str, x)))
    override(PromptCacheBreakData, _optional("toolsAddedRaw", "_tools_added_raw", lambda x: from_list(from_str, x)))
    override(PromptCacheBreakData, _optional("toolsRedefined", "_tools_redefined", lambda x: from_list(from_str, x)))
    override(PromptCacheBreakData, _optional("toolsRedefinedParts", "_tools_redefined_parts", lambda x: from_list(from_str, x)))
    override(PromptCacheBreakData, _optional("toolsRedefinedRaw", "_tools_redefined_raw", lambda x: from_list(from_str, x)))
    override(PromptCacheBreakData, _optional("toolsRemoved", "_tools_removed", lambda x: from_list(from_str, x)))
    override(PromptCacheBreakData, _optional("toolsRemovedRaw", "_tools_removed_raw", lambda x: from_list(from_str, x)))
    override(PromptCacheBreakData, _optional("toolsReordered", "_tools_reordered", from_bool))
    override(ModelCallFailureData, _optional("durationMs", "duration", from_timedelta, to_timedelta_int))
    override(ModelCallFailureData, _optional("instructionUpdateDeliveryId", "_instruction_update_delivery_id", from_str))
    override(ModelCallFailureData, _optional("instructionUpdateLatestEventId", "_instruction_update_latest_event_id", from_str))
    override(ModelCallFailureData, _optional("productStateError", "_product_state_error", lambda x: parse_enum(_ModelCallProductStateError, x), lambda x: to_enum(_ModelCallProductStateError, x)))
    override(ModelCallFailureData, _optional("providerType", "_provider_type", from_str))
    override(ModelCallFailureData, _optional("quotaSnapshots", "_quota_snapshots", lambda x: from_dict(_AssistantUsageQuotaSnapshot.from_dict, x), lambda x: from_dict(lambda x: to_class(_AssistantUsageQuotaSnapshot, x), x)))
    override(ModelCallFailureData, _optional("responseIdsFromGitHub", "_response_ids_from_git_hub", from_bool))
    override(ModelCallFailureData, _optional("runtimeRequestId", "_runtime_request_id", from_str))
    override(ModelCallFailureData, _optional("websocketFallbackAfterMs", "websocket_fallback_after", from_timedelta, to_timedelta_int))
    override(ModelCallFinishedData, _required("dispatchDurationMs", "dispatch_duration", from_timedelta, to_timedelta))
    override(ModelCallStartData, _optional("previousResponseId", "_previous_response_id", from_str))
    override(ToolUserRequestedData, _omittable("arguments", "arguments", lambda x: x))
    override(ToolExecutionStartToolDescriptionMetaUI, _optional("visibility", "visibility", lambda x: from_list(lambda x: parse_enum(ToolExecutionStartToolDescriptionMetaUIVisibility, x), x), lambda x: from_list(lambda x: to_enum(ToolExecutionStartToolDescriptionMetaUIVisibility, x), x)))
    override(ToolExecutionStartToolDescription, _optional("_meta", "_meta", ToolExecutionStartToolDescriptionMeta.from_dict, lambda x: to_class(ToolExecutionStartToolDescriptionMeta, x)))
    override(ToolExecutionStartData, _omittable("arguments", "arguments", lambda x: x))
    override(ToolExecutionProgressData, _omittable("structuredContent", "structured_content", lambda x: x))
    override(PersistedBinaryImage, _optional("metadata", "metadata", lambda x: from_dict(lambda x: x, x)))
    override(OmittedBinaryResult, _optional("metadata", "metadata", lambda x: from_dict(lambda x: x, x)))
    override(BinaryAssetReference, _optional("metadata", "metadata", lambda x: from_dict(lambda x: x, x)))
    override(ToolExecutionCompleteContentResource, _required("resource", "resource", lambda x: from_union([EmbeddedTextResourceContents.from_dict, EmbeddedBlobResourceContents.from_dict], x), lambda x: from_union([lambda x: to_class(EmbeddedTextResourceContents, x), lambda x: to_class(EmbeddedBlobResourceContents, x)], x)))
    override(ToolExecutionCompleteUIResource, _optional("_meta", "_meta", ToolExecutionCompleteUIResourceMeta.from_dict, lambda x: to_class(ToolExecutionCompleteUIResourceMeta, x)))
    override(ToolExecutionCompleteResult, _optional("binaryResultsForLlm", "binary_results_for_llm", lambda x: from_list(lambda x: from_union([PersistedBinaryImage.from_dict, OmittedBinaryResult.from_dict, BinaryAssetReference.from_dict], x), x), lambda x: from_list(lambda x: from_union([lambda x: to_class(PersistedBinaryImage, x), lambda x: to_class(OmittedBinaryResult, x), lambda x: to_class(BinaryAssetReference, x)], x), x)))
    override(ToolExecutionCompleteResult, _optional("contents", "contents", lambda x: from_list(_load_ToolExecutionCompleteContent, x), lambda x: from_list(lambda x: x.to_dict(), x)))
    override(ToolExecutionCompleteResult, _omittable("mcpMeta", "mcp_meta", lambda x: x))
    override(ToolExecutionCompleteResult, _optional("mcpResultMeta", "mcp_result_meta", lambda x: from_dict(lambda x: x, x)))
    override(ToolExecutionCompleteResult, _omittable("structuredContent", "structured_content", lambda x: x))
    override(ToolExecutionCompleteToolDescriptionMetaUI, _optional("visibility", "visibility", lambda x: from_list(lambda x: parse_enum(ToolExecutionCompleteToolDescriptionMetaUIVisibility, x), x), lambda x: from_list(lambda x: to_enum(ToolExecutionCompleteToolDescriptionMetaUIVisibility, x), x)))
    override(ToolExecutionCompleteToolDescription, _optional("_meta", "_meta", ToolExecutionCompleteToolDescriptionMeta.from_dict, lambda x: to_class(ToolExecutionCompleteToolDescriptionMeta, x)))
    override(ToolExecutionUsage, _optional("quotaSnapshots", "_quota_snapshots", lambda x: from_dict(lambda x: x, x)))
    override(ToolExecutionCompleteData, _omittable("mcpMeta", "mcp_meta", lambda x: x))
    override(ToolExecutionCompleteData, _optional("toolTelemetry", "tool_telemetry", lambda x: from_dict(lambda x: x, x)))
    override(SkillInvokedData, _omittable("mcpMeta", "mcp_meta", lambda x: x))
    override(SkillInvokedData, _omittable("mcpOrigin", "mcp_origin", lambda x: x))
    override(SkillInvokedRefData, _omittable("mcpMeta", "mcp_meta", lambda x: x))
    override(SkillInvokedRefData, _omittable("mcpOrigin", "mcp_origin", lambda x: x))
    override(SubagentCompletedData, _optional("durationMs", "duration", from_timedelta, to_timedelta_int))
    override(SubagentFailedData, _optional("durationMs", "duration", from_timedelta, to_timedelta_int))
    override(SubagentSelectedData, _required("tools", "tools", lambda x: from_union([from_none, lambda x: from_list(from_str, x)], x)))
    override(HookStartData, _omittable("input", "input", lambda x: x))
    override(HookEndData, _omittable("output", "output", lambda x: x))
    override(SessionBinaryAssetData, _optional("metadata", "metadata", lambda x: from_dict(lambda x: x, x)))
    override(SystemMessageMetadata, _optional("variables", "variables", lambda x: from_dict(lambda x: x, x)))
    override(InstructionUpdateData, _optional("postInitial", "_post_initial", from_bool))
    override(SystemNotificationWorkflowCompleted, _omittable("failure", "failure", lambda x: x))
    override(SystemNotificationWorkflowCompleted, _optional("pauseInfo", "pause_info", SystemNotificationWorkflowPauseInfo.from_dict, lambda x: to_class(SystemNotificationWorkflowPauseInfo, x)))
    override(SystemNotificationUnclassified, _omittable("metadata", "metadata", lambda x: x))
    override(SystemNotificationData, _required("kind", "kind", _load_SystemNotification, lambda x: x.to_dict()))
    override(PermissionRequestMcp, _omittable("args", "args", lambda x: x))
    override(PermissionAssistedApproval, _optional("approvalRequiredCommandSegments", "approval_required_command_segments", lambda x: from_list(from_int, x), lambda x: from_list(to_int, x)))
    override(PermissionRequestCustomTool, _omittable("args", "args", lambda x: x))
    override(PermissionRequestHook, _omittable("toolArgs", "tool_args", lambda x: x))
    override(PermissionRequestWorkflow, _omittable("args", "args", lambda x: x))
    override(PermissionPromptRequestMcp, _omittable("args", "args", lambda x: x))
    override(PermissionPromptRequestCustomTool, _omittable("args", "args", lambda x: x))
    override(PermissionPromptRequestHook, _omittable("toolArgs", "tool_args", lambda x: x))
    override(PermissionPromptRequestWorkflow, _omittable("args", "args", lambda x: x))
    override(PermissionRequestedData, _required("permissionRequest", "permission_request", _load_PermissionRequest, lambda x: x.to_dict()))
    override(PermissionRequestedData, _optional("assistedApprovalAssessment", "assisted_approval_assessment", _load_AssistedApprovalAssessment, lambda x: x.to_dict()))
    override(PermissionRequestedData, _optional("promptRequest", "prompt_request", _load_PermissionPromptRequest, lambda x: x.to_dict()))
    override(PermissionRequestedData, _omittable("riskAssessment", "risk_assessment", lambda x: x))
    override(UserToolSessionApprovalMcp, _required("toolName", "tool_name", lambda x: from_union([from_none, from_str], x)))
    override(PermissionApprovedForSession, _required("approval", "approval", _load_UserToolSessionApproval, lambda x: x.to_dict()))
    override(PermissionApprovedForLocation, _required("approval", "approval", _load_UserToolSessionApproval, lambda x: x.to_dict()))
    override(PermissionRule, _required("argument", "argument", lambda x: from_union([from_none, from_str], x)))
    override(PermissionCompletedData, _required("result", "result", _load_PermissionResult, lambda x: x.to_dict()))
    override(PermissionMessageAuthorizationData, _omittable("world", "world", lambda x: x))
    override(ElicitationRequestedSchema, _required("properties", "properties", lambda x: from_dict(lambda x: x, x)))
    override(ElicitationRequestedData, _optional("_meta", "_meta", lambda x: from_dict(lambda x: x, x)))
    override(ElicitationCompletedData, _optional("content", "content", lambda x: from_dict(lambda x: x, x)))
    override(ElicitationCompletedData, _optional("_meta", "_meta", lambda x: from_dict(lambda x: x, x)))
    override(ExternalToolRequestedData, _omittable("arguments", "arguments", lambda x: x))
    override(ExternalToolRequestedData, _optional("hasHandler", "_has_handler", from_bool))
    override(SessionAutoModeResolvedData, _optional("categoryScores", "category_scores", lambda x: from_dict(from_float, x), lambda x: from_dict(to_float, x)))
    override(SessionEscalatedData, _optional("hydraScores", "hydra_scores", lambda x: from_dict(from_float, x), lambda x: from_dict(to_float, x)))
    override(ManagedPermissionsContext, _omittable("permissions", "permissions", lambda x: x))
    override(SessionManagedSettingsResolvedData, _omittable("settings", "settings", lambda x: x))
    override(ExitPlanModeRequestedData, _required("actions", "actions", lambda x: from_list(lambda x: parse_enum(ExitPlanModeAction, x), x), lambda x: from_list(lambda x: to_enum(ExitPlanModeAction, x), x)))
    override(HumanResponseRecordedData, _required("response", "response", HumanResponseRecordedResponse.from_dict, lambda x: to_class(HumanResponseRecordedResponse, x)))
    override(CustomAgentsUpdatedAgent, _required("tools", "tools", lambda x: from_union([from_none, lambda x: from_list(from_str, x)], x)))
    override(McpServerMetadata, _required("instructions", "instructions", lambda x: from_union([from_none, from_str], x)))
    override(SessionCanvasOpenedData, _omittable("input", "input", lambda x: x))
    override(CanvasRegistryChangedCanvasAction, _omittable("inputSchema", "input_schema", lambda x: x))
    override(CanvasRegistryChangedCanvas, _omittable("inputSchema", "input_schema", lambda x: x))
    override(SessionCanvasRecordedData, _omittable("input", "input", lambda x: x))
    override(SessionExtensionsAttachmentsPushedData, _required("attachments", "attachments", lambda x: from_list(_load_Attachment, x), lambda x: from_list(lambda x: x.to_dict(), x)))
    override(McpAppToolCallCompleteData, _optional("arguments", "arguments", lambda x: from_dict(lambda x: x, x)))
    override(McpAppToolCallCompleteData, _optional("result", "result", lambda x: from_dict(lambda x: x, x)))

    wire_order = {

    }

    def converters(annotation: str) -> tuple[_Convert, ...]:
        if (preset := standard.get(annotation)) is not None:
            return preset
        if annotation.startswith("list["):
            item = globals()[annotation[5:-1]]
            return lambda x: from_list(item.from_dict, x), lambda x: from_list(lambda v: to_class(item, v), x)
        model = globals()[annotation]
        if issubclass(model, Enum):
            return lambda x: parse_enum(model, x), lambda x: to_enum(model, x)
        return model.from_dict, lambda x: to_class(model, x)

    def bind(cls: type, name: str) -> _Field:
        annotation = cls.__annotations__[name]
        if annotation.startswith("ClassVar["):
            return name, name, True, None, standard["Any"][0]
        custom = overrides.get((cls, name))
        if custom is not None:
            return custom
        key = re.sub(r"_([a-z])", lambda match: match[1].upper(), name)
        if annotation.endswith(" | None"):
            return _optional(key, name, *converters(annotation.removesuffix(" | None")))
        return _required(key, name, *converters(annotation))

    return {
        cls: tuple(bind(cls, name) for name in wire_order.get(cls, cls.__annotations__))
        for cls in _records
    }


_fields = _record_fields()
del _records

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
    "CopilotQuotaSnapshot",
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
    "M365QuotaAcquisitionStatus",
    "M365QuotaSnapshot",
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
    "Quota",
    "QuotaDetails",
    "QuotaDetailsProvider",
    "QuotaMeter",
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
