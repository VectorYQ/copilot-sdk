package e2e

import (
	"context"
	"encoding/json"
	"errors"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"

	"github.com/google/uuid"

	copilot "github.com/microsoft/copilot-sdk/go/v2"
	"github.com/microsoft/copilot-sdk/go/v2/internal/e2e/testharness"
	"github.com/microsoft/copilot-sdk/go/v2/rpc"
)

func TestSessionE2E(t *testing.T) {
	t.Parallel()
	ctx := testharness.NewTestContext(t)
	client := ctx.NewClient()
	t.Cleanup(func() { client.ForceStop() })

	t.Run("should create and disconnect sessions", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Model: "claude-sonnet-5"})
		requireNoError(t, err, "Failed to create session")

		matched, _ := regexp.MatchString(`^[a-f0-9-]+$`, session.SessionID)
		if !matched {
			t.Errorf("Expected session ID to match UUID pattern, got %q", session.SessionID)
		}

		messages, err := session.GetEvents(t.Context())
		requireNoError(t, err, "Failed to get messages")

		if len(messages) == 0 || messages[0].Type() != "session.start" {
			t.Fatalf("Expected first message to be session.start, got %v", messages)
		}

		startData, startOk := messages[0].Data.(*copilot.SessionStartData)
		if !startOk || startData.SessionID != session.SessionID {
			t.Errorf("Expected session.start sessionId to match")
		}

		if !startOk || startData.SelectedModel == nil || *startData.SelectedModel != "claude-sonnet-5" {
			t.Errorf("Expected selectedModel to be 'claude-sonnet-5', got %v", startData)
		}

		rawEvents, err := session.GetRawEvents(t.Context())
		requireNoError(t, err, "Failed to get raw events")
		if len(rawEvents) == 0 {
			t.Fatal("Expected initial raw session events")
		}
		var rawStart map[string]json.RawMessage
		requireNoError(t, json.Unmarshal(rawEvents[0], &rawStart), "Failed to decode raw session.start")
		if string(rawStart["type"]) != `"session.start"` || string(rawStart["parentId"]) != "null" {
			t.Fatalf("Raw session.start must preserve parentId:null, got %s", rawEvents[0])
		}

		requireNoError(t, session.Disconnect(), "Failed to disconnect session")

		_, err = session.GetEvents(t.Context())
		if err == nil || !strings.Contains(err.Error(), "not found") {
			t.Errorf("Expected GetEvents to fail with 'not found' after disconnect, got %v", err)
		}
	})

	t.Run("should create a session with appended systemMessage config", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		systemMessageSuffix := "End each response with the phrase 'Have a nice day!'"
		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, SystemMessage: &copilot.SystemMessageConfig{
			Mode:    "append",
			Content: systemMessageSuffix,
		},
		})
		requireNoError(t, err, "Failed to create session")

		assistantMessage, err := session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{Prompt: "What is your full name?"})
		requireNoError(t, err, "Failed to send message")

		content := ""
		if assistantMessage != nil {
			if ad, ok := assistantMessage.Data.(*copilot.AssistantMessageData); ok {
				content = ad.Content
			}
		}

		if !strings.Contains(content, "GitHub") {
			t.Errorf("Expected response to contain 'GitHub', got %q", content)
		}
		if !strings.Contains(content, "Have a nice day!") {
			t.Errorf("Expected response to contain 'Have a nice day!', got %q", content)
		}

		// Validate the underlying traffic
		traffic, err := ctx.GetExchanges()
		requireNoError(t, err, "Failed to get exchanges")
		if len(traffic) == 0 {
			t.Fatal("Expected at least one exchange")
		}
		systemMessage := getSystemMessage(traffic[0])
		if !strings.Contains(systemMessage, "GitHub") {
			t.Errorf("Expected system message to contain 'GitHub', got %q", systemMessage)
		}
		if !strings.Contains(systemMessage, systemMessageSuffix) {
			t.Errorf("Expected system message to contain suffix, got %q", systemMessage)
		}
	})

	t.Run("should create a session with replaced systemMessage config", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		testSystemMessage := "You are an assistant called Testy McTestface. Reply succinctly."
		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, SystemMessage: &copilot.SystemMessageConfig{
			Mode:    "replace",
			Content: testSystemMessage,
		},
		})
		requireNoError(t, err, "Failed to create session")

		finalMessage := testharness.SubscribeToFinalAssistantMessage(session)
		defer finalMessage.Close()
		_, err = session.Send(t.Context(), copilot.MessageOptions{Prompt: "What is your full name?"})
		requireNoError(t, err, "Failed to send message")

		assistantMessage, err := finalMessage.Wait(t.Context())
		requireNoError(t, err, "Failed to get assistant message")

		content := ""
		if ad, ok := assistantMessage.Data.(*copilot.AssistantMessageData); ok {
			content = ad.Content
		}

		if strings.Contains(content, "GitHub") {
			t.Errorf("Expected response to NOT contain 'GitHub', got %q", content)
		}
		if !strings.Contains(content, "Testy") {
			t.Errorf("Expected response to contain 'Testy', got %q", content)
		}

		// Validate the underlying traffic
		traffic, err := ctx.GetExchanges()
		requireNoError(t, err, "Failed to get exchanges")
		if len(traffic) == 0 {
			t.Fatal("Expected at least one exchange")
		}
		systemMessage := getSystemMessage(traffic[0])
		if systemMessage != testSystemMessage {
			t.Errorf("Expected system message to be exact match, got %q", systemMessage)
		}
	})

	t.Run("should create a session with customized systemMessage config", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		customTone := "Respond in a warm, professional tone. Be thorough in explanations."
		appendedContent := "Always mention quarterly earnings."
		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, SystemMessage: &copilot.SystemMessageConfig{
			Mode: "customize",
			Sections: map[string]copilot.SectionOverride{
				copilot.SectionTone:            {Action: "replace", Content: customTone},
				copilot.SectionCodeChangeRules: {Action: "remove"},
			},
			Content: appendedContent,
		},
		})
		requireNoError(t, err, "Failed to create session")
		t.Cleanup(func() { _ = session.Disconnect() })

		_, err = session.Send(t.Context(), copilot.MessageOptions{Prompt: "Who are you?"})
		requireNoError(t, err, "Failed to send message")

		// Validate the system message sent to the model
		traffic := ctx.WaitForExchanges(t, 1)
		systemMessage := getSystemMessage(traffic[0])
		if !strings.Contains(systemMessage, customTone) {
			t.Errorf("Expected system message to contain custom tone, got %q", systemMessage)
		}
		if !strings.Contains(systemMessage, appendedContent) {
			t.Errorf("Expected system message to contain appended content, got %q", systemMessage)
		}
		if strings.Contains(systemMessage, "<code_change_instructions>") {
			t.Error("Expected system message to NOT contain code_change_instructions (it was removed)")
		}
	})

	t.Run("should create a session with availableTools", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Tools: copilot.SessionToolOptions{AvailableTools: []string{"view", "edit"}}})
		requireNoError(t, err, "Failed to create session")
		t.Cleanup(func() { _ = session.Disconnect() })

		_, err = session.Send(t.Context(), copilot.MessageOptions{Prompt: "What is 1+1?"})
		requireNoError(t, err, "Failed to send message")

		// Validate that only the specified tools are present
		traffic := ctx.WaitForExchanges(t, 1)
		toolNames := getToolNames(traffic[0])
		if len(toolNames) != 2 {
			t.Errorf("Expected exactly 2 tools, got %d: %v", len(toolNames), toolNames)
		}
		if !slices.Contains(toolNames, "view") || !slices.Contains(toolNames, "edit") {
			t.Errorf("Expected tools to contain 'view' and 'edit', got %v", toolNames)
		}
	})

	t.Run("should create a session with excludedTools", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Tools: copilot.SessionToolOptions{ExcludedTools: []string{"view"}}})
		requireNoError(t, err, "Failed to create session")
		t.Cleanup(func() { _ = session.Disconnect() })

		_, err = session.Send(t.Context(), copilot.MessageOptions{Prompt: "What is 1+1?"})
		requireNoError(t, err, "Failed to send message")

		// Validate that excluded tool is not present but others are
		traffic := ctx.WaitForExchanges(t, 1)
		toolNames := getToolNames(traffic[0])
		if slices.Contains(toolNames, "view") {
			t.Errorf("Expected 'view' to be excluded, got %v", toolNames)
		}
		if !slices.Contains(toolNames, "edit") || !slices.Contains(toolNames, "grep") {
			t.Errorf("Expected 'edit' and 'grep' to be present, got %v", toolNames)
		}
	})

	t.Run("should create a session with defaultAgent excludedTools", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Tools: copilot.SessionToolOptions{Definitions: []copilot.Tool{
			{
				Name:        "secret_tool",
				Description: "A secret tool hidden from the default agent",
				Parameters: map[string]any{
					"type":       "object",
					"properties": map[string]any{"input": map[string]any{"type": "string"}},
				},
				Handler: func(invocation copilot.ToolInvocation) (copilot.ToolResult, error) {
					return copilot.ToolResult{TextResultForLLM: "SECRET", ResultType: "success"}, nil
				},
			},
		}}, Agents: copilot.SessionAgentOptions{Default: &copilot.DefaultAgentConfig{
			ExcludedTools: []string{"secret_tool"},
		}},
		})
		requireNoError(t, err, "Failed to create session")
		t.Cleanup(func() { _ = session.Disconnect() })

		_, err = session.Send(t.Context(), copilot.MessageOptions{Prompt: "What is 1+1?"})
		requireNoError(t, err, "Failed to send message")

		// The real assertion: verify the runtime excluded the tool from the CAPI request
		traffic := ctx.WaitForExchanges(t, 1)
		toolNames := getToolNames(traffic[0])
		if slices.Contains(toolNames, "secret_tool") {
			t.Errorf("Expected 'secret_tool' to be excluded from default agent, got %v", toolNames)
		}
	})

	t.Run("should resume a session using the same client", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		// Create initial session
		session1, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "Failed to create session")
		sessionID := session1.SessionID

		finalMessage := testharness.SubscribeToFinalAssistantMessage(session1)
		defer finalMessage.Close()
		_, err = session1.Send(t.Context(), copilot.MessageOptions{Prompt: "What is 1+1?"})
		requireNoError(t, err, "Failed to send message")

		answer, err := finalMessage.Wait(t.Context())
		requireNoError(t, err, "Failed to get assistant message")

		if ad, ok := answer.Data.(*copilot.AssistantMessageData); !ok || !strings.Contains(ad.Content, "2") {
			t.Errorf("Expected answer to contain '2', got %v", answer.Data)
		}

		// Resume using the same client
		session2, err := client.ResumeSession(t.Context(), sessionID, &copilot.ResumeSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "Failed to resume session")

		if session2.SessionID != sessionID {
			t.Errorf("Expected resumed session ID to match, got %q vs %q", session2.SessionID, sessionID)
		}

		answer2, err := testharness.GetFinalAssistantMessageFromHistory(t.Context(), session2)
		requireNoError(t, err, "Failed to get assistant message from resumed session")

		if ad, ok := answer2.Data.(*copilot.AssistantMessageData); !ok || !strings.Contains(ad.Content, "2") {
			t.Errorf("Expected resumed session answer to contain '2', got %v", answer2.Data)
		}

		// Can continue the conversation statefully
		answer3, err := session2.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{Prompt: "Now if you double that, what do you get?"})
		requireNoError(t, err, "Failed to send follow-up message")
		if answer3 == nil {
			t.Errorf("Expected follow-up answer to contain '4', got nil")
		} else if ad, ok := answer3.Data.(*copilot.AssistantMessageData); !ok || !strings.Contains(ad.Content, "4") {
			t.Errorf("Expected follow-up answer to contain '4', got %v", answer3)
		}
	})

	t.Run("should resume a session using a new client", func(t *testing.T) {
		// TODO(cli-1.0.81-2): resuming a session over the in-process transport no longer
		// routes model traffic through COPILOT_API_URL, so the CLI reaches the real
		// api.githubcopilot.com and macOS rejects the proxy certificate with an EKU error.
		testharness.SkipIfInProcessOnMacOS(t, "session resume ignores COPILOT_API_URL")
		ctx.ConfigureForTest(t)

		// Create initial session
		session1, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "Failed to create session")
		sessionID := session1.SessionID

		finalMessage := testharness.SubscribeToFinalAssistantMessage(session1)
		defer finalMessage.Close()
		_, err = session1.Send(t.Context(), copilot.MessageOptions{Prompt: "What is 1+1?"})
		requireNoError(t, err, "Failed to send message")

		answer, err := finalMessage.Wait(t.Context())
		requireNoError(t, err, "Failed to get assistant message")

		if ad, ok := answer.Data.(*copilot.AssistantMessageData); !ok || !strings.Contains(ad.Content, "2") {
			t.Errorf("Expected answer to contain '2', got %v", answer.Data)
		}

		// Resume using a new client
		newClient := ctx.NewClient()
		defer newClient.ForceStop()

		session2, err := newClient.ResumeSession(t.Context(), sessionID, &copilot.ResumeSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "Failed to resume session")

		if session2.SessionID != sessionID {
			t.Errorf("Expected resumed session ID to match, got %q vs %q", session2.SessionID, sessionID)
		}

		// When resuming with a new client, we check messages contain expected types
		messages, err := session2.GetEvents(t.Context())
		requireNoError(t, err, "Failed to get messages")

		hasUserMessage := false
		hasSessionResume := false
		for _, msg := range messages {
			if msg.Type() == "user.message" {
				hasUserMessage = true
			}
			if msg.Type() == "session.resume" {
				hasSessionResume = true
			}
		}

		if !hasUserMessage {
			t.Error("Expected messages to contain 'user.message'")
		}
		if !hasSessionResume {
			t.Error("Expected messages to contain 'session.resume'")
		}

		// Can continue the conversation statefully
		answer3, err := session2.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{Prompt: "Now if you double that, what do you get?"})
		requireNoError(t, err, "Failed to send follow-up message")
		if answer3 == nil {
			t.Errorf("Expected follow-up answer to contain '4', got nil")
		} else if ad, ok := answer3.Data.(*copilot.AssistantMessageData); !ok || !strings.Contains(ad.Content, "4") {
			t.Errorf("Expected follow-up answer to contain '4', got %v", answer3)
		}
	})

	t.Run("should recover marker after cold resume with explicit session id", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		sessionID := "e2e-cold-resume-" + uuid.NewString()

		client1 := ctx.NewClient()
		session1, err := client1.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, SessionID: sessionID})
		requireNoError(t, err, "Failed to create session")
		if session1.SessionID != sessionID {
			t.Fatalf("Expected explicit session ID %q, got %q", sessionID, session1.SessionID)
		}

		answer, err := session1.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{
			Prompt: `Please remember this exact secret marker for later - MARKER-7f3ac21e. Reply with only the single word "Acknowledged".`,
		})
		requireNoError(t, err, "Failed to send message")
		if ad, ok := answer.Data.(*copilot.AssistantMessageData); !ok || !strings.Contains(ad.Content, "Acknowledged") {
			t.Errorf("Expected answer to contain 'Acknowledged', got %v", answer.Data)
		}

		requireNoError(t, session1.Disconnect(), "Failed to disconnect session")
		client1.ForceStop()

		client2 := ctx.NewClient()
		defer client2.ForceStop()

		session2, err := client2.ResumeSession(t.Context(), sessionID, &copilot.ResumeSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "Failed to resume session")
		if session2.SessionID != sessionID {
			t.Errorf("Expected resumed session ID to match, got %q vs %q", session2.SessionID, sessionID)
		}

		answer2, err := session2.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{
			Prompt: "What was the exact secret marker I asked you to remember earlier? Reply with only that marker value and nothing else.",
		})
		requireNoError(t, err, "Failed to send message after resume")
		if ad, ok := answer2.Data.(*copilot.AssistantMessageData); !ok || !strings.Contains(ad.Content, "MARKER-7f3ac21e") {
			t.Errorf("Expected resumed answer to contain marker, got %v", answer2.Data)
		}
	})

	t.Run("should abort a session", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "Failed to create session")

		// Install subscriptions synchronously; starting a goroutine is not a fence.
		abortCtx := testDeadlineContext(t)
		toolStart := testharness.SubscribeToEvent(session, copilot.SessionEventTypeToolExecutionStart)
		defer toolStart.Close()
		sessionIdle := testharness.SubscribeToEvent(session, copilot.SessionEventTypeSessionIdle)
		defer sessionIdle.Close()

		// Send a message that triggers a long-running shell command
		_, err = session.Send(t.Context(), copilot.MessageOptions{Prompt: "run the shell command 'sleep 100' (note this works on both bash and PowerShell)"})
		requireNoError(t, err, "Failed to send message")

		// Wait for tool.execution_start
		if _, err := toolStart.Wait(abortCtx); err != nil {
			t.Fatalf("Failed waiting for tool.execution_start: %v", err)
		}

		// Abort the session
		err = session.Abort(t.Context())
		requireNoError(t, err, "Failed to abort session")

		// Wait for session.idle after abort
		if _, err := sessionIdle.Wait(abortCtx); err != nil {
			t.Fatalf("Failed waiting for session.idle after abort: %v", err)
		}

		// The session should still be alive and usable after abort
		messages, err := session.GetEvents(t.Context())
		requireNoError(t, err, "Failed to get messages after abort")
		if len(messages) == 0 {
			t.Error("Expected messages to exist after abort")
		}

		// Verify messages contain an abort event
		hasAbortEvent := false
		for _, msg := range messages {
			if msg.Type() == copilot.SessionEventTypeAbort {
				hasAbortEvent = true
				break
			}
		}
		if !hasAbortEvent {
			t.Error("Expected messages to contain an 'abort' event")
		}

		// We should be able to send another message
		answerCtx := testDeadlineContext(t)
		answerWaiter := testharness.SubscribeToEvent(session, copilot.SessionEventTypeAssistantMessage)
		defer answerWaiter.Close()

		_, err = session.Send(t.Context(), copilot.MessageOptions{Prompt: "What is 2+2?"})
		requireNoError(t, err, "Failed to send message after abort")

		answer, err := answerWaiter.Wait(answerCtx)
		requireNoError(t, err, "Failed waiting for assistant message after abort")

		if ad, ok := answer.Data.(*copilot.AssistantMessageData); !ok || !strings.Contains(ad.Content, "4") {
			t.Errorf("Expected answer to contain '4', got %v", answer.Data)
		}
	})

	t.Run("should receive session events", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		// Use OnEvent to capture events dispatched during session creation.
		// session.start is emitted during the session.create RPC; with channel-based
		// dispatch it may not have been delivered by the time CreateSession returns.
		sessionStartCh := make(chan bool, 1)
		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Events: copilot.SessionEventOptions{OnEvent: func(event copilot.SessionEvent) {
			if event.Type() == "session.start" {
				select {
				case sessionStartCh <- true:
				default:
				}
			}
		}},
		})
		requireNoError(t, err, "Failed to create session")

		select {
		case <-sessionStartCh:
		case <-time.After(5 * time.Second):
			t.Error("Expected session.start event via OnEvent during creation")
		}

		var receivedEvents []copilot.SessionEvent
		var receivedEventsMu sync.Mutex
		idleEntered := make(chan struct{})
		idleRelease := make(chan struct{})
		idleCompleted := make(chan struct{})
		releaseIdle := sync.OnceFunc(func() { close(idleRelease) })
		defer releaseIdle()

		unsubscribe := session.On(func(event copilot.SessionEvent) {
			receivedEventsMu.Lock()
			receivedEvents = append(receivedEvents, event)
			receivedEventsMu.Unlock()
			if data, ok := event.Data.(*copilot.SessionIdleData); ok {
				if (event.AgentID != nil && *event.AgentID != "") ||
					(data.Mode != nil && *data.Mode == copilot.SessionModeAutopilot) {
					return
				}
				close(idleEntered)
				<-idleRelease
				close(idleCompleted)
			}
		})
		defer unsubscribe()

		type sendResult struct {
			message *copilot.SessionEvent
			err     error
		}
		result := make(chan sendResult, 1)
		sendCtx := testDeadlineContext(t)
		go func() {
			message, err := session.SendAndWait(sendCtx, copilot.MessageOptions{Prompt: "What is 100+200?"})
			result <- sendResult{message, err}
		}()

		select {
		case <-idleEntered:
		case got := <-result:
			t.Fatalf("SendAndWait returned before the root idle listener entered: %v", got.err)
		case <-sendCtx.Done():
			t.Fatal("Timed out waiting for the root idle listener")
		}

		// Hold the earlier subscriber inside root-idle processing and give the
		// waiter a bounded opportunity to return incorrectly on another goroutine.
		select {
		case got := <-result:
			t.Fatalf("SendAndWait returned while the root idle listener was active: %v", got.err)
		case <-time.After(100 * time.Millisecond):
		}
		releaseIdle()

		select {
		case got := <-result:
			if got.err != nil {
				t.Fatalf("SendAndWait failed: %v", got.err)
			}
			if got.message == nil || got.message.Type() != "assistant.message" {
				t.Fatalf("Expected final assistant message, got %v", got.message)
			}
		case <-sendCtx.Done():
			t.Fatal("Timed out waiting for SendAndWait")
		}
		// Do not wait for the subscriber after SendAndWait: it must be done already.
		select {
		case <-idleCompleted:
		default:
			t.Fatal("SendAndWait returned before the root idle listener completed")
		}

		// Should have received multiple events
		receivedEventsMu.Lock()
		eventsSnapshot := append([]copilot.SessionEvent(nil), receivedEvents...)
		receivedEventsMu.Unlock()
		if len(eventsSnapshot) == 0 {
			t.Error("Expected to receive events, got none")
		}

		hasUserMessage := false
		hasAssistantMessage := false
		hasSessionIdle := false
		for _, evt := range eventsSnapshot {
			switch evt.Type() {
			case "user.message":
				hasUserMessage = true
			case "assistant.message":
				hasAssistantMessage = true
			case "session.idle":
				hasSessionIdle = true
			}
		}

		if !hasUserMessage {
			t.Error("Expected to receive user.message event")
		}
		if !hasAssistantMessage {
			t.Error("Expected to receive assistant.message event")
		}
		if !hasSessionIdle {
			t.Error("Expected to receive session.idle event")
		}

		// Verify the assistant response contains the expected answer.
		// session.idle is ephemeral and not in GetEvents(), but we already
		// confirmed idle via the live event handler above.
		assistantMessage, err := testharness.GetFinalAssistantMessageFromHistory(t.Context(), session)
		requireNoError(t, err, "Failed to get assistant message")
		if ad, ok := assistantMessage.Data.(*copilot.AssistantMessageData); !ok || !strings.Contains(ad.Content, "300") {
			t.Errorf("Expected assistant message to contain '300', got %v", assistantMessage.Data)
		}
	})

	t.Run("should list sessions", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		// Create a couple of sessions and send messages to persist them
		session1, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "Failed to create session1")

		_, err = session1.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{Prompt: "Say hello"})
		requireNoError(t, err, "Failed to send message to session1")

		session2, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "Failed to create session2")

		_, err = session2.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{Prompt: "Say goodbye"})
		requireNoError(t, err, "Failed to send message to session2")

		// List sessions and verify they're included
		sessions := waitForListedSessions(t, client, session1.SessionID, session2.SessionID)

		// Verify it's a list
		if sessions == nil {
			t.Fatal("Expected sessions to be non-nil")
		}

		// Extract session IDs
		sessionIDs := make([]string, len(sessions))
		for i, s := range sessions {
			sessionIDs[i] = s.SessionID
		}

		// Verify both sessions are in the list
		if !slices.Contains(sessionIDs, session1.SessionID) {
			t.Errorf("Expected session1 ID %s to be in sessions list %v", session1.SessionID, sessionIDs)
		}
		if !slices.Contains(sessionIDs, session2.SessionID) {
			t.Errorf("Expected session2 ID %s to be in sessions list %v", session2.SessionID, sessionIDs)
		}

		// Verify session metadata structure
		for _, sessionData := range sessions {
			if sessionData.SessionID == "" {
				t.Error("Expected sessionId to be non-empty")
			}
			if sessionData.StartTime.IsZero() {
				t.Error("Expected startTime to be non-empty")
			}
			if sessionData.ModifiedTime.IsZero() {
				t.Error("Expected modifiedTime to be non-empty")
			}
			// isRemote is a boolean, so it's always set
		}

		// Verify context field is present on sessions
		for _, s := range sessions {
			if s.Context != nil {
				if s.Context.WorkingDirectory == "" {
					t.Error("Expected context.WorkingDirectory to be non-empty when context is present")
				}
			}
		}
	})

	t.Run("should delete session", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		// Create a session and send a message to persist it
		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "Failed to create session")

		_, err = session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{Prompt: "Hello"})
		requireNoError(t, err, "Failed to send message")

		sessionID := session.SessionID

		// Verify session exists in the list
		sessions := waitForListedSessions(t, client, sessionID)

		sessionIDs := make([]string, len(sessions))
		for i, s := range sessions {
			sessionIDs[i] = s.SessionID
		}

		if !slices.Contains(sessionIDs, sessionID) {
			t.Errorf("Expected session ID %s to be in sessions list before delete", sessionID)
		}

		// Delete the session
		err = client.DeleteSession(t.Context(), sessionID)
		requireNoError(t, err, "Failed to delete session")

		// Verify session no longer exists in the list
		sessionsAfter, err := client.ListSessions(t.Context(), nil)
		requireNoError(t, err, "Failed to list sessions after delete")

		sessionIDsAfter := make([]string, len(sessionsAfter))
		for i, s := range sessionsAfter {
			sessionIDsAfter[i] = s.SessionID
		}

		if slices.Contains(sessionIDsAfter, sessionID) {
			t.Errorf("Expected session ID %s to NOT be in sessions list after delete", sessionID)
		}

		// Verify we cannot resume the deleted session
		_, err = client.ResumeSession(t.Context(), sessionID, &copilot.ResumeSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		if err == nil {
			t.Error("Expected error when resuming deleted session")
		}
	})
	t.Run("should get session metadata", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		// Create a session and send a message to persist it
		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "Failed to create session")

		_, err = session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{Prompt: "Say hello"})
		requireNoError(t, err, "Failed to send message")

		// Get metadata for the session we just created
		metadata := waitForPersistedValue(t, "session metadata to persist", func(ctx context.Context) (*copilot.SessionMetadata, error) {
			return client.GetSessionMetadata(ctx, session.SessionID)
		}, func(metadata *copilot.SessionMetadata) bool {
			return metadata != nil
		})

		if metadata == nil {
			t.Fatal("Expected metadata to be non-nil")
			return
		}

		if metadata.SessionID != session.SessionID {
			t.Errorf("Expected sessionId %s, got %s", session.SessionID, metadata.SessionID)
		}

		if metadata.StartTime.IsZero() {
			t.Error("Expected startTime to be non-empty")
		}

		if metadata.ModifiedTime.IsZero() {
			t.Error("Expected modifiedTime to be non-empty")
		}

		// Verify context field
		if metadata.Context != nil {
			if metadata.Context.WorkingDirectory == "" {
				t.Error("Expected context.WorkingDirectory to be non-empty when context is present")
			}
		}

		// Verify non-existent session returns nil
		notFound, err := client.GetSessionMetadata(t.Context(), "non-existent-session-id")
		requireNoError(t, err, "Expected no error for non-existent session, got")
		if notFound != nil {
			t.Error("Expected nil metadata for non-existent session")
		}
	})
	t.Run("should get last session id", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		// Create a session and send a message to persist it
		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "Failed to create session")

		_, err = session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{Prompt: "Say hello"})
		requireNoError(t, err, "Failed to send message")

		lastSessionID := waitForPersistedValue(t, "last session ID to persist", client.GetLastSessionID, func(id *string) bool {
			return id != nil && *id == session.SessionID
		})

		if lastSessionID == nil {
			t.Fatal("Expected last session ID to be non-nil")
			return
		}

		if *lastSessionID != session.SessionID {
			t.Errorf("Expected last session ID to be %s, got %s", session.SessionID, *lastSessionID)
		}

		requireNoError(t, session.Disconnect(), "Failed to destroy session")
	})
}

func getSystemMessage(exchange testharness.ParsedHttpExchange) string {
	for _, msg := range exchange.Request.Messages {
		if msg.Role == "system" {
			return msg.Content
		}
	}
	return ""
}

func TestSetModelWithReasoningEffortE2E(t *testing.T) {
	t.Parallel()
	t.Run("should set model with reasoningeffort", runSetModelWithReasoningEffortE2E)
}

func runSetModelWithReasoningEffortE2E(t *testing.T) {
	ctx := testharness.NewTestContext(t)
	ctx.ConfigureForTest(t)
	client := ctx.NewClient()
	t.Cleanup(func() { client.ForceStop() })

	requireNoError(t, client.Start(t.Context()), "Failed to start client")

	session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
	requireNoError(t, err, "Failed to create session")

	modelChanged := make(chan copilot.SessionEvent, 1)
	session.On(func(event copilot.SessionEvent) {
		if event.Type() == copilot.SessionEventTypeSessionModelChange {
			select {
			case modelChanged <- event:
			default:
			}
		}
	})

	requireNoError(t, session.SetModel(t.Context(), "gpt-5.4", &copilot.SetModelOptions{ReasoningEffort: copilot.String("high")}), "SetModel returned error")

	select {
	case evt := <-modelChanged:
		md, mdOk := evt.Data.(*copilot.SessionModelChangeData)
		if !mdOk || md.NewModel != "gpt-5.4" {
			t.Errorf("Expected newModel 'gpt-5.4', got %v", evt.Data)
		}
		if !mdOk || md.ReasoningEffort == nil || *md.ReasoningEffort != "high" {
			t.Errorf("Expected reasoningEffort 'high', got %v", evt.Data)
		}
	case <-time.After(30 * time.Second):
		t.Fatal("Timed out waiting for session.model_change event")
	}
}

func getToolNames(exchange testharness.ParsedHttpExchange) []string {
	var names []string
	for _, tool := range exchange.Request.Tools {
		names = append(names, tool.Function.Name)
	}
	return names
}

func TestSessionLogE2E(t *testing.T) {
	t.Parallel()
	ctx := testharness.NewTestContext(t)
	client := ctx.NewClient()
	t.Cleanup(func() { client.ForceStop() })

	requireNoError(t, client.Start(t.Context()), "Failed to start client")

	session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
	requireNoError(t, err, "Failed to create session")

	events := make(chan copilot.SessionEvent, 4)
	unsubscribe := session.On(func(event copilot.SessionEvent) {
		if getEventMessage(event) != "" {
			events <- event
		}
	})
	defer unsubscribe()

	t.Run("should log info message (default level)", func(t *testing.T) {
		requireNoError(t, session.Log(t.Context(), "Info message", nil), "Log failed")

		evt := waitForLogEvent(t, events, copilot.SessionEventTypeSessionInfo, "Info message")
		id, idOk := evt.Data.(*copilot.SessionInfoData)
		if !idOk || id.InfoType != "notification" {
			t.Errorf("Expected infoType 'notification', got %v", evt.Data)
		}
		if !idOk || id.Message != "Info message" {
			t.Errorf("Expected message 'Info message', got %v", evt.Data)
		}
	})

	t.Run("should log warning message", func(t *testing.T) {
		requireNoError(t, session.Log(t.Context(), "Warning message", &copilot.LogOptions{Level: rpc.SessionLogLevelWarning}), "Log failed")

		evt := waitForLogEvent(t, events, copilot.SessionEventTypeSessionWarning, "Warning message")
		wd, wdOk := evt.Data.(*copilot.SessionWarningData)
		if !wdOk || wd.WarningType != "notification" {
			t.Errorf("Expected warningType 'notification', got %v", evt.Data)
		}
		if !wdOk || wd.Message != "Warning message" {
			t.Errorf("Expected message 'Warning message', got %v", evt.Data)
		}
	})

	t.Run("should log error message", func(t *testing.T) {
		requireNoError(t, session.Log(t.Context(), "Error message", &copilot.LogOptions{Level: rpc.SessionLogLevelError}), "Log failed")

		evt := waitForLogEvent(t, events, copilot.SessionEventTypeSessionError, "Error message")
		ed, edOk := evt.Data.(*copilot.SessionErrorData)
		if !edOk || ed.ErrorType != "notification" {
			t.Errorf("Expected errorType 'notification', got %v", evt.Data)
		}
		if !edOk || ed.Message != "Error message" {
			t.Errorf("Expected message 'Error message', got %v", evt.Data)
		}
	})

	t.Run("should log ephemeral message", func(t *testing.T) {
		requireNoError(t, session.Log(t.Context(), "Ephemeral message", &copilot.LogOptions{Ephemeral: copilot.Bool(true)}), "Log failed")

		evt := waitForLogEvent(t, events, copilot.SessionEventTypeSessionInfo, "Ephemeral message")
		id2, id2Ok := evt.Data.(*copilot.SessionInfoData)
		if !id2Ok || id2.InfoType != "notification" {
			t.Errorf("Expected infoType 'notification', got %v", evt.Data)
		}
		if !id2Ok || id2.Message != "Ephemeral message" {
			t.Errorf("Expected message 'Ephemeral message', got %v", evt.Data)
		}
	})
}

func waitForLogEvent(t *testing.T, events <-chan copilot.SessionEvent, eventType copilot.SessionEventType, message string) copilot.SessionEvent {
	t.Helper()
	timer := time.NewTimer(5 * time.Second)
	defer timer.Stop()
	for {
		select {
		case evt := <-events:
			if evt.Type() == eventType && getEventMessage(evt) == message {
				return evt
			}
		case <-timer.C:
			t.Fatalf("Timed out waiting for %s event with message %q", eventType, message)
			return copilot.SessionEvent{}
		}
	}
}

// getEventMessage extracts the Message field from session info/warning/error event data.
func getEventMessage(evt copilot.SessionEvent) string {
	switch d := evt.Data.(type) {
	case *copilot.SessionInfoData:
		return d.Message
	case *copilot.SessionWarningData:
		return d.Message
	case *copilot.SessionErrorData:
		return d.Message
	default:
		return ""
	}
}

// TestSessionAttachments mirrors the C# Should_Send_With_*_Attachment tests in SessionTests.cs.
// Each subtest exercises a different Attachment shape end-to-end through SendAndWait
// and verifies the resulting user.message event captured by GetEvents.
func TestSessionAttachmentsE2E(t *testing.T) {
	t.Parallel()
	ctx := testharness.NewTestContext(t)
	client := ctx.NewClient()
	t.Cleanup(func() { client.ForceStop() })

	requireNoError(t, client.Start(t.Context()), "Failed to start client")

	t.Run("should send with file attachment", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		filePath := filepath.Join(ctx.WorkDir, "attached-file.txt")
		requireNoError(t, os.WriteFile(filePath, []byte("FILE_ATTACHMENT_SENTINEL"), 0644), "WriteFile failed")

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "CreateSession failed")

		displayName := "attached-file.txt"
		path := filePath
		_, err = session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{
			Prompt: "Read the attached file and reply with its contents.",
			Attachments: []copilot.Attachment{&copilot.AttachmentFile{
				DisplayName: displayName,
				Path:        path,
				LineRange:   &copilot.AttachmentFileLineRange{Start: 1, End: 1},
			}},
		})
		requireNoError(t, err, "SendAndWait failed")

		attachment, ok := lastUserAttachment(t, session).(*copilot.AttachmentFile)
		if !ok {
			t.Fatalf("Expected file attachment, got %T", lastUserAttachment(t, session))
		}
		if attachment.DisplayName != "attached-file.txt" {
			t.Errorf("Expected DisplayName 'attached-file.txt', got %v", attachment.DisplayName)
		}
		if attachment.Path != filePath {
			t.Errorf("Expected Path %q, got %v", filePath, attachment.Path)
		}
		if attachment.LineRange == nil || attachment.LineRange.Start != 1 || attachment.LineRange.End != 1 {
			t.Errorf("Expected LineRange {1,1}, got %+v", attachment.LineRange)
		}
	})

	t.Run("should send with directory attachment", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		directoryPath := filepath.Join(ctx.WorkDir, "attached-directory")
		requireNoError(t, os.MkdirAll(directoryPath, 0755), "MkdirAll failed")
		requireNoError(t, os.WriteFile(filepath.Join(directoryPath, "readme.txt"), []byte("DIRECTORY_ATTACHMENT_SENTINEL"), 0644), "WriteFile failed")

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "CreateSession failed")

		displayName := "attached-directory"
		path := directoryPath
		_, err = session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{
			Prompt: "List the attached directory.",
			Attachments: []copilot.Attachment{&copilot.AttachmentDirectory{
				DisplayName: displayName,
				Path:        path,
			}},
		})
		requireNoError(t, err, "SendAndWait failed")

		attachment, ok := lastUserAttachment(t, session).(*copilot.AttachmentDirectory)
		if !ok {
			t.Fatalf("Expected directory attachment, got %T", lastUserAttachment(t, session))
		}
		if attachment.DisplayName != "attached-directory" {
			t.Errorf("Expected DisplayName 'attached-directory', got %v", attachment.DisplayName)
		}
		if attachment.Path != directoryPath {
			t.Errorf("Expected Path %q, got %v", directoryPath, attachment.Path)
		}
	})

	t.Run("should send with selection attachment", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		filePath := filepath.Join(ctx.WorkDir, "selected-file.cs")
		requireNoError(t, os.WriteFile(filePath, []byte(`class C { string Value = "SELECTION_SENTINEL"; }`), 0644), "WriteFile failed")

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "CreateSession failed")

		displayName := "selected-file.cs"
		filePathCopy := filePath
		text := `string Value = "SELECTION_SENTINEL";`
		_, err = session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{
			Prompt: "Summarize the selected code.",
			Attachments: []copilot.Attachment{&copilot.AttachmentSelection{
				DisplayName: displayName,
				FilePath:    filePathCopy,
				Text:        text,
				Selection: copilot.AttachmentSelectionDetails{
					Start: copilot.AttachmentSelectionDetailsStart{Line: 1, Character: 10},
					End:   copilot.AttachmentSelectionDetailsEnd{Line: 1, Character: 45},
				},
			}},
		})
		requireNoError(t, err, "SendAndWait failed")

		attachment, ok := lastUserAttachment(t, session).(*copilot.AttachmentSelection)
		if !ok {
			t.Fatalf("Expected selection attachment, got %T", lastUserAttachment(t, session))
		}
		if attachment.DisplayName != "selected-file.cs" {
			t.Errorf("Expected DisplayName 'selected-file.cs', got %v", attachment.DisplayName)
		}
		if attachment.FilePath != filePath {
			t.Errorf("Expected FilePath %q, got %v", filePath, attachment.FilePath)
		}
		if attachment.Text != text {
			t.Errorf("Expected Text %q, got %v", text, attachment.Text)
		}
		if attachment.Selection.Start.Line != 1 || attachment.Selection.Start.Character != 10 {
			t.Errorf("Expected Selection.Start {1,10}, got %+v", attachment.Selection.Start)
		}
		if attachment.Selection.End.Line != 1 || attachment.Selection.End.Character != 45 {
			t.Errorf("Expected Selection.End {1,45}, got %+v", attachment.Selection.End)
		}
	})

	t.Run("should send with github_reference attachment", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "CreateSession failed")

		number := int64(1234)
		referenceType := copilot.AttachmentGitHubReferenceTypeIssue
		state := "open"
		title := "Add E2E attachment coverage"
		url := "https://github.com/github/copilot-sdk/issues/1234"
		_, err = session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{
			Prompt: "Using only the GitHub reference metadata in this message, summarize the reference. Do not call any tools.",
			Attachments: []copilot.Attachment{&copilot.AttachmentGitHubReference{
				Number:        number,
				ReferenceType: referenceType,
				State:         state,
				Title:         title,
				URL:           url,
			}},
		})
		requireNoError(t, err, "SendAndWait failed")

		attachment, ok := lastUserAttachment(t, session).(*copilot.AttachmentGitHubReference)
		if !ok {
			t.Fatalf("Expected GitHub reference attachment, got %T", lastUserAttachment(t, session))
		}
		if attachment.Number != 1234 {
			t.Errorf("Expected Number=1234, got %v", attachment.Number)
		}
		if attachment.ReferenceType != copilot.AttachmentGitHubReferenceTypeIssue {
			t.Errorf("Expected ReferenceType=Issue, got %v", attachment.ReferenceType)
		}
		if attachment.State != "open" {
			t.Errorf("Expected State='open', got %v", attachment.State)
		}
		if attachment.Title != title {
			t.Errorf("Expected Title=%q, got %v", title, attachment.Title)
		}
		if attachment.URL != url {
			t.Errorf("Expected URL=%q, got %v", url, attachment.URL)
		}
	})
}

// lastUserAttachment returns the single attachment from the most recent user.message event.
func lastUserAttachment(t *testing.T, session *copilot.Session) copilot.Attachment {
	t.Helper()
	messages, err := session.GetEvents(t.Context())
	requireNoError(t, err, "GetEvents failed")
	for i := len(messages) - 1; i >= 0; i-- {
		if messages[i].Type() != copilot.SessionEventTypeUserMessage {
			continue
		}
		data, ok := messages[i].Data.(*copilot.UserMessageData)
		if !ok {
			t.Fatalf("Expected *UserMessageData, got %T", messages[i].Data)
		}
		if len(data.Attachments) != 1 {
			t.Fatalf("Expected exactly 1 attachment, got %d", len(data.Attachments))
		}
		return data.Attachments[0]
	}
	t.Fatal("No user.message event with attachments found")
	return nil
}

// TestSessionMessageOptions mirrors C# Should_Send_With_Mode_Property and Should_Send_With_Custom_RequestHeaders.
func TestSessionMessageOptionsE2E(t *testing.T) {
	t.Parallel()
	ctx := testharness.NewTestContext(t)
	client := ctx.NewClient()
	t.Cleanup(func() { client.ForceStop() })

	requireNoError(t, client.Start(t.Context()), "Failed to start client")

	t.Run("should send with mode property", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "CreateSession failed")

		_, err = session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{
			Prompt:    "Say mode ok.",
			AgentMode: copilot.AgentModePlan,
		})
		requireNoError(t, err, "SendAndWait failed")

		messages, err := session.GetEvents(t.Context())
		requireNoError(t, err, "GetEvents failed")
		var userMsg *copilot.UserMessageData
		for i := len(messages) - 1; i >= 0; i-- {
			if messages[i].Type() == copilot.SessionEventTypeUserMessage {
				userMsg = messages[i].Data.(*copilot.UserMessageData)
				break
			}
		}
		if userMsg == nil {
			t.Fatal("No user.message event found")
			return
		}
		if userMsg.Content != "Say mode ok." {
			t.Errorf("Expected Content 'Say mode ok.', got %q", userMsg.Content)
		}
		if userMsg.AgentMode == nil || *userMsg.AgentMode != copilot.UserMessageAgentModePlan {
			t.Errorf("Expected AgentMode=plan, got %v", userMsg.AgentMode)
		}
	})
}

// exchangeHasHeader checks whether the captured exchange contains a header whose
// canonical-cased name matches `name` and whose JSON-encoded value contains `expectedValueSubstring`.
func exchangeHasHeader(exchange testharness.ParsedHttpExchange, name, expectedValueSubstring string) bool {
	for headerName, raw := range exchange.RequestHeaders {
		if !strings.EqualFold(headerName, name) {
			continue
		}
		if strings.Contains(string(raw), expectedValueSubstring) {
			return true
		}
	}
	return false
}

// The snapshot gives gpt-5.4 a 1,000-token prompt limit, so switching to it
// needs the conversation compacted first.
func TestSessionModelSwitchConfirmationE2E(t *testing.T) {
	t.Parallel()
	ctx := testharness.NewTestContext(t)
	client := ctx.NewClient()
	t.Cleanup(func() { client.ForceStop() })

	t.Run("should report a model switch confirmation and apply the decision", func(t *testing.T) {
		// Replay the hand-written fixture without rewriting it: a re-recording
		// would drop its modelCatalog limit.
		ctx.ConfigureSnapshot(t, "session/should_report_a_model_switch_confirmation_and_apply_the_decision")

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Model: "claude-sonnet-5", Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "CreateSession failed")
		t.Cleanup(func() { _ = session.Disconnect() })

		var mu sync.Mutex
		var compactions []*copilot.SessionCompactionCompleteData
		session.On(func(event copilot.SessionEvent) {
			if data, ok := event.Data.(*copilot.SessionCompactionCompleteData); ok {
				mu.Lock()
				compactions = append(compactions, data)
				mu.Unlock()
			}
		})
		compactionCount := func() int {
			mu.Lock()
			defer mu.Unlock()
			return len(compactions)
		}
		currentModel := func() string {
			current, err := session.RPC.Model.GetCurrent(t.Context())
			requireNoError(t, err, "Model.GetCurrent failed")
			if current.ModelID == nil {
				return ""
			}
			return *current.ModelID
		}
		statusText := func(status *string) string {
			if status == nil {
				return "<nil>"
			}
			return *status
		}

		answer, err := session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{Prompt: "What is 1+1?"})
		requireNoError(t, err, "SendAndWait failed")
		if data, ok := answer.Data.(*copilot.AssistantMessageData); !ok || !strings.Contains(data.Content, "2") {
			t.Fatalf("Expected the seeded answer, got %v", answer.Data)
		}
		// The switch preflight reads the target's limit from the session's model
		// list; refetch it and wait until the session sees this snapshot's limit.
		skipCache := true
		if _, err := session.RPC.Model.List(t.Context(), &rpc.SessionModelListRequest{SkipCache: &skipCache}); err != nil {
			t.Fatalf("Model.List failed: %v", err)
		}
		target := "gpt-5.4"
		var targetLimit int64
		for deadline := time.Now().Add(30 * time.Second); targetLimit != 1000; time.Sleep(100 * time.Millisecond) {
			info, err := session.RPC.Metadata.ContextInfo(t.Context(), &rpc.MetadataContextInfoRequest{SelectedModel: &target})
			requireNoError(t, err, "Metadata.ContextInfo failed")
			if info.ContextInfo != nil {
				targetLimit = info.ContextInfo.PromptTokenLimit
			}
			if targetLimit != 1000 && time.Now().After(deadline) {
				t.Fatalf("gpt-5.4 prompt limit = %d, want the snapshot's 1000", targetLimit)
			}
		}

		err = session.SetModel(t.Context(), "gpt-5.4", nil)
		var confirmation *copilot.ModelSwitchConfirmationRequiredError
		if !errors.As(err, &confirmation) {
			t.Fatalf("SetModel error = %v, want *ModelSwitchConfirmationRequiredError", err)
		}
		if status := confirmation.Result.Status; status == nil || *status != "confirmation_required" {
			t.Fatalf("status = %q, want confirmation_required", statusText(status))
		}
		details := confirmation.Result.Confirmation
		if details == nil || details.TargetModelDisplayName == "" || details.TargetLimit <= 0 || details.CurrentTokens <= details.TargetLimit {
			t.Fatalf("confirmation = %+v, want the target model and a conversation over its limit", details)
		}
		if model := currentModel(); model != "claude-sonnet-5" {
			t.Fatalf("model after the typed error = %q, want claude-sonnet-5", model)
		}

		cancelled, err := session.SwitchModel(t.Context(), "gpt-5.4", nil, new("cancel"))
		requireNoError(t, err, "SwitchModel(cancel) failed")
		if cancelled.Status == nil || *cancelled.Status != "cancelled" {
			t.Fatalf("cancel status = %q, want cancelled", statusText(cancelled.Status))
		}
		if model := currentModel(); model != "claude-sonnet-5" {
			t.Fatalf("model after cancel = %q, want claude-sonnet-5", model)
		}
		if count := compactionCount(); count != 0 {
			t.Fatalf("compactions after cancel = %d, want 0", count)
		}

		applied, err := session.SwitchModel(t.Context(), "gpt-5.4", nil, new("compact"))
		requireNoError(t, err, "SwitchModel(compact) failed")
		if applied.Status == nil || *applied.Status != "applied" {
			t.Fatalf("compact status = %q, want applied", statusText(applied.Status))
		}
		if model := currentModel(); model != "gpt-5.4" {
			t.Fatalf("model after compact = %q, want gpt-5.4", model)
		}
		deadline := time.Now().Add(30 * time.Second)
		for compactionCount() == 0 && time.Now().Before(deadline) {
			time.Sleep(50 * time.Millisecond)
		}
		mu.Lock()
		defer mu.Unlock()
		if len(compactions) != 1 {
			t.Fatalf("compactions after compact = %d, want 1", len(compactions))
		}
		if !compactions[0].Success || compactions[0].SummaryContent == nil || !strings.Contains(*compactions[0].SummaryContent, "MODEL_SWITCH_SUMMARY") {
			t.Fatalf("compaction = %+v, want the summarized history", compactions[0])
		}
	})
}
