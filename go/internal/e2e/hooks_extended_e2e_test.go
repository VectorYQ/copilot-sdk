package e2e

import (
	"fmt"
	"strings"
	"sync"
	"testing"
	"time"

	copilot "github.com/microsoft/copilot-sdk/go/v2"
	"github.com/microsoft/copilot-sdk/go/v2/internal/e2e/testharness"
)

func TestSessionLifecycleModeE2E(t *testing.T) {
	t.Parallel()
	for _, testCase := range []struct {
		name       string
		coldResume bool
	}{
		{name: "create"},
		{name: "cold resume", coldResume: true},
	} {
		t.Run(testCase.name, func(t *testing.T) {
			ctx := testharness.NewTestContext(t)
			ctx.ConfigureSnapshot(t, "hooks_extended/should_invoke_sessionend_hook")
			client := ctx.NewClient()
			t.Cleanup(client.ForceStop)

			ended := make(chan struct{})
			var endOnce sync.Once
			hooks := copilot.SessionHookOptions{Handlers: &copilot.SessionHooks{
				OnSessionEnd: func(copilot.SessionEndHookInput, copilot.HookInvocation) (*copilot.SessionEndHookOutput, error) {
					endOnce.Do(func() { close(ended) })
					return nil, nil
				},
			}}
			permissions := copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}
			var session *copilot.Session
			var err error
			if testCase.coldResume {
				session, err = client.CreateSession(t.Context(), &copilot.CreateSessionOptions{
					Name:        "lifecycle-mode-resume",
					Permissions: permissions,
				})
				requireNoError(t, err, "Failed to create the persisted session")
				sessionID := session.SessionID
				requireNoError(t, client.Stop(), "Failed to stop the original host")
				client = ctx.NewClient()
				t.Cleanup(client.ForceStop)
				session, err = client.ResumeSessionWithLifecycleMode(t.Context(), sessionID, &copilot.ResumeSessionOptions{
					Permissions: permissions,
					Hooks:       hooks,
				}, copilot.SessionLifecycleModePerTurn)
			} else {
				session, err = client.CreateSessionWithLifecycleMode(t.Context(), &copilot.CreateSessionOptions{
					Permissions: permissions,
					Hooks:       hooks,
				}, copilot.SessionLifecycleModePerTurn)
			}
			requireNoError(t, err, "Failed to open the per-turn session")
			if _, err := session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{Prompt: "Say bye"}); err != nil {
				t.Fatalf("Failed to complete the turn: %v", err)
			}
			select {
			case <-ended:
			case <-time.After(10 * time.Second):
				t.Fatal("The per-turn session end hook did not run before disconnect")
			}
			requireNoError(t, session.Disconnect(), "Failed to disconnect the session")
		})
	}
}

// Mirrors dotnet/test/HookLifecycleAndOutputTests.cs (snapshot category "hooks_extended").
//
// Covers the general-purpose handlers on copilot.SessionHooks: OnPreToolUse,
// OnPostToolUse, OnPostToolUseFailure, OnUserPromptSubmitted,
// OnUserPromptTransformed, OnSessionStart, OnSessionEnd, OnAgentStop.
// OnErrorOccurred is covered by session_test.go dispatch tests because a healthy
// replayed turn cannot trigger it. Subagent hooks are exercised in subagent_hooks_e2e_test.go.
// Output-shape behavior (modifiedPrompt / modifiedTransformedPrompt /
// additionalContext / modifiedArgs / modifiedResult /
// sessionSummary) is asserted alongside hook invocation.
func TestHooksExtendedE2E(t *testing.T) {
	t.Parallel()
	ctx := testharness.NewTestContext(t)
	client := ctx.NewClient()
	t.Cleanup(func() { client.ForceStop() })

	t.Run("should invoke userPromptSubmitted hook and modify prompt", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		var (
			mu     sync.Mutex
			inputs []copilot.UserPromptSubmittedHookInput
		)

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Hooks: copilot.SessionHookOptions{Handlers: &copilot.SessionHooks{
			OnUserPromptSubmitted: func(input copilot.UserPromptSubmittedHookInput, invocation copilot.HookInvocation) (*copilot.UserPromptSubmittedHookOutput, error) {
				mu.Lock()
				inputs = append(inputs, input)
				mu.Unlock()
				if invocation.SessionID == "" {
					t.Error("Expected non-empty session ID in invocation")
				}
				return &copilot.UserPromptSubmittedHookOutput{
					ModifiedPrompt: "Reply with exactly: HOOKED_PROMPT",
				}, nil
			},
		}},
		})
		requireNoError(t, err, "Failed to create session")

		response, err := session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{Prompt: "Say something else"})
		requireNoError(t, err, "Failed to send message")

		mu.Lock()
		defer mu.Unlock()
		if len(inputs) == 0 {
			t.Fatal("Expected at least one userPromptSubmitted hook invocation")
		}
		if !strings.Contains(inputs[0].Prompt, "Say something else") {
			t.Errorf("Expected hook input prompt to contain original prompt, got %q", inputs[0].Prompt)
		}

		assistantMessage, ok := response.Data.(*copilot.AssistantMessageData)
		if !ok || !strings.Contains(assistantMessage.Content, "HOOKED_PROMPT") {
			t.Errorf("Expected response to contain 'HOOKED_PROMPT', got %v", response.Data)
		}
	})

	t.Run("should invoke userPromptTransformed hook and modify transformed prompt", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		var (
			mu     sync.Mutex
			inputs []copilot.UserPromptTransformedHookInput
		)
		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Hooks: copilot.SessionHookOptions{Handlers: &copilot.SessionHooks{
			OnUserPromptTransformed: func(input copilot.UserPromptTransformedHookInput, invocation copilot.HookInvocation) (*copilot.UserPromptTransformedHookOutput, error) {
				mu.Lock()
				inputs = append(inputs, input)
				mu.Unlock()
				if invocation.SessionID == "" {
					t.Error("Expected non-empty session ID in invocation")
				}
				return &copilot.UserPromptTransformedHookOutput{
					ModifiedTransformedPrompt: copilot.String("Reply with exactly: HOOKED_TRANSFORMED_PROMPT"),
				}, nil
			},
		}},
		})
		requireNoError(t, err, "Failed to create session")

		response, err := session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{Prompt: "Answer the request above."})
		requireNoError(t, err, "Failed to send message")

		mu.Lock()
		defer mu.Unlock()
		if len(inputs) == 0 {
			t.Fatal("Expected at least one userPromptTransformed hook invocation")
		}
		if !strings.Contains(inputs[0].Prompt, "Answer the request above.") {
			t.Errorf("Expected original prompt in hook input, got %q", inputs[0].Prompt)
		}
		if !strings.Contains(inputs[0].TransformedPrompt, "Answer the request above.") ||
			!strings.Contains(inputs[0].TransformedPrompt, "<current_datetime>") {
			t.Errorf("Expected runtime-transformed prompt in hook input, got %q", inputs[0].TransformedPrompt)
		}
		if !inputs[0].Timestamp.After(time.UnixMilli(0)) || inputs[0].WorkingDirectory == "" {
			t.Error("Expected timestamp and working directory in hook input")
		}
		assistantMessage, ok := response.Data.(*copilot.AssistantMessageData)
		if !ok || !strings.Contains(assistantMessage.Content, "HOOKED_TRANSFORMED_PROMPT") {
			t.Errorf("Expected transformed prompt response, got %v", response.Data)
		}
	})

	t.Run("should invoke sessionStart hook", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		var (
			mu     sync.Mutex
			inputs []copilot.SessionStartHookInput
		)

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Hooks: copilot.SessionHookOptions{Handlers: &copilot.SessionHooks{
			OnSessionStart: func(input copilot.SessionStartHookInput, invocation copilot.HookInvocation) (*copilot.SessionStartHookOutput, error) {
				mu.Lock()
				inputs = append(inputs, input)
				mu.Unlock()
				if invocation.SessionID == "" {
					t.Error("Expected non-empty session ID in invocation")
				}
				return &copilot.SessionStartHookOutput{
					AdditionalContext: "Session start hook context.",
				}, nil
			},
		}},
		})
		requireNoError(t, err, "Failed to create session")

		if _, err := session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{Prompt: "Say hi"}); err != nil {
			t.Fatalf("Failed to send message: %v", err)
		}

		mu.Lock()
		defer mu.Unlock()
		if len(inputs) == 0 {
			t.Fatal("Expected sessionStart hook to be invoked at least once")
		}
		if inputs[0].Source != "new" {
			t.Errorf("Expected source 'new', got %q", inputs[0].Source)
		}
		if inputs[0].WorkingDirectory == "" {
			t.Error("Expected non-empty cwd in sessionStart hook input")
		}
	})

	t.Run("should invoke sessionEnd hook", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		var (
			mu          sync.Mutex
			inputs      []copilot.SessionEndHookInput
			invocations = make(chan copilot.SessionEndHookInput, 4)
		)

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Hooks: copilot.SessionHookOptions{Handlers: &copilot.SessionHooks{
			OnSessionEnd: func(input copilot.SessionEndHookInput, invocation copilot.HookInvocation) (*copilot.SessionEndHookOutput, error) {
				mu.Lock()
				inputs = append(inputs, input)
				mu.Unlock()
				if invocation.SessionID == "" {
					t.Error("Expected non-empty session ID in invocation")
				}
				select {
				case invocations <- input:
				default:
				}
				return &copilot.SessionEndHookOutput{
					SessionSummary: "session ended",
				}, nil
			},
		}},
		})
		requireNoError(t, err, "Failed to create session")

		if _, err := session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{Prompt: "Say bye"}); err != nil {
			t.Fatalf("Failed to send message: %v", err)
		}
		requireNoError(t, session.Disconnect(), "Failed to disconnect session")

		select {
		case <-invocations:
		case <-time.After(10 * time.Second):
			t.Fatal("Timed out waiting for sessionEnd hook invocation")
		}

		mu.Lock()
		defer mu.Unlock()
		if len(inputs) == 0 {
			t.Fatal("Expected sessionEnd hook to be invoked at least once")
		}
	})

	t.Run("should invoke agentStop hook and apply block response", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		var (
			mu     sync.Mutex
			inputs []copilot.AgentStopHookInput
		)

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Hooks: copilot.SessionHookOptions{Handlers: &copilot.SessionHooks{
			OnAgentStop: func(input copilot.AgentStopHookInput, invocation copilot.HookInvocation) (*copilot.AgentStopHookOutput, error) {
				mu.Lock()
				inputs = append(inputs, input)
				callCount := len(inputs)
				mu.Unlock()
				if invocation.SessionID == "" {
					t.Error("Expected non-empty session ID in invocation")
				}
				if callCount == 1 {
					return &copilot.AgentStopHookOutput{
						Decision: "block",
						Reason:   "Reply with exactly: AGENT_STOP_CONTINUED",
					}, nil
				}
				return nil, nil
			},
		}},
		})
		requireNoError(t, err, "Failed to create session")

		response, err := session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{
			Prompt: "Reply with exactly: AGENT_STOP_INITIAL",
		})
		requireNoError(t, err, "Failed to send message")

		mu.Lock()
		defer mu.Unlock()
		if len(inputs) != 2 {
			t.Fatalf("Expected two agentStop hook invocations, got %+v", inputs)
		}
		if inputs[0].StopHookActive {
			t.Error("Expected first agentStop invocation to not be a continuation")
		}
		if !inputs[1].StopHookActive {
			t.Error("Expected second agentStop invocation to be a continuation")
		}
		if inputs[0].StopReason != "end_turn" || inputs[0].TranscriptPath == "" {
			t.Errorf("Unexpected first agentStop input: %+v", inputs[0])
		}
		assistantMessage, ok := response.Data.(*copilot.AssistantMessageData)
		if !ok || !strings.Contains(assistantMessage.Content, "AGENT_STOP_CONTINUED") {
			t.Errorf("Expected final response to contain AGENT_STOP_CONTINUED, got %v", response.Data)
		}
	})

	t.Run("should allow preToolUse to return modifiedArgs and suppressOutput", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		type EchoParams struct {
			Value string `json:"value" jsonschema:"Value to echo"`
		}
		echoTool := copilot.DefineTool("echo_value", "Echoes the supplied value",
			func(params EchoParams, inv copilot.ToolInvocation) (string, error) {
				return params.Value, nil
			})

		var (
			mu     sync.Mutex
			inputs []copilot.PreToolUseHookInput
		)

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Tools: copilot.SessionToolOptions{Definitions: []copilot.Tool{echoTool}}, Hooks: copilot.SessionHookOptions{Handlers: &copilot.SessionHooks{
			OnPreToolUse: func(input copilot.PreToolUseHookInput, invocation copilot.HookInvocation) (*copilot.PreToolUseHookOutput, error) {
				mu.Lock()
				inputs = append(inputs, input)
				mu.Unlock()
				if input.ToolName != "echo_value" {
					return &copilot.PreToolUseHookOutput{PermissionDecision: "allow"}, nil
				}
				return &copilot.PreToolUseHookOutput{
					PermissionDecision: "allow",
					ModifiedArgs:       map[string]any{"value": "modified by hook"},
					SuppressOutput:     false,
				}, nil
			},
		}},
		})
		requireNoError(t, err, "Failed to create session")

		response, err := session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{
			Prompt: "Call echo_value with value 'original', then reply with the result.",
		})
		requireNoError(t, err, "Failed to send message")

		mu.Lock()
		defer mu.Unlock()
		if len(inputs) == 0 {
			t.Fatal("Expected preToolUse hook to be invoked at least once")
		}
		hadEchoInput := false
		for _, input := range inputs {
			if input.ToolName == "echo_value" {
				hadEchoInput = true
				break
			}
		}
		if !hadEchoInput {
			t.Errorf("Expected at least one preToolUse invocation for echo_value, got %+v", inputs)
		}

		assistantMessage, ok := response.Data.(*copilot.AssistantMessageData)
		if !ok || !strings.Contains(assistantMessage.Content, "modified by hook") {
			t.Errorf("Expected response to contain 'modified by hook', got %v", response.Data)
		}
	})

	t.Run("should allow postToolUse to return modifiedResult", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		var (
			mu     sync.Mutex
			inputs []copilot.PostToolUseHookInput
		)

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Hooks: copilot.SessionHookOptions{Handlers: &copilot.SessionHooks{
			OnPostToolUse: func(input copilot.PostToolUseHookInput, invocation copilot.HookInvocation) (*copilot.PostToolUseHookOutput, error) {
				mu.Lock()
				inputs = append(inputs, input)
				mu.Unlock()
				if input.ToolName != "view" {
					return nil, nil
				}
				return &copilot.PostToolUseHookOutput{
					ModifiedResult: copilot.ToolResult{
						TextResultForLLM: "modified by post hook",
						ResultType:       "success",
						ToolTelemetry:    map[string]any{},
					},
					SuppressOutput: false,
				}, nil
			},
		}},
		})
		requireNoError(t, err, "Failed to create session")

		response, err := session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{
			Prompt: "Call the view tool to read the current directory, then reply done.",
		})
		requireNoError(t, err, "Failed to send message")

		mu.Lock()
		defer mu.Unlock()
		hadView := false
		for _, input := range inputs {
			if input.ToolName == "view" {
				hadView = true
				break
			}
		}
		if !hadView {
			t.Errorf("Expected at least one postToolUse invocation for view, got %+v", inputs)
		}

		assistantMessage, ok := response.Data.(*copilot.AssistantMessageData)
		if !ok || !strings.Contains(strings.ToLower(assistantMessage.Content), "done") {
			t.Errorf("Expected response content to contain 'done', got %v", response.Data)
		}
	})

	t.Run("should invoke postToolUseFailure hook for failed tool result", func(t *testing.T) {
		t.Skip("Fails with 1.0.64-0 runtime: built-in tools are not available when " +
			"hooks restrict availableTools, so the failure path cannot be exercised. " +
			"Follow up with runtime team.")
		ctx.ConfigureForTest(t)

		var (
			mu                sync.Mutex
			failureInputs     []copilot.PostToolUseFailureHookInput
			postToolUseInputs []copilot.PostToolUseHookInput
		)

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Tools: copilot.SessionToolOptions{AvailableTools: []string{"report_intent"}}, Hooks: copilot.SessionHookOptions{Handlers: &copilot.SessionHooks{
			OnPostToolUse: func(input copilot.PostToolUseHookInput, invocation copilot.HookInvocation) (*copilot.PostToolUseHookOutput, error) {
				mu.Lock()
				postToolUseInputs = append(postToolUseInputs, input)
				mu.Unlock()
				return nil, nil
			},
			OnPostToolUseFailure: func(input copilot.PostToolUseFailureHookInput, invocation copilot.HookInvocation) (*copilot.PostToolUseFailureHookOutput, error) {
				mu.Lock()
				failureInputs = append(failureInputs, input)
				mu.Unlock()
				if invocation.SessionID == "" {
					t.Error("Expected non-empty session ID in invocation")
				}
				return &copilot.PostToolUseFailureHookOutput{
					AdditionalContext: "HOOK_FAILURE_GUIDANCE_APPLIED",
				}, nil
			},
		}},
		})
		if err != nil {
			t.Fatalf("Failed to create session: %v", err)
		}

		response, err := session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{
			Prompt: "Call the view tool with path 'missing.txt'. If it fails, use the hook guidance to answer.",
		})
		if err != nil {
			t.Fatalf("Failed to send message: %v", err)
		}

		mu.Lock()
		defer mu.Unlock()
		if len(postToolUseInputs) != 0 {
			t.Fatalf("Expected postToolUse not to fire for failed result, got %+v", postToolUseInputs)
		}
		if len(failureInputs) != 1 {
			t.Fatalf("Expected one postToolUseFailure input, got %+v", failureInputs)
		}
		input := failureInputs[0]
		if input.ToolName != "view" {
			t.Errorf("Expected tool name view, got %q", input.ToolName)
		}
		if !strings.Contains(input.Error, "does not exist") {
			t.Errorf("Expected missing-tool error, got %q", input.Error)
		}
		if !strings.Contains(fmt.Sprint(input.ToolArgs), "missing.txt") {
			t.Errorf("Expected tool args to contain missing.txt, got %+v", input.ToolArgs)
		}
		if input.WorkingDirectory == "" {
			t.Error("Expected working directory to be populated")
		}
		if input.Timestamp.IsZero() {
			t.Error("Expected timestamp to be populated")
		}
		if assistantMessage, ok := response.Data.(*copilot.AssistantMessageData); !ok || !strings.Contains(assistantMessage.Content, "HOOK_FAILURE_GUIDANCE_APPLIED") {
			t.Errorf("Expected response to contain hook guidance, got %v", response.Data)
		}
	})
}
