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
    public async Task GitHub_Auth_Status_Preserves_Copilot_User_Passthrough()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        await using var client = server.CreateCodingAgentClient();
        await using var session = await client.CreateSessionAsync(new CreateSessionOptions());

        const string metadata = """{"copilot_plan":"business","organization_list":{"github":{"id":42}}}""";
        using var response = JsonDocument.Parse(
            $$"""{"isAuthenticated":true,"hasGitHubToken":true,"login":"octocat","copilotUser":{{metadata}}}""");
        server.ResponseFactory = request => request.Method == "session.gitHubAuth.getStatus"
            ? response.RootElement
            : throw new InvalidOperationException($"Unexpected session request '{request.Method}'.");
        server.ClearRequests();

        var status = await session.Rpc.GitHubAuth.GetStatusAsync();

        Assert.True(status.IsAuthenticated);
        Assert.True(status.HasGitHubToken);
        Assert.Equal("octocat", status.Login);
        AssertJsonEqual(metadata, Assert.IsType<JsonElement>(status.CopilotUser));
        var request = Assert.Single(server.Requests);
        Assert.Equal("session.gitHubAuth.getStatus", request.Method);
        Assert.Equal(session.SessionId, request.Params.GetProperty("sessionId").GetString());
    }

    [Fact]
    public async Task Account_Logout_Keeps_Positional_Credential_Selection()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        server.ResponseFactory = request => request.Method == "account.logout"
            ? null
            : throw new InvalidOperationException($"Unexpected account request '{request.Method}'.");
        await using var client = server.CreateCodingAgentClient();
        await client.StartAsync();
        server.ClearRequests();

        await client.Rpc.Account.LogoutAsync("credential");
        await client.Rpc.Account.LogoutAsync("credential-with-cancellation", null, CancellationToken.None);
        await client.Rpc.Account.LogoutWithOptionsAsync(new() { AccountId = "saved-account" });

        var requests = server.Requests.ToArray();
        Assert.Equal(3, requests.Length);
        Assert.Equal("credential", requests[0].Params.GetProperty("selectionId").GetString());
        Assert.False(requests[0].Params.TryGetProperty("accountId", out _));
        Assert.Equal("credential-with-cancellation", requests[1].Params.GetProperty("selectionId").GetString());
        Assert.False(requests[1].Params.TryGetProperty("accountId", out _));
        Assert.Equal("saved-account", requests[2].Params.GetProperty("accountId").GetString());
        Assert.False(requests[2].Params.TryGetProperty("selectionId", out _));
    }

    [Theory]
    [InlineData("token")]
    [InlineData("env")]
    [InlineData("gh-cli")]
    public async Task Account_Auth_Results_Decode_Credential_Free_Token_Identities(string type)
    {
        await using var server = await FakeCopilotServer.StartAsync();
        using var identity = JsonDocument.Parse(
            $$"""{"type":"{{type}}","host":"https://github.com","login":"octocat"}""");
        server.ResponseFactory = request => request.Method switch
        {
            "account.getCurrentAuth" => new Dictionary<string, object?> { ["authInfo"] = identity.RootElement },
            "account.getAllUsers" => new object[] { new Dictionary<string, object?> { ["authInfo"] = identity.RootElement } },
            _ => throw new InvalidOperationException($"Unexpected account request '{request.Method}'."),
        };
        await using var client = server.CreateCodingAgentClient();
        await client.StartAsync();

        var current = await client.Rpc.Account.GetCurrentAuthAsync();
        var users = await client.Rpc.Account.GetAllUsersAsync();

        AssertIdentity(type, current.AuthInfo);
        AssertIdentity(type, Assert.Single(users).AuthInfo);

        static void AssertIdentity(string type, AuthIdentity? identity)
        {
            Assert.NotNull(identity);
            Assert.Equal(type, identity.Type.Value);
            Assert.Equal("https://github.com", identity.Host);
            Assert.Equal("octocat", identity.Login);
        }
    }

    [Fact]
    public async Task Account_Logout_Accepts_The_Current_Auth_Identity()
    {
        await using var server = await FakeCopilotServer.StartAsync();
        using var identity = JsonDocument.Parse("""{"type":"token","host":"https://github.com","login":"octocat"}""");
        server.ResponseFactory = request => request.Method switch
        {
            "account.getCurrentAuth" => new Dictionary<string, object?> { ["authInfo"] = identity.RootElement },
            "account.logout" => null,
            _ => throw new InvalidOperationException($"Unexpected account request '{request.Method}'."),
        };
        await using var client = server.CreateCodingAgentClient();
        await client.StartAsync();
        server.ClearRequests();

        var current = await client.Rpc.Account.GetCurrentAuthAsync();
        await client.Rpc.Account.LogoutAsync(authInfo: current.AuthInfo);
        var logout = server.Requests.Single(request => request.Method == "account.logout");
        AssertJsonEqual(identity.RootElement.GetRawText(), logout.Params.GetProperty("authInfo"));
    }
}
#endif
