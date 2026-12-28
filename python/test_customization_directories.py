# Copyright (c) Microsoft Corporation. All rights reserved.

from copy import deepcopy
from typing import cast
from unittest.mock import AsyncMock

import pytest

from copilot import CopilotClient, MCPServerConfig, RuntimeConnection
from copilot._jsonrpc import JsonRpcClient
from copilot.session import CustomAgentConfig, _MCPRawServerConfig


async def test_agent_raw_mcp_preserves_authored_fields_on_create_and_resume(monkeypatch):
    client = CopilotClient(
        mode="coding-agent", runtime=RuntimeConnection.for_tcp("127.0.0.1", 1234)
    )
    rpc = AsyncMock(spec=JsonRpcClient)
    captured = {}

    async def request(method, params, **kwargs):
        captured[method] = params
        response = {"sessionId": params["sessionId"]}
        if callback := kwargs.get("on_response_inline"):
            callback(response)
        return response

    rpc.request.side_effect = request
    monkeypatch.setattr(client, "_client", rpc)
    configs: list[dict[str, MCPServerConfig]] = [
        {
            "raw": cast(
                MCPServerConfig,
                _MCPRawServerConfig(
                    type="sse",
                    url=f"https://example.test/{label}",
                    tools=["*"],
                    cwd=f"{label}-cwd",
                    working_directory=f"{label}-working",
                    deferTools="never",
                    defer_tools="auto",
                    future={"nested": [revision, None, True]},
                ),
            ),
            "typed": {
                "command": "node",
                "working_directory": f"{label}-typed",
                "defer_tools": "never",
            },
        }
        for label, revision in (("created", 9007199254740993), ("resumed", 9007199254740995))
    ]
    before = deepcopy(configs)
    typed_servers: dict[str, MCPServerConfig] = {
        "local": {"command": "node", "working_directory": "typed-only"}
    }
    typed_agent = CustomAgentConfig(name="typed-agent", prompt="p", mcp_servers=typed_servers)
    try:
        created = await client.create_session(
            agents={
                "definitions": [
                    {"name": "raw-agent", "prompt": "p", "mcp_servers": configs[0]},
                    typed_agent,
                ]
            }
        )
        await client.resume_session(
            created.session_id,
            agents={
                "definitions": [
                    {"name": "raw-agent", "prompt": "p", "mcp_servers": configs[1]},
                    typed_agent,
                ]
            },
        )
        for method, label, expected in zip(
            ("session.create", "session.resume"), ("created", "resumed"), before
        ):
            mixed, typed = captured[method]["agents"]["definitions"]
            wire = mixed["mcpServers"]
            assert wire["raw"] == expected["raw"]
            assert wire["typed"] == {
                "command": "node",
                "cwd": f"{label}-typed",
                "deferTools": "never",
            }
            assert typed["mcpServers"] == {"local": {"command": "node", "cwd": "typed-only"}}
        assert configs == before
    finally:
        await client.force_stop()


@pytest.mark.parametrize("included_builtin_agents", [None, [], ["explore"]])
async def test_create_and_resume_preserve_builtin_agent_allowlist(
    monkeypatch, included_builtin_agents
):
    client = CopilotClient(
        mode="coding-agent", runtime=RuntimeConnection.for_tcp("localhost", 1234)
    )
    rpc = AsyncMock(spec=JsonRpcClient)
    captured = {}

    async def request(method, params, **kwargs):
        captured[method] = params
        result = {"sessionId": params["sessionId"]}
        if callback := kwargs.get("on_response_inline"):
            callback(result)
        return result

    rpc.request.side_effect = request
    monkeypatch.setattr(client, "_client", rpc)
    try:
        session = await client.create_session(
            agents={"included_builtin_agents": included_builtin_agents}
        )
        await client.resume_session(
            session.session_id, agents={"included_builtin_agents": included_builtin_agents}
        )
        for method in ("session.create", "session.resume"):
            if included_builtin_agents is None:
                assert "includedBuiltinAgents" not in captured[method].get("agents", {})
            else:
                assert (
                    captured[method]["agents"]["includedBuiltinAgents"] == included_builtin_agents
                )
    finally:
        await client.force_stop()


@pytest.mark.parametrize("plugin_directories", [None, []])
async def test_create_and_resume_preserve_explicit_empty_plugin_directories(
    monkeypatch, plugin_directories
):
    # An explicitly empty list must reach the runtime: on resume it unloads the
    # plugins the session mounted from these directories, which omitting the key
    # cannot express.
    client = CopilotClient(
        mode="coding-agent", runtime=RuntimeConnection.for_tcp("localhost", 1234)
    )
    rpc = AsyncMock(spec=JsonRpcClient)
    captured = {}

    async def request(method, params, **kwargs):
        captured[method] = params
        result = {"sessionId": params["sessionId"]}
        if callback := kwargs.get("on_response_inline"):
            callback(result)
        return result

    rpc.request.side_effect = request
    monkeypatch.setattr(client, "_client", rpc)
    try:
        session = await client.create_session(plugins={"directories": plugin_directories})
        await client.resume_session(session.session_id, plugins={"directories": plugin_directories})
        for method in ("session.create", "session.resume"):
            if plugin_directories is None:
                assert "directories" not in captured[method].get("plugins", {})
            else:
                assert captured[method]["plugins"]["directories"] == plugin_directories
    finally:
        await client.force_stop()


@pytest.mark.parametrize("disabled_skills", [None, [], ["foo"]])
async def test_resume_sends_explicit_empty_disabled_skills(monkeypatch, disabled_skills):
    # The runtime replaces a loaded session's disabled skills whenever the key is
    # present, so an empty list must reach it to re-enable them; None keeps them.
    client = CopilotClient(
        mode="coding-agent", runtime=RuntimeConnection.for_tcp("localhost", 1234)
    )
    rpc = AsyncMock(spec=JsonRpcClient)
    captured = {}

    async def request(method, params, **kwargs):
        captured[method] = params
        result = {"sessionId": params["sessionId"]}
        if callback := kwargs.get("on_response_inline"):
            callback(result)
        return result

    rpc.request.side_effect = request
    monkeypatch.setattr(client, "_client", rpc)
    try:
        await client.resume_session("s1", skills={"disabled_skills": disabled_skills})
        if disabled_skills is None:
            assert "disabledSkills" not in captured["session.resume"].get("skills", {})
        else:
            assert captured["session.resume"]["skills"]["disabledSkills"] == disabled_skills
    finally:
        await client.force_stop()


@pytest.mark.parametrize("roots", [None, [], ["relative-root", "other-root"]])
async def test_customization_roots_preserved_on_create_and_resume(monkeypatch, roots):
    client = CopilotClient(
        mode="coding-agent", runtime=RuntimeConnection.for_tcp("localhost", 1234)
    )
    rpc = AsyncMock(spec=JsonRpcClient)
    requests = {}

    async def request(method, params, **kwargs):
        requests[method] = params
        if method in ("session.create", "session.resume"):
            response = {"sessionId": params["sessionId"]}
            if callback := kwargs.get("on_response_inline"):
                callback(response)
            return response
        return {}

    rpc.request.side_effect = request
    monkeypatch.setattr(client, "_client", rpc)
    skills = None if roots is None else [f"{root}-skills" for root in roots]
    agents = None if roots is None else [f"{root}-agents" for root in roots]
    instructions = None if roots is None else [f"{root}-instructions" for root in roots]
    hooks = None if roots is None else [f"{root}-hooks" for root in roots]
    try:
        session = await client.create_session(
            working_directory="request-cwd",
            enable_config_discovery=False,
            hooks={
                "enable_repository_hooks": False,
                "enable_host_hooks": False,
                "directories": hooks,
            },
            skills={"directories": skills},
            agents={"directories": agents},
            instructions={"directories": instructions},
        )
        await client.resume_session(
            session.session_id,
            working_directory="resume-cwd",
            enable_config_discovery=False,
            hooks={
                "enable_repository_hooks": False,
                "enable_host_hooks": False,
                "directories": hooks,
            },
            skills={"directories": skills},
            agents={"directories": agents},
            instructions={"directories": instructions},
        )
        for method in ("session.create", "session.resume"):
            payload = requests[method]
            for group, expected in (
                ("skills", skills),
                ("agents", agents),
                ("instructions", instructions),
                ("hooks", hooks),
            ):
                if expected is None:
                    assert "directories" not in payload.get(group, {})
                else:
                    assert payload[group]["directories"] == expected
            assert payload["enableConfigDiscovery"] is False
            assert payload["hooks"]["enableRepositoryHooks"] is False
            assert payload["hooks"]["enableHostHooks"] is False
            assert "additionalDirectories" not in payload.get("filesystem", {})
            assert "definitions" not in payload.get("agents", {})
            assert "hasHandlers" not in payload.get("hooks", {})
    finally:
        await client.force_stop()
