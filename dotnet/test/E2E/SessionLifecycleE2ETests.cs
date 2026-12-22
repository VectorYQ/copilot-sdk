/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

using Microsoft.Copilot.Test.Harness;
using Xunit;
using Xunit.Abstractions;

namespace Microsoft.Copilot.Test.E2E;

/// <summary>
/// Lifecycle coverage at the <see cref="CopilotClient"/> level: listing
/// persisted sessions, deleting a session, and running multiple sessions concurrently. Mirrors
/// <c>nodejs/test/e2e/session_lifecycle.e2e.test.ts</c>. Stored-event retrieval is owned by
/// <see cref="EventFidelityE2ETests"/>.
/// </summary>
public class SessionLifecycleE2ETests(E2ETestFixture fixture, ITestOutputHelper output)
    : E2ETestBase(fixture, "session_lifecycle", output)
{
    [Fact]
    public async Task Should_Delete_Session_Permanently()
    {
        var session = await CreateSessionAsync();
        var sessionId = session.SessionId;

        // Send a message so the session is persisted
        await session.SendAndWaitAsync(new MessageOptions { Prompt = "Say hi" }, timeout: Timeout.InfiniteTimeSpan);

        // Wait for the session to appear in the list
        await TestHelper.WaitForConditionAsync(
            async () =>
            {
                var before = await Client.ListSessionsAsync();
                return before.Any(s => s.SessionId == sessionId);
            },
            timeout: TimeSpan.FromSeconds(10),
            timeoutMessage: "Timed out waiting for the persisted session to appear in ListSessionsAsync().");

        await session.DisposeAsync();
        await Client.DeleteSessionAsync(sessionId);

        // After delete, the session should not be in the list
        var after = await Client.ListSessionsAsync();
        Assert.DoesNotContain(after, s => s.SessionId == sessionId);
    }

    [Fact]
    public async Task Should_Support_Multiple_Concurrent_Sessions()
    {
        var session1 = await CreateSessionAsync();
        var session2 = await CreateSessionAsync();

        // Send to both sessions in parallel
        var task1 = session1.SendAndWaitAsync(
            "What is 1+1? Reply with just the number.", timeout: Timeout.InfiniteTimeSpan);
        var task2 = session2.SendAndWaitAsync(
            "What is 3+3? Reply with just the number.", timeout: Timeout.InfiniteTimeSpan);

        var results = await Task.WhenAll(task1, task2);

        Assert.Contains("2", results[0]?.Data.Content ?? string.Empty);
        Assert.Contains("6", results[1]?.Data.Content ?? string.Empty);

        await session1.DisposeAsync();
        await session2.DisposeAsync();
    }

    [Fact]
    public async Task Should_Isolate_Events_Between_Concurrent_Sessions()
    {
        var session1 = await CreateSessionAsync();
        var session2 = await CreateSessionAsync();

        var session1Events = new List<SessionEvent>();
        var session2Events = new List<SessionEvent>();

        session1.On<SessionEvent>(evt => { lock (session1Events) { session1Events.Add(evt); } });
        session2.On<SessionEvent>(evt => { lock (session2Events) { session2Events.Add(evt); } });

        // Send to both sessions
        await session1.SendAndWaitAsync("Say 'session_one_response'.", timeout: Timeout.InfiniteTimeSpan);
        await session2.SendAndWaitAsync("Say 'session_two_response'.", timeout: Timeout.InfiniteTimeSpan);

        List<SessionEvent> s1Snapshot, s2Snapshot;
        lock (session1Events) { s1Snapshot = [.. session1Events]; }
        lock (session2Events) { s2Snapshot = [.. session2Events]; }

        // Session 1's events should contain "session_one_response" but NOT "session_two_response"
        var s1Messages = s1Snapshot.OfType<AssistantMessageEvent>().Select(e => e.Data.Content ?? "").ToList();
        Assert.Contains(s1Messages, m => m.Contains("session_one_response"));
        Assert.DoesNotContain(s1Messages, m => m.Contains("session_two_response"));

        // Session 2's events should contain "session_two_response" but NOT "session_one_response"
        var s2Messages = s2Snapshot.OfType<AssistantMessageEvent>().Select(e => e.Data.Content ?? "").ToList();
        Assert.Contains(s2Messages, m => m.Contains("session_two_response"));
        Assert.DoesNotContain(s2Messages, m => m.Contains("session_one_response"));

        await session1.DisposeAsync();
        await session2.DisposeAsync();
    }
}
