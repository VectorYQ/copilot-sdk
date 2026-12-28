"""Spawned client lifetime for SDK tests that require force-stop teardown."""

from collections.abc import AsyncGenerator
from contextlib import asynccontextmanager

from copilot import CopilotClient, RuntimeConnection
from e2e.testharness import CLI_PATH


@asynccontextmanager
async def spawned_client() -> AsyncGenerator[CopilotClient, None]:
    client = CopilotClient(
        mode="coding-agent", runtime=RuntimeConnection.for_spawned_stdio(path=CLI_PATH)
    )
    await client.start()
    try:
        yield client
    finally:
        await client.force_stop()
