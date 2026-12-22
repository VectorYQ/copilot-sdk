/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

#if NET
using Microsoft.Copilot.Rpc;
using Xunit;

namespace Microsoft.Copilot.Test.Unit;

public sealed partial class ClientSessionLifetimeTests
{
    private static Dictionary<string, object?> EmptyEventsReadResult() => new()
    {
        ["events"] = Array.Empty<object>(),
        ["cursor"] = "cursor",
        ["hasMore"] = false,
        ["cursorStatus"] = "ok",
    };

    [Fact]
    public async Task Persisted_Event_Reads_Keep_Positional_Cancellation_And_Accept_Binary_References()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        server.ResponseFactory = request => request.Method == "sessions.readPersistedEvents"
            ? EmptyEventsReadResult()
            : throw new InvalidOperationException($"Unexpected persisted read request '{request.Method}'.");
        await using var client = server.CreateCodingAgentClient();
        await client.StartAsync();
        server.ClearRequests();

        Func<string, string?, long?, EventsReadDirection?, CancellationToken, Task<EventsReadResult>> read =
            client.Rpc.Sessions.ReadPersistedEventsAsync;
        await read("session", "cursor", null, null, CancellationToken.None);
        var legacy = Assert.Single(server.Requests);
        Assert.Equal("cursor", legacy.Params.GetProperty("cursor").GetString());
        Assert.False(legacy.Params.TryGetProperty("binaryReferences", out _));
        server.ClearRequests();

        await client.Rpc.Sessions.ReadPersistedEventsAsync(new SessionsReadPersistedEventsRequest
        {
            SessionId = "session",
            BinaryReferences = EventsBinaryReferences.Keep,
        });
        var current = Assert.Single(server.Requests);
        Assert.Equal("keep", current.Params.GetProperty("binaryReferences").GetString());
    }

    [Fact]
    public async Task Event_Log_Reads_Keep_Positional_Cancellation_And_Accept_Binary_References()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        server.ResponseFactory = request => request.Method == "session.eventLog.read"
            ? EmptyEventsReadResult()
            : throw new InvalidOperationException($"Unexpected event log request '{request.Method}'.");
        await using var client = server.CreateCodingAgentClient();
        await using var session = await client.CreateSessionAsync(new CreateSessionOptions());
        server.ClearRequests();

        Func<string?, EventsReadView?, long?, TimeSpan?, object?, EventsAgentScope?, IList<string>?, EventsReadDirection?, bool?, CancellationToken, Task<EventsReadResult>> read =
            session.Rpc.EventLog.ReadAsync;
        await read("cursor", null, null, null, null, null, null, null, false, CancellationToken.None);
        var legacy = Assert.Single(server.Requests);
        Assert.Equal("cursor", legacy.Params.GetProperty("cursor").GetString());
        Assert.False(legacy.Params.TryGetProperty("binaryReferences", out _));
        server.ClearRequests();

        // A null cursor must still bind to the positional overload.
        await session.Rpc.EventLog.ReadAsync(null);
        Assert.False(Assert.Single(server.Requests).Params.TryGetProperty("cursor", out _));
        server.ClearRequests();

        await session.Rpc.EventLog.ReadWithOptionsAsync(new EventLogReadRequest { BinaryReferences = EventsBinaryReferences.Keep });
        var current = Assert.Single(server.Requests);
        Assert.Equal(session.SessionId, current.Params.GetProperty("sessionId").GetString());
        Assert.Equal("keep", current.Params.GetProperty("binaryReferences").GetString());
    }
}
#endif
