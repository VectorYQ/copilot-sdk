#if NET8_0_OR_GREATER
using Microsoft.Copilot.Rpc;
using Xunit;

namespace Microsoft.Copilot.Test.Unit;

public sealed partial class ClientSessionLifetimeTests
{
    [Fact]
    public async Task Extension_Observer_Only_Receives_Notifications_Queued_After_Subscription()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        await using var client = server.CreateCodingAgentClient();
        var entered = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        var release = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        var delivered = new TaskCompletionSource<string[]>(TaskCreationOptions.RunContinuationsAsynchronously);
        var observed = new List<string>();
        var lateObserved = new List<string>();
        using var blocker = client.OnExtensionHostStateChanged(async sessionId =>
        {
            observed.Add(sessionId);
            if (sessionId == "first")
            {
                entered.TrySetResult();
                await release.Task;
            }
        });
        try
        {
            await client.StartAsync();
            await server.SendRequestAsync("runtimeHost.extensionHostStateChanged", new() { ["sessionId"] = "first" });
            await entered.Task;
            await server.SendRequestAsync("runtimeHost.extensionHostStateChanged", new() { ["sessionId"] = "second" });
            using var lateSubscription = client.OnExtensionHostStateChanged(sessionId =>
            {
                lateObserved.Add(sessionId);
                if (sessionId == "third")
                {
                    delivered.TrySetResult(lateObserved.ToArray());
                }
            });
            await server.SendRequestAsync("runtimeHost.extensionHostStateChanged", new() { ["sessionId"] = "third" });
            release.TrySetResult();
            Assert.Equal(["third"], await delivered.Task);
            Assert.Equal(["first", "second", "third"], observed);
        }
        finally
        {
            release.TrySetResult();
        }
    }

    [Fact]
    public async Task Extension_Observer_Can_Refresh_Without_Blocking_Responses()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        await using var client = server.CreateCodingAgentClient();
        using var cancellation = new CancellationTokenSource();
        var delivered = new TaskCompletionSource<string[]>(TaskCreationOptions.RunContinuationsAsynchronously);
        var observed = new List<string>();
        using var subscription = client.OnExtensionHostStateChanged(async sessionId =>
        {
            try
            {
                await client.PingAsync(sessionId, cancellation.Token);
                observed.Add(sessionId);
                if (observed.Count == 2)
                {
                    delivered.TrySetResult(observed.ToArray());
                }
            }
            catch (Exception error)
            {
                delivered.TrySetException(error);
            }
        });
        try
        {
            await client.StartAsync();
            await server.SendNotificationAsync("runtimeHost.extensionHostStateChanged", new() { ["sessionId"] = "first" });
            await server.SendNotificationAsync("runtimeHost.extensionHostStateChanged", new() { ["sessionId"] = "second" });
            Assert.Equal(["first", "second"], await delivered.Task);
        }
        finally
        {
            cancellation.Cancel();
        }
    }

    [Fact]
    public async Task Extension_Observer_Awaits_Async_Duplicate_And_Isolates_Failure()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        await using var client = server.CreateCodingAgentClient();
        var entered = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        var release = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        var returned = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        var delivered = new TaskCompletionSource<string[]>(TaskCreationOptions.RunContinuationsAsynchronously);
        var observed = new List<string>();
        using var blocker = client.OnExtensionHostStateChanged(async _ =>
        {
            entered.TrySetResult();
            await release.Task;
            returned.TrySetResult();
        });
        Func<string, Task> refresh = async sessionId =>
        {
            await client.PingAsync(sessionId);
            observed.Add(sessionId);
            throw new InvalidOperationException("expected asynchronous observer failure");
        };
        using var retired = client.OnExtensionHostStateChanged(refresh);
        using var retained = client.OnExtensionHostStateChanged(refresh);
        using var sentinel = client.OnExtensionHostStateChanged(_ => delivered.TrySetResult(observed.ToArray()));
        try
        {
            await client.StartAsync();
            await server.SendRequestAsync("runtimeHost.extensionHostStateChanged", new() { ["sessionId"] = "changed" });
            await entered.Task;
            retired.Dispose();
            retired.Dispose();
            release.TrySetResult();
            Assert.Equal(["changed"], await delivered.Task);
        }
        finally
        {
            release.TrySetResult();
            if (entered.Task.IsCompleted) await returned.Task;
        }
    }

    [Fact]
    public async Task Host_Transport_Canceled_Start_Stops_Only_Its_Late_Listener()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        var entered = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        var release = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        server.BeforeResponseAsync = async (request, token) =>
        {
            if (request.Method == "host.transports.start")
            {
                entered.TrySetResult();
                await release.Task.WaitAsync(token);
            }
        };
        server.ResponseFactory = request => request.Method switch
        {
            "host.transports.start" => new Dictionary<string, object?> { ["transportId"] = "only-the-new-listener" },
            "host.transports.stop" => new Dictionary<string, object?>(),
            _ => throw new InvalidOperationException($"Unexpected request '{request.Method}'.")
        };
        await using var client = server.CreateCodingAgentClient();
        await client.StartAsync();
        server.ClearRequests();
        using var cancellation = new CancellationTokenSource();
        var start = client.Rpc.Host.Transports.StartAsync(
            HostTransportProtocol.JsonRpc, HostTransportKind.Tcp, cancellationToken: cancellation.Token);
        try
        {
            await entered.Task;
            cancellation.Cancel();
            release.TrySetResult();
            await Assert.ThrowsAnyAsync<OperationCanceledException>(() => start.WaitAsync(TimeSpan.FromSeconds(5)));
            var stopped = Assert.Single(server.Requests, request => request.Method == "host.transports.stop");
            Assert.Equal("only-the-new-listener", stopped.Params.GetProperty("transportId").GetString());
        }
        finally
        {
            release.TrySetResult();
        }
    }
}
#endif
