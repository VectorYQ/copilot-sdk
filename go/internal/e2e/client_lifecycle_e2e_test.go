package e2e

import (
	"sync/atomic"
	"testing"
	"time"

	copilot "github.com/microsoft/copilot-sdk/go/v2"
	"github.com/microsoft/copilot-sdk/go/v2/internal/e2e/testharness"
)

// Mirrors dotnet/test/ClientLifecycleTests.cs.
func TestClientLifecycleE2E(t *testing.T) {
	t.Parallel()
	ctx := testharness.NewTestContext(t)

	t.Run("should receive session created lifecycle event", func(t *testing.T) {
		client := ctx.NewClient()
		t.Cleanup(func() { client.ForceStop() })

		created := make(chan copilot.SessionLifecycleEvent, 4)
		unsubscribe := client.On(func(event copilot.SessionLifecycleEvent) {
			if event.Type == copilot.SessionLifecycleCreated {
				select {
				case created <- event:
				default:
				}
			}
		})
		defer unsubscribe()

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "Failed to create session")

		select {
		case evt := <-created:
			if evt.Type != copilot.SessionLifecycleCreated {
				t.Errorf("Expected event type %q, got %q", copilot.SessionLifecycleCreated, evt.Type)
			}
			if evt.SessionID != session.SessionID {
				t.Errorf("Expected session id %q, got %q", session.SessionID, evt.SessionID)
			}
		case <-time.After(10 * time.Second):
			t.Fatal("Timed out waiting for session.created lifecycle event")
		}
	})

	t.Run("disposing lifecycle subscription stops receiving events", func(t *testing.T) {
		client := ctx.NewClient()
		t.Cleanup(func() { client.ForceStop() })

		var disposedCount int64
		unsubscribeFirst := client.On(func(event copilot.SessionLifecycleEvent) {
			atomic.AddInt64(&disposedCount, 1)
		})
		// Dispose before any session is created — should never be invoked.
		unsubscribeFirst()

		created := make(chan copilot.SessionLifecycleEvent, 4)
		unsubscribeActive := client.OnEventType(copilot.SessionLifecycleCreated, func(event copilot.SessionLifecycleEvent) {
			select {
			case created <- event:
			default:
			}
		})
		defer unsubscribeActive()

		session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
		requireNoError(t, err, "Failed to create session")

		select {
		case evt := <-created:
			if evt.Type != copilot.SessionLifecycleCreated {
				t.Errorf("Expected event type %q, got %q", copilot.SessionLifecycleCreated, evt.Type)
			}
			if evt.SessionID != session.SessionID {
				t.Errorf("Expected session id %q, got %q", session.SessionID, evt.SessionID)
			}
		case <-time.After(10 * time.Second):
			t.Fatal("Timed out waiting for active subscription to receive event")
		}

		if got := atomic.LoadInt64(&disposedCount); got != 0 {
			t.Errorf("Expected disposed subscription to receive 0 events, got %d", got)
		}
	})
}
