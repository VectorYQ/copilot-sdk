// Copyright (c) Microsoft Corporation. All rights reserved.

package e2e

import (
	"testing"

	copilot "github.com/microsoft/copilot-sdk/go/v2"
	"github.com/microsoft/copilot-sdk/go/v2/internal/e2e/testharness"
	"github.com/microsoft/copilot-sdk/go/v2/rpc"
)

func TestGeneratedRPCRoundTrip(t *testing.T) {
	t.Parallel()
	client := testharness.NewTestContext(t).NewClient()
	t.Cleanup(client.ForceStop)
	requireNoError(t, client.Start(t.Context()), "Start failed")

	result, err := client.RPC.Ping(t.Context(), &rpc.PingRequest{Message: copilot.String("typed rpc test")})
	requireNoError(t, err, "RPC.Ping failed")
	if result.Message != "pong: typed rpc test" || result.Timestamp.IsZero() {
		t.Fatalf("RPC.Ping returned %#v", result)
	}

	session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}})
	requireNoError(t, err, "CreateSession failed")
	t.Cleanup(func() { _ = session.Disconnect() })

	mode, err := session.RPC.Mode.Get(t.Context())
	requireNoError(t, err, "RPC.Mode.Get failed")
	if mode == nil || *mode != rpc.SessionModeInteractive {
		t.Fatalf("RPC.Mode.Get returned %v, want interactive", mode)
	}
}
