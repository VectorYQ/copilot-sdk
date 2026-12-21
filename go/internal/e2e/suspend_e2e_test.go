package e2e

import (
	"sync/atomic"
	"testing"

	copilot "github.com/microsoft/copilot-sdk/go/v2"
	"github.com/microsoft/copilot-sdk/go/v2/internal/e2e/testharness"
	"github.com/microsoft/copilot-sdk/go/v2/rpc"
)

func TestSuspendE2E(t *testing.T) {
	t.Parallel()
	ctx := testharness.NewTestContext(t)

	t.Run("should cancel pending permission request when suspending", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		client := ctx.NewClient()
		t.Cleanup(func() { client.ForceStop() })

		type ValueParams struct {
			Value string `json:"value" jsonschema:"Value to transform"`
		}

		permissionRequested := make(chan copilot.PermissionRequest, 1)
		releasePermission := make(chan rpc.PermissionDecision, 1)
		var toolInvoked atomic.Bool

		tool := copilot.DefineTool("suspend_cancel_permission_tool", "Transforms a value (should not run when suspend cancels permission)",
			func(params ValueParams, inv copilot.ToolInvocation) (string, error) {
				toolInvoked.Store(true)
				return "SHOULD_NOT_RUN_" + params.Value, nil
			})

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Tools: copilot.SessionToolOptions{Definitions: []copilot.Tool{tool}}, Permissions: copilot.SessionPermissionOptions{OnRequest: func(request copilot.PermissionRequest, _ copilot.PermissionInvocation) (rpc.PermissionDecision, error) {
			select {
			case permissionRequested <- request:
			default:
			}
			return <-releasePermission, nil
		}},
		})
		requireNoError(t, err, "Failed to create session")
		defer func() {
			select {
			case releasePermission <- &rpc.PermissionDecisionUserNotAvailable{}:
			default:
			}
		}()

		if _, err := session.Send(t.Context(), copilot.MessageOptions{
			Prompt: "Use suspend_cancel_permission_tool with value 'omega', then reply with the result.",
		}); err != nil {
			t.Fatalf("Send failed: %v", err)
		}

		request := <-permissionRequested
		customReq, ok := request.(*copilot.PermissionRequestCustomTool)
		if !ok {
			t.Fatalf("Expected custom-tool permission request, got %#v", request)
		}
		if customReq.ToolName != "suspend_cancel_permission_tool" {
			t.Fatalf("Expected permission request for suspend_cancel_permission_tool, got %#v", request)
		}

		if _, err := session.RPC.Suspend(t.Context(), nil); err != nil {
			t.Fatalf("Suspend failed: %v", err)
		}

		if toolInvoked.Load() {
			t.Fatal("Tool should not have been invoked after suspend cancelled its pending permission")
		}
	})

	t.Run("should reject pending external tool when suspending", func(t *testing.T) {
		ctx.ConfigureForTest(t)

		client := ctx.NewClient()
		t.Cleanup(func() { client.ForceStop() })

		type ValueParams struct {
			Value string `json:"value" jsonschema:"Value to look up"`
		}

		toolStarted := make(chan string, 1)
		releaseTool := make(chan string, 1)

		tool := copilot.DefineTool("suspend_reject_external_tool", "Looks up a value externally",
			func(params ValueParams, inv copilot.ToolInvocation) (string, error) {
				select {
				case toolStarted <- params.Value:
				default:
				}
				return <-releaseTool, nil
			})

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Tools: copilot.SessionToolOptions{Definitions: []copilot.Tool{tool}}, Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "Failed to create session")
		defer func() {
			select {
			case releaseTool <- "RELEASED_AFTER_SUSPEND":
			default:
			}
		}()

		toolEventCh := waitForExternalToolRequests(session, []string{"suspend_reject_external_tool"})

		if _, err := session.Send(t.Context(), copilot.MessageOptions{
			Prompt: "Use suspend_reject_external_tool with value 'sigma', then reply with the result.",
		}); err != nil {
			t.Fatalf("Send failed: %v", err)
		}

		toolEvents, err := waitForExternalToolResults(t, toolEventCh)
		requireNoError(t, err, "waiting for external tool request")
		requestID := toolEvents["suspend_reject_external_tool"].RequestID
		if requestID == "" {
			t.Fatal("Expected external tool request id to be populated")
		}

		if value := <-toolStarted; value != "sigma" {
			t.Fatalf("Expected tool to start with value sigma, got %q", value)
		}

		if _, err := session.RPC.Suspend(t.Context(), nil); err != nil {
			t.Fatalf("Suspend failed: %v", err)
		}
	})
}
