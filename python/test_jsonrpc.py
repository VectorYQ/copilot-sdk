"""
JsonRpcClient Unit Tests

Tests for the JSON-RPC client implementation, focusing on proper handling
of large payloads and short reads from pipes.
"""

import asyncio
import contextvars
import io
import json
import logging
import os
import subprocess
import sys
import threading

import pytest

import copilot
from copilot._jsonrpc import JsonRpcClient, ProcessExitedError


@pytest.mark.parametrize("method", ["sessions.import", "memories.import", "ping"])
async def test_import_error_logs_preserve_caller_error_without_payload(method, monkeypatch, caplog):
    assert "JsonRpcError" in copilot.__all__
    client = JsonRpcClient(MockProcess())
    client._loop = asyncio.get_running_loop()
    message_text = "Unsupported session record type 'private-import-content'."
    data = {"externalId": "private-import-id"}

    async def respond(message):
        client._handle_message(
            {
                "jsonrpc": "2.0",
                "id": message["id"],
                "error": {"code": -32000, "message": message_text, "data": data},
            }
        )

    monkeypatch.setattr(client, "_send_message", respond)
    with caplog.at_level(logging.WARNING, logger="copilot._jsonrpc"):
        with pytest.raises(copilot.JsonRpcError) as caught:
            await client.request(method)

    assert caught.value.code == -32000
    assert caught.value.message == message_text
    assert caught.value.data == data
    assert str(caught.value) == f"JSON-RPC Error -32000: {message_text}"
    assert client.pending_requests == {}
    record = next(record for record in caplog.records if record.method == method)
    assert record.status == "failed"
    assert record.request_id
    assert record.elapsed_ms >= 0
    if method == "ping":
        assert message_text in caplog.text
    else:
        assert not record.exc_info
        assert "private-import" not in caplog.text


class MockProcess:
    """Mock subprocess.Popen for testing JSON-RPC client"""

    def __init__(self):
        self.stdin = io.BytesIO()
        self.stdout = None  # Will be set per test
        self.returncode = None

    def poll(self):
        return self.returncode


async def test_notification_burst_shares_wakeup_and_preserves_delivery(monkeypatch):
    client = JsonRpcClient(MockProcess())
    loop = client._loop = asyncio.get_running_loop()
    value = contextvars.ContextVar("notification_value")
    events = []
    errors = []
    delivered = asyncio.Event()
    wakeups = []
    call_soon_threadsafe = loop.call_soon_threadsafe

    def schedule(callback, *args, **kwargs):
        wakeups.append(callback)
        return call_soon_threadsafe(callback, *args, **kwargs)

    def notify(method, params):
        assert threading.get_ident() == event_loop_thread
        events.append((method, value.get()))
        if method == "first":
            client._handle_message({"method": "later", "params": {}})
        elif method == "fails":
            raise ValueError("notification failed")
        elif method == "later":
            delivered.set()

    def receive():
        for index, method in enumerate(("first", "fails", "last")):
            value.set(index)
            client._handle_message({"method": method, "params": {}})

    monkeypatch.setattr(loop, "call_soon_threadsafe", schedule)
    monkeypatch.setattr(loop, "call_exception_handler", errors.append)
    client.set_notification_handler(notify)
    event_loop_thread = threading.get_ident()
    reader = threading.Thread(target=receive)
    try:
        reader.start()
        reader.join()
        burst_wakeups = len(wakeups)
        loop.call_soon(lambda: events.append(("yield", None)))
        await delivered.wait()
        assert events == [
            ("first", 0),
            ("fails", 1),
            ("last", 2),
            ("yield", None),
            ("later", 0),
        ]
        assert len(errors) == 1
        assert isinstance(errors[0]["exception"], ValueError)
        assert str(errors[0]["exception"]) == "notification failed"
        assert burst_wakeups == 1, "A pending burst should not wake the loop for every notification"
    finally:
        await client.stop()


async def test_notification_arriving_during_delivery_gets_a_later_callback():
    client = JsonRpcClient(MockProcess())
    loop = client._loop = asyncio.get_running_loop()
    initial_queued = threading.Event()
    delivery_started = threading.Event()
    later_queued = threading.Event()
    delivered = asyncio.Event()
    events = []

    def notify(method, params):
        events.append(method)
        if method == "first":
            delivery_started.set()
            later_queued.wait()
        else:
            delivered.set()

    def receive():
        client._handle_message({"method": "first"})
        initial_queued.set()
        delivery_started.wait()
        client._handle_message({"method": "later"})
        later_queued.set()

    client.set_notification_handler(notify)
    reader = threading.Thread(target=receive)
    try:
        reader.start()
        initial_queued.wait()
        loop.call_soon(events.append, "yield")
        await delivered.wait()
        assert events == ["first", "yield", "later"]
    finally:
        delivery_started.set()
        later_queued.set()
        reader.join()
        await client.stop()


def test_interrupted_notification_delivery_keeps_remaining_notifications_queued(monkeypatch):
    client = JsonRpcClient(MockProcess())
    loop = client._loop = asyncio.new_event_loop()
    answered = loop.create_future()
    events = []

    def notify(method, params):
        events.append(method)
        if method == "interrupt":
            client._handle_message({"method": "later"})
            raise KeyboardInterrupt

    def ordered(params):
        events.append("request")
        return {}

    async def answer(request_id, result):
        answered.set_result(request_id)

    client.set_notification_handler(notify)
    client.set_request_handler("ordered", ordered, ordered=True)
    monkeypatch.setattr(client, "_send_response", answer)
    client._handle_message({"method": "interrupt"})
    client._handle_message({"method": "remaining"})
    # A request and close cleanup queued behind the batch must still follow its remainder.
    client._handle_message({"id": 1, "method": "ordered"})
    client._call_soon_after_notifications(events.append, "close")
    try:
        with pytest.raises(KeyboardInterrupt):
            loop.run_forever()
        assert loop.run_until_complete(answered) == 1
    finally:
        loop.close()

    assert events == ["interrupt", "remaining", "request", "close", "later"]


def test_notification_after_loop_close_is_not_queued_into_discarded_batch():
    client = JsonRpcClient(MockProcess())
    loop = client._loop = asyncio.new_event_loop()
    client.set_notification_handler(lambda method, params: None)
    client._handle_message({"method": "scheduled"})
    loop.close()

    with pytest.raises(RuntimeError, match="closed"):
        client._handle_message({"method": "after-close"})


async def test_notification_batches_preserve_rpc_and_close_order(monkeypatch):
    client = JsonRpcClient(MockProcess())
    loop = client._loop = asyncio.get_running_loop()
    client._running = True
    response = loop.create_future()
    client.pending_requests["response"] = response
    closed = asyncio.Event()
    answered = asyncio.Event()
    events = []
    answers = []

    def notify(method, params):
        events.append((method, response.done()))

    def ordered(params):
        events.append(("request", response.done()))
        return {"ok": True}

    async def answer(request_id, result):
        answers.append((request_id, result))
        answered.set()

    def close_on_loop():
        events.append(("close", response.done()))
        closed.set()

    def receive():
        for message in (
            {"method": "before"},
            {"id": "response", "result": "result"},
            {"method": "after-response"},
            {"id": 1, "method": "ordered"},
            {"method": "after-request"},
            {"method": "specific"},
            {"method": "after-specific"},
        ):
            client._handle_message(message)
        client._report_close()

    client.set_notification_handler(notify)
    client.set_request_handler("ordered", ordered, ordered=True)
    client.set_notification_method_handler("specific", lambda params: notify("specific", params))
    client.on_close = lambda: loop.call_soon_threadsafe(close_on_loop)
    monkeypatch.setattr(client, "_send_response", answer)
    reader = threading.Thread(target=receive)
    try:
        reader.start()
        reader.join()
        await closed.wait()
        await answered.wait()
        assert response.result() == "result"
        assert answers == [(1, {"ok": True})]
        assert events == [
            ("before", False),
            ("after-response", True),
            ("request", True),
            ("after-request", True),
            ("specific", True),
            ("after-specific", True),
            ("close", True),
        ]
    finally:
        await client.stop()


@pytest.mark.parametrize("prepare_inline", [False, True])
async def test_notification_preparation_keeps_delivery_on_event_loop(prepare_inline):
    client = JsonRpcClient(MockProcess())
    client._loop = asyncio.get_running_loop()
    prepared_threads = []
    delivered_threads = []
    delivered = asyncio.Event()

    async def deliver():
        delivered_threads.append(threading.get_ident())
        delivered.set()

    def prepare(params):
        prepared_threads.append(threading.get_ident())
        return deliver()

    def receive():
        client._handle_message({"method": "test.notification", "params": {}})

    client.set_notification_method_handler(
        "test.notification", prepare, prepare_inline=prepare_inline
    )
    try:
        reader = threading.Thread(target=receive)
        reader.start()
        reader.join()
        assert len(prepared_threads) == int(prepare_inline)
        await delivered.wait()
        assert prepared_threads == [reader.ident if prepare_inline else threading.get_ident()]
        assert delivered_threads == [threading.get_ident()]

        delivered.clear()
        client.set_notification_method_handler("test.notification", prepare)
        replacement_reader = threading.Thread(target=receive)
        replacement_reader.start()
        replacement_reader.join()
        assert len(prepared_threads) == 1
        await delivered.wait()
        assert prepared_threads[1:] == [threading.get_ident()]
        assert delivered_threads == [threading.get_ident(), threading.get_ident()]
    finally:
        await client.stop()


@pytest.mark.parametrize(
    ("cleanup_outcome", "abandon"),
    [
        ("success", "cancel"),
        ("error", "cancel"),
        ("close", "cancel"),
        ("ack", "cancel"),
        ("ack", "timeout"),
        ("ack_cleanup_error", "cancel"),
        ("ack_cleanup_error", "timeout"),
        ("ack_data_error", "cancel"),
        ("start_error", "cancel"),
    ],
)
async def test_typed_transport_start_retains_canceled_response(
    monkeypatch, cleanup_outcome, abandon
):
    from copilot._generated.rpc import (
        HostTransportKind,
        HostTransportProtocol,
        HostTransportStartRequest,
        ServerHostTransportsApi,
    )

    client = JsonRpcClient(MockProcess())
    client._loop = asyncio.get_running_loop()
    sent = asyncio.Queue()

    async def send(message, **kwargs):
        sent.put_nowait(message)

    monkeypatch.setattr(client, "_send_message", send)
    start = asyncio.create_task(
        ServerHostTransportsApi(client).start(
            HostTransportStartRequest(
                protocol=HostTransportProtocol.JSON_RPC, transport=HostTransportKind.TCP
            ),
            timeout=0 if abandon == "timeout" else None,
        )
    )
    request = await asyncio.wait_for(sent.get(), timeout=5)
    assert request["method"] == "host.transports.start"
    if abandon == "cancel":
        start.cancel()
    cancellation = await asyncio.wait_for(sent.get(), timeout=5)
    assert cancellation == {
        "jsonrpc": "2.0",
        "method": "$/cancelRequest",
        "params": {"id": request["id"]},
    }
    if cleanup_outcome == "close":
        client._fail_pending_requests("owner disconnected")
        with pytest.raises(ProcessExitedError, match="owner disconnected"):
            await start
        return
    if cleanup_outcome in ("ack", "ack_cleanup_error", "ack_data_error", "start_error"):
        error: dict[str, object] = {
            "code": -32000 if cleanup_outcome == "start_error" else -32800,
            "message": (
                "start failed"
                if cleanup_outcome == "start_error"
                else "Request cancelled; transport completion: listener cleanup failed"
                if cleanup_outcome == "ack_cleanup_error"
                else "Request cancelled"
            ),
        }
        if cleanup_outcome == "ack_data_error":
            error["data"] = {"cleanupFailure": "listener cleanup failed"}
        client._handle_message(
            {
                "jsonrpc": "2.0",
                "id": request["id"],
                "error": error,
            }
        )
        expected = (
            copilot.JsonRpcError
            if cleanup_outcome != "ack"
            else TimeoutError
            if abandon == "timeout"
            else asyncio.CancelledError
        )
        with pytest.raises(expected) as raised:
            await start
        if cleanup_outcome in ("ack_cleanup_error", "ack_data_error"):
            assert isinstance(raised.value, copilot.JsonRpcError)
            assert raised.value.code == -32800
            assert raised.value.message == error["message"]
            assert raised.value.data == error.get("data")
        assert client.pending_requests == {}
        assert sent.empty(), "A failed start must not stop another listener"
        return

    client._handle_message(
        {"jsonrpc": "2.0", "id": request["id"], "result": {"transportId": "new-listener"}}
    )
    stop = await asyncio.wait_for(sent.get(), timeout=5)
    assert stop["method"] == "host.transports.stop"
    assert stop["params"] == {"transportId": "new-listener"}
    # A second caller cancellation must not discard the cleanup response.
    start.cancel()
    if cleanup_outcome == "error":
        client._handle_message(
            {
                "jsonrpc": "2.0",
                "id": stop["id"],
                "error": {"code": -32000, "message": "listener cleanup failed"},
            }
        )
        with pytest.raises(copilot.JsonRpcError, match="listener cleanup failed"):
            await start
    else:
        client._handle_message({"jsonrpc": "2.0", "id": stop["id"], "result": {}})
        with pytest.raises(asyncio.CancelledError):
            await start
    assert client.pending_requests == {}


async def test_stop_fails_all_pending_requests_without_eof(monkeypatch):
    read_fd, write_fd = os.pipe()
    with os.fdopen(read_fd, "rb") as stdout, os.fdopen(write_fd, "wb") as writer:
        process = MockProcess()
        process.stdout = stdout
        client = JsonRpcClient(process)
        loop = asyncio.get_running_loop()
        loop_errors = []
        monkeypatch.setattr(loop, "call_exception_handler", loop_errors.append)
        sent = asyncio.Queue()
        callback_results = []
        original_send = client._send_message

        async def send(message):
            await original_send(message)
            sent.put_nowait(message)

        monkeypatch.setattr(client, "_send_message", send)
        client.start()
        requests = [
            asyncio.create_task(client.request(method, on_response_inline=callback_results.append))
            for method in ("first", "second")
        ]
        try:
            for _ in requests:
                await asyncio.wait_for(sent.get(), timeout=5)
            assert all(not request.done() for request in requests)

            await client.stop()
            await client.stop()
            settled = asyncio.Event()
            loop.call_soon(settled.set)
            await settled.wait()

            assert all(request.done() for request in requests), (
                "Intentional stop left requests pending without transport EOF"
            )
            for request in requests:
                with pytest.raises(ProcessExitedError):
                    await request
            assert client.pending_requests == {}
            assert client._pending_inline_callbacks == {}
            assert callback_results == []
            assert loop_errors == []
            with pytest.raises(ProcessExitedError):
                await client.request("after-stop")
            with pytest.raises(ProcessExitedError):
                await client.notify("after-stop")
            assert not writer.closed
            assert process.poll() is None
        finally:
            for request in requests:
                request.cancel()
            await asyncio.gather(*requests, return_exceptions=True)
            writer.close()
            await client.stop()


async def test_stop_does_not_wait_for_process_exit_diagnostics(monkeypatch):
    loop = asyncio.get_running_loop()
    progress = threading.Event()

    def collect_error():
        # A stop that collects diagnostics on the event loop deadlocks here and the suite
        # timeout reports it.
        loop.call_soon_threadsafe(progress.set)
        progress.wait()
        return "unexpected process exit"

    process = MockProcess()
    client = JsonRpcClient(process, process_exit_error=collect_error)
    client._loop = loop
    sent = asyncio.Event()

    async def send(message):
        sent.set()

    monkeypatch.setattr(client, "_send_message", send)
    request = asyncio.create_task(client.request("pending"))
    try:
        await sent.wait()
        await client.stop()
        await client.stop()

        with pytest.raises(ProcessExitedError, match="JSON-RPC client stopped"):
            await request
        assert process.poll() is None
        assert client.pending_requests == {}
    finally:
        progress.set()
        request.cancel()
        await asyncio.gather(request, return_exceptions=True)
        await client.stop()


async def test_client_stop_closes_transport_with_blocked_write():
    loop = asyncio.get_running_loop()
    entered = asyncio.Event()
    release = threading.Event()

    class Output(io.BytesIO):
        def flush(self):
            loop.call_soon_threadsafe(entered.set)
            release.wait()

    class Process(MockProcess):
        def terminate(self):
            self.returncode = 0
            release.set()

    process = Process()
    process.stdin = Output()
    rpc = JsonRpcClient(process)
    rpc._loop = loop
    client = copilot.CopilotClient(
        mode="coding-agent", runtime=copilot.RuntimeConnection.for_tcp("127.0.0.1", 12345)
    )
    client._client = rpc
    client._process = process
    client._state = "connected"
    request = asyncio.create_task(rpc.request("pending"))

    try:
        await entered.wait()
        # Only closing the transport releases the writer, so a stop that waits for the
        # writer first deadlocks here and the suite timeout reports it.
        await client.stop()

        assert process.poll() == 0
        assert client._state == "disconnected"
        with pytest.raises(ProcessExitedError):
            await request
        assert rpc.pending_requests == {}
    finally:
        release.set()
        request.cancel()
        await asyncio.gather(request, return_exceptions=True)
        await client.stop()


@pytest.mark.parametrize("arrival", ["after-stop", "during-inline-callback"])
async def test_stop_ignores_late_response_completion(monkeypatch, arrival):
    client = JsonRpcClient(MockProcess())
    loop = asyncio.get_running_loop()
    client._loop = loop
    loop_errors = []
    monkeypatch.setattr(loop, "call_exception_handler", loop_errors.append)
    sent = asyncio.Queue()
    entered = asyncio.Event()
    release = threading.Event()
    callback_results = []

    async def send(message):
        sent.put_nowait(message)

    def on_response(result):
        callback_results.append(result)
        if arrival == "during-inline-callback":
            loop.call_soon_threadsafe(entered.set)
            release.wait()

    monkeypatch.setattr(client, "_send_message", send)
    request = asyncio.create_task(client.request("pending", on_response_inline=on_response))
    dispatch = None
    try:
        message = await asyncio.wait_for(sent.get(), 5)
        response = {"id": message["id"], "result": {"ok": True}}
        if arrival == "during-inline-callback":
            dispatch = asyncio.create_task(asyncio.to_thread(client._handle_message, response))
            await asyncio.wait_for(entered.wait(), 5)

        await client.stop()
        if dispatch is None:
            client._handle_message(response)
        else:
            release.set()
            await asyncio.wait_for(dispatch, 5)

        with pytest.raises(ProcessExitedError):
            await asyncio.wait_for(request, 5)
        assert callback_results == ([{"ok": True}] if dispatch is not None else [])
        assert loop_errors == []
        assert client.pending_requests == {}
        assert client._pending_inline_callbacks == {}
    finally:
        release.set()
        if dispatch is not None:
            await dispatch
        request.cancel()
        await asyncio.gather(request, return_exceptions=True)
        await client.stop()


@pytest.mark.parametrize("completion", ["response", "cancellation", "timeout"])
async def test_stop_preserves_request_completion(monkeypatch, completion):
    client = JsonRpcClient(MockProcess())
    loop = asyncio.get_running_loop()
    client._loop = loop
    loop_errors = []
    monkeypatch.setattr(loop, "call_exception_handler", loop_errors.append)
    sent = asyncio.Queue()

    async def send(message):
        sent.put_nowait(message)

    monkeypatch.setattr(client, "_send_message", send)
    request = asyncio.create_task(
        client.request("pending", timeout=0 if completion == "timeout" else None)
    )
    try:
        message = await asyncio.wait_for(sent.get(), timeout=5)
        if completion == "response":
            client._handle_message({"id": message["id"], "result": {"ok": True}})
        await client.stop()
        if completion == "cancellation":
            request.cancel()

        if completion == "response":
            assert await request == {"ok": True}
        else:
            expected = asyncio.CancelledError if completion == "cancellation" else TimeoutError
            with pytest.raises(expected):
                await request
        assert client.pending_requests == {}
        assert loop_errors == []
    finally:
        request.cancel()
        await asyncio.gather(request, return_exceptions=True)
        await client.stop()


@pytest.mark.parametrize("error", ["not an object", 42, [], None, {"message": "readable"}])
async def test_unreadable_error_fails_request_and_keeps_reading(error, monkeypatch):
    read_fd, write_fd = os.pipe()
    with os.fdopen(read_fd, "rb") as stdout, os.fdopen(write_fd, "wb") as writer:
        process = MockProcess()
        process.stdout = stdout
        client = JsonRpcClient(process)
        callback_results = []

        async def respond(message):
            payload = (
                {"error": error} if message["method"] == "bad" else {"result": {"recovered": True}}
            )
            body = json.dumps({"jsonrpc": "2.0", "id": message["id"], **payload}).encode()
            writer.write(f"Content-Length: {len(body)}\r\n\r\n".encode() + body)
            writer.flush()

        monkeypatch.setattr(client, "_send_message", respond)
        client.start()
        try:
            expected = copilot.JsonRpcError if isinstance(error, dict) else ValueError
            match = "readable" if isinstance(error, dict) else "Invalid JSON-RPC error response"
            with pytest.raises(expected, match=match):
                await asyncio.wait_for(
                    client.request("bad", on_response_inline=callback_results.append), timeout=5
                )
            assert callback_results == []
            assert await asyncio.wait_for(client.request("next"), timeout=5) == {"recovered": True}
            assert client.pending_requests == {}
        finally:
            writer.close()
            await client.stop()


@pytest.mark.parametrize("phase", ["during-write", "after-write", "blocked-cancellation"])
@pytest.mark.parametrize(
    "method",
    [
        "session.sendAndWait",
        "localModels.watch",
        "feedback.upload.read",
        "taskAnalytics.classifyTrajectory",
        "session.resume",
    ],
)
async def test_completion_cancellation_preserves_frame_order_without_blocking_caller(
    phase, method, monkeypatch
):
    loop = asyncio.get_running_loop()
    entered = asyncio.Event()
    sent = asyncio.Event()
    cancellation_written = asyncio.Event()
    release = threading.Event()

    class Output(io.BytesIO):
        def __init__(self):
            super().__init__()
            self.frames = 0

        def flush(self):
            super().flush()
            self.frames += 1
            # Only the test releases a blocked writer, so a caller that waits for the write
            # deadlocks and the suite timeout reports it.
            if self.frames == 1:
                loop.call_soon_threadsafe(entered.set)
                if phase == "during-write":
                    release.wait()
            else:
                if phase == "blocked-cancellation":
                    release.wait()
                loop.call_soon_threadsafe(cancellation_written.set)

    process = MockProcess()
    process.stdin = Output()
    client = JsonRpcClient(process)
    client._loop = loop
    original_send = client._send_message

    async def send(message, **kwargs):
        await original_send(message, **kwargs)
        if message.get("method") == method:
            sent.set()

    monkeypatch.setattr(client, "_send_message", send)
    params = {"sessionId": "session"} if method == "session.sendAndWait" else {"afterRevision": 0}
    request = asyncio.create_task(client.request(method, params))
    try:
        await (entered if phase == "during-write" else sent).wait()
        request.cancel()
        with pytest.raises(asyncio.CancelledError):
            await request
        release.set()
        await cancellation_written.wait()
        stream = io.BytesIO(process.stdin.getvalue())
        frames = []
        while header := stream.readline():
            length = int(header.split(b":", 1)[1])
            assert stream.readline() == b"\r\n"
            frames.append(json.loads(stream.read(length)))
        assert frames[0]["method"] == method
        assert all(frame["method"] == "$/cancelRequest" for frame in frames[1:])
        assert all(frame["params"]["id"] == frames[0]["id"] for frame in frames[1:])
        assert client.pending_requests == {}
    finally:
        release.set()
        request.cancel()
        await asyncio.gather(request, return_exceptions=True)
        await client.stop()


@pytest.mark.parametrize("abandon", ["timeout", "cancel"])
async def test_abandoned_revision_read_cancels_its_transport_request(abandon, monkeypatch):
    loop = asyncio.get_running_loop()
    process = MockProcess()
    client = JsonRpcClient(process)
    client._loop = loop
    original_send = client._send_message
    sent = asyncio.Event()

    async def send(message, **kwargs):
        await original_send(message, **kwargs)
        sent.set()

    def written_frames():
        stream = io.BytesIO(process.stdin.getvalue())
        frames = []
        while header := stream.readline():
            length = int(header.split(b":", 1)[1])
            assert stream.readline() == b"\r\n"
            frames.append(json.loads(stream.read(length)))
        return frames

    monkeypatch.setattr(client, "_send_message", send)
    params = {"sessionId": "session", "afterRevision": 7}
    try:
        if abandon == "timeout":
            with pytest.raises(TimeoutError):
                await client.request("session.featureFlags.read", params, timeout=0.05)
        else:
            request = asyncio.create_task(client.request("session.featureFlags.read", params))
            await asyncio.wait_for(sent.wait(), 5)
            request.cancel()
            with pytest.raises(asyncio.CancelledError):
                await asyncio.wait_for(request, 1)
        await asyncio.wait_for(asyncio.gather(*client._completion_cancellations), 5)
        frames = written_frames()
        assert [frame["method"] for frame in frames] == [
            "session.featureFlags.read",
            "$/cancelRequest",
        ]
        assert frames[1]["params"] == {"id": frames[0]["id"]}
        assert client.pending_requests == {}
    finally:
        await client.stop()


async def test_send_message_supports_streams_without_process_poll():
    class StreamProcess:
        def __init__(self):
            self.stdin = io.BytesIO()
            self.stdout = io.BytesIO()
            self.stderr = None

    process = StreamProcess()
    client = JsonRpcClient(process)

    await client._send_message({"jsonrpc": "2.0", "method": "ping"})

    assert process.stdin.getvalue() == (
        b'Content-Length: 33\r\n\r\n{"jsonrpc":"2.0","method":"ping"}'
    )


@pytest.mark.parametrize("operation", ["request", "notify"])
@pytest.mark.parametrize("eof", ["before-request", "after-request"])
async def test_rejects_messages_after_stdout_eof_while_process_is_alive(operation, eof):
    with subprocess.Popen(
        [
            # Windows' venv launcher retains stdout while waiting for the interpreter.
            sys._base_executable,
            "-c",
            """
import os
import sys
if sys.argv[1] == "after-request":
    header = sys.stdin.buffer.readline()
    sys.stdin.buffer.readline()
    sys.stdin.buffer.read(int(header.split(b":")[1]))
os.close(sys.stdout.fileno())
sys.stdin.buffer.read()
""",
            eof,
        ],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
    ) as process:
        client = JsonRpcClient(process)
        loop = asyncio.get_running_loop()
        closed = asyncio.Event()

        def on_close():
            loop.call_soon_threadsafe(closed.set)

        client.on_close = on_close
        client.start()
        try:
            if eof == "after-request":
                with pytest.raises(ProcessExitedError):
                    await asyncio.wait_for(client.request("initial"), timeout=5)
            await asyncio.wait_for(closed.wait(), timeout=5)
            assert process.poll() is None

            with pytest.raises(ProcessExitedError):
                await asyncio.wait_for(getattr(client, operation)("ping"), timeout=5)

            assert client.pending_requests == {}
        finally:
            if process.poll() is None:
                process.kill()
            await asyncio.to_thread(process.wait, timeout=5)
            await client.stop()


async def test_terminal_error_includes_stderr_when_stdout_closes_during_start(monkeypatch):
    process = MockProcess()
    process.returncode = 1
    process.stdout = io.BytesIO()
    process.stderr = io.BytesIO(b"startup diagnostic\n")
    client = JsonRpcClient(process)
    original_start = threading.Thread.start

    def start_thread(thread):
        original_start(thread)
        if thread is client._read_thread:
            thread.join()

    try:
        with monkeypatch.context() as patch:
            patch.setattr(threading.Thread, "start", start_thread)
            client.start()

        with pytest.raises(ProcessExitedError, match="stderr: startup diagnostic"):
            await client.request("connect")
    finally:
        await client.stop()


@pytest.mark.parametrize("operation", ["request", "notify"])
@pytest.mark.parametrize("phase", ["collecting-diagnostics", "queued-write"])
async def test_eof_rejects_writes_across_diagnostic_and_executor_windows(
    monkeypatch, operation, phase
):
    read_fd, write_fd = os.pipe()
    with os.fdopen(read_fd, "rb") as stdout, os.fdopen(write_fd, "wb") as stdout_writer:
        process = MockProcess()
        process.stdout = stdout
        client = JsonRpcClient(process)
        loop = asyncio.get_running_loop()
        diagnostics_started = asyncio.Event()
        writer_started = asyncio.Event()
        closed = asyncio.Event()
        release = threading.Event()
        original_error = client._get_process_exit_error
        task = None

        def collect_error():
            if (
                threading.current_thread() is client._read_thread
                and phase == "collecting-diagnostics"
            ):
                loop.call_soon_threadsafe(diagnostics_started.set)
                release.wait()
            return original_error()

        def poll():
            if threading.current_thread() is not client._read_thread:
                loop.call_soon_threadsafe(writer_started.set)
                if phase == "queued-write":
                    release.wait()
            return None

        def on_close():
            loop.call_soon_threadsafe(closed.set)

        monkeypatch.setattr(client, "_get_process_exit_error", collect_error)
        monkeypatch.setattr(process, "poll", poll)
        client.on_close = on_close
        client.start()
        try:
            if phase == "collecting-diagnostics":
                stdout_writer.close()
                await diagnostics_started.wait()
            task = asyncio.create_task(getattr(client, operation)("ping"))
            await writer_started.wait()
            if phase == "queued-write":
                stdout_writer.close()
                await closed.wait()
            release.set()

            with pytest.raises(ProcessExitedError):
                await task
            assert process.stdin.getvalue() == b""
            assert client.pending_requests == {}
        finally:
            release.set()
            stdout_writer.close()
            if task is not None:
                if not task.done():
                    task.cancel()
                await asyncio.gather(task, return_exceptions=True)
            await client.stop()


class ShortReadStream:
    """
    Mock stream that simulates short reads from a pipe.

    This simulates the behavior of Unix pipes when reading data larger than
    the pipe buffer (typically 64KB). The read() method will return fewer
    bytes than requested, requiring multiple read calls.
    """

    def __init__(self, data: bytes, chunk_size: int = 32768):
        """
        Args:
            data: Complete data to be read
            chunk_size: Maximum bytes to return per read() call (simulates pipe buffer)
        """
        self.data = data
        self.chunk_size = chunk_size
        self.pos = 0

    def readline(self):
        """Read until newline"""
        end = self.data.find(b"\n", self.pos) + 1
        if end == 0:  # Not found
            result = self.data[self.pos :]
            self.pos = len(self.data)
        else:
            result = self.data[self.pos : end]
            self.pos = end
        return result

    def read(self, n: int) -> bytes:
        """
        Read at most n bytes, but may return fewer (short read).

        This simulates the behavior of pipes when data exceeds buffer size.
        """
        # Calculate how much we can return (limited by chunk_size)
        available = len(self.data) - self.pos
        to_read = min(n, available, self.chunk_size)

        result = self.data[self.pos : self.pos + to_read]
        self.pos += to_read
        return result


class TestReadExact:
    """Tests for the _read_exact() method that handles short reads"""

    def test_read_exact_partial_data_raises_eof(self):
        """Test that stream ending mid-message raises EOFError"""
        # Only 50 bytes available, but we request 100
        content = b"a" * 50
        mock_stream = ShortReadStream(content, chunk_size=1024)

        process = MockProcess()
        process.stdout = mock_stream

        client = JsonRpcClient(process)

        with pytest.raises(EOFError, match="Unexpected end of stream"):
            client._read_exact(100)


async def test_process_exit_waits_for_stderr_reader():
    process = MockProcess()
    process.returncode = 1
    client = JsonRpcClient(process)
    client._loop = asyncio.get_running_loop()
    future = client._loop.create_future()
    client.pending_requests["request-id"] = future
    stderr_join_started = threading.Event()

    class StderrThread(threading.Thread):
        def join(self, timeout=None):
            stderr_join_started.set()
            super().join(timeout)

    def capture_stderr():
        # Publish output only once the product waits for the stderr reader.
        stderr_join_started.wait()
        with client._stderr_lock:
            client._stderr_output.append("unsupported argument\n")

    client._stderr_thread = StderrThread(target=capture_stderr, daemon=True)
    client._stderr_thread.start()
    try:
        client._fail_pending_requests()

        with pytest.raises(ProcessExitedError, match=r"stderr: unsupported argument"):
            await future

        await client.stop()
        with pytest.raises(ProcessExitedError, match=r"stderr: unsupported argument"):
            await client.request("after-stop")
    finally:
        stderr_join_started.set()


class TestReadMessageWithLargePayloads:
    """Tests for _read_message() with large JSON-RPC messages"""

    def create_jsonrpc_message(self, content_dict: dict) -> bytes:
        """Create a complete JSON-RPC message with a Content-Length header."""
        content = json.dumps(content_dict, separators=(",", ":"))
        content_bytes = content.encode("utf-8")
        header = f"Content-Length: {len(content_bytes)}\r\n\r\n"
        return header.encode("utf-8") + content_bytes

    def test_read_message_multiple_messages_in_sequence(self):
        """Test reading multiple large messages in sequence"""
        message1 = {"jsonrpc": "2.0", "id": "1", "result": {"data": "a" * 50000}}
        message2 = {"jsonrpc": "2.0", "id": "2", "result": {"data": "b" * 80000}}

        data1 = self.create_jsonrpc_message(message1)
        data2 = self.create_jsonrpc_message(message2)
        full_data = data1 + data2

        mock_stream = ShortReadStream(full_data, chunk_size=32768)
        process = MockProcess()
        process.stdout = mock_stream

        client = JsonRpcClient(process)

        result1 = client._read_message()
        assert result1 == message1

        result2 = client._read_message()
        assert result2 == message2


class TestOnClose:
    """Tests for the on_close callback when the read loop exits unexpectedly."""

    def test_on_close_not_called_on_intentional_stop(self):
        """on_close should not fire when stop() is called intentionally."""
        import asyncio

        r_fd, w_fd = os.pipe()
        process = MockProcess()
        process.stdout = os.fdopen(r_fd, "rb")

        client = JsonRpcClient(process)

        called = threading.Event()
        client.on_close = lambda: called.set()

        loop = asyncio.new_event_loop()
        try:
            client.start(loop=loop)

            # Intentional stop sets _running = False before the thread sees EOF
            loop.run_until_complete(client.stop())
            os.close(w_fd)

            # The reader can call on_close only before it exits.
            client._read_thread.join()
            assert not called.is_set(), "on_close should not be called on intentional stop"
        finally:
            loop.close()

    async def test_pending_requests_fail_after_on_close_returns(self):
        """A caller reacting to a lost connection sees the close already reported."""
        read_fd, write_fd = os.pipe()
        with os.fdopen(read_fd, "rb") as stdout, os.fdopen(write_fd, "wb") as writer:
            process = MockProcess()
            process.stdout = stdout
            client = JsonRpcClient(process)
            closing = threading.Event()
            release = threading.Event()
            reported: list[bool] = []

            def on_close():
                closing.set()
                release.wait()
                reported.append(True)

            client.on_close = on_close
            client.start()
            request = asyncio.create_task(client.request("ping"))
            new_request = None
            try:
                while not process.stdin.getvalue():
                    await asyncio.sleep(0.01)
                writer.close()
                await asyncio.to_thread(closing.wait)
                new_request = asyncio.create_task(client.request("after-close"))
                await asyncio.sleep(0.05)
                assert not request.done()
                assert not new_request.done()

                release.set()
                for task in (request, new_request):
                    with pytest.raises(ProcessExitedError):
                        await task
                assert reported == [True]
            finally:
                release.set()
                if not request.done():
                    request.cancel()
                await asyncio.gather(request, return_exceptions=True)
                if new_request is not None:
                    new_request.cancel()
                    await asyncio.gather(new_request, return_exceptions=True)
                await client.stop()

    @pytest.mark.parametrize("operation", ["request", "notify"])
    async def test_write_failure_reports_close_before_reader_eof(self, operation):
        read_fd, write_fd = os.pipe()
        with os.fdopen(read_fd, "rb") as stdout, os.fdopen(write_fd, "wb") as writer:
            process = MockProcess()
            process.stdout = stdout
            process.stdin.close()
            client = JsonRpcClient(process)
            reported: list[bool] = []
            client.on_close = lambda: reported.append(True)
            client.start()
            try:
                with pytest.raises(ProcessExitedError):
                    await asyncio.wait_for(getattr(client, operation)("ping"), timeout=5)
                assert reported == [True]
                assert not writer.closed
            finally:
                writer.close()
                await client.stop()

    @pytest.mark.parametrize("connection_lost", [False, True])
    async def test_inline_callback_does_not_block_connection_loss(
        self, monkeypatch, connection_lost
    ):
        read_fd, write_fd = os.pipe()
        with os.fdopen(read_fd, "rb") as stdout, os.fdopen(write_fd, "wb") as writer:
            process = MockProcess()
            process.stdout = stdout
            client = JsonRpcClient(process)
            loop = asyncio.get_running_loop()
            entered = asyncio.Event()
            notified = asyncio.Event()
            release = threading.Event()
            sent = asyncio.Queue()
            events = []
            original_send = client._send_message

            async def send(message):
                await original_send(message)
                sent.put_nowait(message)

            def on_response(result):
                loop.call_soon_threadsafe(entered.set)
                release.wait()
                events.append(result)

            def on_notification(method, params):
                events.append(method)
                notified.set()

            monkeypatch.setattr(client, "_send_message", send)
            client.on_close = lambda: events.append("close")
            client.set_notification_handler(on_notification)
            client.start()
            request = asyncio.create_task(
                client.request("session.create", on_response_inline=on_response)
            )
            pending = asyncio.create_task(client.request("pending"))
            try:
                messages = [await asyncio.wait_for(sent.get(), 5) for _ in range(2)]
                message = next(
                    message for message in messages if message["method"] == "session.create"
                )
                for payload in (
                    {"id": message["id"], "result": {"sessionId": "cloud-session"}},
                    {"method": "session.event", "params": {}},
                ):
                    body = json.dumps(payload).encode()
                    writer.write(f"Content-Length: {len(body)}\r\n\r\n".encode() + body)
                writer.flush()
                await asyncio.wait_for(entered.wait(), 5)

                if connection_lost:
                    process.stdin.close()
                    with pytest.raises(ProcessExitedError):
                        await asyncio.wait_for(client.request("ping"), 5)
                    for task in (request, pending):
                        with pytest.raises(ProcessExitedError):
                            await asyncio.wait_for(asyncio.shield(task), 5)
                    assert events == ["close"]
                    assert client.pending_requests == {}

                release.set()
                if not connection_lost:
                    assert await asyncio.wait_for(request, 5) == {"sessionId": "cloud-session"}
                    await asyncio.wait_for(notified.wait(), 5)
                writer.close()
                await asyncio.to_thread(client._read_thread.join, 5)
                assert not client._read_thread.is_alive()
                drained = asyncio.Event()
                loop.call_soon(drained.set)
                await drained.wait()
                assert events == (
                    ["close", {"sessionId": "cloud-session"}]
                    if connection_lost
                    else [{"sessionId": "cloud-session"}, "session.event", "close"]
                )
            finally:
                release.set()
                writer.close()
                await client.stop()
                for task in (request, pending):
                    task.cancel()
                await asyncio.gather(request, pending, return_exceptions=True)

    async def test_write_failure_retires_notification_already_being_read(self, monkeypatch):
        read_fd, write_fd = os.pipe()
        with os.fdopen(read_fd, "rb") as stdout, os.fdopen(write_fd, "wb") as writer:
            process = MockProcess()
            process.stdout = stdout
            process.stdin.close()
            client = JsonRpcClient(process)
            reading = threading.Event()
            release = threading.Event()
            events = []
            read_message = client._read_message

            def paused_read():
                message = read_message()
                if message is not None:
                    reading.set()
                    release.wait()
                return message

            monkeypatch.setattr(client, "_read_message", paused_read)
            client.set_notification_handler(lambda method, params: events.append(method))
            client.on_close = lambda: events.append("close")
            message = json.dumps(
                {"jsonrpc": "2.0", "method": "session.event", "params": {"sessionId": "session"}}
            ).encode("utf-8")
            writer.write(f"Content-Length: {len(message)}\r\n\r\n".encode("ascii") + message)
            writer.flush()
            client.start()
            try:
                assert await asyncio.to_thread(reading.wait, 5)
                with pytest.raises(ProcessExitedError):
                    await asyncio.wait_for(client.notify("ping"), timeout=5)
                assert events == ["close"]

                release.set()
                writer.close()
                await asyncio.to_thread(client._read_thread.join, 5)
                assert not client._read_thread.is_alive()
                # The reader has retired; drain callbacks it queued before exiting.
                drained = asyncio.Event()
                asyncio.get_running_loop().call_soon(drained.set)
                await drained.wait()
                assert events == ["close"], "A buffered notification ran after connection cleanup"
            finally:
                release.set()
                writer.close()
                await client.stop()


class _HandlerGaveUp(BaseException):
    """A ``BaseException`` that is not an ``Exception``, as ``pytest.fail()`` raises."""


class _AnswerRecorder:
    def __init__(self) -> None:
        self.answers: list[tuple] = []
        self.answered = asyncio.Event()

    async def response(self, request_id, result) -> None:
        self.answers.append(("result", request_id, result))
        self.answered.set()

    async def error(self, request_id, code, message, data) -> None:
        self.answers.append(("error", request_id, code, message))
        self.answered.set()


def _recording_client() -> tuple[JsonRpcClient, _AnswerRecorder]:
    client = JsonRpcClient(MockProcess())
    client._loop = asyncio.get_running_loop()
    recorder = _AnswerRecorder()
    client._send_response = recorder.response
    client._send_error_response = recorder.error
    return client, recorder


async def _await_future_its_owner_cancels() -> None:
    # A handler's own CancelledError, not a cancellation of the dispatch running it.
    future = asyncio.get_running_loop().create_future()
    asyncio.get_running_loop().call_soon(future.cancel)
    await future


async def _fail_with(failure: str):
    if failure == "cancelled":
        await _await_future_its_owner_cancels()
    if failure == "base_exception":
        raise _HandlerGaveUp("handler gave up")
    if failure == "exception":
        raise RuntimeError("lookup failed")
    if failure == "json_rpc_error":
        raise copilot.JsonRpcError(-32001, "denied")
    return {"ok": True}


@pytest.mark.parametrize(
    "failure,expected",
    [
        ("none", ("result", 1, {"ok": True})),
        ("exception", ("error", 1, -32603, "lookup failed")),
        ("json_rpc_error", ("error", 1, -32001, "denied")),
        ("cancelled", ("error", 1, -32603, "CancelledError")),
        ("base_exception", ("error", 1, -32603, "handler gave up")),
    ],
)
async def test_incoming_request_handler_failure_is_answered(failure, expected):
    client, recorder = _recording_client()

    await asyncio.wait_for(
        client._dispatch_request(
            {"jsonrpc": "2.0", "id": 1, "method": "probe", "params": {}},
            lambda _params: _fail_with(failure),
            None,
        ),
        5,
    )

    assert recorder.answers == [expected]


async def test_cancelling_the_dispatch_leaves_its_request_unanswered():
    client, recorder = _recording_client()
    started = asyncio.Event()

    async def handler(_params):
        started.set()
        await asyncio.Event().wait()

    dispatch = asyncio.create_task(
        client._dispatch_request(
            {"jsonrpc": "2.0", "id": 1, "method": "probe", "params": {}}, handler, None
        )
    )
    await asyncio.wait_for(started.wait(), 5)
    dispatch.cancel()
    with pytest.raises(asyncio.CancelledError):
        await dispatch

    assert recorder.answers == []


@pytest.mark.parametrize("error", [KeyboardInterrupt, SystemExit])
async def test_exit_or_interrupt_from_a_handler_propagates_unanswered(error):
    client, recorder = _recording_client()

    async def handler(_params):
        raise error()

    with pytest.raises(error):
        await client._dispatch_request(
            {"jsonrpc": "2.0", "id": 1, "method": "probe", "params": {}}, handler, None
        )

    assert recorder.answers == []


@pytest.mark.parametrize(
    "error,expected",
    [
        (RuntimeError("lookup failed"), ("error", 1, -32603, "lookup failed")),
        (_HandlerGaveUp("handler gave up"), ("error", 1, -32603, "handler gave up")),
    ],
)
async def test_ordered_request_handler_that_raises_synchronously_is_answered(error, expected):
    client, recorder = _recording_client()

    def handler(_params):
        raise error

    client._dispatch_ordered_request(
        {"jsonrpc": "2.0", "id": 1, "method": "probe", "params": {}}, handler, None
    )
    await asyncio.wait_for(recorder.answered.wait(), 5)

    assert recorder.answers == [expected]


async def test_ordered_request_handler_interrupt_propagates_unanswered():
    client, recorder = _recording_client()

    def handler(_params):
        raise KeyboardInterrupt()

    with pytest.raises(KeyboardInterrupt):
        client._dispatch_ordered_request(
            {"jsonrpc": "2.0", "id": 1, "method": "probe", "params": {}}, handler, None
        )

    assert recorder.answers == []


@pytest.mark.parametrize(
    "failure,expected",
    [
        # The hook's own failure handling: an ordinary exception is logged and the hook
        # answers with no output, so the tool still runs.
        ("none", ("result", 7, {})),
        ("exception", ("result", 7, {})),
        ("cancelled", ("error", 7, -32603, "CancelledError")),
        ("base_exception", ("error", 7, -32603, "handler gave up")),
    ],
)
async def test_hooks_invoke_answers_every_pre_tool_use_failure(failure, expected):
    from copilot._generated.rpc import (
        ClientGlobalApiHandlers,
        register_client_global_api_handlers,
    )
    from copilot.client import _HooksAdapter
    from copilot.session import CopilotSession

    session = CopilotSession("s1", None)

    async def on_pre_tool_use(_input, _invocation):
        await _fail_with(failure)
        return None

    session._register_hooks({"on_pre_tool_use": on_pre_tool_use})
    client, recorder = _recording_client()
    register_client_global_api_handlers(
        client, ClientGlobalApiHandlers(hooks=_HooksAdapter(lambda _id: session))
    )

    client._handle_message(
        {
            "jsonrpc": "2.0",
            "id": 7,
            "method": "hooks.invoke",
            "params": {
                "sessionId": "s1",
                "hookType": "preToolUse",
                "input": {
                    "sessionId": "s1",
                    "timestamp": 0,
                    "cwd": "/",
                    "toolName": "probe_tool",
                    "toolArgs": {},
                },
            },
        }
    )
    await asyncio.wait_for(recorder.answered.wait(), 5)

    assert recorder.answers == [expected]


async def _cancel_its_own_task() -> None:
    # The handler cancels the task it runs in, which is not a cancellation of the dispatch.
    task = asyncio.current_task()
    assert task is not None
    task.cancel()
    await asyncio.sleep(0)


def _session_callback_dispatch(method, callback):
    from copilot._generated.rpc import register_client_session_api_handlers
    from copilot.session import CopilotSession

    session = CopilotSession("s1", None)
    session._register_bearer_token_providers({"provider": callback})
    session._register_transform_callbacks({"identity": callback})
    client, recorder = _recording_client()
    register_client_session_api_handlers(client, lambda _id: session._client_session_apis)
    client.set_request_handler(
        "systemMessage.transform",
        lambda params: session._handle_system_message_transform(params["sections"]),
    )
    params = (
        {"sessionId": "s1", "providerName": "provider"}
        if method == "providerToken.getToken"
        else {"sessionId": "s1", "sections": {"identity": {"content": "original"}}}
    )
    return (
        client._dispatch_request(
            {"jsonrpc": "2.0", "id": 9, "method": method, "params": params},
            client.request_handlers[method],
            None,
        ),
        recorder,
    )


@pytest.mark.parametrize("method", ["providerToken.getToken", "systemMessage.transform"])
@pytest.mark.parametrize("outcome", ["self_cancel", "sync", "async", "exception"])
async def test_session_callback_request_answers_handler_outcome(method, outcome):
    def callback(_input):
        if outcome == "self_cancel":
            return _cancel_its_own_task()
        if outcome == "exception":
            raise RuntimeError("lookup failed")
        if outcome == "async":
            return asyncio.sleep(0, result="updated")
        return "updated"

    dispatch, recorder = _session_callback_dispatch(method, callback)
    await asyncio.wait_for(dispatch, 5)

    if outcome == "self_cancel":
        expected = ("error", 9, -32603, "CancelledError")
    elif outcome == "exception" and method == "providerToken.getToken":
        expected = ("error", 9, -32603, "lookup failed")
    elif method == "providerToken.getToken":
        expected = ("result", 9, {"token": "updated"})
    else:
        content = "original" if outcome == "exception" else "updated"
        expected = ("result", 9, {"sections": {"identity": {"content": content}}})
    assert recorder.answers == [expected]


@pytest.mark.parametrize("method", ["providerToken.getToken", "systemMessage.transform"])
async def test_session_callback_request_dispatch_cancellation_propagates(method):
    started = asyncio.Event()
    stopped = asyncio.Event()

    async def callback(_input):
        started.set()
        try:
            await asyncio.Event().wait()
        finally:
            stopped.set()

    pending, recorder = _session_callback_dispatch(method, callback)
    dispatch = asyncio.create_task(pending)
    try:
        await asyncio.wait_for(started.wait(), 5)
        dispatch.cancel()
        with pytest.raises(asyncio.CancelledError):
            await dispatch
        assert stopped.is_set()
        assert recorder.answers == []
    finally:
        dispatch.cancel()
        await asyncio.gather(dispatch, return_exceptions=True)


async def test_hooks_invoke_answers_a_hook_that_cancels_its_own_task():
    from copilot.session import CopilotSession

    session = CopilotSession("s1", None)

    async def on_pre_tool_use(_input, _invocation):
        await _cancel_its_own_task()

    session._register_hooks({"on_pre_tool_use": on_pre_tool_use})
    client, recorder = _recording_client()

    await asyncio.wait_for(
        client._dispatch_request(
            {"jsonrpc": "2.0", "id": 7, "method": "probe", "params": {}},
            lambda _params: session._handle_hooks_invoke("preToolUse", {"timestamp": 0}),
            None,
        ),
        5,
    )

    assert recorder.answers == [("error", 7, -32603, "CancelledError")]


async def test_user_input_answers_a_handler_that_cancels_its_own_task():
    from copilot.session import CopilotSession

    session = CopilotSession("s1", None)

    async def on_user_input(_request, _invocation):
        await _cancel_its_own_task()

    session._register_user_input_handler(on_user_input)
    client, recorder = _recording_client()

    await asyncio.wait_for(
        client._dispatch_request(
            {"jsonrpc": "2.0", "id": 8, "method": "probe", "params": {}},
            lambda _params: session._handle_user_input_request({"question": "Proceed?"}),
            None,
        ),
        5,
    )

    assert recorder.answers == [("error", 8, -32603, "CancelledError")]


async def test_cancelling_the_dispatch_cancels_a_hook_and_leaves_its_request_unanswered():
    from copilot.session import CopilotSession

    session = CopilotSession("s1", None)
    started = asyncio.Event()
    stopped = asyncio.Event()

    async def on_pre_tool_use(_input, _invocation):
        started.set()
        try:
            await asyncio.Event().wait()
        finally:
            stopped.set()

    session._register_hooks({"on_pre_tool_use": on_pre_tool_use})
    client, recorder = _recording_client()
    dispatch = asyncio.create_task(
        client._dispatch_request(
            {"jsonrpc": "2.0", "id": 7, "method": "probe", "params": {}},
            lambda _params: session._handle_hooks_invoke("preToolUse", {"timestamp": 0}),
            None,
        )
    )
    await asyncio.wait_for(started.wait(), 5)
    dispatch.cancel()
    with pytest.raises(asyncio.CancelledError):
        await dispatch
    await asyncio.wait_for(stopped.wait(), 5)

    assert recorder.answers == []


@pytest.mark.parametrize("failure", ["cancelled", "base_exception"])
async def test_raw_request_handler_failure_is_answered(failure):
    client, recorder = _recording_client()

    async def handler(_message):
        await _fail_with(failure)

    await asyncio.wait_for(
        client._dispatch_raw_request(
            {"jsonrpc": "2.0", "id": 3, "method": "probe", "params": {}}, handler, None
        ),
        5,
    )

    assert recorder.answers == [("error", 3, -32603, "Internal error")]


async def test_cancelling_the_dispatch_leaves_a_raw_request_unanswered():
    client, recorder = _recording_client()
    started = asyncio.Event()

    async def handler(_message):
        started.set()
        await asyncio.Event().wait()

    dispatch = asyncio.create_task(
        client._dispatch_raw_request(
            {"jsonrpc": "2.0", "id": 3, "method": "probe", "params": {}}, handler, None
        )
    )
    await asyncio.wait_for(started.wait(), 5)
    dispatch.cancel()
    with pytest.raises(asyncio.CancelledError):
        await dispatch

    assert recorder.answers == []
