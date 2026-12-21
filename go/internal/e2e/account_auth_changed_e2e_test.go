package e2e

import (
	"encoding/json"
	"strings"
	"testing"

	"github.com/google/uuid"
	copilot "github.com/microsoft/copilot-sdk/go/v2"
	"github.com/microsoft/copilot-sdk/go/v2/internal/e2e/testharness"
	"github.com/microsoft/copilot-sdk/go/v2/rpc"
)

func TestAccountAuthChangedE2E(t *testing.T) {
	t.Parallel()
	ctx := testharness.NewTestContext(t)

	token := "github_pat_go_auth_changed_" + uuid.NewString()
	login := "go-auth-changed-" + uuid.NewString()
	if err := ctx.SetCopilotUserByToken(token, map[string]interface{}{
		"login":                 login,
		"copilot_plan":          "individual_pro",
		"endpoints":             map[string]interface{}{"api": ctx.ProxyURL},
		"analytics_tracking_id": "tracking-" + login,
	}); err != nil {
		t.Fatalf("Failed to set copilot user: %v", err)
	}

	home := t.TempDir()
	env := withoutAuthEnv(append(ctx.Env(),
		"COPILOT_DEBUG_GITHUB_API_URL="+ctx.ProxyURL,
		"COPILOT_HOME="+home,
		"GH_CONFIG_DIR="+home,
		"XDG_CONFIG_HOME="+home,
		"XDG_STATE_HOME="+home,
		"COPILOT_DISABLE_KEYTAR=1",
	))
	client := copilot.NewClient(&copilot.ClientOptions{
		Mode:    copilot.ModeCodingAgent,
		GitHub:  copilot.ClientGitHubOptions{UseLoggedInUser: copilot.Bool(false)},
		Runtime: copilot.SpawnedStdioConnection{Path: ctx.CLIPath, WorkingDirectory: ctx.WorkDir, Env: env},
	})
	t.Cleanup(func() { client.ForceStop() })

	events := make(chan *rpc.AccountAuthChangedNotification, 8)
	client.OnAuthChanged(func(event *rpc.AccountAuthChangedNotification) { events <- event })
	removed := 0
	client.OnAuthChanged(func(*rpc.AccountAuthChangedNotification) { removed++ })()

	requireNoError(t, client.Start(t.Context()), "Failed to start client")
	current, err := client.RPC.Account.GetCurrentAuth(t.Context())
	requireNoError(t, err, "GetCurrentAuth failed")
	if current.AuthInfo != nil {
		t.Fatalf("Expected no signed-in account, got %#v", current.AuthInfo)
	}
	// The signed-out first load is reported so consumers can finish startup.
	if startup := <-events; startup.AuthInfo != nil || startup.SelectionID != nil {
		t.Fatalf("Expected signed-out startup event, got %#v", startup)
	}

	if _, err := client.RPC.Account.Login(t.Context(), &rpc.AccountLoginRequest{Host: "https://github.com", Token: token}); err != nil {
		t.Fatalf("Login failed: %v", err)
	}
	signedIn := <-events
	if signedIn.AuthInfo == nil || signedIn.AuthInfo.Login == nil || *signedIn.AuthInfo.Login != login {
		t.Fatalf("Expected signed-in event for %q, got %#v", login, signedIn.AuthInfo)
	}
	if signedIn.SelectionID == nil || *signedIn.SelectionID == "" {
		t.Fatalf("Expected a selection ID for the signed-in account, got %#v", signedIn)
	}

	if _, err := client.RPC.Account.LogoutCurrent(t.Context()); err != nil {
		t.Fatalf("LogoutCurrent failed: %v", err)
	}
	signedOut := <-events
	if signedOut.AuthInfo != nil || signedOut.SelectionID != nil {
		t.Fatalf("Expected signed-out event, got %#v", signedOut)
	}

	select {
	case extra := <-events:
		t.Fatalf("Unexpected extra event: %#v", extra)
	default:
	}
	if removed != 0 {
		t.Fatalf("Removed observer ran %d times", removed)
	}
	serialized, err := json.Marshal([]*rpc.AccountAuthChangedNotification{signedIn, signedOut})
	requireNoError(t, err)
	if strings.Contains(string(serialized), token) {
		t.Fatalf("Notification contains the token: %s", serialized)
	}
}
