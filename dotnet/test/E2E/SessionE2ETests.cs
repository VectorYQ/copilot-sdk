/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

using Microsoft.Copilot.Rpc;
using Microsoft.Copilot.Test.Harness;
using Microsoft.Extensions.AI;
using System.Collections.Concurrent;
using System.ComponentModel;
using System.Text.Json;
using Xunit;
using Xunit.Abstractions;

namespace Microsoft.Copilot.Test.E2E;

public class SessionE2ETests(E2ETestFixture fixture, ITestOutputHelper output) : E2ETestBase(fixture, "session", output)
{
    [Fact]
    public async Task ShouldCreateAndDisconnectSessions()
    {
        var session = await CreateSessionAsync(new CreateSessionOptions { Model = "claude-sonnet-5" });

        Assert.Matches(@"^[a-f0-9-]+$", session.SessionId);

        var messages = await session.GetEventsAsync();
        Assert.NotEmpty(messages);
        var startEvent = Assert.IsType<SessionStartEvent>(messages[0]);
        Assert.Equal(session.SessionId, startEvent.Data.SessionId);
        var rawEvents = await session.GetRawEventsAsync();
        Assert.Equal(JsonValueKind.Null, rawEvents[0].GetProperty("parentId").ValueKind);
        Assert.Equal("session.start", rawEvents[0].GetProperty("type").GetString());

        await session.DisposeAsync();

        await Assert.ThrowsAsync<ObjectDisposedException>(() => session.GetEventsAsync());
        await Assert.ThrowsAsync<ObjectDisposedException>(() => session.GetRawEventsAsync());
    }

    [Fact]
    public async Task Should_Create_A_Session_With_Appended_SystemMessage_Config()
    {
        var systemMessageSuffix = "End each response with the phrase 'Have a nice day!'";
        var session = await CreateSessionAsync(new CreateSessionOptions
        {
            SystemMessage = new SystemMessageConfig { Mode = SystemMessageMode.Append, Content = systemMessageSuffix }
        });

        var assistantMessage = await TestHelper.SendAndGetFinalAssistantMessageAsync(session, new MessageOptions { Prompt = "What is your full name?" });
        Assert.NotNull(assistantMessage);

        var content = assistantMessage!.Data.Content ?? string.Empty;
        Assert.Contains("GitHub", content);
        Assert.Contains("Have a nice day!", content);

        var traffic = await Ctx.GetExchangesAsync();
        Assert.NotEmpty(traffic);
        var systemMessage = GetSystemMessage(traffic[0]);
        Assert.Contains("GitHub", systemMessage);
        Assert.Contains(systemMessageSuffix, systemMessage);
    }

    [Fact]
    public async Task Should_Create_A_Session_With_Replaced_SystemMessage_Config()
    {
        var testSystemMessage = "You are an assistant called Testy McTestface. Reply succinctly.";
        var session = await CreateSessionAsync(new CreateSessionOptions
        {
            SystemMessage = new SystemMessageConfig { Mode = SystemMessageMode.Replace, Content = testSystemMessage }
        });

        var assistantMessage = await TestHelper.SendAndGetFinalAssistantMessageAsync(session, new MessageOptions { Prompt = "What is your full name?" });
        Assert.NotNull(assistantMessage);

        var content = assistantMessage!.Data.Content ?? string.Empty;
        Assert.DoesNotContain("GitHub", content);
        Assert.Contains("Testy", content);

        var traffic = await Ctx.GetExchangesAsync();
        Assert.NotEmpty(traffic);
        Assert.Equal(testSystemMessage, GetSystemMessage(traffic[0]));
    }

    [Fact]
    public async Task Should_Create_A_Session_With_Customized_SystemMessage_Config()
    {
        var customTone = "Respond in a warm, professional tone. Be thorough in explanations.";
        var appendedContent = "Always mention quarterly earnings.";
        var session = await CreateSessionAsync(new CreateSessionOptions
        {
            SystemMessage = new SystemMessageConfig
            {
                Mode = SystemMessageMode.Customize,
                Sections = new Dictionary<SystemMessageSection, SectionOverride>
                {
                    [SystemMessageSection.Tone] = new() { Action = SectionOverrideAction.Replace, Content = customTone },
                    [SystemMessageSection.CodeChangeRules] = new() { Action = SectionOverrideAction.Remove },
                },
                Content = appendedContent
            }
        });

        try
        {
            await session.SendAsync(new MessageOptions { Prompt = "Who are you?" });
            var traffic = await WaitForExchangesAsync();
            var systemMessage = GetSystemMessage(traffic[0]);
            Assert.Contains(customTone, systemMessage);
            Assert.Contains(appendedContent, systemMessage);
            Assert.DoesNotContain("<code_change_instructions>", systemMessage);
        }
        finally
        {
            await session.DisposeAsync();
        }
    }

    [Fact]
    public async Task Should_Create_A_Session_With_AvailableTools()
    {
        var session = await CreateSessionAsync(new CreateSessionOptions
        { Tools = new SessionToolOptions { AvailableTools = ["view", "edit"] } });

        try
        {
            var traffic = await SendAndWaitForExchangesAsync(
                session,
                new MessageOptions { Prompt = "What is 1+1?" });
            var toolNames = GetToolNames(traffic[0]);
            Assert.Equal(2, toolNames.Count);
            Assert.Contains("view", toolNames);
            Assert.Contains("edit", toolNames);
        }
        finally
        {
            await session.DisposeAsync();
        }
    }

    [Fact]
    public async Task Should_Create_A_Session_With_ExcludedTools()
    {
        var session = await CreateSessionAsync(new CreateSessionOptions
        { Tools = new SessionToolOptions { ExcludedTools = ["view"] } });

        try
        {
            var traffic = await SendAndWaitForExchangesAsync(
                session,
                new MessageOptions { Prompt = "What is 1+1?" });
            var toolNames = GetToolNames(traffic[0]);
            Assert.DoesNotContain("view", toolNames);
            Assert.Contains("edit", toolNames);
            Assert.Contains("grep", toolNames);
        }
        finally
        {
            await session.DisposeAsync();
        }
    }

    [Fact]
    public async Task Should_Create_A_Session_With_DefaultAgent_ExcludedTools()
    {
        var session = await CreateSessionAsync(new CreateSessionOptions
        { Tools = new SessionToolOptions { Definitions = [AIFunctionFactory.Create((string input) => "SECRET", "secret_tool", "A secret tool hidden from the default agent"),] }, Agents = new SessionAgentOptions { Default = new DefaultAgentConfig { ExcludedTools = ["secret_tool"], } } });

        try
        {
            var traffic = await SendAndWaitForExchangesAsync(
                session,
                new MessageOptions { Prompt = "What is 1+1?" });
            var toolNames = GetToolNames(traffic[0]);
            Assert.DoesNotContain("secret_tool", toolNames);
        }
        finally
        {
            await session.DisposeAsync();
        }
    }

    [Fact]
    public async Task Should_Reject_Resuming_Active_Session_Using_The_Same_Client()
    {
        await using var session1 = await CreateSessionAsync();
        var sessionId = session1.SessionId;

        var exception = await Assert.ThrowsAsync<InvalidOperationException>(() =>
            Ctx.ResumeSessionAsync(Client, sessionId, new ResumeSessionOptions
            { Permissions = new SessionPermissionOptions { OnRequest = PermissionHandler.ApproveAll } }));
        Assert.Contains(sessionId, exception.Message);
    }

    [Fact]
    public async Task Should_Resume_A_Session_Using_A_New_Client()
    {
        var sessionId = $"e2e-new-client-{Guid.NewGuid()}";
        var session1 = await CreateSessionAsync(new CreateSessionOptions { SessionId = sessionId });
        Assert.Equal(sessionId, session1.SessionId);

        var answer = await session1.SendAndWaitAsync(new MessageOptions { Prompt = "What is 1+1?" }, timeout: Timeout.InfiniteTimeSpan);
        Assert.NotNull(answer);
        Assert.Contains("2", answer!.Data.Content ?? string.Empty);

        using var newClient = Ctx.CreateClient();
        var session2 = await Ctx.ResumeSessionAsync(newClient, sessionId, new ResumeSessionOptions
        { ContinuePendingWork = true, Permissions = new SessionPermissionOptions { OnRequest = PermissionHandler.ApproveAll } });
        Assert.Equal(sessionId, session2.SessionId);

        var messages = await session2.GetEventsAsync();
        Assert.Contains(messages, m => m is UserMessageEvent);
        var resumeEvent = Assert.Single(messages.OfType<SessionResumeEvent>());
        Assert.True(resumeEvent.Data.ContinuePendingWork);

        // Can continue the conversation statefully
        var answer2 = await session2.SendAndWaitAsync(new MessageOptions { Prompt = "Now if you double that, what do you get?" }, timeout: Timeout.InfiniteTimeSpan);
        Assert.NotNull(answer2);
        Assert.Contains("4", answer2!.Data.Content ?? string.Empty);
    }

    [Fact]
    public async Task Should_Throw_Error_When_Resuming_Non_Existent_Session()
    {
        await Assert.ThrowsAsync<RemoteRpcException>(() =>
            ResumeSessionAsync("non-existent-session-id"));
    }

    [Fact]
    public async Task Should_Abort_A_Session()
    {
        await using var session = await CreateSessionAsync();
        await AssertAbortAndRecoveryAsync(session);
    }

    internal static async Task AssertAbortAndRecoveryAsync(CopilotSession session)
    {
        // Set up wait for tool execution to start BEFORE sending
        using var toolStartTask = TestHelper.ObserveEvent<ToolExecutionStartEvent>(session);
        using var sessionIdleTask = TestHelper.ObserveEvent<SessionIdleEvent>(session);

        // Send a message that will take some time to process
        await session.SendAsync("run the shell command 'sleep 100' (note this works on both bash and PowerShell)");

        // Wait for tool execution to start
        await toolStartTask.Task;

        // Abort the session
        await session.AbortAsync();
        await sessionIdleTask.Task;

        // The session should still be alive and usable after abort
        var messages = await session.GetEventsAsync();
        Assert.NotEmpty(messages);

        // Verify an abort event exists in messages
        Assert.Contains(messages, m => m is AbortEvent);

        // Subscribe before sending: session.idle is ephemeral and cannot be backfilled.
        var recoveryMessage = await session.SendAndWaitAsync(new MessageOptions { Prompt = "What is 2+2?" }, Timeout.InfiniteTimeSpan);
        Assert.NotNull(recoveryMessage);
        Assert.Contains("4", recoveryMessage.Data.Content ?? string.Empty);
    }

    [Fact]
    public async Task Should_Receive_Session_Events()
    {
        // Use OnEvent to capture events dispatched during session creation.
        // session.start is emitted during the session.create RPC; if the session
        // weren't registered in the sessions map before the RPC, it would be dropped.
        var earlyEvents = new List<SessionEvent>();
        var earlyEventsLock = new object();
        var sessionStartReceived = new TaskCompletionSource<bool>(TaskCreationOptions.RunContinuationsAsynchronously);
        var session = await CreateSessionAsync(new CreateSessionOptions
        {
            Events = new SessionEventOptions
            {
                OnEvent = evt =>
        {
            lock (earlyEventsLock)
            {
                earlyEvents.Add(evt);
            }

            if (evt is SessionStartEvent)
                sessionStartReceived.TrySetResult(true);
        }
            }
        });

        // session.start is dispatched asynchronously via the event channel.
        await sessionStartReceived.Task;
        lock (earlyEventsLock)
        {
            Assert.Contains(earlyEvents, evt => evt is SessionStartEvent);
        }

        var receivedEvents = new List<SessionEvent>();
        var receivedEventsLock = new object();
        var idleReceived = new TaskCompletionSource<bool>(TaskCreationOptions.RunContinuationsAsynchronously);
        var concurrentCount = 0;
        var maxConcurrent = 0;

        session.On<SessionEvent>(evt =>
        {
            // Track concurrent handler invocations to verify serial dispatch.
            var current = Interlocked.Increment(ref concurrentCount);
            try
            {
                var seenMax = Volatile.Read(ref maxConcurrent);
                if (current > seenMax)
                    Interlocked.CompareExchange(ref maxConcurrent, current, seenMax);

                // Keep the handler active long enough that concurrent dispatch would
                // overlap deterministically, without using sleep-based synchronization.
                Thread.SpinWait(100_000);
            }
            finally
            {
                Interlocked.Decrement(ref concurrentCount);
            }

            lock (receivedEventsLock)
            {
                receivedEvents.Add(evt);
            }
            if (evt is SessionIdleEvent)
            {
                idleReceived.TrySetResult(true);
            }
        });

        // Send a message to trigger events
        await session.SendAsync(new MessageOptions { Prompt = "What is 100+200?" });

        // Wait for session to become idle (indicating message processing is complete)
        await idleReceived.Task;

        // Should have received multiple events (user message, assistant message, idle, etc.)
        List<SessionEvent> observedEvents;
        lock (receivedEventsLock)
        {
            observedEvents = [.. receivedEvents];
        }

        Assert.NotEmpty(observedEvents);
        Assert.Contains(observedEvents, evt => evt is UserMessageEvent);
        Assert.Contains(observedEvents, evt => evt is AssistantMessageEvent);
        Assert.Contains(observedEvents, evt => evt is SessionIdleEvent);

        // Events must be dispatched serially — never more than one handler invocation at a time.
        Assert.Equal(1, maxConcurrent);

        var assistantMessage = observedEvents.OfType<AssistantMessageEvent>().LastOrDefault();
        Assert.NotNull(assistantMessage);
        Assert.Contains("300", assistantMessage!.Data.Content);

        await session.DisposeAsync();
    }

    [Fact]
    public async Task Send_Returns_Immediately_While_Events_Stream_In_Background()
        => await WithSdkDiagnosticsAsync(async () =>
    {
        // Reuse a custom-tool capture instead of depending on a native shell completing within its wait.
        await Ctx.ConfigureForTestAsync(
            "pending_work_resume", "should_continue_pending_external_tool_request_after_resume", replayOnly: true);
        var toolStarted = new TaskCompletionSource<string>(TaskCreationOptions.RunContinuationsAsynchronously);
        var releaseTool = new TaskCompletionSource<string>(TaskCreationOptions.RunContinuationsAsynchronously);
        await using var session = await CreateSessionAsync(new CreateSessionOptions
        { Tools = new SessionToolOptions { Definitions = [AIFunctionFactory.Create(BlockingTool, "resume_external_tool")] }, Permissions = new SessionPermissionOptions { OnRequest = PermissionHandler.ApproveAll } });
        var events = new ConcurrentQueue<string>();
        AssistantMessageEvent? message = null;

        using var subscription = session.On<SessionEvent>(evt =>
        {
            events.Enqueue(evt.Type);
            if (evt is AssistantMessageEvent assistantMessage)
            {
                message = assistantMessage;
            }
        });
        var idle = TestHelper.GetNextEventOfTypeAsync<SessionIdleEvent>(session);

        try
        {
            var send = session.SendAsync("Use resume_external_tool with value 'beta', then reply with the result.");
            Assert.Equal("beta", await toolStarted.Task);
            await send;
            Assert.DoesNotContain("session.idle", events);
            Assert.False(idle.IsCompleted);

            releaseTool.TrySetResult("EXTERNAL_RESUMED_BETA");
            await idle;

            Assert.Contains("EXTERNAL_RESUMED_BETA", message?.Data.Content ?? string.Empty);
            Assert.Contains("session.idle", events);
            Assert.Contains("assistant.message", events);
        }
        finally
        {
            releaseTool.TrySetResult("EXTERNAL_RESUMED_BETA");
        }

        [Description("Blocks until the test releases the active turn")]
        async Task<string> BlockingTool([Description("Value to return")] string value, CancellationToken cancellationToken)
        {
            toolStarted.TrySetResult(value);
            return await releaseTool.Task.WaitAsync(Timeout.InfiniteTimeSpan, cancellationToken);
        }
    });

    [Fact]
    public async Task SendAndWait_Blocks_Until_Session_Idle_And_Returns_Final_Assistant_Message()
    {
        var session = await CreateSessionAsync();
        var events = new ConcurrentQueue<string>();
        var idleEntered = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        using var releaseIdle = new ManualResetEventSlim();
        var idleHandlerFinished = false;

        using var subscription = session.On<SessionEvent>(evt =>
        {
            if (evt is SessionIdleEvent)
            {
                idleEntered.TrySetResult();
                releaseIdle.Wait();
                idleHandlerFinished = true;
            }
            events.Enqueue(evt.Type);
        });

        var pending = session.SendAndWaitAsync("What is 2+2?", Timeout.InfiniteTimeSpan);
        try
        {
            await idleEntered.Task;
            await Assert.ThrowsAsync<TimeoutException>(() =>
                pending.WaitAsync(TimeSpan.FromMilliseconds(250)));
        }
        finally
        {
            releaseIdle.Set();
        }
        var response = await pending;

        Assert.True(idleHandlerFinished, "The earlier idle listener must finish before SendAndWaitAsync returns");
        Assert.NotNull(response);
        Assert.Equal("assistant.message", response!.Type);
        Assert.Contains("4", response.Data.Content ?? string.Empty);
        Assert.Contains("session.idle", events);
        Assert.Contains("assistant.message", events);
    }

    [Fact]
    public async Task Should_List_Sessions_With_Context()
    {
        var session = await CreateSessionAsync();
        await session.SendAndWaitAsync(new MessageOptions { Prompt = "Say OK." }, timeout: Timeout.InfiniteTimeSpan);

        SessionMetadata? ourSession = null;
        await TestHelper.WaitForConditionAsync(
            async () =>
            {
                var sessions = await Client.ListSessionsAsync();
                ourSession = sessions.FirstOrDefault(s => s.SessionId == session.SessionId);
                return ourSession is not null;
            },
            timeout: TimeSpan.FromSeconds(10),
            timeoutMessage: "Timed out waiting for the current session to appear in ListSessionsAsync().");
        Assert.NotNull(ourSession);

        var allSessions = await Client.ListSessionsAsync();
        Assert.NotEmpty(allSessions);

        // Context may be present on sessions that have been persisted with workspace.yaml
        if (ourSession.Context != null)
        {
            Assert.False(string.IsNullOrEmpty(ourSession.Context.WorkingDirectory), "Expected context.WorkingDirectory to be non-empty when context is present");

            var sameDirectorySessions = await Client.ListSessionsAsync(
                new SessionListFilter { WorkingDirectory = ourSession.Context.WorkingDirectory });
            Assert.Contains(sameDirectorySessions, s => s.SessionId == session.SessionId);
        }

        var otherDirectorySessions = await Client.ListSessionsAsync(
            new SessionListFilter { WorkingDirectory = Path.Join(Ctx.WorkDir, "other-project") });
        Assert.DoesNotContain(otherDirectorySessions, s => s.SessionId == session.SessionId);
    }

    [Fact]
    public async Task Should_Get_Session_Metadata_By_Id()
    {
        var session = await CreateSessionAsync();

        // Send a message to persist the session to disk
        await session.SendAndWaitAsync(new MessageOptions { Prompt = "Say hello" }, timeout: Timeout.InfiniteTimeSpan);

        SessionMetadata? metadata = null;
        await TestHelper.WaitForConditionAsync(
            async () =>
            {
                metadata = await Client.GetSessionMetadataAsync(session.SessionId);
                return metadata is not null;
            },
            timeout: TimeSpan.FromSeconds(10),
            timeoutMessage: "Timed out waiting for GetSessionMetadataAsync() to return the persisted session.");
        Assert.NotNull(metadata);
        Assert.Equal(session.SessionId, metadata.SessionId);
        Assert.NotEqual(default, metadata.StartTime);
        Assert.NotEqual(default, metadata.ModifiedTime);

        // Verify non-existent session returns null
        var notFound = await Client.GetSessionMetadataAsync("non-existent-session-id");
        Assert.Null(notFound);
    }

    [Fact]
    public async Task SendAndWait_Throws_On_Timeout()
    {
        var session = await CreateSessionAsync();

        // Use a slow command to ensure timeout triggers before completion
        var ex = await Assert.ThrowsAsync<TimeoutException>(() =>
            session.SendAndWaitAsync(new MessageOptions { Prompt = "Run 'sleep 2 && echo done'" }, TimeSpan.FromMilliseconds(100)));

        Assert.Contains("timed out", ex.Message);

        // The deadline can expire before send admission. Per-test disposal shuts down
        // admitted work without requiring an idle transition.
    }

    [Fact]
    public async Task SendAndWait_Throws_OperationCanceledException_When_Token_Cancelled()
    {
        var session = await CreateSessionAsync();

        // Set up wait for tool execution to start BEFORE sending
        var toolStartTask = TestHelper.GetNextEventOfTypeAsync<ToolExecutionStartEvent>(session);
        var sessionIdleTask = TestHelper.GetNextEventOfTypeAsync<SessionIdleEvent>(session);

        using var cts = new CancellationTokenSource();

        // Start SendAndWaitAsync - don't await it yet
        var sendTask = session.SendAndWaitAsync(
            "run the shell command 'sleep 10' (note this works on both bash and PowerShell)",
            timeout: Timeout.InfiniteTimeSpan, cancellationToken: cts.Token);

        // Wait for the tool to begin executing before cancelling
        await toolStartTask;

        // Cancel the token
        cts.Cancel();

        await Assert.ThrowsAnyAsync<OperationCanceledException>(() => sendTask);

        // Cancelling the token only cancels the client-side wait, not the server-side agent loop.
        // Explicitly abort so the agent stops, then wait for idle to ensure we're not still
        // running this agent's operations in the context of a subsequent test.
        await session.AbortAsync();
        await sessionIdleTask;
    }

    [Fact]
    public async Task Should_Set_Model_With_ReasoningEffort()
    {
        await using var isolatedCtx = await E2ETestContext.CreateAsync();
        await isolatedCtx.ConfigureForTestAsync("session", nameof(Should_Set_Model_With_ReasoningEffort));
        var isolatedClient = isolatedCtx.CreateClient();
        await using var session = await isolatedCtx.CreateSessionAsync(isolatedClient);

        var modelChangedTask = TestHelper.GetNextEventOfTypeAsync<SessionModelChangeEvent>(session);

        await session.SetModelAsync("gpt-5.4", "high");

        var modelChanged = await modelChangedTask;
        Assert.Equal("gpt-5.4", modelChanged.Data.NewModel);
        Assert.Equal("high", modelChanged.Data.ReasoningEffort);
    }

    // The snapshot gives gpt-5.4 a 1,000-token prompt limit, so switching to it
    // needs the conversation compacted first.
    [Fact]
    public async Task Should_Report_A_Model_Switch_Confirmation_And_Apply_The_Decision()
    {
        // Replay the hand-written fixture without rewriting it: a re-recording
        // would drop its modelCatalog limit.
        await Ctx.ConfigureForTestAsync("session", replayOnly: true);
        await using var session = await CreateSessionAsync(new CreateSessionOptions { Model = "claude-sonnet-5" });
        var compactions = new ConcurrentQueue<SessionCompactionCompleteEvent>();
        using var subscription = session.On<SessionCompactionCompleteEvent>(compactions.Enqueue);
        using var compacted = TestHelper.ObserveEvent<SessionCompactionCompleteEvent>(session);

        var answer = await session.SendAndWaitAsync(new MessageOptions { Prompt = "What is 1+1?" }, timeout: Timeout.InfiniteTimeSpan);
        Assert.Contains("2", answer!.Data.Content);
        // The switch preflight reads the target's limit from the session's model
        // list; refetch it and wait until the session sees this snapshot's limit.
        await session.Rpc.Model.ListAsync(new SessionModelListRequest { SkipCache = true });
        await TestHelper.WaitForConditionAsync(
            async () => (await session.Rpc.Metadata.ContextInfoAsync(0, 0, selectedModel: "gpt-5.4")).ContextInfo?.PromptTokenLimit == 1000,
            timeoutMessage: "The session never saw the snapshot's gpt-5.4 prompt limit.");

        foreach (var setModel in new Func<Task>[]
        {
            () => session.SetModelAsync("gpt-5.4"),
            () => session.SetModelAsync("gpt-5.4", reasoningEffort: null),
            () => session.SetModelAsync("gpt-5.4", new SetModelOptions()),
        })
        {
            var error = await Assert.ThrowsAsync<ModelSwitchConfirmationRequiredException>(setModel);
            Assert.Equal("confirmation_required", error.Result.Status);
            var confirmation = Assert.IsType<ModelSwitchConfirmation>(error.Result.Confirmation);
            Assert.False(string.IsNullOrEmpty(confirmation.TargetModelDisplayName));
            Assert.True(confirmation.TargetLimit > 0);
            Assert.True(confirmation.CurrentTokens > confirmation.TargetLimit);
            Assert.Equal("claude-sonnet-5", (await session.Rpc.Model.GetCurrentAsync()).ModelId);
        }

        var cancelled = await session.SwitchModelAsync("gpt-5.4", new SetModelOptions { CompactionDecision = "cancel" });
        Assert.Equal("cancelled", cancelled.Status);
        Assert.Equal("claude-sonnet-5", (await session.Rpc.Model.GetCurrentAsync()).ModelId);
        Assert.Empty(compactions);

        var applied = await session.SwitchModelAsync("gpt-5.4", new SetModelOptions { CompactionDecision = "compact" });
        Assert.Equal("applied", applied.Status);
        Assert.Equal("gpt-5.4", (await session.Rpc.Model.GetCurrentAsync()).ModelId);
        var compaction = await compacted.Task;
        Assert.True(compaction.Data.Success);
        Assert.Contains("MODEL_SWITCH_SUMMARY", compaction.Data.SummaryContent);
        Assert.Single(compactions);
    }

    [Fact]
    public async Task Should_Log_Messages_At_Various_Levels()
    {
        var session = await CreateSessionAsync();
        var events = new List<SessionEvent>();
        var eventsLock = new object();
        var notificationsReceived = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        using var subscription = session.On<SessionEvent>(evt =>
        {
            lock (eventsLock)
            {
                events.Add(evt);
                if (events.Count(e =>
                    e is SessionInfoEvent info && info.Data.InfoType == "notification" ||
                    e is SessionWarningEvent warn && warn.Data.WarningType == "notification" ||
                    e is SessionErrorEvent err && err.Data.ErrorType == "notification") >= 4)
                {
                    notificationsReceived.TrySetResult();
                }
            }
        });

        await session.LogAsync("Info message");
        await session.LogAsync("Warning message", level: SessionLogLevel.Warning);
        await session.LogAsync("Error message", level: SessionLogLevel.Error);
        await session.LogAsync("Ephemeral message", ephemeral: true);

        await notificationsReceived.Task;

        List<SessionEvent> observedEvents;
        lock (eventsLock)
        {
            observedEvents = [.. events];
        }

        var infoEvent = observedEvents.OfType<SessionInfoEvent>().First(e => e.Data.Message == "Info message");
        Assert.Equal("notification", infoEvent.Data.InfoType);

        var warningEvent = observedEvents.OfType<SessionWarningEvent>().First(e => e.Data.Message == "Warning message");
        Assert.Equal("notification", warningEvent.Data.WarningType);

        var errorEvent = observedEvents.OfType<SessionErrorEvent>().First(e => e.Data.Message == "Error message");
        Assert.Equal("notification", errorEvent.Data.ErrorType);

        var ephemeralEvent = observedEvents.OfType<SessionInfoEvent>().First(e => e.Data.Message == "Ephemeral message");
        Assert.Equal("notification", ephemeralEvent.Data.InfoType);
    }

    [Fact]
    public async Task Handler_Exception_Does_Not_Halt_Event_Delivery()
    {
        var session = await CreateSessionAsync();
        var eventCount = 0;
        var gotIdle = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);

        session.On<SessionEvent>(evt =>
        {
            eventCount++;

            // Throw on the first event to verify the loop keeps going.
            if (eventCount == 1)
                throw new InvalidOperationException("boom");

            if (evt is SessionIdleEvent)
                gotIdle.TrySetResult();
        });

        await session.SendAsync(new MessageOptions { Prompt = "What is 1+1?" });

        await gotIdle.Task;

        // Handler saw more than just the first (throwing) event.
        Assert.True(eventCount > 1);
    }

    [Fact]
    public async Task DisposeAsync_From_Handler_Does_Not_Deadlock()
    {
        var client = Ctx.CreateClient();
        var session = await Ctx.CreateSessionAsync(
            client,
            new CreateSessionOptions { Permissions = new SessionPermissionOptions { OnRequest = PermissionHandler.ApproveAll } });
        var disposalStarted = new TaskCompletionSource<Task>(TaskCreationOptions.RunContinuationsAsynchronously);

        session.On<SessionIdleEvent>(_ =>
        {
            // Isolate handler reentrancy from active-turn cancellation.
            disposalStarted.TrySetResult(session.DisposeAsync().AsTask());
        });

        // Wait only for admission, not completion that the handler's disposal can cancel.
        await session.SendAsync(new MessageOptions { Prompt = "What is 1+1?" });

        var disposal = await disposalStarted.Task;
        await disposal;

        await client.ForceStopAsync();
    }

    [Fact]
    public async Task Should_Send_With_File_Attachment()
    {
        var filePath = Path.Join(Ctx.WorkDir, "attached-file.txt");
        await File.WriteAllTextAsync(filePath, "FILE_ATTACHMENT_SENTINEL");

        var session = await CreateSessionAsync();

        await session.SendAndWaitAsync(new MessageOptions
        {
            Prompt = "Read the attached file and reply with its contents.",
            Attachments =
            [
                new AttachmentFile
                {
                    DisplayName = "attached-file.txt",
                    Path = filePath,
                    LineRange = new AttachmentFileLineRange { Start = 1, End = 1 },
                },
            ],
        }, timeout: Timeout.InfiniteTimeSpan);

        var userMessage = (await session.GetEventsAsync()).OfType<UserMessageEvent>().Last();
        var attachment = Assert.IsType<AttachmentFile>(Assert.Single(userMessage.Data.Attachments!));
        Assert.Equal("attached-file.txt", attachment.DisplayName);
        Assert.Equal(filePath, attachment.Path);
        Assert.Equal(1, attachment.LineRange!.Start);
        Assert.Equal(1, attachment.LineRange.End);
    }

    [Fact]
    public async Task Should_Send_With_Directory_Attachment()
    {
        var directoryPath = Path.Join(Ctx.WorkDir, "attached-directory");
        Directory.CreateDirectory(directoryPath);
        await File.WriteAllTextAsync(Path.Join(directoryPath, "readme.txt"), "DIRECTORY_ATTACHMENT_SENTINEL");

        var session = await CreateSessionAsync();

        await session.SendAndWaitAsync(new MessageOptions
        {
            Prompt = "List the attached directory.",
            Attachments =
            [
                new AttachmentDirectory
                {
                    DisplayName = "attached-directory",
                    Path = directoryPath,
                },
            ],
        }, timeout: Timeout.InfiniteTimeSpan);

        var userMessage = (await session.GetEventsAsync()).OfType<UserMessageEvent>().Last();
        var attachment = Assert.IsType<AttachmentDirectory>(Assert.Single(userMessage.Data.Attachments!));
        Assert.Equal("attached-directory", attachment.DisplayName);
        Assert.Equal(directoryPath, attachment.Path);
    }

    [Fact]
    public async Task Should_Send_With_Selection_Attachment()
    {
        var filePath = Path.Join(Ctx.WorkDir, "selected-file.cs");
        await File.WriteAllTextAsync(filePath, "class C { string Value = \"SELECTION_SENTINEL\"; }");

        var session = await CreateSessionAsync();

        await session.SendAndWaitAsync(new MessageOptions
        {
            Prompt = "Summarize the selected code.",
            Attachments =
            [
                new AttachmentSelection
                {
                    DisplayName = "selected-file.cs",
                    FilePath = filePath,
                    Text = "string Value = \"SELECTION_SENTINEL\";",
                    Selection = new AttachmentSelectionDetails
                    {
                        Start = new AttachmentSelectionDetailsStart { Line = 1, Character = 10 },
                        End = new AttachmentSelectionDetailsEnd { Line = 1, Character = 45 },
                    },
                },
            ],
        }, timeout: Timeout.InfiniteTimeSpan);

        var userMessage = (await session.GetEventsAsync()).OfType<UserMessageEvent>().Last();
        var attachment = Assert.IsType<AttachmentSelection>(Assert.Single(userMessage.Data.Attachments!));
        Assert.Equal("selected-file.cs", attachment.DisplayName);
        Assert.Equal(filePath, attachment.FilePath);
        Assert.Equal("string Value = \"SELECTION_SENTINEL\";", attachment.Text);
        Assert.Equal(1, attachment.Selection.Start.Line);
        Assert.Equal(10, attachment.Selection.Start.Character);
        Assert.Equal(1, attachment.Selection.End.Line);
        Assert.Equal(45, attachment.Selection.End.Character);
    }

    [Fact]
    public async Task Should_Send_With_GitHub_Reference_Attachment()
    {
        var session = await CreateSessionAsync();

        await session.SendAndWaitAsync(new MessageOptions
        {
            Prompt = "Using only the GitHub reference metadata in this message, summarize the reference. Do not call any tools.",
            Attachments =
            [
                new AttachmentGitHubReference
                {
                    Number = 1234,
                    ReferenceType = AttachmentGitHubReferenceType.Issue,
                    State = "open",
                    Title = "Add E2E attachment coverage",
                    Url = "https://github.com/github/copilot-sdk/issues/1234",
                },
            ],
        }, timeout: Timeout.InfiniteTimeSpan);

        var userMessage = (await session.GetEventsAsync()).OfType<UserMessageEvent>().Last();
        var attachment = Assert.IsType<AttachmentGitHubReference>(Assert.Single(userMessage.Data.Attachments!));
        Assert.Equal(1234, attachment.Number);
        Assert.Equal(AttachmentGitHubReferenceType.Issue, attachment.ReferenceType);
        Assert.Equal("open", attachment.State);
        Assert.Equal("Add E2E attachment coverage", attachment.Title);
        Assert.Equal("https://github.com/github/copilot-sdk/issues/1234", attachment.Url);
    }

    [Fact]
    public async Task Should_Send_With_Mode_Property()
    {
        var session = await CreateSessionAsync();

        await session.SendAndWaitAsync(new MessageOptions
        {
            Prompt = "Say mode ok.",
            AgentMode = AgentMode.Plan,
        }, timeout: Timeout.InfiniteTimeSpan);

        var userMessage = (await session.GetEventsAsync()).OfType<UserMessageEvent>().Last();
        Assert.Equal("Say mode ok.", userMessage.Data.Content);
        Assert.Equal(UserMessageAgentMode.Plan, userMessage.Data.AgentMode);
    }
}
