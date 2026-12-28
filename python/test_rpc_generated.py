"""Tests for generated RPC method behavior."""

import json
import os
import subprocess
import sys
import time
import typing
from copy import deepcopy
from datetime import UTC, datetime, timedelta
from inspect import Parameter, signature
from unittest.mock import AsyncMock, Mock

import pytest
from dateutil.parser import ParserError, parse

from copilot._generated import rpc as generated_rpc
from copilot._generated import session_events as generated_events
from copilot._generated.rpc import (
    RPC,
    AhpConnectionSessionOptions,
    CustomizationReloadOutcome,
    CustomizationReloadStatus,
    CustomizationReloadSubsystem,
    FetchResponseMode,
    FetchSendResult,
    MetadataSnapshotCurrentMode,
    PlanSQLTodosRow,
    SessionMetadataSnapshot,
    ToolsApi,
    ToolsExecuteRequest,
    UsageGetMetricsResult,
    UserSettingsApplyTopKeyRequest,
    UserSettingsNormalizeRequest,
    UserSettingsProblemSource,
    UserSettingsProblemsRequest,
    UserSettingsSetRequest,
    UserSettingsValidateRequest,
    UserSettingsWriteAllIfUnchangedRequest,
    UserSettingsWriteAllRequest,
    UserSettingsWriteKeyRequest,
    _AgentGeneratedMetadata,
    _AgentMetadataGenerationRequest,
    _CatalogReleasableHandle,
    _CatalogReleasableHandleKind,
    _CatalogReleaseHandlesRequest,
    _InternalServerRpc,
    _InternalSessionRpc,
    _SettingsRedactValueForDisplayRequest,
    _UserSettingsBuildRuntimeRequest,
    _UserSettingsEditRequest,
    _UserSettingsLoadAndMergeRepoRequest,
    _UserSettingsMergeManagedAndUserParams,
    _UserSettingsMergeRepoValueParams,
    _UserSettingsUpdateRequest,
)
from copilot._jsonrpc import JsonRpcClient
from copilot.rpc import (
    Account,
    AccountGetQuotaRequest,
    AccountLogoutRequest,
    AuthInfoType,
    AuthValidationError,
    AutopilotObjectiveState,
    AutopilotObjectiveStatus,
    BuiltinToolInputSchemaType,
    CatalogInvalidRequestError,
    CommandsApi,
    CommandsInvokeRequest,
    CommandsRespondToQueuedCommandRequest,
    CopilotUserResponse,
    ExtensionSources,
    ExternalToolTextResultForLlm,
    HandlePendingToolCallRequest,
    HostDisposeRequest,
    HostEmptyResult,
    LocalSessionMetadataValue,
    MCPDiscoverRequest,
    MCPDiscoverResult,
    MCPGrantType,
    MCPSecretSaveRequest,
    MCPSerializableServerConfig,
    MCPServerConfigHTTP,
    MCPServerConfigLocal,
    MCPStartServerRequest,
    Model,
    ModelCapabilities,
    ModelsListRequest,
    ModelsListTokenPriceUnitsRequest,
    ModelSwitchConfirmation,
    PendingPermissionRequest,
    QueuedCommandHandled,
    QueuedCommandNotHandled,
    QuotaCachePolicy,
    RemoteControlStatusOff,
    RemoteControlStatusResult,
    RemoteSessionMetadataValue,
    RuntimeHostConfiguration,
    SandboxConfig,
    SandboxConfigSource,
    ServerRpc,
    SessionAuthStatus,
    SessionImportRequest,
    SessionLifecycleMode,
    SessionList,
    SessionModelList,
    SessionOpenOptions,
    SessionRpc,
    SessionSandboxResetSessionChoicesRequest,
    SessionsOpenHandoff,
    ShellBuildInteractiveEnvironmentRequest,
    ShellBuildInteractiveEnvironmentResult,
    SkillsDiscoverRequest,
    SlashCommandInfo,
    SlashCommandKind,
    SlashCommandTextResult,
    TaskAgentInfo,
    UIElicitationSchemaType,
    UISnapshot,
    UpdateSubagentSettingsRequest,
    UserSettingsLoadRepoResult,
    UserSettingsRepoHookSources,
    WorkflowAgentOptions,
)


@pytest.mark.parametrize("decode", [generated_rpc.from_datetime, generated_events.from_datetime])
@pytest.mark.parametrize(
    ("wire", "expected"),
    [
        ("2026-01-02T03:04:05.123Z", "2026-01-02T03:04:05.123000+00:00"),
        ("2024-02-29T23:59:59.000Z", "2024-02-29T23:59:59+00:00"),
        ("2026-01-02T03:04:05.123456+05:30", "2026-01-02T03:04:05.123456+05:30"),
        ("2026-01-02T03:04:05", "2026-01-02T03:04:05"),
        ("Fri, 02 Jan 2026 03:04:05 GMT", "2026-01-02T03:04:05+00:00"),
    ],
)
def test_generated_timestamps_preserve_precision_timezone_and_legacy_formats(
    decode, wire, expected
):
    assert decode(wire).isoformat() == expected


@pytest.mark.parametrize("decode", [generated_rpc.from_datetime, generated_events.from_datetime])
def test_generated_timestamps_keep_dateutil_utc_tzinfo(decode):
    wire = "2026-01-02T03:04:05.123Z"
    parsed = decode(wire)
    assert type(parsed.tzinfo) is type(parse(wire).tzinfo)
    assert type(decode(parsed.isoformat()).tzinfo) is type(parsed.tzinfo)


@pytest.mark.parametrize("decode", [generated_rpc.from_datetime, generated_events.from_datetime])
def test_generated_timestamps_match_dateutil_on_fixed_utc_host(decode, monkeypatch):
    for name, value in [
        ("tzname", ("UTC", "UTC")),
        ("daylight", 0),
        ("timezone", 0),
        ("altzone", 0),
    ]:
        monkeypatch.setattr(time, name, value)
    wire = "2026-01-02T03:04:05.123Z"
    parsed = decode(wire)
    assert type(parsed.tzinfo) is type(parse(wire).tzinfo)
    assert parsed == parse(wire)


def test_generated_timestamps_match_dateutil_across_dst_on_utc_named_host():
    # dateutil picks "Z"'s tzinfo per date on a host whose standard zone is named UTC, so the
    # simulated host must be in place before the generated modules are imported.
    code = (
        "import dateutil.parser, dateutil.tz, time, types\n"
        "from datetime import datetime, timezone\n"
        "time.tzname, time.daylight, time.timezone, time.altzone = ('UTC', 'BST'), 1, 0, -3600\n"
        "time.localtime = lambda ts: types.SimpleNamespace(\n"
        "    tm_isdst=int(4 <= datetime.fromtimestamp(ts, timezone.utc).month <= 10)\n"
        ")\n"
        "from copilot._generated import rpc, session_events\n"
        "from dateutil.parser import parse\n"
        "for wire in ['2026-01-02T03:04:05.123Z', '2026-07-02T03:04:05.123Z']:\n"
        "    for decode in (rpc.from_datetime, session_events.from_datetime):\n"
        "        got, want = decode(wire), parse(wire)\n"
        "        assert got == want and got.utcoffset() == want.utcoffset(), (wire, got, want)\n"
        "        assert got.tzname() == want.tzname(), (wire, got, want)\n"
    )
    result = subprocess.run(
        [sys.executable, "-c", code],
        env={**os.environ, "PYTHONPATH": os.pathsep.join(sys.path)},
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode == 0, result.stderr


@pytest.mark.parametrize("decode", [generated_rpc.from_datetime, generated_events.from_datetime])
@pytest.mark.parametrize(
    "wire",
    [
        "2026-02-30T03:04:05.123Z",
        "2026-01-02T03:04:60.123Z",
        "2026-01-02T24:00:00.000Z",
        "not-a-timestamp",
    ],
)
def test_generated_timestamps_preserve_invalid_date_errors(decode, wire):
    with pytest.raises(ParserError):
        decode(wire)


def test_model_switch_confirmation_preserves_positional_long_context_limit():
    confirmation = ModelSwitchConfirmation(100, 200, "target", 300)
    wire = {
        "currentTokens": 100,
        "targetLimit": 200,
        "targetModelDisplayName": "target",
        "longContextLimit": 300,
    }
    assert confirmation.to_dict() == wire

    wire["historyConversionModelDisplayName"] = "producer"
    confirmation = ModelSwitchConfirmation.from_dict(wire)
    assert confirmation.long_context_limit == 300
    assert confirmation.history_conversion_model_display_name == "producer"
    assert confirmation.to_dict() == wire


def test_workflow_agent_options_preserve_existing_positional_arguments():
    assert WorkflowAgentOptions(None, None, "run").to_dict() == {"label": "run"}

    schema = {"type": "object"}
    options = WorkflowAgentOptions("explore", None, "run", "model", "high", schema)
    assert options.to_dict() == {
        "agent": "explore",
        "label": "run",
        "model": "model",
        "reasoningEffort": "high",
        "schema": schema,
    }


def test_ahp_connection_session_options_keep_working_directory_positional():
    assert AhpConnectionSessionOptions(None, None, None, None, "/repo").to_dict() == {
        "workingDirectory": "/repo"
    }

    options = AhpConnectionSessionOptions(working_directory="/repo", session_id="root-session")
    assert options.to_dict() == {"sessionId": "root-session", "workingDirectory": "/repo"}
    assert AhpConnectionSessionOptions.from_dict(options.to_dict()) == options


@pytest.mark.parametrize(
    ("field", "value"),
    [
        ("session_mcp_get_third_party_policy_result", True),
        ("extensions_begin_process_shutdown_result", 2),
    ],
)
def test_rpc_additions_preserve_positional_arguments(field, value):
    parameters = signature(RPC).parameters
    old_positional = [
        name
        for name, parameter in parameters.items()
        if parameter.kind == Parameter.POSITIONAL_OR_KEYWORD and name != field
    ]
    values = [object() for _ in old_positional]
    rpc = RPC(*values, **{field: value})

    for name in (
        "session_mcp_external_client_exchange_result",
        "session_mcp_ide_state_result",
        "session_mcp_inspect_configuration_request",
    ):
        assert getattr(rpc, name) is values[old_positional.index(name)]
    assert getattr(rpc, field) == value
    assert parameters[field].kind == Parameter.KEYWORD_ONLY


def test_internal_logging_types_stay_outside_rpc_aggregate():
    # A required aggregate field would break RPC(...) and RPC.from_dict calls written before it.
    parameters = signature(RPC).parameters
    assert "file_log_ahp_path_result" not in parameters
    assert "runtime_log_forward_request" not in parameters
    assert generated_rpc._FileLogAhpPathResult.from_dict({"path": "ahp.log"}).path == "ahp.log"
    for name in ("FileLogAhpPathResult", "RuntimeLogForwardRequest"):
        assert name not in generated_rpc.__all__
        assert not hasattr(generated_rpc, name)


@pytest.mark.parametrize(
    ("field", "wire_name", "value", "expected"),
    [
        (
            "session_mcp_get_third_party_policy_result",
            "SessionMcpGetThirdPartyPolicyResult",
            False,
            False,
        ),
        ("extensions_begin_process_shutdown_result", "ExtensionsBeginProcessShutdownResult", 0, 0),
        ("models_host_auto_availability_result", "ModelsHostAutoAvailabilityResult", False, False),
        (
            "session_model_is_auto_available_for_picker_result",
            "SessionModelIsAutoAvailableForPickerResult",
            True,
            True,
        ),
        (
            "model_selection_snapshot",
            "ModelSelectionSnapshot",
            generated_rpc._ModelSelectionSnapshot([], "model"),
            {"catalog": [], "modelId": "model"},
        ),
        (
            "model_get_selection_policy_request",
            "ModelGetSelectionPolicyRequest",
            generated_rpc._ModelGetSelectionPolicyRequest(),
            {},
        ),
        (
            "session_model_get_selection_policy_request",
            "SessionModelGetSelectionPolicyRequest",
            generated_rpc._ModelGetSelectionPolicyRequest(
                generated_rpc._ModelSelectionSnapshot([], "m")
            ),
            {"snapshot": {"catalog": [], "modelId": "m"}},
        ),
        (
            "provider_context_resolve_request",
            "ProviderContextResolveRequest",
            generated_rpc._ProviderContextResolveRequest(False, environment={}),
            {"isExplicitSource": False, "environment": {}},
        ),
        (
            "provider_context_resolve_result",
            "ProviderContextResolveResult",
            generated_rpc._ProviderContextResolveResult(False, [], False, False, []),
            {
                "configured": False,
                "errors": [],
                "ghesCredentialsIgnoredOfflineOff": False,
                "isGhes": False,
                "warnings": [],
            },
        ),
        (
            "_agent_generated_metadata",
            "AgentGeneratedMetadata",
            _AgentGeneratedMetadata("d", "i", "n"),
            {"description": "d", "instructions": "i", "name": "n"},
        ),
        (
            "_agent_metadata_generation",
            "AgentMetadataGeneration",
            generated_rpc._AgentMetadataGeneration("id"),
            {"generationId": "id"},
        ),
        (
            "_agent_metadata_generation_request",
            "AgentMetadataGenerationRequest",
            _AgentMetadataGenerationRequest("id"),
            {"generationId": "id"},
        ),
        (
            "_agent_metadata_generation_result",
            "AgentMetadataGenerationResult",
            generated_rpc._AgentMetadataGenerationResultError("failed"),
            {"kind": "error", "message": "failed"},
        ),
        (
            "_agent_metadata_generation_result_error",
            "AgentMetadataGenerationResultError",
            generated_rpc._AgentMetadataGenerationResultError("failed"),
            {"kind": "error", "message": "failed"},
        ),
        (
            "_agent_metadata_generation_result_success",
            "AgentMetadataGenerationResultSuccess",
            generated_rpc._AgentMetadataGenerationResultSuccess(
                _AgentGeneratedMetadata("d", "i", "n")
            ),
            {"kind": "success", "agent": {"description": "d", "instructions": "i", "name": "n"}},
        ),
        (
            "_agent_metadata_model",
            "AgentMetadataModel",
            generated_rpc._AgentMetadataModel("id", "model"),
            {"id": "id", "name": "model"},
        ),
        (
            "_agent_start_metadata_generation_request",
            "AgentStartMetadataGenerationRequest",
            generated_rpc._AgentStartMetadataGenerationRequest(
                "d", [generated_rpc._AgentMetadataModel("id", "m")]
            ),
            {"description": "d", "availableModels": [{"id": "id", "name": "m"}]},
        ),
    ],
)
def test_rpc_optional_additions_serialization(monkeypatch, field, wire_name, value, expected):
    placeholder = object()

    def allow_placeholder(write):
        return lambda item: None if item is placeholder else write(item)

    monkeypatch.setitem(
        generated_rpc._fields,
        RPC,
        tuple(
            (key, name, required, read, allow_placeholder(write))
            for key, name, required, read, write in generated_rpc._fields[RPC]
        ),
    )

    positional_count = sum(
        parameter.kind == Parameter.POSITIONAL_OR_KEYWORD
        for parameter in signature(RPC).parameters.values()
    )
    arguments = [placeholder] * positional_count
    omitted = RPC(*arguments)
    present = RPC(*arguments, **{field: value})

    assert getattr(omitted, field) is None
    baseline = omitted.to_dict()
    assert wire_name not in baseline
    assert present.to_dict() == {**baseline, wire_name: expected}


def test_optional_collections_validate_nested_values(monkeypatch):
    request = generated_rpc._AgentStartMetadataGenerationRequest("d")
    event = generated_events.AssistantMessageServerTools("provider")
    assert request.to_dict() == {"description": "d"}
    assert event.to_dict() == {"provider": "provider"}
    request.available_models = []
    event.function_call_namespaces = {"call": ""}
    assert request.to_dict() == {"description": "d", "availableModels": []}
    assert event.to_dict() == {"provider": "provider", "functionCallNamespaces": {"call": ""}}
    monkeypatch.setattr(request, "available_models", [{"id": "id", "name": "m"}])
    monkeypatch.setattr(event, "function_call_namespaces", {"call": False})
    with pytest.raises(AssertionError):
        request.to_dict()
    with pytest.raises(AssertionError):
        event.to_dict()


def test_wire_lists_validate_members_without_restricting_opaque_values():
    wire = {"field": "category", "selectedOptions": ["", "other"]}
    answer = generated_events.NextActionSuggestionAnswerField.from_dict(wire)
    assert answer.selected_options == ["", "other"]
    assert answer.to_dict() == wire
    with pytest.raises(AssertionError):
        generated_events.NextActionSuggestionAnswerField.from_dict({"selectedOptions": [False]})

    registration = generated_rpc.CanvasProviderRegisterRequest.from_dict(
        {"canvases": [], "connectionId": "provider", "info": [False, None, {"value": 1}]}
    )
    assert registration.to_dict()["info"] == [False, None, {"value": 1}]


def test_managed_operations_decode_typed_list_members_and_reject_unrelated_url_kinds(monkeypatch):
    wire = {
        "context": {"failClosed": False},
        "operations": [{"kind": "url", "url": "https://example.com"}],
    }
    request = generated_rpc.ManagedPermissionsEvaluateRequest.from_dict(wire)
    (operation,) = request.operations
    assert isinstance(operation, generated_rpc.ManagedPermissionOperation)
    assert operation.kind is generated_rpc.ManagedPermissionOperationKind.URL
    assert request.to_dict() == wire
    with pytest.raises(AssertionError):
        generated_rpc.ManagedPermissionsEvaluateRequest.from_dict({**wire, "operations": [None]})
    monkeypatch.setattr(operation, "kind", generated_rpc.MCPServerCardURLKind.URL)
    with pytest.raises(AssertionError):
        request.to_dict()


def test_empty_callback_options_are_distinct_from_absent_options():
    request = generated_rpc.NetworkSetProviderRequest.from_dict({"resolveProxy": {}})
    assert isinstance(request.resolve_proxy, generated_rpc.NetworkResolveProxyOptions)
    assert request.authenticate_basic is None
    assert request.to_dict() == {"resolveProxy": {}}


def test_assistant_tool_requests_keep_nested_caller_and_enum_identity():
    tool = {
        "name": "edit",
        "toolCallId": "child",
        "type": "custom",
        "caller": {"callerId": "parent", "type": "program"},
    }
    wire = {"content": "", "messageId": "msg", "toolRequests": [tool]}
    message = generated_events.AssistantMessageData.from_dict(wire)
    assert message.tool_requests is not None
    (request,) = message.tool_requests
    assert request.type is generated_events.AssistantMessageToolRequestType.CUSTOM
    assert request.caller is not None
    assert request.caller.type is generated_events.AssistantMessageToolRequestCallerType.PROGRAM
    assert message.to_dict() == wire
    with pytest.raises(AssertionError):
        generated_events.AssistantMessageToolRequest.from_dict({**tool, "type": "program"})


def test_rpc_internal_model_list_types_stay_out_of_public_surface():
    prefixes = (
        "model_enable_policy_",
        "model_list_watch_",
        "session_model_enable_policy_",
        "session_model_list_watch_",
    )
    assert not [name for name in signature(RPC).parameters if name.startswith(prefixes)]
    assert not [
        name
        for name in vars(generated_rpc)
        if name.startswith(
            (
                "ModelEnablePolicy",
                "ModelListWatch",
                "SessionModelEnablePolicy",
                "SessionModelListWatch",
            )
        )
    ]
    assert generated_rpc._ModelListWatchOutcome is not None


def test_extension_sources_preserve_existing_positional_arguments():
    assert ExtensionSources(None, None, False).to_dict() == {"user": False}


def test_optional_scalars_preserve_falsy_values_and_private_wire_names():
    request = generated_rpc.SendMessagesRequest(
        [], client_turn_id="", max_tool_turns=0, prepend=False, _send_admission_id="admit"
    )
    wire = request.to_dict()
    assert list(wire.items()) == [
        ("messages", []),
        ("clientTurnId", ""),
        ("maxToolTurns", 0),
        ("prepend", False),
        ("sendAdmissionId", "admit"),
    ]
    assert generated_rpc.SendMessagesRequest.from_dict(wire) == request
    assert generated_rpc.LspProbeExitStatus().to_dict() == {"code": None, "signal": None}
    assert generated_events.SessionIdleData(aborted=False).to_dict()["aborted"] is False


def test_omitted_scalars_skip_conversion_but_present_values_are_validated(monkeypatch):
    encode = Mock(wraps=generated_rpc.from_str)
    monkeypatch.setattr(generated_rpc, "from_str", encode)
    assert AccountGetQuotaRequest().to_dict() == {}
    encode.assert_not_called()
    request = AccountGetQuotaRequest.from_dict({"accountId": "account"})
    assert request.to_dict() == {"accountId": "account"}
    monkeypatch.setattr(request, "account_id", False)
    with pytest.raises(AssertionError):
        request.to_dict()


def test_optional_event_durations_use_their_wire_units():
    event = generated_events.AgentInterruptedData(
        generated_events.AgentInterruptedActivity.MODEL_CALL, timedelta(seconds=1), 1
    )
    assert "outputTtftMs" not in event.to_dict()
    event.output_ttft = timedelta(microseconds=1500)
    assert event.to_dict()["outputTtftMs"] == 1.5
    schedule = generated_events.SessionScheduleCreatedData(1, "prompt", interval=timedelta())
    interval = schedule.to_dict()["intervalMs"]
    assert type(interval) is int and interval == 0


def test_skill_command_identity_preserves_wire_order():
    skill = generated_rpc.Skill(
        "description", True, "test", generated_rpc.SkillSource.SDK, True, path="", is_command=False
    )
    assert list(skill.to_dict().items())[-2:] == [("isCommand", False), ("path", "")]


def test_ui_snapshot_preserves_existing_positional_arguments():
    snapshot = UISnapshot(
        False,
        0,
        [],
        [],
        [],
        False,
        [],
        [],
        [],
        False,
        None,
        None,
        None,
        None,
        None,
        None,
        {"assistant.message": 2},
        7,
    )

    assert snapshot.plugin_activation_policy is None
    assert snapshot.plugin_activation_snapshot is None
    assert snapshot.primary_event_counts == {"assistant.message": 2}
    assert snapshot.working_directory_revision == 7
    assert snapshot.metadata is None
    assert snapshot.to_dict()["primaryEventCounts"] == {"assistant.message": 2}
    assert snapshot.to_dict()["workingDirectoryRevision"] == 7
    timestamp = datetime(2026, 1, 1, tzinfo=UTC)
    snapshot.metadata = SessionMetadataSnapshot(
        False, MetadataSnapshotCurrentMode.INTERACTIVE, False, timestamp, "id", timestamp, "/work"
    )
    snapshot.plugin_activation_policy = generated_rpc.UIPluginActivationPolicy(
        [], False, generated_rpc.UIPluginTrustContext("workspace")
    )
    snapshot.plugin_activation_snapshot = generated_rpc.UIPluginActivationSnapshot(
        generated_rpc.UIPluginActivationContext("/work", "/work", "/settings", True, "user"),
        "fingerprint",
        [],
        [],
        [],
    )
    assert list(snapshot.to_dict()) == [
        "agentTurnActive",
        "initializingServiceCount",
        "pendingElicitationRequests",
        "pendingExitPlanModeRequests",
        "pendingUserInputRequests",
        "processing",
        "serviceTasks",
        "sidekickBackgroundTasks",
        "startupPrompts",
        "supportsMcpApps",
        "metadata",
        "pluginActivationPolicy",
        "pluginActivationSnapshot",
        "primaryEventCounts",
        "workingDirectoryRevision",
    ]


def test_utility_model_fields_preserve_existing_positional_arguments():
    model = Model(ModelCapabilities(), "gpt", "GPT", *([None] * 10), "openai")
    assert model.vendor == "openai"
    assert model.utility is None

    for request_type in (ModelsListRequest, ModelsListTokenPriceUnitsRequest):
        assert request_type(None, "account", True).to_dict() == {
            "selectionId": "account",
            "streamerMode": True,
        }


def test_session_metadata_snapshot_preserves_positional_client_name():
    timestamp = datetime(2026, 1, 1, tzinfo=UTC)
    snapshot = SessionMetadataSnapshot(
        False,
        MetadataSnapshotCurrentMode.INTERACTIVE,
        False,
        timestamp,
        "session",
        timestamp,
        "/work",
        "client",
    )

    assert snapshot.client_name == "client"
    assert snapshot.authoritative_workspace_trust is None


def test_skill_discovery_preserves_positional_arguments_with_preview_options():
    request = SkillsDiscoverRequest(
        True,
        ["/ignored"],
        ["/project"],
        ["/custom"],
        config_dir="/config",
        home_directory="/home",
    )

    assert request.to_dict() == {
        "excludeHostSkills": True,
        "ignoredSkillsLocations": ["/ignored"],
        "projectPaths": ["/project"],
        "skillDirectories": ["/custom"],
        "configDir": "/config",
        "homeDirectory": "/home",
    }


def test_skill_discovery_paths_new_fields_are_keyword_only():
    from copilot._generated.rpc import SkillsGetDiscoveryPathsRequest

    request = SkillsGetDiscoveryPathsRequest(
        True, ["/ignored"], ["/project"], ["/custom"], config_dir="/config"
    )

    assert request.to_dict() == {
        "configDir": "/config",
        "excludeHostSkills": True,
        "ignoredSkillsLocations": ["/ignored"],
        "projectPaths": ["/project"],
        "skillDirectories": ["/custom"],
    }
    with pytest.raises(TypeError):
        SkillsGetDiscoveryPathsRequest(True, ["/ignored"], ["/project"], ["/custom"], "/config")


def test_session_open_interaction_preserves_positional_arguments():
    options = generated_rpc.SessionOpenInteractionOptions(False, True)
    assert options.to_dict() == {
        "askUserDisabled": False,
        "runningInInteractiveMode": True,
    }

    opted_in = generated_rpc.SessionOpenInteractionOptions(
        False, True, request_fusion_feedback=True
    )
    assert opted_in.to_dict() == {
        "askUserDisabled": False,
        "runningInInteractiveMode": True,
        "requestFusionFeedback": True,
    }


def test_event_log_reads_keep_positional_cursors_with_binary_references():
    from copilot._generated.rpc import (
        EventLogReadRequest,
        EventsBinaryReferences,
        SessionsReadPersistedEventsRequest,
    )

    persisted = SessionsReadPersistedEventsRequest(
        "session", "cursor", binary_references=EventsBinaryReferences.KEEP
    )
    assert persisted.to_dict() == {
        "sessionId": "session",
        "cursor": "cursor",
        "binaryReferences": "keep",
    }
    assert EventLogReadRequest(None, None, "cursor").to_dict() == {"cursor": "cursor"}


def test_existing_requests_keep_every_positional_field_despite_legacy_metadata():
    from copilot._generated.rpc import SandboxConfigUserPolicySeatbelt

    discover = MCPDiscoverRequest(True, False, None, ["/plugins"], "/work")
    assert discover.include_configuration is True
    assert discover.include_effective_source is False
    assert discover.plugin_directories == ["/plugins"]
    assert discover.working_directory == "/work"

    seatbelt = SandboxConfigUserPolicySeatbelt(["com.apple.example"], True)
    assert seatbelt.extra_mach_lookups == ["com.apple.example"]
    assert seatbelt.keychain_access is True


def test_settings_problems_preserves_positional_sources():
    source = UserSettingsProblemSource(file_path="/settings.json", kind="user", label="User")
    sources = [{"filePath": "/settings.json", "kind": "user", "label": "User"}]

    assert UserSettingsProblemsRequest([source]).to_dict() == {"sources": sources}
    payload = {"sources": sources, "allowHttpAuthHooks": False, "allowLocalhostHooks": True}
    request = UserSettingsProblemsRequest(
        [source], allow_http_auth_hooks=False, allow_localhost_hooks=True
    )
    assert request.to_dict() == payload
    assert UserSettingsProblemsRequest.from_dict(payload).to_dict() == payload


def test_repository_settings_result_preserves_positional_arguments():
    settings = {"example": "value"}
    legacy = UserSettingsLoadRepoResult(settings, "warning")
    assert legacy.to_dict() == {"settings": settings, "warning": "warning"}

    sources = UserSettingsRepoHookSources(["/repo/.github/hooks"], True)
    extended = UserSettingsLoadRepoResult(settings, "warning", hook_sources=sources)
    payload = {
        "settings": settings,
        "warning": "warning",
        "hookSources": {"directories": ["/repo/.github/hooks"], "hasInlineHooks": True},
    }
    assert extended.to_dict() == payload
    assert UserSettingsLoadRepoResult.from_dict(payload) == extended


def test_session_import_preserves_positional_arguments():
    request = SessionImportRequest(
        "/workspace", "/source.jsonl", "{}", True, "Imported", "/project"
    )
    assert request.to_dict() == {
        "defaultWorkingDirectory": "/workspace",
        "inputPath": "/source.jsonl",
        "jsonl": "{}",
        "dryRun": True,
        "name": "Imported",
        "workingDirectory": "/project",
    }


def test_session_open_options_preserve_positional_working_directory():
    options = SessionOpenOptions(*([None] * 34), "/workspace")
    assert options.to_dict() == {"workingDirectory": "/workspace"}


def test_open_canvas_additions_preserve_positional_arguments():
    matcher = generated_rpc.GrantMatcher(
        generated_rpc.GrantMatcherKind.SHELL_PROGRAMS,
        *([None] * 8),
        ["git"],
    )
    assert matcher.to_dict() == {"kind": "shell_programs", "programs": ["git"]}

    caps = generated_rpc.PermissionsCapabilities(True, False, True, False, True, False)
    assert caps.to_dict() == {
        "assistedApproval": True,
        "bypassPermissions": False,
        "authorityGrants": True,
        "boundTargets": False,
        "delegatedUserMessages": True,
        "hostPolicyPreCheck": False,
    }


def test_session_handoff_preserves_positional_options():
    metadata = RemoteSessionMetadataValue.from_dict(
        {
            "sessionId": "remote",
            "startTime": "2026-07-26T11:00:00.000Z",
            "modifiedTime": "2026-07-26T11:05:00.000Z",
            "isRemote": True,
            "remoteSessionIds": ["remote"],
            "repository": {"owner": "github", "name": "copilot-sdk", "branch": "main"},
        }
    )
    handoff = SessionsOpenHandoff(
        metadata, None, None, SessionOpenOptions(working_directory="/workspace")
    )
    wire = handoff.to_dict()
    assert wire["options"] == {"workingDirectory": "/workspace"}
    assert "onProgress" not in wire
    wire["callbackId"] = "handoff-callback"
    assert SessionsOpenHandoff.from_dict(wire).to_dict() == wire


def test_new_session_rpc_fields_preserve_wire_names():
    import_payload = {
        "defaultWorkingDirectory": "/workspace",
        "inputPath": "/source.jsonl",
        "jsonl": "{}",
        "clientKind": "cli",
        "clientName": "Copilot CLI",
    }
    assert SessionImportRequest.from_dict(import_payload).to_dict() == import_payload

    options = SessionOpenOptions(session_lifecycle_mode=SessionLifecycleMode.PER_TURN)
    assert options.to_dict() == {"sessionLifecycleMode": "per-turn"}


@pytest.mark.asyncio
async def test_pending_tool_result_preserves_existing_positional_arguments():
    client = Mock(request=AsyncMock(return_value={"success": True}))
    result = ExternalToolTextResultForLlm(
        "large output", None, None, None, "success", "log", ["view"], {"source": "test"}
    )
    expected = {
        "textResultForLlm": "large output",
        "resultType": "success",
        "sessionLog": "log",
        "toolReferences": ["view"],
        "toolTelemetry": {"source": "test"},
    }

    await SessionRpc(client, "tools-session").tools.handle_pending_tool_call(
        HandlePendingToolCallRequest(request_id="request-1", result=result)
    )

    client.request.assert_awaited_once_with(
        "session.tools.handlePendingToolCall",
        {"sessionId": "tools-session", "requestId": "request-1", "result": expected},
    )
    expected["skipLargeOutputProcessing"] = True
    decoded = ExternalToolTextResultForLlm.from_dict(expected)
    assert decoded.tool_references == ["view"]
    assert decoded.tool_telemetry == {"source": "test"}
    assert decoded.skip_large_output_processing is True
    assert decoded.to_dict() == expected


@pytest.mark.parametrize("model", [MCPDiscoverRequest, MCPDiscoverResult])
def test_mcp_discovery_repr_redacts_configuration_without_changing_wire(model):
    configuration = {
        "type": "http",
        "url": "https://example.com/mcp",
        "env": {"TOKEN": "fake-discovery-token"},
        "headers": {"Authorization": "Bearer fake-discovery-authorization"},
    }
    if model is MCPDiscoverRequest:
        wire = {
            "includeConfiguration": True,
            "options": {
                "additionalConfig": [json.dumps({"mcpServers": {"configured": configuration}})],
                "disabledServers": ["disabled"],
            },
        }
    else:
        wire = {
            "servers": [
                {
                    "name": "configured",
                    "source": "user",
                    "enabled": True,
                    "configuration": configuration,
                }
            ],
            "diagnostics": [],
        }
    value = model.from_dict(wire)

    diagnostic = repr(value)
    assert "fake-discovery-token" not in diagnostic
    assert "fake-discovery-authorization" not in diagnostic
    assert ("disabled" if model is MCPDiscoverRequest else "configured") in diagnostic
    assert value.to_dict() == wire


def test_mcp_secret_save_repr_hides_credential_without_changing_wire():
    wire = {"secretId": "server/key", "value": "synthetic-mcp-credential"}
    request = MCPSecretSaveRequest.from_dict(wire)

    assert wire["value"] not in repr(request)
    assert wire["secretId"] in repr(request)
    assert request.to_dict() == wire


@pytest.mark.asyncio
@pytest.mark.parametrize("integer", [2**64 + 1])
@pytest.mark.parametrize(
    "method,request_type,arguments,field",
    [
        ("set", UserSettingsSetRequest, {}, "settings"),
        ("_update", _UserSettingsUpdateRequest, {"key": "statusLine"}, "value"),
        ("_write_all", UserSettingsWriteAllRequest, {}, "settings"),
        (
            "_write_all_if_unchanged",
            UserSettingsWriteAllIfUnchangedRequest,
            {"expectedFileText": "{}\n"},
            "settings",
        ),
        ("_write_key", UserSettingsWriteKeyRequest, {"key": "statusLine"}, "value"),
        (
            "_apply_top_key",
            UserSettingsApplyTopKeyRequest,
            {"canonicalPath": ["statusLine"], "topKey": "statusLine"},
            "value",
        ),
        (
            "_edit",
            _UserSettingsEditRequest,
            {"canonicalPath": ["statusLine", "padding"], "operation": "set"},
            "value",
        ),
        ("_normalize", UserSettingsNormalizeRequest, {}, "settings"),
        ("_validate", UserSettingsValidateRequest, {"topKey": "statusLine"}, "value"),
        (
            "_build_runtime",
            _UserSettingsBuildRuntimeRequest,
            {"environment": {}, "platform": "linux", "workingDirectory": "/workspace"},
            "overrides",
        ),
        (
            "_load_and_merge_repo",
            _UserSettingsLoadAndMergeRepoRequest,
            {"repoRoot": "/workspace"},
            "userSettings",
        ),
        (
            "_merge_managed_and_user",
            _UserSettingsMergeManagedAndUserParams,
            {"managed": {}},
            "user",
        ),
        (
            "_merge_repo_value",
            _UserSettingsMergeRepoValueParams,
            {"repoSettings": {}},
            "userSettings",
        ),
        ("_diagnose_problems", UserSettingsProblemsRequest, {}, "sources"),
        (
            "_redact_value_for_display",
            _SettingsRedactValueForDisplayRequest,
            {"basePath": []},
            "value",
        ),
    ],
)
async def test_settings_inputs_reject_oversized_integers(
    method, request_type, arguments, field, integer
):
    client = Mock(
        request=AsyncMock(side_effect=AssertionError("An oversized integer reached the transport"))
    )
    value = integer if method == "_edit" else {"nested": [integer]}
    if method == "_diagnose_problems":
        value = [{"filePath": "/settings.json", "kind": "user", "label": "User", "config": value}]
    payload = {**arguments, field: value}
    params = request_type.from_dict(payload)
    if method == "set":
        api = ServerRpc(client).user.settings
    elif method == "_redact_value_for_display":
        api = _InternalServerRpc(client).settings
    else:
        api = _InternalServerRpc(client).user.settings

    with pytest.raises(ValueError, match="integer.*range"):
        await getattr(api, method)(params)

    client.request.assert_not_awaited()
    assert params.to_dict() == payload


@pytest.mark.asyncio
async def test_settings_set_preserves_supported_values_and_caller_objects():
    client = Mock(request=AsyncMock())
    shared = [-(2**63), 2**64 - 1, 1e20, "-9223372036854775809", None, True]
    value = {"first": shared, "second": shared, "tuple": (1e20,)}
    params = UserSettingsSetRequest(settings=value)

    await ServerRpc(client).user.settings.set(params)

    client.request.assert_awaited_once_with("user.settings.set", {"settings": value})
    assert params.settings is value
    assert value["first"] is shared
    assert value["second"] is shared
    assert value["tuple"] == (1e20,)


@pytest.mark.asyncio
@pytest.mark.parametrize("integer", [-(2**63) - 1, 2**64])
async def test_settings_update_rejects_oversized_condition_integers(integer):
    client = Mock(request=AsyncMock(return_value={"value": {}}))
    conditions = {"nested": [{"padding": integer}]}
    params = _UserSettingsUpdateRequest(
        key="statusLine", value={"command": "echo after"}, if_fields_match=conditions
    )

    with pytest.raises(ValueError, match="integer.*range"):
        await _InternalServerRpc(client).user.settings._update(params)

    client.request.assert_not_awaited()
    assert params.if_fields_match == {"nested": [{"padding": integer}]}


@pytest.mark.asyncio
async def test_settings_update_preserves_supported_condition_values():
    client = Mock(request=AsyncMock(return_value={"value": {}}))
    shared = [-(2**63), 2**64 - 1, 1e20, "-9223372036854775809", None, True]
    conditions = {"first": shared, "second": shared, "tuple": (1e20,)}
    params = _UserSettingsUpdateRequest(
        key="statusLine", value={"command": "echo after"}, if_fields_match=conditions
    )

    await _InternalServerRpc(client).user.settings._update(params)

    client.request.assert_awaited_once_with(
        "user.settings.update",
        {"key": "statusLine", "value": {"command": "echo after"}, "ifFieldsMatch": conditions},
    )
    assert conditions["first"] is shared
    assert conditions["second"] is shared
    assert conditions["tuple"] == (1e20,)


@pytest.mark.asyncio
async def test_settings_update_preserves_circular_reference_error():
    client = Mock(request=AsyncMock())
    conditions = {"nested": []}
    conditions["nested"].append(conditions)

    with pytest.raises(ValueError, match="Circular reference detected"):
        await _InternalServerRpc(client).user.settings._update(
            _UserSettingsUpdateRequest(key="statusLine", value={}, if_fields_match=conditions)
        )

    client.request.assert_not_awaited()


@pytest.mark.asyncio
@pytest.mark.parametrize("integer", [-(2**63), 2**64 - 1])
async def test_conditional_settings_write_preserves_supported_integers(integer):
    client = Mock(request=AsyncMock(return_value=True))
    payload = {
        "settings": {"custom": {"nested": [integer]}},
        "expectedFileText": '{"custom":{}}\n',
    }
    params = UserSettingsWriteAllIfUnchangedRequest.from_dict(deepcopy(payload))

    assert await _InternalServerRpc(client).user.settings._write_all_if_unchanged(params) is True

    client.request.assert_awaited_once_with("user.settings.writeAllIfUnchanged", payload)
    assert params.to_dict() == payload


@pytest.mark.parametrize(
    "config,source,expected",
    [
        (
            SandboxConfig(enabled=True, add_current_working_directory=False),
            "user_enabled",
            {"enabled": True, "addCurrentWorkingDirectory": False},
        ),
        (
            {"enabled": True, "futurePreference": {"value": "kept"}},
            SandboxConfigSource.USER_ENABLED,
            {"enabled": True, "futurePreference": {"value": "kept"}},
        ),
        (None, SandboxConfigSource.USER_ENABLED, None),
    ],
)
@pytest.mark.asyncio
async def test_sandbox_reset_accepts_typed_config_and_source_without_changing_raw_json(
    config, source, expected
):
    original = deepcopy(config)
    client = Mock(
        request=AsyncMock(
            return_value={
                "config": expected,
                "configSource": "user_enabled",
                "autoApproveBypass": False,
                "disabledForSession": False,
                "incarnation": 1,
                "revision": 1,
                "sessionOverride": None,
            }
        )
    )
    api = SessionRpc(client, "sandbox-session").sandbox
    request = SessionSandboxResetSessionChoicesRequest(config=config, config_source=source)

    result = await api.reset_session_choices(request)

    client.request.assert_awaited_once()
    assert client.request.call_args.args[0] == "session.sandbox.resetSessionChoices"
    assert json.loads(json.dumps(client.request.call_args.args[1])) == {
        "sessionId": "sandbox-session",
        "config": expected,
        "configSource": "user_enabled",
    }
    assert result.config == expected
    assert request.config is config
    assert config == original
    assert request.config_source is source


@pytest.mark.parametrize(
    "model,environment_field",
    [
        (ShellBuildInteractiveEnvironmentRequest, "hostEnvironment"),
        (ShellBuildInteractiveEnvironmentResult, "environment"),
    ],
)
def test_shell_environment_repr_redacts_values_without_changing_wire(model, environment_field):
    environment = {
        "GITHUB_TOKEN": "fake-shell-token",
        "CUSTOM_CREDENTIAL": "fake-shell-custom-credential",
    }
    wire = {environment_field: environment}
    if model is ShellBuildInteractiveEnvironmentRequest:
        wire.update(additionalBlockedNames=[], caseInsensitive=False)
    value = model.from_dict(wire)

    for secret in environment.values():
        assert secret not in repr(value)
    assert value.to_dict() == wire


@pytest.mark.parametrize("mode", list(FetchResponseMode))
def test_fetch_response_mode_matches_request_mode_and_round_trips(mode):
    wire = {
        "responseMode": mode.value,
        "url": "https://example.com",
        "status": 200,
        "statusText": "OK",
        "headers": [],
    }
    if mode == FetchResponseMode.TEXT:
        wire.update(bodyText="hello", endedAtUnverifiedEof=False)
    elif mode == FetchResponseMode.FILE:
        wire.update(path="response.txt", sizeBytes=5, endedAtUnverifiedEof=False)
    result = FetchSendResult.from_dict(wire)
    assert result.response_mode == mode
    assert result.to_dict() == wire


@pytest.mark.parametrize("value", ["openai"])
def test_legacy_provider_type_remains_compatible_with_named_config_and_endpoint(value):
    from copilot import rpc

    kind = rpc.ProviderType(value)
    config = rpc.NamedProviderConfig(name="local", base_url="http://localhost:1234", type=kind)
    endpoint = rpc.ProviderEndpoint(base_url="http://localhost:1234", headers={}, type=kind)

    assert "ProviderType" in rpc.__all__
    assert config.to_dict()["type"] == value
    assert endpoint.to_dict()["type"] == value
    assert rpc.NamedProviderConfig.from_dict(config.to_dict()).type is kind
    assert rpc.ProviderEndpoint.from_dict(endpoint.to_dict()).type is kind
    assert config.type is kind
    assert endpoint.type is kind
    named = rpc.NamedProviderConfig.from_dict(
        {"name": "local", "baseUrl": config.base_url, "type": value}
    )
    assert named.type is kind
    assert named.to_dict()["type"] == value
    current = rpc.NamedProviderConfig(
        name="local", base_url=config.base_url, type=rpc.ProviderConfigType(value)
    )
    assert current.to_dict()["type"] == value
    assert current.type is rpc.ProviderConfigType(value)
    restored = rpc.NamedProviderConfig.from_dict(current.to_dict())
    assert restored.type is current.type
    assert restored == current
    named_current = rpc.NamedProviderConfig(
        name="local", base_url=config.base_url, type=current.type
    )
    assert rpc.NamedProviderConfig.from_dict(named_current.to_dict()) == named_current


def test_optional_provider_protocol_omits_null_and_rejects_winml():
    adapter = {"adapterId": "a", "providerKind": "local"}
    wire = {
        "displayName": "Local",
        "provenance": {**adapter, "source": "configured"},
        "reference": {**adapter, "id": "local", "managementEndpoint": "http://localhost"},
    }
    for payload in (wire, {**wire, "inferenceType": None}):
        instance = generated_rpc.ModelProviderInstance.from_dict(payload)
        assert instance.inference_type is None
        assert instance.to_dict() == wire

    valid = {**wire, "inferenceType": "openai"}
    instance = generated_rpc.ModelProviderInstance.from_dict(valid)
    assert instance.to_dict() == valid
    with pytest.raises(AssertionError):
        generated_rpc.ModelProviderInstance.from_dict({**wire, "inferenceType": "winml"})
    instance.inference_type = generated_rpc.ProviderConfigType.WINML
    with pytest.raises(AssertionError):
        instance.to_dict()


def test_winml_provider_type_keeps_its_named_config_representation():
    from copilot import rpc

    config = rpc.NamedProviderConfig(
        name="local", base_url="model.gguf", type=rpc.ProviderConfigType.WINML
    )
    assert config.to_dict()["type"] == "winml"
    assert rpc.NamedProviderConfig.from_dict(config.to_dict()).type is rpc.ProviderConfigType.WINML
    with pytest.raises(ValueError):
        rpc.ProviderEndpoint.from_dict({"baseUrl": config.base_url, "headers": {}, "type": "winml"})
    with pytest.raises(ValueError):
        rpc.ProviderEndpoint(
            base_url=config.base_url, headers={}, type=rpc.ProviderConfigType.WINML
        ).to_dict()


@pytest.mark.parametrize(
    "model_name,enum_name,field,payload",
    [
        (
            "LocalModelGPURequirement",
            "LocalModelGPURequirementKind",
            "kind",
            {"kind": "unknown"},
        ),
        (
            "LocalModelTimelineMessage",
            "SessionLogLevel",
            "type",
            {"type": "info", "text": "Model ready"},
        ),
    ],
)
def test_local_model_values_preserve_published_types_and_enum_identities(
    model_name, enum_name, field, payload
):
    from copilot import rpc

    restored = getattr(rpc, model_name).from_dict(payload)

    assert getattr(restored, field) is getattr(rpc, enum_name)(payload[field])
    assert restored.to_dict() == payload


def test_http_oauth_grant_uses_the_published_shared_enum():
    payload = {"url": "https://example.test/mcp", "oauthGrantType": "client_credentials"}
    restored = MCPServerConfigHTTP.from_dict(payload)

    assert restored.oauth_grant_type is MCPGrantType.CLIENT_CREDENTIALS
    configured = MCPServerConfigHTTP(
        url=payload["url"], oauth_grant_type=MCPGrantType.CLIENT_CREDENTIALS
    )
    assert configured.to_dict() == payload


def test_mcp_config_list_update_round_trip_preserves_auth_redirect_path():
    from copilot.rpc import MCPConfigList, MCPConfigUpdateRequest, MCPServerAuthConfigRedirectPort

    # Positional construction keeps redirect_port first for backwards compatibility.
    port_only = MCPServerAuthConfigRedirectPort(8080)
    assert port_only.redirect_port == 8080
    assert port_only.redirect_path is None
    assert port_only.to_dict() == {"redirectPort": 8080}

    listed = MCPConfigList.from_dict(
        {
            "servers": {
                "remote": {
                    "type": "http",
                    "url": "https://example.test/mcp",
                    "tools": ["*"],
                    "auth": {"redirectPort": 3118, "redirectPath": "/callback"},
                }
            }
        }
    )
    server = listed.servers["remote"]
    assert isinstance(server, MCPSerializableServerConfig)
    assert isinstance(server.auth, MCPServerAuthConfigRedirectPort)
    assert server.auth.redirect_port == 3118
    assert server.auth.redirect_path == "/callback"

    # Saving an unrelated edit via mcp.config.update must preserve auth.redirectPath.
    server.display_name = "Updated Remote"
    update = MCPConfigUpdateRequest(config=server, name="remote")
    assert list(update.to_dict()["config"]["auth"].items()) == [
        ("redirectPath", "/callback"),
        ("redirectPort", 3118),
    ]
    assert update.to_dict()["config"]["displayName"] == "Updated Remote"


def test_shared_permission_union_rejects_an_unrelated_dataclass():
    request = PendingPermissionRequest(request=HostEmptyResult(), request_id="request")

    with pytest.raises(AssertionError):
        request.to_dict()


def test_slash_command_text_result_preserves_positional_rendering_flags():
    result = SlashCommandTextResult("hello", True, False, directory_granted="/accepted")

    assert result.to_dict() == {
        "kind": "text",
        "text": "hello",
        "markdown": True,
        "preserveAnsi": False,
        "directoryGranted": "/accepted",
    }


@pytest.mark.asyncio
async def test_raw_setting_write_keeps_required_null():
    client = Mock()
    client.request = AsyncMock(return_value=None)
    await _InternalServerRpc(client).user.settings._write_key(
        UserSettingsWriteKeyRequest(key="showReasoning", value=None)
    )
    client.request.assert_awaited_once_with(
        "user.settings.writeKey", {"key": "showReasoning", "value": None}
    )


@pytest.mark.asyncio
async def test_catalog_release_handle_preserves_typed_request_wire():
    client = Mock(request=AsyncMock(return_value=[True]))
    handle = _CatalogReleasableHandle(
        kind=_CatalogReleasableHandleKind.CANDIDATE,
        handle="candidate-to-release",
    )
    request = _CatalogReleaseHandlesRequest(handles=[handle])
    assert handle.handle not in repr(request)

    released = await _InternalServerRpc(client).catalog._release_handles(request)

    assert released == [True]
    client.request.assert_awaited_once_with(
        "catalog.releaseHandles",
        {"handles": [{"kind": "candidate", "handle": "candidate-to-release"}]},
    )


def test_catalog_product_validation_refusal_preserves_typed_field():
    payload = {
        "kind": "invalid-request",
        "field": "product",
        "message": "The product must contain between 1 and 256 characters.",
    }

    result = CatalogInvalidRequestError.from_dict(payload)

    assert result.kind == "invalid-request"
    assert result.field.value == "product"
    assert result.field.name == "PRODUCT"
    assert result.to_dict() == payload


async def test_settings_redaction_keeps_required_opaque_null():
    client = Mock(request=AsyncMock(return_value={"value": None}))

    result = await _InternalServerRpc(client).settings._redact_value_for_display(
        _SettingsRedactValueForDisplayRequest(value=None, base_path=[])
    )

    client.request.assert_awaited_once_with(
        "settings.redactValueForDisplay", {"value": None, "basePath": []}
    )
    assert result.value is None


@pytest.mark.parametrize(
    "context_settings",
    [{}, {"contextManagementTools": True}, {"contextManagementTools": False}],
    ids=["absent", "enabled", "disabled"],
)
async def test_subagent_settings_getter_setter_preserve_context_management_tools(context_settings):
    settings = {
        "agents": {
            "rubber-duck": {
                "model": "model-id",
                "providerId": "provider-id",
                "autoInvoke": False,
            },
            "task": {"model": "task-model", "contextTier": "long_context"},
        },
        "disabledSubagents": ["explore"],
        "maxConcurrency": 7,
        "maxDepth": 3,
        **context_settings,
    }
    client = Mock(request=AsyncMock(side_effect=[{"subagents": settings}, {}]))
    api = SessionRpc(client, "settings-session").tools

    result = await api.get_subagent_settings()
    assert result.subagents is not None
    assert result.subagents.agents is not None
    result.subagents.agents["rubber-duck"].auto_invoke = True
    await api.update_subagent_settings(UpdateSubagentSettingsRequest(subagents=result.subagents))

    expected = {
        **settings,
        "agents": {
            **settings["agents"],
            "rubber-duck": {**settings["agents"]["rubber-duck"], "autoInvoke": True},
        },
    }
    assert client.request.await_count == 2
    client.request.assert_awaited_with(
        "session.tools.updateSubagentSettings",
        {"sessionId": "settings-session", "subagents": expected},
    )


async def test_session_usage_get_metrics_deserializes_shared_event_type():
    payload = {
        "codeChanges": {
            "filesModified": ["example.py"],
            "filesModifiedCount": 1,
            "linesAdded": 4,
            "linesRemoved": 2,
        },
        "lastCallInputTokens": 12,
        "lastCallOutputTokens": 7,
        "modelMetrics": {},
        "sessionStartTime": "2026-10-07T00:00:00Z",
        "totalApiDurationMs": 125,
        "totalPremiumRequestCost": 1.5,
        "totalUserRequests": 2,
        "aiCreditsStatus": "partial",
    }
    client = Mock(request=AsyncMock(return_value=payload))

    result = await SessionRpc(client, "usage-session").usage.get_metrics(timeout=2.5)

    assert isinstance(result, UsageGetMetricsResult)
    assert result.code_changes.lines_added == 4
    assert result.last_call_input_tokens == 12
    assert result.total_user_requests == 2
    assert result.session_start_time.isoformat() == "2026-10-07T00:00:00+00:00"
    assert result.total_api_duration == timedelta(milliseconds=125)
    assert result.ai_credits_status.value == "partial"
    client.request.assert_awaited_once_with(
        "session.usage.getMetrics", {"sessionId": "usage-session"}, timeout=2.5
    )


async def test_account_validation_errors_deserialize_records_and_empty_lists():
    payload = [
        {"message": "Sign-in failed", "githubMessage": "Bad credentials"},
        {"message": "Account unavailable"},
    ]
    client = Mock(request=AsyncMock(side_effect=[payload, []]))
    api = SessionRpc(client, "auth-session").account

    errors = await api.last_errors()

    assert all(isinstance(error, AuthValidationError) for error in errors)
    assert [error.message for error in errors] == ["Sign-in failed", "Account unavailable"]
    assert errors[0].github_message == payload[0]["githubMessage"]
    assert errors[1].github_message is None
    assert [error.to_dict() for error in errors] == payload
    assert await api.last_errors() == []
    assert client.request.await_count == 2
    client.request.assert_awaited_with("session.account.lastErrors", {"sessionId": "auth-session"})


def test_customization_reload_outcome_preserves_future_enum_values():
    payload = {"status": "newStatus", "subsystem": "newSubsystem", "detail": "new component"}
    outcome = CustomizationReloadOutcome.from_dict(payload)

    assert outcome.status.value == payload["status"]
    assert outcome.subsystem.value == payload["subsystem"]
    assert outcome.to_dict() == payload
    assert outcome.status is CustomizationReloadStatus("newStatus")
    assert outcome.subsystem is CustomizationReloadSubsystem("newSubsystem")
    assert CustomizationReloadOutcome.from_dict(payload).status is outcome.status
    assert CustomizationReloadOutcome.from_dict(payload).subsystem is outcome.subsystem
    assert CustomizationReloadStatus("anotherStatus") is not outcome.status
    assert CustomizationReloadSubsystem("anotherSubsystem") is not outcome.subsystem
    assert CustomizationReloadStatus("reloaded") is CustomizationReloadStatus.RELOADED
    assert CustomizationReloadSubsystem("skills") is CustomizationReloadSubsystem.SKILLS
    with pytest.raises(ValueError):
        CustomizationReloadStatus(None)


async def test_host_dispose_deserializes_empty_acknowledgement():
    client = Mock(request=AsyncMock(return_value={}))

    result = await ServerRpc(client).host.dispose(HostDisposeRequest(host_id="host"))

    assert isinstance(result, HostEmptyResult)
    assert result.to_dict() == {}
    client.request.assert_awaited_once_with("host.dispose", {"hostId": "host"})


@pytest.mark.parametrize("argument_count", [5, 16])
async def test_global_handler_legacy_positions_dispatch_hooks(argument_count):
    from copilot._generated.rpc import (
        _HookInvokeRequest,
        _HookInvokeResponse,
        register_client_global_api_handlers,
    )
    from copilot.rpc import ClientGlobalApiHandlers

    client = JsonRpcClient(Mock())
    client._send_message = AsyncMock()
    hooks = Mock(invoke=AsyncMock(return_value=_HookInvokeResponse(output={"allow": True})))
    arguments = [None] * argument_count
    arguments[4] = hooks
    register_client_global_api_handlers(client, ClientGlobalApiHandlers(*arguments))
    assert "embedder.prepareShutdown" not in client.request_handlers
    assert "acp.telemetry" not in client.request_handlers

    params = {"hookType": "sessionStart", "input": {"source": "startup"}, "sessionId": "session"}
    await client._dispatch_request(
        {"jsonrpc": "2.0", "id": "hook", "method": "hooks.invoke", "params": params},
        client.request_handlers["hooks.invoke"],
        cancellation_id=None,
    )

    client._send_message.assert_awaited_once_with(
        {"jsonrpc": "2.0", "id": "hook", "result": {"output": {"allow": True}}}
    )
    hooks.invoke.assert_awaited_once_with(_HookInvokeRequest.from_dict(params))


async def test_host_shutdown_handler_round_trips_empty_acknowledgement():
    from copilot._generated.rpc import register_client_global_api_handlers
    from copilot.rpc import (
        ClientGlobalApiHandlers,
        HooksHandler,
        HostHandler,
        McpHandler,
    )

    client = JsonRpcClient(Mock())
    client._send_message = AsyncMock()
    host = Mock(shutdown=AsyncMock(return_value=HostEmptyResult()))
    register_client_global_api_handlers(
        client,
        ClientGlobalApiHandlers(
            host=typing.cast(HostHandler, host),
            hooks=typing.cast(HooksHandler, Mock()),
            mcp=typing.cast(McpHandler, Mock()),
        ),
    )
    assert "hooks.invoke" in client.request_handlers
    assert "mcp.oauth.authorizationUrl" in client.request_handlers
    assert "runtimeHost.sessionCleanup" not in client.request_handlers

    await client._dispatch_request(
        {"jsonrpc": "2.0", "id": "shutdown", "method": "host.shutdown", "params": {}},
        client.request_handlers["host.shutdown"],
        cancellation_id=None,
    )

    host.shutdown.assert_awaited_once()
    assert isinstance(host.shutdown.call_args.args[0], HostEmptyResult)
    client._send_message.assert_awaited_once_with(
        {"jsonrpc": "2.0", "id": "shutdown", "result": {}}
    )


def test_host_transport_preserves_existing_positional_parameters():
    from copilot.rpc import (
        HostTransportKind,
        HostTransportProtocol,
        HostTransportStartRequest,
    )

    request = HostTransportStartRequest(
        HostTransportProtocol("json-rpc"),
        HostTransportKind("tcp"),
        None,
        "connection-token",
        "127.0.0.1",
        12345,
    )
    expected = {
        "protocol": "json-rpc",
        "transport": "tcp",
        "connectionToken": "connection-token",
        "hostname": "127.0.0.1",
        "port": 12345,
    }
    assert request.to_dict() == expected
    assert HostTransportStartRequest.from_dict(expected) == request


def test_runtime_host_configuration_preserves_positional_feature_flags():
    configuration = RuntimeHostConfiguration(*([None] * 16), {"flag": True}, "sdk-integration")

    assert configuration.to_dict() == {
        "featureFlags": {"flag": True},
        "integrationId": "sdk-integration",
    }


def test_slash_command_info_preserves_existing_positional_parameters():
    command = SlashCommandInfo(
        True, "Select a model", SlashCommandKind.BUILTIN, "model", ["md"], False, None, True
    )
    wire = {
        "allowDuringAgentExecution": True,
        "description": "Select a model",
        "kind": "builtin",
        "name": "model",
        "aliases": ["md"],
        "experimental": False,
        "schedulable": True,
    }
    assert command.experimental is False
    assert command.schedulable is True
    assert command.to_dict() == wire
    assert SlashCommandInfo.from_dict(wire) == command

    extended = SlashCommandInfo(
        True,
        "Select a model",
        SlashCommandKind.BUILTIN,
        "model",
        ["md"],
        False,
        None,
        True,
        available_at_session_start=True,
        cli_args_json='{"model": {}}',
        display_name="/model",
        plugin_name="catalog-plugin",
        skill_name="catalog-skill",
        source="runtime",
        stops_queue_processing=False,
    )
    extended_wire = {
        **wire,
        "availableAtSessionStart": True,
        "cliArgsJson": '{"model": {}}',
        "displayName": "/model",
        "pluginName": "catalog-plugin",
        "skillName": "catalog-skill",
        "source": "runtime",
        "stopsQueueProcessing": False,
    }
    assert extended.to_dict() == extended_wire
    assert SlashCommandInfo.from_dict(extended_wire) == extended


def test_autopilot_objective_state_preserves_existing_positional_parameters():
    state = AutopilotObjectiveState(
        "0", 1, "task", AutopilotObjectiveStatus.PAUSED, 0, None, None, "autopilot_off"
    )
    wire = {
        "creditCountNanoAiu": "0",
        "id": 1,
        "objective": "task",
        "status": "paused",
        "turnCount": 0,
        "pauseReason": "autopilot_off",
    }
    assert state.pause_reason == "autopilot_off"
    assert state.credit_limit is None
    assert state.to_dict() == wire
    assert AutopilotObjectiveState.from_dict(wire) == state

    extended = AutopilotObjectiveState(
        "0",
        1,
        "task",
        AutopilotObjectiveStatus.PAUSED,
        0,
        None,
        None,
        "autopilot_off",
        created_at="2026-11-14T17:00:00Z",
        resume_count=2,
    )
    extended_wire = {**wire, "createdAt": "2026-11-14T17:00:00Z", "resumeCount": 2}
    assert extended.to_dict() == extended_wire
    assert AutopilotObjectiveState.from_dict(extended_wire) == extended
    extended.completion_summary = ""
    extended.credit_limit = generated_rpc.AutopilotObjectiveCreditLimit(0, "0", credits=0.0)
    assert list(extended.to_dict()) == [
        "creditCountNanoAiu",
        "id",
        "objective",
        "status",
        "turnCount",
        "completionSummary",
        "createdAt",
        "creditLimit",
        "pauseReason",
        "resumeCount",
    ]


def test_sandbox_config_round_trips_allow_bypass_and_omits_when_absent():
    configured = SandboxConfig(enabled=True, allow_bypass=True)

    assert configured.to_dict() == {"enabled": True, "allowBypass": True}
    assert SandboxConfig.from_dict(configured.to_dict()).allow_bypass is True
    assert SandboxConfig(enabled=True).to_dict() == {"enabled": True}


def test_sandbox_config_rejects_null_allow_temp_storage_but_accepts_omission():
    assert SandboxConfig.from_dict({"enabled": True}).allow_temp_storage is None

    with pytest.raises(ValueError, match="null is not allowed"):
        SandboxConfig.from_dict({"enabled": True, "allowTempStorage": None})


def test_optional_rpc_fields_without_non_null_contract_accept_null():
    row = PlanSQLTodosRow.from_dict({"id": "todo", "description": None})

    assert row.description is None


@pytest.mark.asyncio
@pytest.mark.parametrize(
    "model,payload",
    [
        (
            MCPSerializableServerConfig,
            {"type": "stdio", "command": "example", "args": []},
        ),
        (
            MCPServerConfigLocal,
            {
                "type": "local-http",
                "socketPath": "/runtime/ide.sock",
                "headers": {},
                "ide": {
                    "ideName": "Test IDE",
                    "workspaceFolder": "/workspace",
                    "pid": 123,
                    "lockFilePath": "/runtime/ide.lock",
                    "clientVersion": "1.0.0",
                    "clientPid": 456,
                    "parentPid": 1,
                },
            },
        ),
    ],
)
async def test_mcp_start_accepts_existing_and_local_config_models(model, payload):
    client = Mock()
    client.request = AsyncMock(return_value=None)
    config = model.from_dict(payload)

    await SessionRpc(client, "ide-session").mcp.start_server(
        MCPStartServerRequest(server_name="ide", config=config)
    )

    client.request.assert_awaited_once_with(
        "session.mcp.startServer",
        {"sessionId": "ide-session", "serverName": "ide", "config": payload},
    )
    assert config.to_dict() == payload


@pytest.mark.asyncio
@pytest.mark.parametrize(
    "config",
    [
        {
            "type": "http",
            "url": "https://example.test/mcp",
            "headers": {"Authorization": "Bearer test-token", "X-Workspace": "test"},
        },
        {
            "type": "local-http",
            "socketPath": "/runtime/ide.sock",
            "headers": {"Authorization": "Bearer test-token"},
        },
    ],
)
async def test_mcp_start_request_preserves_header_values(config):
    client = Mock()
    client.request = AsyncMock(return_value=None)
    payload = {"serverName": "ide", "config": config}
    request = MCPStartServerRequest.from_dict(payload)

    await SessionRpc(client, "ide-session").mcp.start_server(request)

    assert request.to_dict() == payload
    client.request.assert_awaited_once_with(
        "session.mcp.startServer", {"sessionId": "ide-session", **payload}
    )


@pytest.mark.asyncio
async def test_get_active_account_decodes_flat_account_or_null():
    payload = {
        "accountId": "github:octocat",
        "host": "https://github.com",
        "kind": "gitHub",
        "supportsInference": True,
        "login": "octocat",
    }
    client = Mock()
    client.request = AsyncMock(side_effect=[payload, None])
    accounts = SessionRpc(client, "account-session").account

    account = await accounts.get_active()
    assert isinstance(account, Account)
    assert account.to_dict() == payload
    assert await accounts.get_active() is None
    client.request.assert_awaited_with(
        "session.account.getActive", {"sessionId": "account-session"}
    )


@pytest.mark.asyncio
@pytest.mark.parametrize(
    ("auth_type", "extra"),
    [
        (AuthInfoType.TOKEN, {}),
        (AuthInfoType.ENV, {"envVar": "GH_TOKEN"}),
        (AuthInfoType.GH_CLI, {}),
    ],
)
async def test_get_current_auth_decodes_credential_free_token_identities(auth_type, extra):
    identity = {"type": auth_type.value, "host": "https://github.com", "login": "octocat", **extra}
    client = Mock(request=AsyncMock(return_value={"authInfo": identity}))

    current = await ServerRpc(client).account.get_current_auth()
    assert current.auth_info is not None
    assert current.auth_info.type == auth_type
    assert current.to_dict() == {"authInfo": identity}


def test_account_requests_keep_the_legacy_positional_selectors():
    assert AccountLogoutRequest(None, "credential").to_dict() == {"selectionId": "credential"}
    assert AccountLogoutRequest(account_id="saved-account").to_dict() == {
        "accountId": "saved-account"
    }
    assert AccountGetQuotaRequest("token").to_dict() == {"gitHubToken": "token"}
    assert AccountGetQuotaRequest(account_id="saved-account").to_dict() == {
        "accountId": "saved-account"
    }
    cached = AccountGetQuotaRequest("token", cache_policy=QuotaCachePolicy.CACHE_ONLY)
    assert cached.to_dict() == {"gitHubToken": "token", "cachePolicy": "cacheOnly"}


def test_session_auth_status_preserves_its_positional_fields():
    status = SessionAuthStatus(
        True, AuthInfoType.USER, "business", True, "https://github.com", "octocat", "Signed in"
    )
    expected = {
        "isAuthenticated": True,
        "authType": "user",
        "copilotPlan": "business",
        "hasGitHubToken": True,
        "host": "https://github.com",
        "login": "octocat",
        "statusMessage": "Signed in",
    }
    assert status.to_dict() == expected

    with_user = SessionAuthStatus(True, copilot_user=CopilotUserResponse(copilot_plan="business"))
    wire = {
        "isAuthenticated": True,
        "copilotUser": {"copilot_plan": "business"},
    }
    assert with_user.to_dict() == wire
    assert SessionAuthStatus.from_dict(wire) == with_user


@pytest.mark.parametrize(
    ("dto", "legacy_args", "legacy_field", "legacy_value"),
    [
        (generated_rpc.Plugin, (None, "direct"), "id", "plugin-id"),
        (
            generated_rpc.InstalledPluginInfo,
            (None, "description", "direct"),
            "iconUrl",
            "https://example.com/icon.png",
        ),
    ],
)
def test_plugin_display_name_preserves_legacy_positional_metadata(
    dto, legacy_args, legacy_field, legacy_value
):
    wire = {"enabled": True, "marketplace": "", "name": "example", "directSourceId": "direct"}
    if dto is generated_rpc.InstalledPluginInfo:
        wire["description"] = "description"
    wire[legacy_field] = legacy_value
    positional = (True, "", "example", *legacy_args, legacy_value)
    assert dto(*positional).to_dict() == wire
    wire["displayName"] = "Example Plugin"
    assert dto(*positional, display_name="Example Plugin").to_dict() == wire
    assert dto.from_dict(wire).to_dict() == wire


def test_model_list_round_trips_metadata_without_remapping_existing_fields():
    payload = {
        "list": [{"id": "fixture-model"}],
        "modelPriceCategories": [],
        "providers": [],
        "quotaSnapshots": {"premium": {"remaining": 42}},
        "auto": {
            "defaultTier": "premium-v2",
            "tiers": [
                {
                    "id": "premium-v2",
                    "displayName": "Premium",
                    "description": "Provider tier",
                    "type": "auto",
                    "status": {"enabled": True},
                }
            ],
        },
    }

    result = SessionModelList.from_dict(payload)

    assert result.auto is not None
    assert result.auto.default_tier == "premium-v2"
    assert result.auto.tiers[0].id == "premium-v2"
    assert result.model_price_categories == []
    assert result.providers == []
    assert result.quota_snapshots == payload["quotaSnapshots"]
    assert result.to_dict() == payload


@pytest.mark.asyncio
async def test_commands_invoke_deserializes_slash_command_result():
    client = AsyncMock()
    client.request = AsyncMock(return_value={"kind": "text", "text": "hello", "markdown": True})
    api = CommandsApi(client, "sess-1")

    result = await api.invoke(CommandsInvokeRequest(name="help"))

    assert isinstance(result, SlashCommandTextResult)
    assert result.text == "hello"
    assert result.markdown is True


@pytest.mark.parametrize(
    "payload",
    [
        "plain tool output",
        {
            "textResultForLlm": "Tool 'missing' is not available.",
            "resultType": "failure",
            "error": "tool not available",
        },
    ],
)
@pytest.mark.parametrize("arguments", [{}, None])
async def test_tools_execute_returns_a_value_of_its_annotated_type(payload, arguments):
    client = Mock(request=AsyncMock(return_value=payload))

    result = await SessionRpc(client, "tools-session").tools.execute(
        ToolsExecuteRequest(name="missing", arguments=arguments)
    )

    assert result == payload
    annotation = typing.get_type_hints(ToolsApi.execute)["return"]
    allowed = tuple(typing.get_origin(t) or t for t in typing.get_args(annotation) or (annotation,))
    assert isinstance(result, allowed), f"{type(result).__name__} is not {annotation}"
    client.request.assert_awaited_once_with(
        "session.tools.execute",
        {"name": "missing", "arguments": arguments, "sessionId": "tools-session"},
    )


@pytest.mark.parametrize(
    "payload",
    [
        {
            "kind": "success",
            "agent": {
                "name": "reviewer",
                "description": "Review changes.",
                "instructions": "Check the proposed changes.",
            },
        },
        {"kind": "error", "message": "Generation cancelled"},
    ],
)
async def test_metadata_generation_result_dispatches_required_payload(payload):
    from copilot._generated.rpc import (
        _AgentMetadataGenerationResultError,
        _AgentMetadataGenerationResultSuccess,
    )

    client = Mock(spec=JsonRpcClient)
    client.request = AsyncMock(return_value=deepcopy(payload))

    result = await _InternalSessionRpc(
        client, "metadata-session"
    ).agent._get_metadata_generation_result(
        _AgentMetadataGenerationRequest(generation_id="generation")
    )

    if payload["kind"] == "success":
        assert isinstance(result, _AgentMetadataGenerationResultSuccess)
        assert isinstance(result.agent, _AgentGeneratedMetadata)
        assert result.agent.name == payload["agent"]["name"]
    else:
        assert isinstance(result, _AgentMetadataGenerationResultError)
        assert result.message == payload["message"]
    assert result.to_dict() == payload
    client.request.assert_awaited_once_with(
        "session.agent.getMetadataGenerationResult",
        {"generationId": "generation", "sessionId": "metadata-session"},
    )


@pytest.mark.parametrize(
    ("payload", "error"),
    [
        ({"kind": "success"}, AssertionError),
        ({"kind": "success", "agent": None}, AssertionError),
        ({"kind": "error"}, AssertionError),
        ({"kind": "error", "message": None}, AssertionError),
        ({"kind": "unknown"}, ValueError),
    ],
)
async def test_metadata_generation_result_rejects_invalid_payload(payload, error):
    client = Mock(spec=JsonRpcClient)
    client.request = AsyncMock(return_value=payload)

    with pytest.raises(error):
        await _InternalSessionRpc(client, "metadata-session").agent._get_metadata_generation_result(
            _AgentMetadataGenerationRequest(generation_id="generation")
        )

    client.request.assert_awaited_once_with(
        "session.agent.getMetadataGenerationResult",
        {"generationId": "generation", "sessionId": "metadata-session"},
    )


def test_remote_control_status_deserializes_string_discriminated_union():
    result = RemoteControlStatusResult.from_dict({"status": {"state": "off"}})

    assert isinstance(result.status, RemoteControlStatusOff)
    assert result.status.state == "off"
    assert result.status.to_dict() == {"state": "off"}


def test_ui_elicitation_schema_type_preserves_public_alias():
    assert UIElicitationSchemaType is BuiltinToolInputSchemaType


def test_session_list_deserializes_boolean_discriminated_entries():
    payload = {
        "sessions": [
            {
                "sessionId": "example-local",
                "startTime": "2026-07-26T10:00:00.000Z",
                "modifiedTime": "2026-07-26T10:05:00.000Z",
                "isRemote": False,
            },
            {
                "sessionId": "example-remote",
                "startTime": "2026-07-26T11:00:00.000Z",
                "modifiedTime": "2026-07-26T11:05:00.000Z",
                "isRemote": True,
                "remoteSessionIds": ["example-remote"],
                "repository": {"owner": "github", "name": "copilot-sdk", "branch": "main"},
            },
        ]
    }

    result = SessionList.from_dict(payload)

    local, remote = result.sessions
    assert isinstance(local, LocalSessionMetadataValue)
    assert local.session_id == "example-local"
    assert local.is_remote is False
    assert isinstance(remote, RemoteSessionMetadataValue)
    assert remote.session_id == "example-remote"
    assert remote.is_remote is True
    assert remote.repository.owner == "github"


def test_task_agent_info_deserializes_integral_float_milliseconds():
    task = TaskAgentInfo.from_dict(
        {
            "agentType": "general-purpose",
            "description": "Example task",
            "id": "agent-1",
            "prompt": "Do the task",
            "startedAt": "2026-08-19T12:00:00Z",
            "status": "running",
            "toolCallId": "tool-1",
            "type": "agent",
            "activeTimeMs": 43.0,
        }
    )

    assert task.active_time_ms == 43
    assert task.to_dict()["activeTimeMs"] == 43


@pytest.mark.parametrize(
    ("variant", "expected_handled", "expected_json"),
    [
        (QueuedCommandHandled(), True, '{"handled": true}'),
        (QueuedCommandNotHandled(), False, '{"handled": false}'),
    ],
)
def test_queued_command_result_serializes_boolean_discriminator(
    variant, expected_handled, expected_json
):
    encoded = variant.to_dict()

    assert encoded["handled"] is expected_handled
    assert json.dumps(encoded) == expected_json

    request = CommandsRespondToQueuedCommandRequest(request_id="example-request", result=variant)
    round_tripped = CommandsRespondToQueuedCommandRequest.from_dict(request.to_dict())

    assert request.to_dict()["result"]["handled"] is expected_handled
    assert isinstance(round_tripped.result, type(variant))


@pytest.mark.parametrize("payload", [{}, {"handled": False}, {"handled": "unknown"}])
def test_direct_variant_uses_its_own_tag_but_union_dispatch_checks_the_wire_tag(payload):
    direct = QueuedCommandHandled.from_dict(payload)
    assert direct.to_dict() == {"handled": True}

    request = {"requestId": "example-request", "result": payload}
    if payload.get("handled") is False:
        decoded = CommandsRespondToQueuedCommandRequest.from_dict(request)
        assert isinstance(decoded.result, QueuedCommandNotHandled)
    else:
        with pytest.raises(ValueError, match="Unknown QueuedCommandResult handled"):
            CommandsRespondToQueuedCommandRequest.from_dict(request)
