import asyncio
import io
import json
import os

import pytest

from copilot._jsonrpc import JsonRpcClient
from copilot.rpc import (
    PermissionDecisionApproveOnce,
    PermissionDecisionOutcome,
    PermissionDecisionSource,
    PermissionDecisionSurface,
    PermissionDecisionUserNotAvailable,
    SessionPermissionsManagedReviewRequiredRequest,
    SessionRpc,
)
from copilot.session import (
    CopilotSession,
    PermissionHandler,
    PermissionNoResult,
    _resolve_permission_approval_policy,
    accept_assisted_approval,
)
from copilot.session_events import (
    AssistedApprovalAssessmentCompleted,
    AssistedApprovalCompletedRecommendation,
    AssistedApprovalRecommendation,
    PermissionApprovalPolicy,
    PermissionAssistedApproval,
    PermissionPromptRequestCommands,
    PermissionRequestedData,
    PermissionRequestMcp,
    PermissionRequestRead,
    PermissionRequestShell,
    PermissionRequestShellCommand,
    SessionEvent,
)


def _complete_frame_body(buffer: bytes) -> bytes | None:
    header, separator, body = buffer.partition(b"\r\n\r\n")
    if not separator:
        return None
    length = int(header.removeprefix(b"Content-Length: "))
    return body[:length] if len(body) >= length else None


async def test_managed_review_required_sends_permission_request_dataclass_with_kind() -> None:
    read_fd, write_fd = os.pipe()
    with os.fdopen(read_fd, "rb") as stdout, os.fdopen(write_fd, "wb") as writer:

        class Process:
            stdin = io.BytesIO()
            stderr = None
            returncode = None

            def poll(self):
                return None

        process = Process()
        process.stdout = stdout
        client = JsonRpcClient(process)
        client.start()
        request = PermissionRequestShell(
            can_offer_session_approval=False,
            commands=[PermissionRequestShellCommand(identifier="git", read_only=True)],
            full_command_text="git status",
            has_write_file_redirection=False,
            intention="Check status",
            possible_paths=[],
            possible_urls=[],
        )
        call = asyncio.create_task(
            SessionRpc(client, "session-1").permissions.managed_review_required(
                SessionPermissionsManagedReviewRequiredRequest(request=request)
            )
        )
        try:
            # The writer sends the header and the body separately; wait for the whole frame.
            while (body := _complete_frame_body(process.stdin.getvalue())) is None:
                if call.done():
                    call.result()
                await asyncio.sleep(0)
            sent = json.loads(body)["params"]["request"]
            assert sent["kind"] == "shell"
            assert sent["fullCommandText"] == "git status"
        finally:
            call.cancel()
            await asyncio.gather(call, return_exceptions=True)
            writer.close()
            await client.stop()


def test_permission_event_exposes_managed_approval_required() -> None:
    data = PermissionRequestedData.from_dict(
        {
            "permissionRequest": {
                "kind": "read",
                "intention": "Read managed content",
                "path": "/workspace/file.txt",
                "managedApprovalRequired": True,
            },
            "requestId": "permission-1",
        }
    )

    assert data.permission_request.managed_approval_required is True
    assert data.to_dict()["permissionRequest"]["managedApprovalRequired"] is True


def test_approve_all_rejects_managed_settings_session() -> None:
    request = PermissionRequestRead(
        intention="Read ordinary content",
        path="/workspace/file.txt",
    )

    with pytest.raises(RuntimeError, match="managed settings are enabled"):
        PermissionHandler.approve_all(
            request,
            {"session_id": "session-1", "managed_settings_enabled": True},
        )


def test_approve_all_rejects_managed_request_in_managed_settings_session() -> None:
    request = PermissionRequestRead(
        intention="Read managed content",
        path="/workspace/file.txt",
        managed_approval_required=True,
    )

    with pytest.raises(RuntimeError, match="managed settings are enabled"):
        PermissionHandler.approve_all(
            request,
            {"session_id": "session-1", "managed_settings_enabled": True},
        )


def test_approve_all_approves_ordinary_request() -> None:
    request = PermissionRequestRead(
        intention="Read ordinary content",
        path="/workspace/file.txt",
    )

    assert isinstance(
        PermissionHandler.approve_all(
            request,
            {"session_id": "session-1", "managed_settings_enabled": False},
        ),
        PermissionDecisionApproveOnce,
    )


def test_approve_all_leaves_managed_request_pending_when_session_flag_is_absent() -> None:
    request = PermissionRequestRead(
        intention="Read managed content",
        path="/workspace/file.txt",
        managed_approval_required=True,
    )

    assert isinstance(
        PermissionHandler.approve_all(request, {"session_id": "session-1"}),
        PermissionNoResult,
    )


async def test_legacy_permission_callback_rejects_no_result() -> None:
    request = PermissionRequestRead(
        intention="Read managed content",
        path="/workspace/file.txt",
        managed_approval_required=True,
    )
    session = CopilotSession("session-1", client=None)
    session._register_permission_handler(lambda _request, _invocation: PermissionNoResult())

    result = await session._handle_permission_request(request)

    assert isinstance(result, PermissionDecisionUserNotAvailable)


async def test_permission_callback_receives_derived_prompt_context() -> None:
    data = PermissionRequestedData.from_dict(
        {
            "requestId": "permission-1",
            "permissionRequest": {
                "kind": "shell",
                "fullCommandText": "ls",
                "intention": "List files",
                "commands": [],
                "possiblePaths": [],
                "possibleUrls": [],
                "hasWriteFileRedirection": False,
                "canOfferSessionApproval": False,
                "managedApprovalRequired": True,
            },
            "promptRequest": {
                "kind": "commands",
                "fullCommandText": "ls",
                "intention": "List files",
                "commandIdentifiers": ["ls"],
                "canOfferSessionApproval": False,
                "assistedApproval": {"recommendation": "approve"},
            },
            "assistedApprovalAssessment": {
                "status": "completed",
                "recommendation": "requireApproval",
                "rationale": "The command modifies protected files.",
            },
        }
    )
    captured = {}
    session = CopilotSession("session-1", client=None, managed_settings_enabled=True)

    def handler(_request, invocation):
        captured.update(invocation)
        return PermissionNoResult()

    await session._execute_permission_and_respond(
        data.request_id,
        data.permission_request,
        handler,
        data.prompt_request,
        data.assisted_approval_assessment,
    )

    prompt_request = captured["prompt_request"]
    assert captured["request_id"] == "permission-1"
    assert isinstance(prompt_request, PermissionPromptRequestCommands)
    assert prompt_request.managed_approval_required is None
    assert prompt_request.assisted_approval is not None
    assert prompt_request.assisted_approval.recommendation is AssistedApprovalRecommendation.APPROVE
    assessment = captured["assisted_approval_assessment"]
    assert isinstance(assessment, AssistedApprovalAssessmentCompleted)
    assert assessment.recommendation is AssistedApprovalCompletedRecommendation.REQUIRE_APPROVAL
    assert assessment.rationale == "The command modifies protected files."
    assert captured["managed_settings_enabled"] is True


@pytest.mark.parametrize("program_tool_call_id", [None, "program-parent"])
async def test_broadcast_permission_callback_preserves_program_ownership(
    program_tool_call_id: str | None,
) -> None:
    data = {
        "requestId": "permission-1",
        "permissionRequest": {
            "kind": "read",
            "path": "/workspace/file.txt",
            "intention": "Read content",
        },
        "approvalPolicy": {
            "hostAutoApprovalAllowed": False,
            "canAcceptAssistedApproval": True,
        },
    }
    if program_tool_call_id is not None:
        data["programToolCallId"] = program_tool_call_id
    captured = {}
    invoked = asyncio.Event()
    session = CopilotSession("session-1", client=None)

    def handler(_request, invocation):
        captured.update(invocation)
        invoked.set()
        return PermissionNoResult()

    session._register_permission_handler(handler)
    session._dispatch_event(
        SessionEvent.from_dict(
            {
                "id": "00000000-0000-0000-0000-000000000001",
                "timestamp": "2026-01-01T00:00:00Z",
                "type": "permission.requested",
                "data": data,
            }
        )
    )
    await asyncio.wait_for(invoked.wait(), timeout=1)

    assert captured.get("program_tool_call_id") == program_tool_call_id
    assert ("program_tool_call_id" in captured) == (program_tool_call_id is not None)
    assert captured["host_auto_approval_allowed"] is False
    assert captured["can_accept_assisted_approval"] is True
    assert captured["requires_human_approval"] is False


def test_accept_assisted_approval_attributes_decision() -> None:
    attributed = accept_assisted_approval()
    assert isinstance(attributed.result, PermissionDecisionApproveOnce)
    ctx = attributed.decision_context
    assert ctx.source is PermissionDecisionSource.ASSISTED_APPROVAL
    assert ctx.response_capability is None
    assert ctx.surface is PermissionDecisionSurface.SDK
    assert ctx.outcome is PermissionDecisionOutcome.AUTO_APPROVED


def test_approval_policy_prefers_runtime_and_fails_closed_on_older_runtimes() -> None:
    managed_mcp = PermissionRequestMcp(
        read_only=True,
        server_name="srv",
        tool_name="read",
        tool_title="Read",
        managed_approval_required=True,
    )
    runtime_policy = _resolve_permission_approval_policy(
        managed_mcp,
        None,
        PermissionApprovalPolicy(
            host_auto_approval_allowed=False, can_accept_assisted_approval=True
        ),
    )
    assert runtime_policy.host_auto_approval_allowed is False
    assert runtime_policy.can_accept_assisted_approval is True

    # Under `python -O`, generated from_none skips its assert and leaves approval_policy as a dict.
    raw_dict_policy = _resolve_permission_approval_policy(
        managed_mcp,
        None,
        {"hostAutoApprovalAllowed": False, "canAcceptAssistedApproval": True},  # type: ignore[arg-type]
    )
    assert raw_dict_policy.host_auto_approval_allowed is False
    assert raw_dict_policy.can_accept_assisted_approval is True

    # Older runtimes without approvalPolicy allow host auto-approval on unmanaged non-bypass
    # requests, and fail closed to human approval on managed or sandbox-bypass requests.
    plain_shell = PermissionRequestShell(
        can_offer_session_approval=False,
        commands=[],
        full_command_text="ls",
        has_write_file_redirection=False,
        intention="List",
        possible_paths=[],
        possible_urls=[],
    )
    assisted_commands = PermissionPromptRequestCommands(
        can_offer_session_approval=False,
        command_identifiers=["ls"],
        full_command_text="ls",
        intention="List",
        assisted_approval=PermissionAssistedApproval(
            recommendation=AssistedApprovalRecommendation.APPROVE
        ),
    )
    older_plain = _resolve_permission_approval_policy(plain_shell, assisted_commands, None)
    assert older_plain.host_auto_approval_allowed is True
    assert older_plain.can_accept_assisted_approval is False

    older_managed = _resolve_permission_approval_policy(
        PermissionRequestShell(
            can_offer_session_approval=False,
            commands=[],
            full_command_text="ls",
            has_write_file_redirection=False,
            intention="List",
            possible_paths=[],
            possible_urls=[],
            managed_approval_required=True,
        ),
        assisted_commands,
        None,
    )
    assert older_managed.host_auto_approval_allowed is False
    assert older_managed.can_accept_assisted_approval is False
