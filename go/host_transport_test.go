package copilot

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"strings"
	"sync"
	"sync/atomic"
	"testing"

	"github.com/microsoft/copilot-sdk/go/v2/internal/jsonrpc2"
	"github.com/microsoft/copilot-sdk/go/v2/rpc"
)

func TestExtensionStateNotificationRegistrationPreservesOtherCallbacks(t *testing.T) {
	client, server, _ := ahpFixture(t)
	var requests []bool
	server.SetRequestHandler("host.callbacks.registerApplication", func(raw json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		var flags map[string]bool
		if err := json.Unmarshal(raw, &flags); err != nil {
			return nil, &jsonrpc2.Error{Code: -32602, Message: err.Error()}
		}
		enabled, ok := flags["extensionHostStateChanged"]
		if !ok || len(flags) != 1 {
			return nil, &jsonrpc2.Error{Code: -32602, Message: "registration changed unrelated callbacks"}
		}
		requests = append(requests, enabled)
		if !enabled {
			return nil, &jsonrpc2.Error{Code: -32000, Message: "controller rejected"}
		}
		return []byte(`{}`), nil
	})
	requireNoError(t, client.SetExtensionHostStateNotificationsEnabled(t.Context(), true))
	err := client.SetExtensionHostStateNotificationsEnabled(t.Context(), false)
	var rpcErr *RPCError
	if !errors.As(err, &rpcErr) || rpcErr.Code != -32000 || rpcErr.Message != "controller rejected" {
		t.Fatalf("Expected original runtime rejection, got %v", err)
	}
	ctx, cancel := context.WithCancel(t.Context())
	cancel()
	if err := client.SetExtensionHostStateNotificationsEnabled(ctx, true); !errors.Is(err, context.Canceled) {
		t.Fatalf("Expected canceled admission, got %v", err)
	}
	if len(requests) != 2 || !requests[0] || requests[1] {
		t.Fatalf("Expected only enable and disable requests, got %v", requests)
	}
}

func TestExtensionObserverUnsubscribedDuringDeliveryIsSkipped(t *testing.T) {
	transport, server, _, peer := newRuntimeShutdownRpcPairWithPeer(t)
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent})
	client.client, client.RPC, client.state = transport, rpc.NewServerRPC(transport), stateConnected
	client.setupNotificationHandler()
	t.Cleanup(func() { client.ForceStop(); server.Stop() })
	entered := make(chan struct{})
	release := make(chan struct{})
	var releaseOnce sync.Once
	unblock := func() { releaseOnce.Do(func() { close(release) }) }
	defer unblock()
	var calls atomic.Int32
	handler := func(string) {
		if calls.Add(1) == 1 {
			close(entered)
			<-release
		}
	}
	first := client.OnExtensionHostStateChanged(handler)
	second := client.OnExtensionHostStateChanged(handler)
	third := client.OnExtensionHostStateChanged(handler)
	defer first()
	defer second()
	defer third()
	firstDelivered := make(chan struct{})
	unsubscribeFirstDelivery := client.OnExtensionHostStateChanged(func(sessionID string) {
		if sessionID == "changed" {
			close(firstDelivered)
		}
	})
	defer unsubscribeFirstDelivery()
	body := `{"jsonrpc":"2.0","method":"runtimeHost.extensionHostStateChanged","params":{"sessionId":"changed"}}`
	if _, err := fmt.Fprintf(peer, "Content-Length: %d\r\n\r\n%s", len(body), body); err != nil {
		t.Fatal(err)
	}
	awaitAhpTest(t, entered)
	first()
	second()
	third()
	retained := client.OnExtensionHostStateChanged(handler)
	defer retained()
	first()
	unblock()
	awaitAhpTest(t, firstDelivered)
	if got := calls.Load(); got != 1 {
		t.Fatalf("disposed subscriptions ran from the snapshot: got %d calls, want 1", got)
	}
	nextDelivered := make(chan struct{})
	unsubscribeNextDelivery := client.OnExtensionHostStateChanged(func(sessionID string) {
		if sessionID == "next" {
			close(nextDelivered)
		}
	})
	defer unsubscribeNextDelivery()
	body = `{"jsonrpc":"2.0","method":"runtimeHost.extensionHostStateChanged","params":{"sessionId":"next"}}`
	if _, err := fmt.Fprintf(peer, "Content-Length: %d\r\n\r\n%s", len(body), body); err != nil {
		t.Fatal(err)
	}
	awaitAhpTest(t, nextDelivered)
	if got := calls.Load(); got != 2 {
		t.Fatalf("the replacement subscription was removed: got %d calls, want 2", got)
	}
}

func TestExtensionObserverOnlyReceivesNotificationsQueuedAfterSubscription(t *testing.T) {
	transport, server, _, peer := newRuntimeShutdownRpcPairWithPeer(t)
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent})
	client.client, client.RPC, client.state = transport, rpc.NewServerRPC(transport), stateConnected
	client.setupNotificationHandler()
	t.Cleanup(func() { client.ForceStop(); server.Stop() })
	transport.SetRequestHandler("test.barrier", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		return []byte(`{}`), nil
	})
	entered := make(chan struct{})
	release := make(chan struct{})
	var releaseOnce sync.Once
	unblock := func() { releaseOnce.Do(func() { close(release) }) }
	defer unblock()
	var observed, lateObserved []string
	unsubscribe := client.OnExtensionHostStateChanged(func(sessionID string) {
		observed = append(observed, sessionID)
		if sessionID == "first" {
			close(entered)
			<-release
		}
	})
	defer unsubscribe()
	notify := func(sessionID string) {
		t.Helper()
		body := fmt.Sprintf(`{"jsonrpc":"2.0","method":"runtimeHost.extensionHostStateChanged","params":{"sessionId":%q}}`, sessionID)
		if _, err := fmt.Fprintf(peer, "Content-Length: %d\r\n\r\n%s", len(body), body); err != nil {
			t.Fatal(err)
		}
		if _, err := server.Request(t.Context(), "test.barrier", nil); err != nil {
			t.Fatal(err)
		}
	}
	notify("first")
	awaitAhpTest(t, entered)
	notify("second")
	lateUnsubscribe := client.OnExtensionHostStateChanged(func(sessionID string) {
		lateObserved = append(lateObserved, sessionID)
	})
	defer lateUnsubscribe()
	delivered := make(chan struct{})
	unsubscribeDelivery := client.OnExtensionHostStateChanged(func(sessionID string) {
		if sessionID == "third" {
			close(delivered)
		}
	})
	defer unsubscribeDelivery()
	notify("third")
	unblock()
	awaitAhpTest(t, delivered)
	if got := strings.Join(observed, ","); got != "first,second,third" {
		t.Fatalf("notification order: got %q", got)
	}
	if got := strings.Join(lateObserved, ","); got != "third" {
		t.Fatalf("late observer received old notifications: got %q, want third", got)
	}
}

func TestExtensionObserverCanRefreshStateInWireOrder(t *testing.T) {
	transport, server, _, peer := newRuntimeShutdownRpcPairWithPeer(t)
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent})
	client.client, client.RPC, client.state = transport, rpc.NewServerRPC(transport), stateConnected
	client.setupNotificationHandler()
	t.Cleanup(func() { client.ForceStop(); server.Stop() })
	server.SetRequestHandler("session.extensions.getHostState", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		return []byte(`{}`), nil
	})
	type observation struct {
		sessionID string
		err       error
	}
	observed := make(chan observation, 2)
	ctx, cancel := context.WithCancel(t.Context())
	defer cancel()
	unsubscribe := client.OnExtensionHostStateChanged(func(sessionID string) {
		_, err := client.client.Request(ctx, "session.extensions.getHostState", map[string]string{"sessionId": sessionID})
		observed <- observation{sessionID, err}
	})
	defer unsubscribe()
	sent := make(chan error, 1)
	go func() {
		var frames strings.Builder
		for _, sessionID := range []string{"first", "second"} {
			body := fmt.Sprintf(`{"jsonrpc":"2.0","method":"runtimeHost.extensionHostStateChanged","params":{"sessionId":%q}}`, sessionID)
			fmt.Fprintf(&frames, "Content-Length: %d\r\n\r\n%s", len(body), body)
		}
		// One net.Pipe write keeps both notifications ahead of any reentrant reply's header and body.
		_, err := io.WriteString(peer, frames.String())
		sent <- err
	}()
	for _, sessionID := range []string{"first", "second"} {
		result := awaitAhpTest(t, observed)
		if result.sessionID != sessionID || result.err != nil {
			t.Fatalf("expected refresh for %s, got %+v", sessionID, result)
		}
	}
	requireNoError(t, awaitAhpTest(t, sent))
}

func TestExtensionObserverDiscardsRetiredConnectionQueue(t *testing.T) {
	transport, server, _, peer := newRuntimeShutdownRpcPairWithPeer(t)
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent})
	client.client, client.RPC, client.state = transport, rpc.NewServerRPC(transport), stateConnected
	client.setupNotificationHandler()
	t.Cleanup(func() { client.ForceStop(); server.Stop() })
	entered := make(chan struct{})
	release := make(chan struct{})
	var releaseOnce sync.Once
	unblock := func() { releaseOnce.Do(func() { close(release) }) }
	defer unblock()
	observed := make(chan string, 3)
	unsubscribe := client.OnExtensionHostStateChanged(func(sessionID string) {
		if sessionID == "first" {
			close(entered)
			<-release
		}
		observed <- sessionID
	})
	defer unsubscribe()
	notify := func(writer io.Writer, sessionID string) {
		t.Helper()
		body := fmt.Sprintf(`{"jsonrpc":"2.0","method":"runtimeHost.extensionHostStateChanged","params":{"sessionId":%q}}`, sessionID)
		if _, err := fmt.Fprintf(writer, "Content-Length: %d\r\n\r\n%s", len(body), body); err != nil {
			t.Fatal(err)
		}
	}
	transport.SetRequestHandler("test.barrier", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		return []byte(`{}`), nil
	})
	notify(peer, "first")
	awaitAhpTest(t, entered)
	notify(peer, "stale")
	if _, err := server.Request(t.Context(), "test.barrier", nil); err != nil {
		t.Fatal(err)
	}
	client.ForceStop()
	replacement, replacementServer, _, replacementPeer := newRuntimeShutdownRpcPairWithPeer(t)
	t.Cleanup(replacementServer.Stop)
	client.client, client.RPC, client.state = replacement, rpc.NewServerRPC(replacement), stateConnected
	client.setupNotificationHandler()
	notify(replacementPeer, "new")
	if next := awaitAhpTest(t, observed); next != "new" {
		t.Fatalf("expected new connection notification while the retired callback is held, got %q", next)
	}
	unblock()
	if first := awaitAhpTest(t, observed); first != "first" {
		t.Fatalf("expected admitted first observer, got %q", first)
	}
}

func TestTypedHostTransportStartCleansUpLateSuccess(t *testing.T) {
	for _, failCleanup := range []bool{false, true} {
		t.Run(map[bool]string{false: "success", true: "cleanup-error"}[failCleanup], func(t *testing.T) {
			client, server, _ := ahpFixture(t)
			entered := make(chan struct{}, 1)
			release := make(chan struct{})
			var releaseOnce sync.Once
			unblock := func() { releaseOnce.Do(func() { close(release) }) }
			t.Cleanup(unblock)
			stopped := make(chan string, 1)
			server.SetRequestHandler("host.transports.start", jsonrpc2.RequestHandlerFor(func(*rpc.HostTransportStartRequest) (*rpc.HostTransportsStartResult, *jsonrpc2.Error) {
				entered <- struct{}{}
				<-release
				return &rpc.HostTransportsStartResult{TransportID: "only-the-new-listener"}, nil
			}))
			server.SetRequestHandler("host.transports.stop", jsonrpc2.RequestHandlerFor(func(params *rpc.HostTransportRequest) (map[string]any, *jsonrpc2.Error) {
				stopped <- params.TransportID
				if failCleanup {
					return nil, &jsonrpc2.Error{Code: -32000, Message: "listener cleanup failed"}
				}
				return map[string]any{}, nil
			}))
			ctx, cancel := context.WithCancel(t.Context())
			defer cancel()
			done := make(chan error, 1)
			go func() {
				_, err := client.RPC.Host.Transports().Start(ctx, &rpc.HostTransportStartRequest{
					Protocol: rpc.HostTransportProtocolJSONRPC, Transport: rpc.HostTransportKindTCP,
				})
				done <- err
			}()
			awaitAhpTest(t, entered)
			cancel()
			unblock()
			if id := awaitAhpTest(t, stopped); id != "only-the-new-listener" {
				t.Fatalf("stopped the wrong listener: %q", id)
			}
			err := awaitAhpTest(t, done)
			if errors.Is(err, context.Canceled) == failCleanup {
				t.Fatalf("cancellation classification = %v, cleanup failed = %v: %v", errors.Is(err, context.Canceled), failCleanup, err)
			}
			if failCleanup && !strings.Contains(err.Error(), "listener cleanup failed") {
				t.Fatalf("lost cleanup failure: %v", err)
			}
		})
	}
}

func TestTypedHostTransportStartClassifiesCancellationAcknowledgement(t *testing.T) {
	for _, test := range []struct {
		name     string
		response *jsonrpc2.Error
		canceled bool
	}{
		{"clean", &jsonrpc2.Error{Code: -32800, Message: "Request cancelled"}, true},
		{"cleanup-message", &jsonrpc2.Error{Code: -32800, Message: "Request cancelled: listener cleanup failed"}, false},
		{"cleanup-data", &jsonrpc2.Error{Code: -32800, Message: "Request cancelled", Data: json.RawMessage(`{"cleanupError":"listener cleanup failed"}`)}, false},
		{"startup-error", &jsonrpc2.Error{Code: -32000, Message: "listener startup failed"}, false},
	} {
		t.Run(test.name, func(t *testing.T) {
			client, server, _ := ahpFixture(t)
			entered := make(chan struct{}, 1)
			release := make(chan struct{})
			var releaseOnce sync.Once
			unblock := func() { releaseOnce.Do(func() { close(release) }) }
			t.Cleanup(unblock)
			server.SetRequestHandler("host.transports.start", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				entered <- struct{}{}
				<-release
				return nil, test.response
			})
			ctx, cancel := context.WithCancel(t.Context())
			defer cancel()
			done := make(chan error, 1)
			go func() {
				_, err := client.RPC.Host.Transports().Start(ctx, &rpc.HostTransportStartRequest{
					Protocol: rpc.HostTransportProtocolJSONRPC, Transport: rpc.HostTransportKindTCP,
				})
				done <- err
			}()
			awaitAhpTest(t, entered)
			cancel()
			unblock()
			err := awaitAhpTest(t, done)
			if errors.Is(err, context.Canceled) != test.canceled {
				t.Fatalf("cancellation classification = %v, want %v: %v", errors.Is(err, context.Canceled), test.canceled, err)
			}
			if !test.canceled {
				var rpcErr *jsonrpc2.Error
				if !errors.As(err, &rpcErr) || rpcErr.Code != test.response.Code || rpcErr.Message != test.response.Message || string(rpcErr.Data) != string(test.response.Data) {
					t.Fatalf("lost startup or cleanup failure: %v, want %+v", err, test.response)
				}
			}
		})
	}
}
