/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

#if NET
using Microsoft.Copilot.Rpc;
using Xunit;

namespace Microsoft.Copilot.Test.Unit;

public sealed partial class ClientSessionLifetimeTests
{
    [Fact]
    public async Task Models_List_Sends_Account_And_Streamer_Mode_And_Honors_Cancellation()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        server.ResponseFactory = request => request.Method == "models.list"
            ? new Dictionary<string, object?> { ["models"] = Array.Empty<object>() }
            : throw new InvalidOperationException($"Unexpected models request '{request.Method}'.");
        await using var client = server.CreateCodingAgentClient();
        await client.StartAsync();
        server.ClearRequests();
        using var cancellation = new CancellationTokenSource();

        await client.Rpc.Models.ListAsync(cancellation.Token);
        await client.Rpc.Models.ListAsync(new ModelsListRequest { SelectionId = "account", GitHubToken = "token" }, cancellation.Token);
        await client.Rpc.Models.ListAsync(new ModelsListRequest { StreamerMode = true });
        await client.Rpc.Models.ListAsync(new ModelsListRequest { StreamerMode = false }, cancellation.Token);
        await client.Rpc.Models.ListAsync();

        var requests = server.Requests.ToArray();
        Assert.Equal(5, requests.Length);
        Assert.All(requests, request => Assert.Equal("models.list", request.Method));
        Assert.False(requests[0].Params.TryGetProperty("streamerMode", out _));
        Assert.False(requests[1].Params.TryGetProperty("streamerMode", out _));
        Assert.Equal("account", requests[1].Params.GetProperty("selectionId").GetString());
        Assert.Equal("token", requests[1].Params.GetProperty("gitHubToken").GetString());
        Assert.True(requests[2].Params.GetProperty("streamerMode").GetBoolean());
        Assert.False(requests[3].Params.GetProperty("streamerMode").GetBoolean());
        Assert.False(requests[4].Params.TryGetProperty("streamerMode", out _));

        cancellation.Cancel();
        await Assert.ThrowsAnyAsync<OperationCanceledException>(
            () => client.Rpc.Models.ListAsync(cancellation.Token));
    }

    [Fact]
    public async Task ListDecisionModels_Shares_ListModels_Cache_And_Excludes_Decision_Models_From_Chat_Models()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        server.ResponseFactory = request => request.Method == "models.list"
            ? ModelCatalog()
            : throw new InvalidOperationException($"Unexpected models request '{request.Method}'.");
        await using var client = server.CreateCodingAgentClient();

        var decisionModels = await client.ListDecisionModelsAsync();
        var models = await client.ListModelsAsync();

        var decisionModel = Assert.Single(decisionModels);
        Assert.Equal("decision-model", decisionModel.Id);
        Assert.True(decisionModel.IsDefault);
        Assert.Equal(4, decisionModel.Limits.MaxQuestions);
        Assert.Equal("chat-model", Assert.Single(models).Id);
        Assert.Single(server.Requests, request => request.Method == "models.list");
    }

    [Fact]
    public async Task ListDecisionModels_Queries_Runtime_Without_Replacing_Custom_Chat_Models()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        server.ResponseFactory = request => request.Method == "models.list"
            ? ModelCatalog()
            : throw new InvalidOperationException($"Unexpected models request '{request.Method}'.");
        await using var client = new CopilotClient(new CopilotClientOptions
        {
            Mode = CopilotClientMode.CodingAgent,
            Runtime = RuntimeConnection.ForTcp(server.Host, server.Port),
            Models = new ClientModelOptions
            {
                OnListModels = _ => Task.FromResult<IList<Model>>([new Model { Id = "host-model" }])
            },
        });

        Assert.Equal("decision-model", Assert.Single(await client.ListDecisionModelsAsync()).Id);
        Assert.Equal("host-model", Assert.Single(await client.ListModelsAsync()).Id);
        Assert.Single(server.Requests, request => request.Method == "models.list");
    }

    [Fact]
    public async Task Custom_ListModels_Handler_Can_Await_ListDecisionModels()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        server.ResponseFactory = request => request.Method == "models.list"
            ? ModelCatalog()
            : throw new InvalidOperationException($"Unexpected models request '{request.Method}'.");
        CopilotClient? client = null;
        IList<DecisionModelInfo>? handlerDecisionModels = null;
        client = new CopilotClient(new CopilotClientOptions
        {
            Mode = CopilotClientMode.CodingAgent,
            Runtime = RuntimeConnection.ForTcp(server.Host, server.Port),
            Models = new ClientModelOptions
            {
                OnListModels = async cancellationToken =>
                {
                    handlerDecisionModels = await client!.ListDecisionModelsAsync(cancellationToken);
                    return [new Model { Id = "host-model" }];
                }
            },
        });
        await using var ownedClient = client;
        await client.StartAsync();

        // The timeout only stops a deadlocked test; it never decides a passing verdict.
        var models = await client.ListModelsAsync().WaitAsync(TimeSpan.FromSeconds(30));

        Assert.Equal("host-model", Assert.Single(models).Id);
        Assert.Equal("decision-model", Assert.Single(handlerDecisionModels!).Id);
        Assert.Equal("decision-model", Assert.Single(await client.ListDecisionModelsAsync()).Id);
        Assert.Single(server.Requests, request => request.Method == "models.list");
    }

    private static Dictionary<string, object?> ModelCatalog() => new()
    {
        ["models"] = new[]
        {
            new Dictionary<string, object?>
            {
                ["id"] = "chat-model",
                ["name"] = "Chat model",
                ["capabilities"] = new Dictionary<string, object?>
                {
                    ["supports"] = new Dictionary<string, object?>(),
                    ["limits"] = new Dictionary<string, object?> { ["max_context_window_tokens"] = 1000 },
                },
            },
        },
        ["decisionModels"] = new[]
        {
            new Dictionary<string, object?>
            {
                ["id"] = "decision-model",
                ["name"] = "Decision model",
                ["isDefault"] = true,
                ["supportsRefusals"] = false,
                ["limits"] = new Dictionary<string, object?>
                {
                    ["maxJsonDepth"] = 8,
                    ["maxLevels"] = 5,
                    ["maxOptions"] = 10,
                    ["maxQuestions"] = 4,
                    ["maxRequestBytes"] = 65536,
                    ["minLevels"] = 2,
                    ["minOptions"] = 2,
                },
            },
        },
    };
}
#endif
