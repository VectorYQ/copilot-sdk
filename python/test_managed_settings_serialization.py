# Copyright (c) Microsoft Corporation. All rights reserved.

"""Exercise the explicit serializer through the public create/resume paths."""

import json
from unittest.mock import Mock

import pytest

from copilot import CopilotClient, RuntimeConnection
from copilot._jsonrpc import JsonRpcClient
from copilot.client import ManagedSettings, ManagedSettingsPermissions
from copilot.rpc import (
    SessionManagedBypassPermissionsMode,
    SessionManagedPermissions,
    SessionManagedSandbox,
    SessionManagedSandboxPermissions,
)


@pytest.mark.parametrize("value", [False, "future-policy-mode"])
def test_generated_managed_permissions_preserve_scalar_wire_values(value):
    assert isinstance(value, SessionManagedBypassPermissionsMode)
    wire = {"disableBypassPermissionsMode": value}
    settings = SessionManagedPermissions.from_dict(wire)
    assert settings.to_dict() == wire


@pytest.mark.parametrize("value", [42, {}, []])
def test_generated_managed_permissions_reject_other_json_kinds(value):
    with pytest.raises(AssertionError):
        SessionManagedPermissions.from_dict({"disableBypassPermissionsMode": value})


@pytest.mark.parametrize("method", ["session.create", "session.resume"])
@pytest.mark.parametrize("root", [True, False, "disable", "future-fail-closed-mode"])
async def test_managed_bypass_injection_serialization(method, root):
    client = CopilotClient(
        mode="coding-agent", runtime=RuntimeConnection.for_tcp("localhost", 1234)
    )
    captured = []

    async def request(requested, params, **kwargs):
        if requested == method:
            captured.append(json.loads(json.dumps(params)))
            response = {"sessionId": params["sessionId"]}
            if callback := kwargs.get("on_response_inline"):
                callback(response)
            return response
        if requested == "session.detach":
            return {"success": True}
        raise AssertionError(f"Unexpected request: {requested}")

    rpc = Mock(spec=JsonRpcClient)
    rpc.request = request
    client._client = rpc
    override = not root if isinstance(root, bool) else False
    settings = ManagedSettings(
        permissions=ManagedSettingsPermissions(disable_bypass_permissions_mode=root),
        sandbox=SessionManagedSandbox(
            permissions=SessionManagedSandboxPermissions(disable_bypass_permissions_mode=override)
        ),
    )
    if method == "session.create":
        session = await client.create_session(policy={"managed_settings": settings})
    else:
        session = await client.resume_session(
            "session-managed", policy={"managed_settings": settings}
        )
    try:
        assert len(captured) == 1
        assert captured[0]["policy"]["managedSettings"] == {
            "permissions": {"disableBypassPermissionsMode": root},
            "sandbox": {"permissions": {"disableBypassPermissionsMode": override}},
        }
    finally:
        await session.disconnect()
