package e2e

import (
	"strings"
	"testing"

	copilot "github.com/microsoft/copilot-sdk/go/v2"
	"github.com/microsoft/copilot-sdk/go/v2/internal/e2e/testharness"
)

func TestConnectionToken(t *testing.T) {
	t.Parallel()
	t.Run("auto-generated token round-trips successfully", func(t *testing.T) {
		ctx := testharness.NewTestContext(t)
		client := ctx.NewClient(func(opts *copilot.ClientOptions) {
			useTCP(opts, 0, "")
		})
		t.Cleanup(func() { client.ForceStop() })

		requireNoError(t, client.Start(t.Context()), "Start failed")

		resp, err := client.Ping(t.Context(), "hi")
		requireNoError(t, err, "Ping failed")
		if resp.Message != "pong: hi" {
			t.Errorf("expected message 'pong: hi', got %q", resp.Message)
		}
	})

	t.Run("sibling clients with wrong or no token are rejected", func(t *testing.T) {
		ctx := testharness.NewTestContext(t)
		good := ctx.NewClient(func(opts *copilot.ClientOptions) {
			useTCP(opts, 0, "right-token")
		})
		t.Cleanup(func() { good.ForceStop() })

		requireNoError(t, good.Start(t.Context()), "good client Start failed")
		port := good.RuntimePort()
		if port == 0 {
			t.Fatalf("expected non-zero port from TCP mode client")
		}

		bad := copilot.NewClient(&copilot.ClientOptions{Mode: copilot.ModeCodingAgent, Runtime: copilot.TCPConnection{
			Host: "127.0.0.1", Port: port,
			ConnectionToken: "wrong",
		},
		})
		t.Cleanup(func() { bad.ForceStop() })

		err := bad.Start(t.Context())
		if err == nil {
			t.Fatalf("expected sibling client with wrong token to fail")
		}
		if !strings.Contains(err.Error(), "AUTHENTICATION_FAILED") {
			t.Errorf("expected AUTHENTICATION_FAILED error, got: %v", err)
		}

		none := copilot.NewClient(&copilot.ClientOptions{Mode: copilot.ModeCodingAgent, Runtime: copilot.TCPConnection{Host: "127.0.0.1", Port: port}})
		t.Cleanup(func() { none.ForceStop() })

		err = none.Start(t.Context())
		if err == nil {
			t.Fatalf("expected sibling client with no token to fail")
		}
		if !strings.Contains(err.Error(), "AUTHENTICATION_FAILED") {
			t.Errorf("expected AUTHENTICATION_FAILED error, got: %v", err)
		}
	})
}
