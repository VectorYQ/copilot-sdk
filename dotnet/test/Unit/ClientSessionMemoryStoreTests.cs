/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

#if NET
using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.Json;
using System.Threading.Tasks;
using Xunit;

namespace Microsoft.Copilot.Test.Unit;

public sealed partial class ClientSessionLifetimeTests
{
    [Fact]
    public async Task MemoryStore_Create_And_Resume_Flag_Store_And_Serve_Callback_Before_Response()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        server.ResponseFactory = _ => null;
        await using var client = server.CreateCodingAgentClient();
        var stored = new List<StoredMemory>();
        var memory = new MemoryConfiguration
        {
            Enabled = true,
            StoreMemory = (item, _) =>
            {
                lock (stored)
                {
                    stored.Add(item);
                }
                return Task.CompletedTask;
            }
        };
        var storeResults = new List<Task<JsonElement>>();
        server.BeforeResponseAsync = async (request, _) =>
        {
            if (request.Method is "session.create" or "session.resume")
            {
                storeResults.Add(await server.SendRequestWithoutWaitingAsync(
                    "memoryStore.store",
                    MemoryStoreRequest(request.Params.GetProperty("sessionId").GetString()!)));
            }
        };

        await using var created = await client.CreateSessionAsync(new CreateSessionOptions { SessionId = "memory-create", State = new SessionStateOptions { Memory = memory } });
        await using var resumed = await client.ResumeSessionAsync("memory-resume", new ResumeSessionOptions { State = new SessionStateOptions { Memory = memory } });

        foreach (var method in new[] { "session.create", "session.resume" })
        {
            var wireParams = Assert.Single(server.Requests, request => request.Method == method).Params;
            Assert.Equal("""{"enabled":true}""", wireParams.GetProperty("state").GetProperty("memory").GetRawText());
            Assert.True(wireParams.GetProperty("state").GetProperty("hasMemoryStore").GetBoolean());
        }

        Assert.Equal(2, storeResults.Count);
        foreach (var result in storeResults)
        {
            Assert.Equal(JsonValueKind.Null, (await result.WaitAsync(TimeSpan.FromSeconds(5))).ValueKind);
        }
        Assert.Equal(["memory-create", "memory-resume"], stored.Select(item => item.SessionId).Order());
        Assert.All(stored, item =>
        {
            Assert.Equal("package manager", item.Subject);
            Assert.Equal("Use pnpm.", item.Fact);
            Assert.Equal("package.json", item.Citations);
            Assert.Equal("The workspace uses pnpm.", item.Reason);
        });
        Assert.DoesNotContain(server.Requests, request => request.Method == "session.memory.configureStore");

        server.BeforeResponseAsync = null;
        server.ClearRequests();
        await using var withoutStore = await client.CreateSessionAsync(new CreateSessionOptions { State = new SessionStateOptions { Memory = new MemoryConfiguration { Enabled = true } } });
        Assert.False(Assert.Single(server.Requests, request => request.Method == "session.create")
            .Params.GetProperty("state").TryGetProperty("hasMemoryStore", out _));
    }

    [Fact]
    public async Task MemoryStore_Requires_Enabled_Memory_Before_Sending_Requests()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        server.ResponseFactory = _ => null;
        await using var client = server.CreateCodingAgentClient();
        var memory = new MemoryConfiguration { Enabled = false, StoreMemory = (_, _) => Task.CompletedTask };

        var createError = await Assert.ThrowsAsync<ArgumentException>(() =>
            client.CreateSessionAsync(new CreateSessionOptions { State = new SessionStateOptions { Memory = memory } }));
        var resumeError = await Assert.ThrowsAsync<ArgumentException>(() =>
            client.ResumeSessionAsync("memory-resume", new ResumeSessionOptions { State = new SessionStateOptions { Memory = memory } }));

        Assert.StartsWith("Memory.StoreMemory requires Memory.Enabled to be true.", createError.Message);
        Assert.StartsWith("Memory.StoreMemory requires Memory.Enabled to be true.", resumeError.Message);
        Assert.DoesNotContain(server.Requests, request => request.Method is "session.create" or "session.resume");

        var cloudError = await Assert.ThrowsAsync<ArgumentException>(() => client.CreateSessionAsync(new CreateSessionOptions
        { Cloud = new CloudSessionOptions(), State = new SessionStateOptions { Memory = new MemoryConfiguration { Enabled = true, StoreMemory = (_, _) => Task.CompletedTask } } }));
        Assert.Equal("Memory stores are not supported for cloud sessions.", cloudError.Message);
    }

    [Fact]
    public async Task MemoryStore_Store_Request_Failures_Are_Generic()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        server.ResponseFactory = _ => null;
        await using var client = server.CreateCodingAgentClient();
        await using var failing = await client.CreateSessionAsync(new CreateSessionOptions
        { State = new SessionStateOptions { Memory = new MemoryConfiguration { Enabled = true, StoreMemory = (_, _) => throw new InvalidOperationException("secret backend detail") } } });
        await using var noStore = await client.CreateSessionAsync(new CreateSessionOptions());

        var failure = await Assert.ThrowsAsync<InvalidOperationException>(() =>
            server.SendRequestAsync("memoryStore.store", MemoryStoreRequest(failing.SessionId)));
        Assert.Equal("Memory store callback failed", failure.Message);
        Assert.DoesNotContain("secret", Assert.IsType<JsonElement>(failure.Data["error"]).GetRawText(), StringComparison.OrdinalIgnoreCase);

        var missing = await Assert.ThrowsAsync<InvalidOperationException>(() =>
            server.SendRequestAsync("memoryStore.store", MemoryStoreRequest(noStore.SessionId)));
        Assert.Equal("No memory store is registered", missing.Message);

        var unknown = await Assert.ThrowsAsync<InvalidOperationException>(() =>
            server.SendRequestAsync("memoryStore.store", MemoryStoreRequest("unknown-session")));
        Assert.Equal("Memory store owner is unavailable", unknown.Message);
    }

    private static Dictionary<string, object?> MemoryStoreRequest(string sessionId) => new()
    {
        ["sessionId"] = sessionId,
        ["subject"] = "package manager",
        ["fact"] = "Use pnpm.",
        ["citations"] = "package.json",
        ["reason"] = "The workspace uses pnpm."
    };
}
#endif
