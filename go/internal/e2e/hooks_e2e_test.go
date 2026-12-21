package e2e

import (
	"os"
	"path/filepath"
	"sync"
	"testing"

	copilot "github.com/microsoft/copilot-sdk/go/v2"
	"github.com/microsoft/copilot-sdk/go/v2/internal/e2e/testharness"
)

func TestHooksE2E(t *testing.T) {
	t.Parallel()
	ctx := testharness.NewTestContext(t)
	client := ctx.NewClient()
	t.Cleanup(func() { client.ForceStop() })

	t.Run("should invoke both preToolUse and postToolUse hooks for a single tool call", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		var preToolUseInputs []copilot.PreToolUseHookInput
		var postToolUseInputs []copilot.PostToolUseHookInput
		var invocationSessionIDs []string
		var mu sync.Mutex

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Hooks: copilot.SessionHookOptions{Handlers: &copilot.SessionHooks{
			OnPreToolUse: func(input copilot.PreToolUseHookInput, invocation copilot.HookInvocation) (*copilot.PreToolUseHookOutput, error) {
				mu.Lock()
				preToolUseInputs = append(preToolUseInputs, input)
				invocationSessionIDs = append(invocationSessionIDs, invocation.SessionID)
				mu.Unlock()
				return &copilot.PreToolUseHookOutput{PermissionDecision: "allow"}, nil
			},
			OnPostToolUse: func(input copilot.PostToolUseHookInput, invocation copilot.HookInvocation) (*copilot.PostToolUseHookOutput, error) {
				mu.Lock()
				postToolUseInputs = append(postToolUseInputs, input)
				invocationSessionIDs = append(invocationSessionIDs, invocation.SessionID)
				mu.Unlock()
				return nil, nil
			},
		}},
		})
		requireNoError(t, err, "Failed to create session")

		testFile := filepath.Join(ctx.WorkDir, "both.txt")
		err = os.WriteFile(testFile, []byte("Testing both hooks!"), 0644)
		requireNoError(t, err, "Failed to write test file")

		_, err = session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{
			Prompt: "Read the contents of both.txt",
		})
		requireNoError(t, err, "Failed to send message")

		mu.Lock()
		defer mu.Unlock()

		if len(preToolUseInputs) == 0 {
			t.Error("Expected at least one preToolUse hook call")
		}
		if len(postToolUseInputs) == 0 {
			t.Error("Expected at least one postToolUse hook call")
		}
		for _, id := range invocationSessionIDs {
			if id != session.SessionID {
				t.Errorf("Expected invocation session ID %q, got %q", session.SessionID, id)
			}
		}
		hasResult := false
		for _, input := range postToolUseInputs {
			if input.ToolResult != nil {
				hasResult = true
			}
		}
		if !hasResult {
			t.Error("Expected at least one input with a tool result")
		}
		// Check that the same tool appears in both
		preToolNames := make(map[string]bool)
		for _, input := range preToolUseInputs {
			if input.ToolName != "" {
				preToolNames[input.ToolName] = true
			}
		}

		foundCommon := false
		for _, input := range postToolUseInputs {
			if preToolNames[input.ToolName] {
				foundCommon = true
				break
			}
		}
		if !foundCommon {
			t.Error("Expected the same tool to appear in both pre and post hooks")
		}
	})

	t.Run("should deny tool execution when preToolUse returns deny", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		var preToolUseInputs []copilot.PreToolUseHookInput
		var mu sync.Mutex

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Hooks: copilot.SessionHookOptions{Handlers: &copilot.SessionHooks{
			OnPreToolUse: func(input copilot.PreToolUseHookInput, invocation copilot.HookInvocation) (*copilot.PreToolUseHookOutput, error) {
				mu.Lock()
				preToolUseInputs = append(preToolUseInputs, input)
				mu.Unlock()
				// Deny all tool calls
				return &copilot.PreToolUseHookOutput{PermissionDecision: "deny"}, nil
			},
		}},
		})
		requireNoError(t, err, "Failed to create session")

		// Create a file
		originalContent := "Original content that should not be modified"
		testFile := filepath.Join(ctx.WorkDir, "protected.txt")
		err = os.WriteFile(testFile, []byte(originalContent), 0644)
		requireNoError(t, err, "Failed to write test file")

		response, err := session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{
			Prompt: "Edit protected.txt and replace 'Original' with 'Modified'",
		})
		requireNoError(t, err, "Failed to send message")

		mu.Lock()
		defer mu.Unlock()

		if len(preToolUseInputs) == 0 {
			t.Error("Expected at least one preToolUse hook call")
		}

		// The response should be defined
		if response == nil {
			t.Error("Expected non-nil response")
		}

		// Strengthen: verify the actual deny behavior — the protected file was NOT
		// modified by the runtime even though the LLM tried to edit it. The
		// pre-tool-use hook denial blocks tool execution before it can mutate state.
		actualContent, readErr := os.ReadFile(testFile)
		if readErr != nil {
			t.Fatalf("Failed to read protected.txt: %v", readErr)
		}
		if string(actualContent) != originalContent {
			t.Errorf("protected.txt should be unchanged after deny; got: %q", string(actualContent))
		}
	})
}
