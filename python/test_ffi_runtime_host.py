import asyncio
import gc
import threading
import weakref
from collections.abc import Callable
from unittest.mock import AsyncMock, Mock, patch

import pytest

from copilot import CopilotClient, RuntimeConnection
from copilot._ffi_runtime_host import FfiRuntimeHost
from copilot._jsonrpc import JsonRpcClient, ProcessExitedError


class _TestLibrary:
    connection_admit_owned_host: Callable[[int], bool] | None = None

    def __init__(self) -> None:
        self.allow_close = False
        self.close_calls = 0
        self.shutdown_calls = 0
        self.shutdown = threading.Event()
        self.ui_calls: list[tuple[int, int | bool]] = []
        self.ui_result = True

    def connection_set_ui_thread_handler(self, connection_id: int, enabled: bool) -> bool:
        self.ui_calls.append((connection_id, enabled))
        return self.ui_result

    def connection_run_ui_action(self, connection_id: int, action_id: int) -> bool:
        self.ui_calls.append((connection_id, action_id))
        return self.ui_result

    def connection_close(self, _connection_id: int) -> bool:
        self.close_calls += 1
        return self.allow_close

    def host_shutdown(self, _server_id: int) -> bool:
        self.shutdown_calls += 1
        self.shutdown.set()
        return True


def test_dispose_retains_callback_until_connection_close_succeeds():
    library = _TestLibrary()
    with (
        patch("copilot._ffi_runtime_host._load_library", return_value=library),
        patch("copilot._ffi_runtime_host._CLEANUP_RETRY_INTERVAL_SECONDS", 0.01),
    ):
        host = FfiRuntimeHost("test-runtime", None)
        callback = object()
        host._server_id = 11
        host._connection_id = 21
        host._outbound_callback = callback

        host.dispose()

        assert host._outbound_callback is callback
        assert host._connection_id == 21
        assert library.close_calls >= 1
        assert library.shutdown_calls == 0

        library.allow_close = True
        library.shutdown.wait()

        assert host._outbound_callback is None
        assert host._connection_id == 0
        assert library.close_calls >= 2
        assert library.shutdown_calls == 1

        close_calls_after_cleanup = library.close_calls
        host.dispose()
        # Retries run only from the cleanup timer, so none can follow if none is pending.
        assert host._cleanup_timer is None
        assert library.close_calls == close_calls_after_cleanup
        assert library.shutdown_calls == 1


class _OpeningLibrary(_TestLibrary):
    def __init__(self, connection_id: int) -> None:
        super().__init__()
        self.connection_id = connection_id

    def host_start(self, *_args: object) -> int:
        return 11

    def connection_open(self, *_args: object) -> int:
        return self.connection_id


def _release_host(host: FfiRuntimeHost | None, library: _OpeningLibrary) -> None:
    # Keep the class-level registries clean for later tests even when an
    # assertion fails while the host is still rooted.
    if host is None:
        return
    library.allow_close = True
    host.dispose()
    FfiRuntimeHost._callback_rooted_hosts.discard(host)
    FfiRuntimeHost._quarantined_hosts.discard(host)


def _start_and_drop_host(library: _OpeningLibrary) -> weakref.ref[FfiRuntimeHost]:
    with patch("copilot._ffi_runtime_host._load_library", return_value=library):
        host = FfiRuntimeHost("test-runtime", None)
    try:
        if library.connection_id:
            host.start_blocking()
        else:
            with pytest.raises(RuntimeError, match="connection_open failed"):
                host.start_blocking()
    except BaseException:
        _release_host(host, library)
        raise
    return weakref.ref(host)


def test_open_connection_roots_callback_until_connection_close_succeeds():
    library = _OpeningLibrary(connection_id=21)
    # Native code holds only the callback's address; the application dropping
    # every reference must not let the host -> callback cycle be collected.
    host_ref = _start_and_drop_host(library)
    try:
        gc.collect()
        host = host_ref()
        assert host is not None, "An open connection's outbound callback was collected"
        assert host._outbound_callback is not None

        library.allow_close = True
        host.dispose()
        assert host._outbound_callback is None
        del host
        gc.collect()
        assert host_ref() is None, "A closed connection's host stayed rooted"
    finally:
        _release_host(host_ref(), library)


def test_refused_connection_does_not_root_callback():
    library = _OpeningLibrary(connection_id=0)
    host_ref = _start_and_drop_host(library)
    try:
        gc.collect()
        assert host_ref() is None, "A refused connection's host stayed rooted"
    finally:
        _release_host(host_ref(), library)


def test_ui_actions_are_synchronous_connection_scoped_and_reject_after_disposal():
    library = _TestLibrary()
    library.allow_close = True
    with patch("copilot._ffi_runtime_host._load_library", return_value=library):
        host = FfiRuntimeHost("test-runtime", None)
    host._server_id = 11
    host._connection_id = 21
    try:
        host.configure_ui_thread(True)
        host.run_ui_action(42)
        assert library.ui_calls == [(21, True), (21, 42)]
        library.ui_result = False
        with pytest.raises(RuntimeError, match="retired, already executed"):
            host.run_ui_action(42)
    finally:
        host.dispose()
    with pytest.raises(RuntimeError, match="retired, already executed"):
        host.run_ui_action(43)
    assert library.ui_calls == [(21, True), (21, 42), (21, 42)]


async def test_rejected_controller_admission_fails_client_start_and_releases_native_host():
    library = _OpeningLibrary(connection_id=21)
    library.allow_close = True
    admission = Mock(return_value=False)
    library.connection_admit_owned_host = admission
    with (
        patch("copilot._ffi_runtime_host._load_library", return_value=library),
        patch.object(CopilotClient, "_resolve_inprocess_runtime", return_value="test-runtime"),
        patch.object(FfiRuntimeHost, "create") as create_host,
    ):
        create_host.return_value = FfiRuntimeHost("test-runtime", None)
        client = CopilotClient(mode="coding-agent", runtime=RuntimeConnection.for_inprocess())
        try:
            with pytest.raises(
                RuntimeError, match="Failed to admit the SDK-owned runtime controller"
            ):
                await client.start()
            admission.assert_called_once_with(21)
            assert library.close_calls == 1
            assert library.shutdown_calls == 1
            assert client._ffi_host is None
        finally:
            await client.force_stop()


async def test_graceful_stop_settles_pending_rpc(monkeypatch):
    written = threading.Event()

    class Library(_OpeningLibrary):
        def connection_write(self, *_args: object) -> bool:
            written.set()
            return True

    library = Library(connection_id=21)
    library.allow_close = True
    with (
        patch("copilot._ffi_runtime_host._load_library", return_value=library),
        patch.object(CopilotClient, "_resolve_inprocess_runtime", return_value="test-runtime"),
    ):
        host = FfiRuntimeHost("test-runtime", None)
        client = CopilotClient(mode="coding-agent", runtime=RuntimeConnection.for_inprocess())
    rpc = JsonRpcClient(host.process)
    runtime = Mock(shutdown=AsyncMock())
    pending = None
    try:
        host.start_blocking()
        rpc.start()
        client._ffi_host = host
        client._process = host.process
        client._client = rpc
        client._rpc = Mock(runtime=runtime)
        client._state = "connected"
        pending = asyncio.create_task(rpc.request("test.pending"))
        await asyncio.to_thread(written.wait)
        assert not pending.done()

        reader = rpc._read_thread
        assert reader is not None
        join_reader = reader.join

        def join_after_transport_close(timeout: float | None = None) -> None:
            assert host._receive_buffer._closed, "Joined the reader before delivering transport EOF"
            join_reader(timeout)

        monkeypatch.setattr(reader, "join", join_after_transport_close)
        await client.stop()
        settled = asyncio.Event()
        asyncio.get_running_loop().call_soon(settled.set)
        await settled.wait()

        assert client._state == "disconnected"
        assert not reader.is_alive(), "Client stopped without joining its reader"
        assert library.shutdown_calls == 1
        runtime.shutdown.assert_awaited_once()
        assert pending.done(), "Client stopped its native host but left the RPC request pending"
        with pytest.raises(ProcessExitedError):
            await pending
        assert rpc.pending_requests == {}
        await client.stop()
        assert library.shutdown_calls == 1
    finally:
        if pending is not None:
            pending.cancel()
            await asyncio.gather(pending, return_exceptions=True)
        await asyncio.to_thread(host.dispose)
        await rpc.stop()


@pytest.mark.parametrize("cancel_stop", [False, True])
async def test_graceful_stop_keeps_runtime_owned_until_native_cleanup_finishes(
    monkeypatch, cancel_stop
):
    loop = asyncio.get_running_loop()
    shutdown_started = asyncio.Event()
    disposed = asyncio.Event()
    release_shutdown = threading.Event()

    class Library(_OpeningLibrary):
        def host_shutdown(self, server_id: int) -> bool:
            loop.call_soon_threadsafe(shutdown_started.set)
            release_shutdown.wait()
            return super().host_shutdown(server_id)

    library = Library(connection_id=21)
    library.allow_close = True
    with (
        patch("copilot._ffi_runtime_host._load_library", return_value=library),
        patch.object(CopilotClient, "_resolve_inprocess_runtime", return_value="test-runtime"),
    ):
        host = FfiRuntimeHost("test-runtime", None)
        replacement_host = FfiRuntimeHost("test-runtime", None)
        client = CopilotClient(mode="coding-agent", runtime=RuntimeConnection.for_inprocess())
    rpc = JsonRpcClient(host.process)
    dispose = host.dispose

    def dispose_and_signal():
        try:
            dispose()
        finally:
            loop.call_soon_threadsafe(disposed.set)

    monkeypatch.setattr(host, "dispose", dispose_and_signal)

    async def reject_replacement():
        # Failed startup also disposes the old host, so unblock its cleanup first.
        release_shutdown.set()
        raise AssertionError("Started a replacement runtime before native cleanup finished")

    start_runtime = AsyncMock(side_effect=reject_replacement)
    start_cli_server = client._start_cli_server
    monkeypatch.setattr(client, "_start_cli_server", start_runtime)
    monkeypatch.setattr(FfiRuntimeHost, "create", Mock(return_value=replacement_host))
    monkeypatch.setattr(client, "_initialize_connection", AsyncMock())
    stopping = None
    try:
        host.start_blocking()
        client._ffi_host = host
        client._process = host.process
        client._client = rpc
        client._rpc = Mock(runtime=Mock(shutdown=AsyncMock()))
        client._state = "connected"
        rpc.on_close = client._handle_connection_close
        rpc.start()

        stopping = asyncio.create_task(client.stop())
        await shutdown_started.wait()
        reader = rpc._read_thread
        assert reader is not None
        await asyncio.to_thread(reader.join)

        with pytest.raises(RuntimeError, match="Client disconnected during session initialization"):
            await client.start()
        start_runtime.assert_not_awaited()
        assert client._ffi_host is host
        assert client._process is host.process
        assert client._client is rpc
        if cancel_stop:
            stopping.cancel()
            with pytest.raises(asyncio.CancelledError):
                await stopping
        release_shutdown.set()
        await disposed.wait()
        if not cancel_stop:
            await stopping
            assert client._ffi_host is None
            assert client._process is None
            assert client._client is None

        assert library.shutdown_calls == 1
        assert host._server_id == 0
        assert host._connection_id == 0
        monkeypatch.setattr(client, "_start_cli_server", start_cli_server)
        await client.start()
        assert client._ffi_host is replacement_host
        assert client._process is replacement_host.process
        assert client._client is not None and client._client is not rpc
        assert not client._client.is_closed
        assert client._state == "connected"
    finally:
        release_shutdown.set()
        if stopping is not None:
            await asyncio.gather(stopping, return_exceptions=True)
        await client.force_stop()


@pytest.mark.parametrize("method", ["stop", "force_stop"])
async def test_client_shutdown_keeps_event_loop_responsive_until_native_cleanup_finishes(method):
    loop = asyncio.get_running_loop()
    loop_response = threading.Event()

    class BlockingLibrary(_TestLibrary):
        def host_shutdown(self, server_id: int) -> bool:
            # Returns only once the event loop runs the callback, so a shutdown that
            # blocks the loop deadlocks here and the suite timeout reports it.
            loop.call_soon_threadsafe(loop_response.set)
            loop_response.wait()
            return super().host_shutdown(server_id)

    library = BlockingLibrary()
    library.allow_close = True
    with patch("copilot._ffi_runtime_host._load_library", return_value=library):
        host = FfiRuntimeHost("test-runtime", None)
    host._server_id = 11
    host._connection_id = 21
    host._outbound_callback = object()

    client = CopilotClient(
        mode="coding-agent", runtime=RuntimeConnection.for_spawned_stdio(path="copilot")
    )
    client._ffi_host = host
    client._process = host.process
    client._state = "connected"

    await getattr(client, method)()

    assert library.shutdown.is_set(), "Client shutdown returned before native cleanup"
    assert library.shutdown_calls == 1
    assert host._server_id == 0
    assert host._connection_id == 0
    assert host._outbound_callback is None
    assert client._ffi_host is None
    assert client._process is None
    assert client._state == "disconnected"
