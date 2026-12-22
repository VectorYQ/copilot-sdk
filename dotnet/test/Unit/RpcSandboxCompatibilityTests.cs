/* Copyright (c) Microsoft Corporation. All rights reserved. */

#if NET
using System.Text.Json;
using Microsoft.Copilot.Rpc;
using Xunit;

#pragma warning disable MCPSDK001 // Exercise the shipped experimental RPC surface.

namespace Microsoft.Copilot.Test.Unit;

public sealed partial class ClientSessionLifetimeTests
{
    [Fact]
    public async Task Sandbox_Reset_Preserves_Positional_Cancellation_And_Optional_Fence()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        server.ResponseFactory = request => request.Method == "session.sandbox.resetSessionChoices"
            ? new Dictionary<string, object?>()
            : throw new InvalidOperationException($"Unexpected sandbox request '{request.Method}'.");
        await using var client = server.CreateCodingAgentClient();
        await using var session = await client.CreateSessionAsync(new CreateSessionOptions());
        server.ClearRequests();

        using var cancellation = new CancellationTokenSource();
        Func<object?, SandboxConfigSource, CancellationToken, Task<SessionSandboxResetSessionChoicesResult>> reset =
            session.Rpc.Sandbox.ResetSessionChoicesAsync;
        await reset(null, SandboxConfigSource.UserEnabled, cancellation.Token);
        await session.Rpc.Sandbox.ResetSessionChoicesAsync(null, SandboxConfigSource.UserEnabled, default);
        using var config = JsonDocument.Parse("""{"enabled":true}""");
        await session.Rpc.Sandbox.ResetSessionChoicesWithOptionsAsync(new()
        {
            Config = config.RootElement,
            ConfigSource = SandboxConfigSource.UserEnabled,
            ExpectedChoice = new() { Incarnation = 3, Revision = 7 }
        }, cancellation.Token);

        var requests = server.Requests.ToArray();
        Assert.Equal(3, requests.Length);
        Assert.All(requests, request =>
        {
            Assert.Equal("session.sandbox.resetSessionChoices", request.Method);
            Assert.Equal(session.SessionId, request.Params.GetProperty("sessionId").GetString());
        });
        Assert.All(requests.Take(2), request =>
        {
            Assert.Equal(JsonValueKind.Null, request.Params.GetProperty("config").ValueKind);
            Assert.False(request.Params.TryGetProperty("expectedChoice", out _));
        });
        var fence = requests[2].Params.GetProperty("expectedChoice");
        Assert.Equal(3, fence.GetProperty("incarnation").GetInt64());
        Assert.Equal(7, fence.GetProperty("revision").GetInt64());
    }
}
#endif
