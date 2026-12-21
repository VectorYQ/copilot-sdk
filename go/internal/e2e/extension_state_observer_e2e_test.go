package e2e

import (
	"context"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"sync"
	"sync/atomic"
	"testing"
	"time"

	copilot "github.com/microsoft/copilot-sdk/go/v2"
	"github.com/microsoft/copilot-sdk/go/v2/internal/e2e/testharness"
)

func TestExtensionStateObserverRetiredConnectionDoesNotBlockRestart(t *testing.T) {
	t.Parallel()
	fixture := testharness.NewTestContext(t)
	client := fixture.NewClient(func(options *copilot.ClientOptions) {
		options.Runtime = copilot.InProcessConnection{BaseDirectory: fixture.HomeDir}
	})
	t.Cleanup(func() {
		if err := client.Stop(); err != nil {
			client.ForceStop()
			t.Errorf("Stop extension observer runtime: %v", err)
		}
	})
	// Use one hang backstop for the scenario, as in the harness's 120-second waits.
	ctx, cancel := context.WithTimeout(t.Context(), 120*time.Second)
	defer cancel()
	oldID := "observer-retired-" + randomHex(t)
	firstID := "observer-restarted-first-" + randomHex(t)
	secondID := "observer-restarted-second-" + randomHex(t)
	entered := make(chan struct{})
	release := make(chan struct{})
	returned := make(chan struct{})
	unblock := sync.OnceFunc(func() { close(release) })
	var blockOnce sync.Once
	retire := client.OnExtensionHostStateChanged(func(sessionID string) {
		if sessionID == oldID {
			blockOnce.Do(func() {
				close(entered)
				<-release
				close(returned)
			})
		}
	})
	defer retire()
	defer func() {
		unblock()
		select {
		case <-entered:
			<-returned
		default:
		}
	}()
	initialize := func(sessionID string) {
		t.Helper()
		if _, err := client.CreateSession(ctx, &copilot.CreateSessionOptions{
			SessionID:             sessionID,
			WorkingDirectory:      fixture.WorkDir,
			ConfigDirectory:       fixture.HomeDir,
			EnableConfigDiscovery: copilot.Bool(false),
			Extensions:            copilot.SessionExtensionOptions{Enabled: copilot.Bool(false)},
			Permissions:           copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll},
		}); err != nil {
			t.Fatalf("Create real session %q: %v", sessionID, err)
		}
	}
	requireNoError(t, client.SetExtensionHostStateNotificationsEnabled(ctx, true), "Enable original connection notifications")
	initialize(oldID)
	select {
	case <-entered:
	case <-ctx.Done():
		t.Fatalf("Original observer did not enter: %v", ctx.Err())
	}
	requireNoError(t, client.Stop(), "Stop while original observer waits")
	requireNoError(t, client.Start(ctx), "Restart the same client")
	retire()
	retire()
	var trace []string
	var traceMux sync.Mutex
	seen := make(map[string]bool)
	completed := make(chan string, 2)
	var failures atomic.Int32
	unsubscribeFailure := client.OnExtensionHostStateChanged(func(sessionID string) {
		if sessionID == firstID || sessionID == secondID {
			failures.Add(1)
			panic("expected observer failure")
		}
	})
	defer unsubscribeFailure()
	unsubscribeFirst := client.OnExtensionHostStateChanged(func(sessionID string) {
		if sessionID != firstID && sessionID != secondID {
			return
		}
		traceMux.Lock()
		defer traceMux.Unlock()
		key := sessionID + ":first"
		if !seen[key] {
			seen[key] = true
			trace = append(trace, key)
		}
	})
	defer unsubscribeFirst()
	unsubscribeSecond := client.OnExtensionHostStateChanged(func(sessionID string) {
		if sessionID != firstID && sessionID != secondID {
			return
		}
		traceMux.Lock()
		defer traceMux.Unlock()
		key := sessionID + ":second"
		if !seen[key] {
			seen[key] = true
			trace = append(trace, key)
			completed <- sessionID
		}
	})
	defer unsubscribeSecond()
	pong, err := client.Ping(ctx, "restarted observer connection")
	requireNoError(t, err, "Ordinary RPC while retired observer waits")
	if pong.Message != "pong: restarted observer connection" {
		t.Fatalf("New connection ping: got %q", pong.Message)
	}
	requireNoError(t, client.SetExtensionHostStateNotificationsEnabled(ctx, true), "Enable replacement connection notifications")
	initialize(firstID)
	initialize(secondID)
	for _, want := range []string{firstID, secondID} {
		select {
		case got := <-completed:
			if got != want {
				t.Fatalf("New connection notification order: got %q, want %q", got, want)
			}
		case <-ctx.Done():
			t.Fatalf("New connection notification %q blocked behind the retired observer: %v", want, ctx.Err())
		}
	}
	traceMux.Lock()
	actual := strings.Join(trace, ",")
	traceMux.Unlock()
	want := strings.Join([]string{firstID + ":first", firstID + ":second", secondID + ":first", secondID + ":second"}, ",")
	if actual != want || failures.Load() < 2 {
		t.Fatalf("New connection order/isolation: trace=%q, want %q; failing observer calls=%d", actual, want, failures.Load())
	}
	select {
	case <-returned:
		t.Fatal("Retired observer returned before the new connection delivered notifications")
	default:
	}
	unblock()
	<-returned
	requireNoError(t, client.SetExtensionHostStateNotificationsEnabled(ctx, false), "Disable replacement connection notifications")
}

func TestExtensionStateObserverRetiresOnlyOneDuplicate(t *testing.T) {
	t.Parallel()
	fixture := testharness.NewTestContext(t)
	client := fixture.NewClient(func(options *copilot.ClientOptions) {
		options.Runtime = copilot.InProcessConnection{BaseDirectory: fixture.HomeDir}
	})
	stopClient := sync.OnceFunc(func() {
		if err := client.Stop(); err != nil {
			client.ForceStop()
			t.Errorf("Stop extension observer runtime: %v", err)
		}
	})
	t.Cleanup(stopClient)
	firstID := "observer-first-" + randomHex(t)
	disabledID := "observer-disabled-" + randomHex(t)
	reEnabledID := "observer-reenabled-" + randomHex(t)
	counts := map[string]*atomic.Int32{
		firstID: {}, disabledID: {}, reEnabledID: {},
	}
	var finished sync.Map

	entered := make(chan string, 1)
	release := make(chan struct{})
	var releaseOnce sync.Once
	unblock := func() { releaseOnce.Do(func() { close(release) }) }
	defer unblock()
	var blockOnce sync.Once
	unsubscribeBlocker := client.OnExtensionHostStateChanged(func(sessionID string) {
		if sessionID != firstID {
			return
		}
		blockOnce.Do(func() {
			entered <- sessionID
			<-release
		})
	})
	defer unsubscribeBlocker()
	handler := func(sessionID string) {
		if count := counts[sessionID]; count != nil {
			if _, delivered := finished.Load(sessionID); !delivered {
				count.Add(1)
			}
		}
	}
	retire := client.OnExtensionHostStateChanged(handler)
	defer retire()
	retained := client.OnExtensionHostStateChanged(handler)
	defer retained()
	type delivery struct {
		sessionID string
		returned  <-chan struct{}
	}
	completed := make(chan delivery, len(counts))
	unsubscribeSentinel := client.OnExtensionHostStateChanged(func(sessionID string) {
		if counts[sessionID] != nil {
			if _, delivered := finished.LoadOrStore(sessionID, true); !delivered {
				returned := make(chan struct{})
				defer close(returned)
				completed <- delivery{sessionID, returned}
			}
		}
	})
	defer unsubscribeSentinel()
	requireNoError(t, client.SetExtensionHostStateNotificationsEnabled(t.Context(), true), "Enable original controller notifications")

	initializeExtensionState := func(sessionID string) {
		t.Helper()
		if _, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{
			SessionID:             sessionID,
			WorkingDirectory:      fixture.WorkDir,
			ConfigDirectory:       fixture.HomeDir,
			EnableConfigDiscovery: copilot.Bool(false),
			Extensions:            copilot.SessionExtensionOptions{Enabled: copilot.Bool(false)},
			Permissions:           copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll},
		}); err != nil {
			t.Fatalf("Initialize canonical extension state for %q: %v", sessionID, err)
		}
	}
	initializeExtensionState(firstID)
	if got := <-entered; got != firstID {
		t.Fatalf("Blocker received session %q, want %q", got, firstID)
	}
	retire()
	retire()
	unblock()
	first := <-completed
	<-first.returned
	if first.sessionID != firstID {
		t.Fatalf("Sentinel received session %q, want %q", first.sessionID, firstID)
	}
	if got := counts[firstID].Load(); got != 1 {
		t.Fatalf("Queued duplicate delivery: got %d calls, want only the retained subscription", got)
	}

	requireNoError(t, client.SetExtensionHostStateNotificationsEnabled(t.Context(), false), "Disable original controller notifications")
	initializeExtensionState(disabledID)
	requireNoError(t, client.SetExtensionHostStateNotificationsEnabled(t.Context(), true), "Re-enable original controller notifications")
	initializeExtensionState(reEnabledID)
	last := <-completed
	<-last.returned
	if last.sessionID != reEnabledID {
		t.Fatalf("Re-enabled sentinel received session %q, want %q", last.sessionID, reEnabledID)
	}
	if disabled, reEnabled := counts[disabledID].Load(), counts[reEnabledID].Load(); disabled != 0 || reEnabled != 1 {
		t.Fatalf("Disable/re-enable delivery: got disabled=%d re-enabled=%d, want 0 and 1 after the delivery fence", disabled, reEnabled)
	}
	t.Logf("Extension state changed for session %s; only the retained duplicate ran", firstID)
	requireNoError(t, client.SetExtensionHostStateNotificationsEnabled(t.Context(), false), "Disable notifications before teardown")
	unsubscribeSentinel()
	retained()
	retire()
	unsubscribeBlocker()
	stopClient()

	readme, err := os.ReadFile(testharness.RepoPath("go", "README.md"))
	requireNoError(t, err)
	_, example, ok := strings.Cut(string(readme), "<!-- extension-state-observer-example -->")
	if !ok {
		t.Fatal("Missing executable extension observer example")
	}
	example, ok = strings.CutPrefix(strings.TrimLeft(example, " \t\r\n"), "```go\n")
	if !ok {
		t.Fatal("Missing extension observer example Go fence")
	}
	example, _, ok = strings.Cut(example, "\n```")
	if !ok {
		t.Fatal("Missing extension observer example closing fence")
	}
	exampleDir := t.TempDir()
	source := filepath.Join(exampleDir, "observer.go")
	requireNoError(t, os.WriteFile(source, []byte(example), 0600))
	executable := filepath.Join(exampleDir, "observer.exe")
	build := exec.CommandContext(t.Context(), "go", "build", "-o", executable, source)
	build.Dir = testharness.RepoPath("go")
	build.Env = fixture.Env()
	if output, err := build.CombinedOutput(); err != nil {
		t.Fatalf("Build README observer example: %v\n%s", err, output)
	}
	command := exec.CommandContext(t.Context(), executable, filepath.Join(exampleDir, "data"))
	command.Env = fixture.Env()
	output, err := command.CombinedOutput()
	if err != nil {
		t.Fatalf("Run README observer example: %v\n%s", err, output)
	}
	if !strings.Contains(string(output), "Extension state changed for session extension-state-example\n") {
		t.Fatalf("README example did not observe real extension state:\n%s", output)
	}
	t.Logf("README example output: %s", output)
}
