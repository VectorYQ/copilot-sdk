package e2e

import (
	"os"
	"path/filepath"
	"testing"

	copilot "github.com/microsoft/copilot-sdk/go/v2"
	"github.com/microsoft/copilot-sdk/go/v2/internal/e2e/testharness"
	"github.com/microsoft/copilot-sdk/go/v2/rpc"
)

func TestTrustedRootsPublicCreate(t *testing.T) {
	t.Parallel()
	ctx := testharness.NewTestContext(t)
	client := ctx.NewClient()
	t.Cleanup(func() {
		if err := client.Stop(); err != nil {
			client.ForceStop()
			t.Errorf("Stop trusted-roots runtime: %v", err)
		}
	})

	root := filepath.Join(ctx.WorkDir, "trusted-root")
	requireNoError(t, os.Mkdir(root, 0o755))
	session, err := client.Client.CreateSession(t.Context(), &copilot.CreateSessionOptions{
		WorkingDirectory: ctx.WorkDir,
		ConfigDirectory:  ctx.HomeDir,
		Extensions:       copilot.SessionExtensionOptions{Enabled: copilot.Bool(false)},
		Permissions:      copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll},
		Filesystem: copilot.CreateSessionFilesystemOptions{
			TrustedRoots: []copilot.TrustedRoot{{
				Path:  root,
				Scope: copilot.TrustedRootScopeSession,
			}},
		},
	})
	requireNoError(t, err, "Create trusted-roots session")
	t.Cleanup(func() { _ = session.Disconnect() })

	trusted, err := session.RPC.Permissions.FolderTrust().IsTrusted(
		t.Context(),
		&rpc.FolderTrustCheckParams{Path: root},
	)
	requireNoError(t, err, "Read trusted-root state")
	if !trusted.Trusted {
		t.Fatalf("Expected %q to be trusted through the Go SDK", root)
	}
}
