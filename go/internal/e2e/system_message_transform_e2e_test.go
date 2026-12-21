// Copyright (c) Microsoft Corporation.
// Licensed under the MIT License.

package e2e

import (
	"os"
	"path/filepath"
	"strings"
	"sync"
	"testing"

	copilot "github.com/microsoft/copilot-sdk/go/v2"
	"github.com/microsoft/copilot-sdk/go/v2/internal/e2e/testharness"
)

func TestSystemMessageTransformE2E(t *testing.T) {
	t.Parallel()
	ctx := testharness.NewTestContext(t)
	client := ctx.NewClient()
	t.Cleanup(func() { client.ForceStop() })

	t.Run("should_invoke_transform_callbacks_with_section_content", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		var identityContent string
		var toneContent string
		var mu sync.Mutex
		identityCalled := false
		toneCalled := false

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, SystemMessage: &copilot.SystemMessageConfig{
			Mode: "customize",
			Sections: map[string]copilot.SectionOverride{
				"identity": {
					Transform: func(currentContent string) (string, error) {
						mu.Lock()
						identityCalled = true
						identityContent = currentContent
						mu.Unlock()
						return currentContent, nil
					},
				},
				"tone": {
					Transform: func(currentContent string) (string, error) {
						mu.Lock()
						toneCalled = true
						toneContent = currentContent
						mu.Unlock()
						return currentContent, nil
					},
				},
			},
		},
		})
		requireNoError(t, err, "Failed to create session")

		testFile := filepath.Join(ctx.WorkDir, "test.txt")
		err = os.WriteFile(testFile, []byte("Hello transform!"), 0644)
		requireNoError(t, err, "Failed to write test file")

		_, err = session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{
			Prompt: "Read the contents of test.txt and tell me what it says",
		})
		requireNoError(t, err, "Failed to send message")

		mu.Lock()
		defer mu.Unlock()

		if !identityCalled {
			t.Error("Expected identity transform callback to be invoked")
		}
		if !toneCalled {
			t.Error("Expected tone transform callback to be invoked")
		}
		if identityContent == "" {
			t.Error("Expected identity transform to receive non-empty content")
		}
		if toneContent == "" {
			t.Error("Expected tone transform to receive non-empty content")
		}
	})

	t.Run("should_apply_transform_modifications_to_section_content", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, SystemMessage: &copilot.SystemMessageConfig{
			Mode: "customize",
			Sections: map[string]copilot.SectionOverride{
				"identity": {
					Transform: func(currentContent string) (string, error) {
						return currentContent + "\nAlways end your reply with TRANSFORM_MARKER", nil
					},
				},
				"code_change_rules": {Action: copilot.SectionActionRemove},
			},
		},
		})
		requireNoError(t, err, "Failed to create session")

		testFile := filepath.Join(ctx.WorkDir, "hello.txt")
		err = os.WriteFile(testFile, []byte("Hello!"), 0644)
		requireNoError(t, err, "Failed to write test file")

		assistantMessage, err := session.SendAndWait(testDeadlineContext(t), copilot.MessageOptions{
			Prompt: "Read the contents of hello.txt",
		})
		requireNoError(t, err, "Failed to send message")

		// Verify the transform result was actually applied to the system message
		traffic, err := ctx.GetExchanges()
		requireNoError(t, err, "Failed to get exchanges")
		if len(traffic) == 0 {
			t.Fatal("Expected at least one exchange")
		}
		systemMessage := getSystemMessage(traffic[0])
		if !strings.Contains(systemMessage, "TRANSFORM_MARKER") {
			t.Errorf("Expected system message to contain TRANSFORM_MARKER, got %q", systemMessage)
		}
		if strings.Contains(systemMessage, "<code_change_instructions>") {
			t.Errorf("Expected code_change_rules section to be removed, got %q", systemMessage)
		}

		_ = assistantMessage
	})
}
