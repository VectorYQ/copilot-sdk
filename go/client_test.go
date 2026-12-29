// Copyright (c) Microsoft Corporation. All rights reserved.

package copilot

import (
	"bufio"
	"bytes"
	"context"
	"crypto/sha256"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net"
	"os"
	"os/exec"
	"path/filepath"
	"reflect"
	"runtime"
	"slices"
	"strconv"
	"strings"
	"sync"
	"sync/atomic"
	"testing"
	"testing/synctest"
	"time"

	"github.com/microsoft/copilot-sdk/go/v2/internal/embeddedcli"
	"github.com/microsoft/copilot-sdk/go/v2/internal/jsonrpc2"
	"github.com/microsoft/copilot-sdk/go/v2/internal/truncbuffer"
	"github.com/microsoft/copilot-sdk/go/v2/rpc"
)

// This file is for unit tests. Where relevant, prefer to add e2e tests in e2e/*.test.go instead

func TestClientReconnectsAfterTransportLoss(t *testing.T) {
	for _, action := range []string{"start", "create"} {
		t.Run(action, func(t *testing.T) {
			listener, err := net.ListenTCP("tcp", &net.TCPAddr{IP: net.IPv4(127, 0, 0, 1)})
			requireNoError(t, err)
			t.Cleanup(func() { listener.Close() })
			oldSession, _ := newSetToolsTestSession(t)
			oldSession.client.Stop()
			client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: TCPConnection{Host: "127.0.0.1", Port: listener.Addr().(*net.TCPAddr).Port}})
			client.client = oldSession.client
			if action == "start" {
				client.state = stateConnected
			}
			t.Cleanup(client.ForceStop)
			ctx, cancel := context.WithTimeout(t.Context(), 5*time.Second)
			defer cancel()
			completed := make(chan error, 1)
			go func() {
				if action == "start" {
					completed <- client.Start(ctx)
				} else {
					_, err := client.CreateSession(ctx, &CreateSessionOptions{SessionID: "reconnected"})
					completed <- err
				}
			}()
			requireNoError(t, listener.SetDeadline(time.Now().Add(5*time.Second)))
			conn, err := listener.Accept()
			if err != nil {
				t.Fatal("client did not reconnect:", err)
			}
			t.Cleanup(func() { conn.Close() })
			peer := &installationConfirmationPeer{t: t, conn: conn, reader: bufio.NewReader(conn)}
			connect := peer.readMessage()
			if connect.Method != "connect" {
				t.Fatalf("first request = %q, want connect", connect.Method)
			}
			peer.write(map[string]any{"jsonrpc": "2.0", "id": connect.ID, "result": map[string]any{
				"ok": true, "protocolVersion": SDKProtocolVersion, "version": "test",
			}})
			if action == "create" {
				create := peer.readMessage()
				if create.Method != "session.create" {
					t.Fatalf("request = %q, want session.create", create.Method)
				}
				peer.write(map[string]any{"jsonrpc": "2.0", "id": create.ID, "result": map[string]any{"sessionId": "reconnected"}})
			}
			select {
			case err := <-completed:
				if err != nil {
					t.Fatal("request after reconnect:", err)
				}
			case <-ctx.Done():
				t.Fatal("request did not finish:", ctx.Err())
			}
		})
	}
}

func TestClientStartAfterTransportLossRetiresLostSessions(t *testing.T) {
	listener, err := net.ListenTCP("tcp", &net.TCPAddr{IP: net.IPv4(127, 0, 0, 1)})
	requireNoError(t, err)
	t.Cleanup(func() { listener.Close() })
	clientConn, serverConn := net.Pipe()
	t.Cleanup(func() {
		clientConn.Close()
		serverConn.Close()
	})
	lostTransport := jsonrpc2.NewClient(clientConn, clientConn)
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: TCPConnection{Host: "127.0.0.1", Port: listener.Addr().(*net.TCPAddr).Port}})
	t.Cleanup(client.ForceStop)
	client.client, client.RPC, client.state = lostTransport, rpc.NewServerRPC(lostTransport), stateConnected
	client.setupNotificationHandler()
	lostTransport.Start()
	lostPeer := &installationConfirmationPeer{t: t, conn: serverConn, reader: bufio.NewReader(serverConn)}
	session := newSession("lost-session", lostTransport, "", false)
	client.sessionsMux.Lock()
	client.sessions[session.SessionID] = session
	client.sessionsMux.Unlock()

	// A runtime without session.sendAndWait leaves SendAndWait waiting for the
	// idle event, which the lost connection never delivers.
	waitDone := make(chan error, 1)
	go func() {
		_, err := session.SendAndWait(t.Context(), MessageOptions{Prompt: "hello"})
		waitDone <- err
	}()
	completion := lostPeer.readMessage()
	if completion.Method != "session.sendAndWait" {
		t.Fatalf("request = %q, want session.sendAndWait", completion.Method)
	}
	lostPeer.write(map[string]any{"jsonrpc": "2.0", "id": completion.ID, "error": map[string]any{
		"code": jsonrpc2.ErrMethodNotFound.Code, "message": "method not found",
	}})
	send := lostPeer.readMessage()
	if send.Method != "session.send" {
		t.Fatalf("request = %q, want session.send", send.Method)
	}
	lostPeer.write(map[string]any{"jsonrpc": "2.0", "id": send.ID, "result": map[string]any{"messageId": "message-1"}})
	serverConn.Close()
	select {
	case <-lostTransport.ConnectionClosed():
	case <-time.After(5 * time.Second):
		t.Fatal("transport did not observe the lost connection")
	}

	ctx, cancel := context.WithTimeout(t.Context(), 5*time.Second)
	defer cancel()
	started := make(chan error, 1)
	go func() { started <- client.Start(ctx) }()
	requireNoError(t, listener.SetDeadline(time.Now().Add(5*time.Second)))
	conn, err := listener.Accept()
	if err != nil {
		t.Fatal("client did not reconnect:", err)
	}
	t.Cleanup(func() { conn.Close() })
	peer := &installationConfirmationPeer{t: t, conn: conn, reader: bufio.NewReader(conn)}
	connect := peer.readMessage()
	if connect.Method != "connect" {
		t.Fatalf("first request = %q, want connect", connect.Method)
	}
	peer.write(map[string]any{"jsonrpc": "2.0", "id": connect.ID, "result": map[string]any{
		"ok": true, "protocolVersion": SDKProtocolVersion, "version": "test",
	}})
	if err := <-started; err != nil {
		t.Fatal("Start after transport loss:", err)
	}

	client.sessionsMux.Lock()
	_, resident := client.sessions[session.SessionID]
	client.sessionsMux.Unlock()
	if resident {
		t.Error("Start kept the lost connection's session")
	}
	select {
	case <-session.eventDone:
	default:
		t.Error("Start left the lost connection's session processing events")
	}
	select {
	case err := <-waitDone:
		if err == nil || !strings.Contains(err.Error(), "session closed before response completed") {
			t.Fatalf("SendAndWait error = %v, want session closed before response completed", err)
		}
	case <-time.After(5 * time.Second):
		t.Fatal("SendAndWait on the lost session was still waiting after Start reconnected")
	}
}

func TestClientForceStopEndsStartWaitingForExternalServer(t *testing.T) {
	listener, err := net.ListenTCP("tcp", &net.TCPAddr{IP: net.IPv4(127, 0, 0, 1)})
	requireNoError(t, err)
	t.Cleanup(func() { listener.Close() })
	requireNoError(t, listener.SetDeadline(time.Now().Add(5*time.Second)))
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: TCPConnection{Host: "127.0.0.1", Port: listener.Addr().(*net.TCPAddr).Port}})
	t.Cleanup(client.ForceStop)
	accept := func() (*installationConfirmationPeer, installationConfirmationMessage) {
		t.Helper()
		conn, err := listener.Accept()
		if err != nil {
			t.Fatal("client did not connect:", err)
		}
		t.Cleanup(func() { conn.Close() })
		peer := &installationConfirmationPeer{t: t, conn: conn, reader: bufio.NewReader(conn)}
		connect := peer.readMessage()
		if connect.Method != "connect" {
			t.Fatalf("first request = %q, want connect", connect.Method)
		}
		return peer, connect
	}

	// The server never answers connect, and the caller's context never ends.
	started := make(chan error, 1)
	go func() { started <- client.Start(context.Background()) }()
	accept()
	stopped := make(chan struct{})
	go func() {
		client.ForceStop()
		close(stopped)
	}()
	select {
	case <-stopped:
	case <-time.After(5 * time.Second):
		t.Fatal("ForceStop waited for a Start blocked on the connect handshake")
	}
	select {
	case err := <-started:
		if !errors.Is(err, context.Canceled) {
			t.Fatalf("Start error = %v, want context.Canceled", err)
		}
	case <-time.After(5 * time.Second):
		t.Fatal("Start was still waiting for the connect handshake after ForceStop")
	}

	restarted := make(chan error, 1)
	go func() { restarted <- client.Start(t.Context()) }()
	peer, connect := accept()
	peer.write(map[string]any{"jsonrpc": "2.0", "id": connect.ID, "result": map[string]any{
		"ok": true, "protocolVersion": SDKProtocolVersion, "version": "test",
	}})
	select {
	case err := <-restarted:
		if err != nil {
			t.Fatal("Start after ForceStop:", err)
		}
	case <-time.After(5 * time.Second):
		t.Fatal("Start after ForceStop did not finish")
	}
}

func TestClientStartFailsWhileForceStopWaitsForIt(t *testing.T) {
	listener, err := net.ListenTCP("tcp", &net.TCPAddr{IP: net.IPv4(127, 0, 0, 1)})
	requireNoError(t, err)
	t.Cleanup(func() { listener.Close() })
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: TCPConnection{Host: "127.0.0.1", Port: listener.Addr().(*net.TCPAddr).Port}})
	t.Cleanup(client.ForceStop)

	// A ForceStop that found no Start in progress, because Start had not yet
	// published it, is waiting for startStopMux. Start must end itself rather
	// than wait for a server that never answers.
	client.pendingForceStops.Add(1)
	ctx, cancel := context.WithTimeout(t.Context(), 5*time.Second)
	defer cancel()
	err = client.Start(ctx)
	client.pendingForceStops.Add(-1)
	if !errors.Is(err, context.Canceled) {
		t.Fatalf("Start error = %v, want context.Canceled", err)
	}
}

// TestClientExitingRuntimeProcess stands in for a runtime that publishes a
// session lifecycle notification and exits when the next request arrives,
// without answering it.
func TestClientExitingRuntimeProcess(t *testing.T) {
	if os.Getenv("GO_WANT_EXITING_RUNTIME") != "1" {
		return
	}
	notification, _ := json.Marshal(map[string]any{"jsonrpc": "2.0", "method": "session.lifecycle", "params": map[string]any{
		"type": "session.updated", "sessionId": "lifecycle-session",
	}})
	fmt.Fprintf(os.Stdout, "Content-Length: %d\r\n\r\n%s", len(notification), notification)
	// Read the whole request before exiting: the client writes its header and
	// body separately, and exiting between them fails the write with a broken
	// pipe instead of the request with the runtime's exit.
	_, _ = readTestJSONRPCFrame(os.Stdin)
	os.Exit(3)
}

// connectRuntimeProcess connects client over stdio to the test binary running
// helperTest, as Start does for a runtime it spawns.
func connectRuntimeProcess(t *testing.T, client *Client, helperTest, env string) *jsonrpc2.Client {
	t.Helper()
	process := exec.Command(os.Args[0], "-test.run=^"+helperTest+"$")
	process.Env = append(os.Environ(), env)
	stdin, err := process.StdinPipe()
	requireNoError(t, err)
	stdout, err := process.StdoutPipe()
	requireNoError(t, err)
	requireNoError(t, process.Start())
	client.process = process
	client.processStdin = stdin
	client.monitorProcess()
	done := client.processDone
	t.Cleanup(func() {
		process.Process.Kill()
		<-done
	})
	transport := jsonrpc2.NewClient(stdin, stdout)
	transport.SetProcessDone(client.processDone, client.processErrorPtr, 0)
	client.client, client.RPC, client.internalRPC = transport, rpc.NewServerRPC(transport), rpc.NewInternalServerRPC(transport)
	client.setupNotificationHandler()
	transport.Start()
	client.state = stateConnected
	return transport
}

func TestClientStartAfterRuntimeExitReconnectsWhileReaderIsBusy(t *testing.T) {
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: SpawnedStdioConnection{Path: filepath.Join(t.TempDir(), "missing-runtime")}})
	t.Cleanup(client.ForceStop)
	release := make(chan struct{})
	var releaseOnce sync.Once
	releaseListener := func() { releaseOnce.Do(func() { close(release) }) }
	// Cleanups run last-in first-out, so the listener is released before ForceStop joins the reader.
	t.Cleanup(releaseListener)
	listening := make(chan struct{}, 1)
	client.On(func(SessionLifecycleEvent) {
		select {
		case listening <- struct{}{}:
		default:
		}
		<-release
	})
	transport := connectRuntimeProcess(t, client, "TestClientExitingRuntimeProcess", "GO_WANT_EXITING_RUNTIME=1")

	ctx, cancel := context.WithTimeout(t.Context(), 10*time.Second)
	defer cancel()
	select {
	case <-listening:
	case <-ctx.Done():
		t.Fatal("the lifecycle listener did not run")
	}
	// The runtime exits on this request. The reader is still in the listener,
	// so the request fails with the exit before the connection closes.
	if _, err := client.Ping(ctx, ""); err == nil || !strings.Contains(err.Error(), "exit status 3") {
		t.Fatalf("Ping error = %v, want the runtime's exit status", err)
	}
	select {
	case <-transport.ConnectionClosed():
		t.Fatal("the connection closed while the reader was in the listener")
	default:
	}

	started := make(chan error, 1)
	go func() { started <- client.Start(ctx) }()
	ticker := time.NewTicker(time.Millisecond)
	defer ticker.Stop()
	var startErr error
wait:
	for {
		select {
		case startErr = <-started:
			break wait
		case <-ticker.C:
			// Keep the reader busy until Start has retired the exited runtime,
			// so Start cannot rely on the connection closing first.
			if client.osProcess.Load() == nil {
				releaseListener()
			}
		case <-ctx.Done():
			t.Fatal("Start did not return:", ctx.Err())
		}
	}
	if startErr == nil {
		t.Fatal("Start returned nil without starting a new runtime after the runtime exited")
	}
	if !strings.Contains(startErr.Error(), "missing-runtime") {
		t.Fatalf("Start error = %v, want the replacement runtime's start error", startErr)
	}
	// Start does not wait for the reader, which closes the exited runtime's
	// connection once the listener returns.
	releaseListener()
	select {
	case <-transport.ConnectionClosed():
	case <-ctx.Done():
		t.Error("Start kept the exited runtime's connection open")
	}
}

func TestClientStartFromALifecycleListenerAfterRuntimeExit(t *testing.T) {
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: SpawnedStdioConnection{Path: filepath.Join(t.TempDir(), "missing-runtime")}})
	t.Cleanup(client.ForceStop)
	ctx, cancel := context.WithTimeout(t.Context(), 10*time.Second)
	defer cancel()
	listening := make(chan struct{})
	pinged := make(chan struct{})
	started := make(chan error, 1)
	var transport *jsonrpc2.Client
	var once sync.Once
	client.On(func(SessionLifecycleEvent) {
		once.Do(func() {
			close(listening)
			select {
			case <-pinged:
			case <-ctx.Done():
				return
			}
			// The listener runs on the connection's reader, so Start must not
			// wait for the reader to finish.
			err := client.Start(context.Background())
			select {
			case <-transport.ConnectionClosed():
			default:
				t.Error("Start left the exited runtime's connection open while its reader was busy")
			}
			started <- err
		})
	})
	transport = connectRuntimeProcess(t, client, "TestClientExitingRuntimeProcess", "GO_WANT_EXITING_RUNTIME=1")
	// Wait until the reader has the notification: the runtime exits on the
	// next request, and an unread notification is lost with its output.
	select {
	case <-listening:
	case <-ctx.Done():
		t.Fatal("the lifecycle listener did not run")
	}

	if _, err := client.Ping(ctx, ""); err == nil || !strings.Contains(err.Error(), "exit status 3") {
		t.Fatalf("Ping error = %v, want the runtime's exit status", err)
	}
	close(pinged)
	select {
	case err := <-started:
		if err == nil || !strings.Contains(err.Error(), "missing-runtime") {
			t.Fatalf("Start error = %v, want the replacement runtime's start error", err)
		}
	case <-ctx.Done():
		t.Fatal("Start called from a lifecycle listener did not return")
	}
}

func TestClientStartKeepsTheConnectionToARunningRuntime(t *testing.T) {
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: SpawnedStdioConnection{Path: filepath.Join(t.TempDir(), "missing-runtime")}})
	t.Cleanup(client.ForceStop)
	transport := connectRuntimeProcess(t, client, "TestClientReconnectOwnerProcess", "GO_WANT_RECONNECT_OWNER=1")

	if err := client.Start(t.Context()); err != nil {
		t.Fatal("Start on a connected client:", err)
	}
	if client.client != transport {
		t.Error("Start replaced the connection to a running runtime")
	}
	select {
	case <-client.processDone:
		t.Error("Start stopped a running runtime")
	default:
	}
}

type reconnectOwnerHost struct {
	inProcessHost
	disposed bool
}

func (h *reconnectOwnerHost) Dispose() { h.disposed = true }

func TestClientReconnectOwnerProcess(t *testing.T) {
	if os.Getenv("GO_WANT_RECONNECT_OWNER") != "1" {
		return
	}
	_, _ = io.Copy(io.Discard, os.Stdin)
	os.Exit(0)
}

func TestClientReconnectRetiresPreviousOwnerBeforeStarting(t *testing.T) {
	for _, owner := range []string{"process", "exited process", "released process", "ffi"} {
		t.Run(owner, func(t *testing.T) {
			client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: SpawnedStdioConnection{Path: filepath.Join(t.TempDir(), "missing-runtime")}})
			t.Cleanup(client.ForceStop)
			oldSession, _ := newSetToolsTestSession(t)
			oldSession.client.Stop()
			client.client = oldSession.client
			client.state = stateConnected
			var processDone <-chan struct{}
			host := &reconnectOwnerHost{}
			if owner == "ffi" {
				client.ffiHost = host
			} else {
				process := exec.Command(os.Args[0], "-test.run=^TestClientReconnectOwnerProcess$")
				process.Env = append(os.Environ(), "GO_WANT_RECONNECT_OWNER=1")
				stdin, err := process.StdinPipe()
				requireNoError(t, err)
				t.Cleanup(func() { stdin.Close() })
				requireNoError(t, process.Start())
				client.process = process
				client.processStdin = stdin
				client.monitorProcess()
				processDone = client.processDone
				t.Cleanup(func() {
					process.Process.Kill()
					<-processDone
				})
				if owner == "exited process" || owner == "released process" {
					var released *os.Process
					if owner == "released process" {
						released, err = os.FindProcess(process.Process.Pid)
						requireNoError(t, err)
					}
					stdin.Close()
					<-processDone
					if released != nil {
						requireNoError(t, released.Release())
						client.osProcess.Store(released)
					}
				}
			}

			if err := client.Start(t.Context()); err == nil || !strings.Contains(err.Error(), "missing-runtime") {
				t.Fatalf("Start error = %v, want the replacement executable error", err)
			}
			if owner == "ffi" {
				if !host.disposed || client.ffiHost != nil {
					t.Fatal("Start did not dispose the previous FFI host")
				}
			} else {
				select {
				case <-processDone:
				default:
					t.Fatal("Start did not reap the previous process")
				}
				if client.osProcess.Load() != nil {
					t.Fatal("Start retained the previous process owner")
				}
			}
		})
	}
}

func TestClientReconnectRetainsOwnerAfterKillFailure(t *testing.T) {
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent})
	t.Cleanup(client.ForceStop)
	process := exec.Command(os.Args[0], "-test.run=^TestClientReconnectOwnerProcess$")
	process.Env = append(os.Environ(), "GO_WANT_RECONNECT_OWNER=1")
	stdin, err := process.StdinPipe()
	requireNoError(t, err)
	t.Cleanup(func() { stdin.Close() })
	requireNoError(t, process.Start())
	client.process = process
	client.monitorProcess()
	done := client.processDone
	t.Cleanup(func() {
		process.Process.Kill()
		<-done
	})
	released, err := os.FindProcess(process.Process.Pid)
	requireNoError(t, err)
	requireNoError(t, released.Release())
	client.osProcess.Store(released)

	for attempt := 1; attempt <= 2; attempt++ {
		if err := client.killProcess(); err == nil {
			t.Fatalf("kill attempt %d reported success with a released handle", attempt)
		}
		select {
		case <-done:
			t.Fatal("the runtime exited before retirement could be retried")
		default:
		}
	}
}

func TestGetStatusResponseHostDiagnostics(t *testing.T) {
	for _, state := range []string{"", "pending", "enabled", "disabled"} {
		t.Run(state, func(t *testing.T) {
			payload := `{"version":"1.2.3","protocolVersion":2}`
			if state != "" {
				payload = fmt.Sprintf(`{"version":"1.2.3","protocolVersion":2,"hostDiagnostics":{"errorReporting":%q}}`, state)
			}
			var response GetStatusResponse
			requireNoError(t, json.Unmarshal([]byte(payload), &response))
			if response.Version != "1.2.3" || response.ProtocolVersion != 2 {
				t.Fatalf("status version fields = %s, %d", response.Version, response.ProtocolVersion)
			}
			if (response.HostDiagnostics == nil) != (state == "") {
				t.Fatalf("host diagnostics = %+v, state = %q", response.HostDiagnostics, state)
			}
			encoded, err := json.Marshal(response)
			requireNoError(t, err)
			if string(encoded) != payload {
				t.Fatalf("status round trip = %s, want %s", encoded, payload)
			}
		})
	}
}

func TestResolveRuntimeExecutable(t *testing.T) {
	t.Run("managed launch requires bundled runtime pair", func(t *testing.T) {
		_, err := resolveRuntimeExecutable("", "")
		if err == nil {
			t.Fatal("expected missing managed runtime error")
		}
		for _, want := range []string{
			"copilot-runtime and adjacent runtime.node",
			"go get -tool github.com/microsoft/copilot-sdk/go/v2/cmd/bundler",
			"go tool bundler",
			"COPILOT_CLI_PATH",
		} {
			if !strings.Contains(err.Error(), want) {
				t.Errorf("missing managed runtime error %q does not mention %q", err, want)
			}
		}
	})

	t.Run("explicit path does not require bundled runtime pair", func(t *testing.T) {
		path, err := resolveRuntimeExecutable("/explicit/copilot", "")
		requireNoError(t, err)
		if path != "/explicit/copilot" {
			t.Fatalf("resolveRuntimeExecutable() = %q", path)
		}
	})

	t.Run("managed launch selects bundled wrapper", func(t *testing.T) {
		path, err := resolveRuntimeExecutable("", "/bundle/copilot-runtime")
		requireNoError(t, err)
		if path != "/bundle/copilot-runtime" {
			t.Fatalf("resolveRuntimeExecutable() = %q", path)
		}
	})
}

func TestClientEmbeddedInstallFailure(t *testing.T) {
	const childKey = "COPILOT_SDK_TEST_INSTALL_FAILURE"
	if os.Getenv(childKey) != "1" {
		cmd := exec.Command(os.Args[0], "-test.run=^TestClientEmbeddedInstallFailure$")
		cmd.Env = setEnvValue(os.Environ(), childKey, "1")
		if output, err := cmd.CombinedOutput(); err != nil {
			t.Fatalf("isolated embedded-cache test: %v\n%s", err, output)
		}
		return
	}

	t.Setenv("COPILOT_CLI_PATH", "")
	tempDir := t.TempDir()
	blockedDir := filepath.Join(tempDir, "not-a-directory")
	requireNoError(t, os.WriteFile(blockedDir, []byte("block installation"), 0600))
	cli, wrapper, node := []byte("cli"), []byte("wrapper"), []byte("node")
	cliHash, wrapperHash, nodeHash := sha256.Sum256(cli), sha256.Sum256(wrapper), sha256.Sum256(node)
	embeddedcli.Setup(embeddedcli.Config{
		Cli:                   bytes.NewReader(cli),
		CliHash:               cliHash[:],
		RuntimeExecutable:     bytes.NewReader(wrapper),
		RuntimeExecutableHash: wrapperHash[:],
		RuntimeNode:           bytes.NewReader(node),
		RuntimeNodeHash:       nodeHash[:],
		Directory:             blockedDir,
	})
	for name, connection := range map[string]RuntimeConnection{
		"managed":   SpawnedStdioConnection{},
		"inprocess": InProcessConnection{},
	} {
		t.Run(name, func(t *testing.T) {
			client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: connection})
			err := client.Start(context.Background())
			want := "creating install directory"
			if name == "inprocess" && !inProcessAvailable {
				want = "in-process transport unavailable"
			}
			if err == nil || !strings.Contains(err.Error(), want) {
				t.Fatalf("Start must expose %q, got %v", want, err)
			}
		})
	}
}

func TestClient_TCPConnections(t *testing.T) {
	// Hostnames, IPv4, unbracketed IPv6 (including zones) and a host literally named "https" are accepted.
	for _, tc := range []struct {
		host string
		port int
	}{{"localhost", 8080}, {"127.0.0.1", 9000}, {"::1", 9000}, {"fe80::1%Ethernet 2", 9000}, {"https", 9000}} {
		t.Run("connects to "+tc.host, func(t *testing.T) {
			client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: TCPConnection{Host: tc.host, Port: tc.port}})
			if client.RuntimePort() != tc.port || client.actualHost != tc.host || !client.isExternalServer {
				t.Errorf("Expected external %s:%d, got %s:%d (external=%v)", tc.host, tc.port, client.actualHost, client.RuntimePort(), client.isExternalServer)
			}
		})
	}

	const invalidHost = "TCPConnection Host must be a hostname or IP address without a scheme, port, or path"
	for _, tc := range []struct {
		name string
		conn TCPConnection
		want any // nil accepts any panic
	}{
		{"port too high", TCPConnection{Host: "localhost", Port: 99999}, nil},
		{"port zero", TCPConnection{Host: "localhost", Port: 0}, nil},
		{"port negative", TCPConnection{Host: "localhost", Port: -1}, nil},
		{"no host or port", TCPConnection{}, nil},
		{"host empty", TCPConnection{Host: "", Port: 9000}, invalidHost},
		{"host blank", TCPConnection{Host: " ", Port: 9000}, invalidHost},
		{"host http scheme", TCPConnection{Host: "http://localhost", Port: 9000}, invalidHost},
		{"host https scheme", TCPConnection{Host: "https://localhost", Port: 9000}, invalidHost},
		{"host with port", TCPConnection{Host: "localhost:9000", Port: 9000}, invalidHost},
		{"host with path", TCPConnection{Host: "localhost/path", Port: 9000}, invalidHost},
		{"bracketed IPv6", TCPConnection{Host: "[::1]", Port: 9000}, invalidHost},
		{"bracketed non-IPv6", TCPConnection{Host: "[not-ipv6]", Port: 9000}, invalidHost},
	} {
		t.Run("panics for "+tc.name, func(t *testing.T) {
			r := recoverPanic(func() { NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: tc.conn}) })
			if r == nil || (tc.want != nil && r != tc.want) {
				t.Errorf("Expected panic %v, got %v", tc.want, r)
			}
		})
	}

	t.Run("stdio connection uses stdio transport", func(t *testing.T) {
		client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: SpawnedStdioConnection{}})
		if !client.useStdio {
			t.Error("Expected useStdio=true for SpawnedStdioConnection")
		}
	})

	t.Run("tcp connection uses tcp transport", func(t *testing.T) {
		client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: SpawnedTCPConnection{Port: 8080}})
		if client.useStdio {
			t.Error("Expected useStdio=false for SpawnedTCPConnection")
		}
		if client.port != 8080 {
			t.Errorf("Expected port=8080, got %d", client.port)
		}
		if client.actualHost != "127.0.0.1" {
			t.Errorf("Expected IPv4 loopback, got %q", client.actualHost)
		}
	})

	t.Run("spawned TCP uses the last explicit bind host", func(t *testing.T) {
		for _, tc := range []struct {
			args []string
			host string
		}{
			{[]string{"--host", "::1"}, "::1"},
			{[]string{"--host=127.0.0.1", "--host", "::1"}, "::1"},
			{[]string{"--host", "127.0.0.1", "--host=::1"}, "::1"},
			{[]string{"--host=::"}, "::1"},
			{[]string{"--host", "0.0.0.0"}, "127.0.0.1"},
		} {
			args := tc.args
			original := append([]string(nil), args...)
			client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: SpawnedTCPConnection{Args: args}})
			if client.actualHost != tc.host {
				t.Errorf("Args %v: expected dial host %q, got %q", args, tc.host, client.actualHost)
			}
			if !reflect.DeepEqual(args, original) || !reflect.DeepEqual(client.cliArgs, original) {
				t.Errorf("Host selection changed CLI arguments: input %v, forwarded %v, original %v", args, client.cliArgs, original)
			}
		}
	})
}

func TestClient_BuiltinPluginDirectories(t *testing.T) {
	t.Run("default and empty do not call RPC", func(t *testing.T) {
		for _, paths := range [][]string{nil, []string{}} {
			t.Run(fmt.Sprintf("len=%d", len(paths)), func(t *testing.T) {
				port, requests, cleanup := newStartupRPCServer(t)
				defer cleanup()

				client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Plugins: ClientPluginOptions{BuiltinDirectories: paths}, Runtime: TCPConnection{Host: "127.0.0.1", Port: port}})
				requireNoError(t, client.Start(t.Context()), "Start failed")
				defer client.ForceStop()

				if got := countMethod(requests(), "plugins.builtin.set"); got != 0 {
					t.Fatalf("plugins.builtin.set call count = %d, want 0", got)
				}
			})
		}
	})

	t.Run("configured paths call RPC once", func(t *testing.T) {
		port, requests, cleanup := newStartupRPCServer(t)
		defer cleanup()
		cwd, err := os.Getwd()
		requireNoError(t, err, "Getwd failed")
		paths := []string{
			filepath.Join(cwd, "plugins", "core"),
			filepath.Join(cwd, "plugins", "github"),
		}

		client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Plugins: ClientPluginOptions{BuiltinDirectories: paths}, Runtime: TCPConnection{Host: "127.0.0.1", Port: port}})
		requireNoError(t, client.Start(t.Context()), "Start failed")
		defer client.ForceStop()

		var calls []startupRPCRequest
		for _, request := range requests() {
			if request.Method == "plugins.builtin.set" {
				calls = append(calls, request)
			}
		}
		if len(calls) != 1 {
			t.Fatalf("plugins.builtin.set call count = %d, want 1", len(calls))
		}
		var payload struct {
			Paths []string `json:"paths"`
		}
		requireNoError(t, json.Unmarshal(calls[0].Params, &payload), "decode plugins.builtin.set params")
		if !reflect.DeepEqual(payload.Paths, paths) {
			t.Fatalf("paths = %v, want %v", payload.Paths, paths)
		}
	})

	t.Run("relative path panics", func(t *testing.T) {
		if recoverPanic(func() {
			NewClient(&ClientOptions{Mode: ModeCodingAgent, Plugins: ClientPluginOptions{BuiltinDirectories: []string{"plugins/core"}}})
		}) == nil {
			t.Fatal("expected NewClient to panic")
		}
	})

	t.Run("startup RPC failure clears transport for reconnect", func(t *testing.T) {
		port, _, cleanup := newStartupRPCServerWithBuiltinFailure(t, true)
		defer cleanup()
		cwd, err := os.Getwd()
		requireNoError(t, err, "Getwd failed")
		client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Plugins: ClientPluginOptions{BuiltinDirectories: []string{filepath.Join(cwd, "plugins", "core")}}, Runtime: TCPConnection{Host: "127.0.0.1", Port: port}})

		if err := client.Start(t.Context()); err == nil {
			t.Fatal("Start unexpectedly succeeded")
		}
		if client.client != nil {
			t.Fatal("client transport was not cleared after startup RPC failure")
		}
		if client.conn != nil {
			t.Fatal("connection was not cleared after startup RPC failure")
		}
		if client.RPC != nil {
			t.Fatal("typed RPC client was not cleared after startup RPC failure")
		}
		if client.internalRPC != nil {
			t.Fatal("internal RPC client was not cleared after startup RPC failure")
		}

		requireNoError(t, client.Start(t.Context()), "second Start failed")
		defer client.ForceStop()
	})
}

func TestClient_ClientInfo(t *testing.T) {
	for _, tt := range []struct {
		name  string
		opts  ClientOptions
		field string
		want  any
	}{
		{"forwards the host Entra registration", ClientOptions{
			Entra: &EntraAuthOptions{ClientID: "host-entra-client", MatsAppName: String("TestHost"), OneAuthApplicationID: String("host-native-descriptor")},
		}, "entra", map[string]any{"clientId": "host-entra-client", "matsAppName": "TestHost", "oneAuthApplicationId": "host-native-descriptor"}},
		{"forwards a declared identity on the connect handshake", ClientOptions{ClientInfo: &ClientInfo{
			ApplicationName:    "acme-developer-portal",
			ApplicationVersion: "2.4.0",
			IntegrationName:    "copilot-assistant",
			IntegrationVersion: "1.5.0",
		}}, "clientInfo", map[string]any{
			"editorName":       "acme-developer-portal",
			"editorVersion":    "2.4.0",
			"extensionName":    "copilot-assistant",
			"extensionVersion": "1.5.0",
		}},
		{"omits clientInfo when unset", ClientOptions{}, "clientInfo", nil},
		{"omits empty fields", ClientOptions{ClientInfo: &ClientInfo{ApplicationName: "example-app"}}, "clientInfo", map[string]any{"editorName": "example-app"}},
		{"omits clientInfo when all fields empty", ClientOptions{ClientInfo: &ClientInfo{}}, "clientInfo", nil},
	} {
		t.Run(tt.name, func(t *testing.T) {
			port, requests, cleanup := newStartupRPCServer(t)
			defer cleanup()
			opts := tt.opts
			opts.Mode = ModeCodingAgent
			opts.Runtime = TCPConnection{Host: "127.0.0.1", Port: port}
			client := NewClient(&opts)
			requireNoError(t, client.Start(t.Context()), "Start failed")
			defer client.ForceStop()

			var connect json.RawMessage
			for _, request := range requests() {
				if request.Method == "connect" {
					connect = request.Params
					break
				}
			}
			if connect == nil {
				t.Fatal("connect was not called")
			}
			assertWireFields(t, connect, map[string]any{tt.field: tt.want})
		})
	}
}

func TestClient_EntraHandshakeFailureClosesExternalConnection(t *testing.T) {
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	requireNoError(t, err)
	t.Cleanup(func() { listener.Close() })
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Entra: &EntraAuthOptions{ClientID: "host-entra-client"}, Runtime: TCPConnection{Host: "127.0.0.1", Port: listener.Addr().(*net.TCPAddr).Port}})
	t.Cleanup(func() { client.ForceStop() })

	for attempt := range 2 {
		closed := make(chan struct{})
		serverReady := make(chan *jsonrpc2.Client, 1)
		go func() {
			conn, acceptErr := listener.Accept()
			if acceptErr != nil {
				serverReady <- nil
				return
			}
			server := jsonrpc2.NewClient(conn, conn)
			server.SetRequestHandler("connect", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				return nil, &jsonrpc2.Error{Code: -32601, Message: "Method not found"}
			})
			server.SetOnClose(func() { close(closed) })
			server.Start()
			serverReady <- server
		}()

		ctx, cancel := context.WithTimeout(t.Context(), 5*time.Second)
		err := client.Start(ctx)
		server := <-serverReady
		if server == nil {
			cancel()
			t.Fatal("server failed to accept the connection")
		}
		t.Cleanup(server.Stop)
		if err == nil || !strings.Contains(err.Error(), "does not support Entra client configuration") {
			cancel()
			t.Fatalf("attempt %d: Start returned %v", attempt, err)
		}
		select {
		case <-closed:
		case <-ctx.Done():
			cancel()
			t.Fatalf("attempt %d: rejected connection remained open", attempt)
		}
		cancel()
		if client.client != nil || client.conn != nil || client.RPC != nil || client.internalRPC != nil {
			t.Fatalf("attempt %d: failed handshake retained connection state", attempt)
		}
	}
}

type startupRPCRequest struct {
	Method string
	Params json.RawMessage
}

func newStartupRPCServer(t *testing.T) (int, func() []startupRPCRequest, func()) {
	return newStartupRPCServerWithBuiltinFailure(t, false)
}

func newStartupRPCServerWithBuiltinFailure(t *testing.T, failFirstBuiltin bool) (int, func() []startupRPCRequest, func()) {
	t.Helper()
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	requireNoError(t, err, "listen")

	var mux sync.Mutex
	var requests []startupRPCRequest
	serverReady := make(chan *jsonrpc2.Client, 8)
	var builtinSetCount int
	go func() {
		for {
			conn, acceptErr := listener.Accept()
			if acceptErr != nil {
				return
			}
			server := jsonrpc2.NewClient(conn, conn)
			record := func(method string, params json.RawMessage) {
				mux.Lock()
				requests = append(requests, startupRPCRequest{
					Method: method,
					Params: append(json.RawMessage(nil), params...),
				})
				mux.Unlock()
			}
			server.SetRequestHandler("connect", func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				record("connect", params)
				return []byte(`{"ok":true,"protocolVersion":4,"version":"test"}`), nil
			})
			server.SetRequestHandler("plugins.builtin.set", func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				record("plugins.builtin.set", params)
				mux.Lock()
				builtinSetCount++
				shouldFail := failFirstBuiltin && builtinSetCount == 1
				mux.Unlock()
				if shouldFail {
					return nil, &jsonrpc2.Error{Code: -32000, Message: "builtin registration failed"}
				}
				return []byte(`{}`), nil
			})
			server.Start()
			serverReady <- server
		}
	}()

	snapshot := func() []startupRPCRequest {
		mux.Lock()
		defer mux.Unlock()
		return append([]startupRPCRequest(nil), requests...)
	}
	cleanup := func() {
		listener.Close()
		for {
			select {
			case server := <-serverReady:
				server.Stop()
			case <-time.After(time.Second):
				return
			default:
				return
			}
		}
	}
	return listener.Addr().(*net.TCPAddr).Port, snapshot, cleanup
}

func countMethod(requests []startupRPCRequest, method string) int {
	count := 0
	for _, request := range requests {
		if request.Method == method {
			count++
		}
	}
	return count
}

func TestClient_StopRequestsRuntimeShutdownForOwnedProcess(t *testing.T) {
	rpcClient, server, shutdownCalled := newRuntimeShutdownRpcPair(t)
	client := &Client{
		process:     &exec.Cmd{},
		client:      rpcClient,
		RPC:         rpc.NewServerRPC(rpcClient),
		sessions:    make(map[string]*Session),
		processDone: make(chan struct{}),
	}
	close(client.processDone)

	requireNoError(t, client.Stop(), "Stop failed")

	select {
	case <-shutdownCalled:
	default:
		t.Fatal("Stop did not request runtime.shutdown")
	}

	server.Stop()
}

func TestClient_StopDrainsShutdownResponseAfterProcessExit(t *testing.T) {
	for _, outcome := range []string{"response", "RPC error", "EOF", "timeout"} {
		t.Run(outcome, func(t *testing.T) {
			synctest.Test(t, func(t *testing.T) {
				rpcClient, server, _ := newRuntimeShutdownRpcPair(t)
				done := make(chan struct{})
				processErr := errors.New("CLI process exited unexpectedly")
				rpcClient.SetProcessDone(done, &processErr, 0)
				client := &Client{
					process:         &exec.Cmd{},
					client:          rpcClient,
					RPC:             rpc.NewServerRPC(rpcClient),
					sessions:        make(map[string]*Session),
					processDone:     done,
					processErrorPtr: &processErr,
				}
				started := make(chan struct{})
				release := make(chan struct{})
				releaseReply := sync.OnceFunc(func() { close(release) })
				defer func() {
					releaseReply()
					client.ForceStop()
					server.Stop()
				}()
				server.SetRequestHandler("runtime.shutdown", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
					close(done)
					close(started)
					<-release
					if outcome == "RPC error" {
						return nil, &jsonrpc2.Error{Code: -32001, Message: "shutdown rejected"}
					}
					return []byte(`{}`), nil
				})
				stopped := make(chan error, 1)
				go func() { stopped <- client.Stop() }()
				<-started
				synctest.Wait()
				select {
				case err := <-stopped:
					t.Fatalf("Stop returned before the shutdown response or EOF: %v", err)
				default:
				}

				switch outcome {
				case "EOF":
					server.Close()
				case "timeout":
					time.Sleep(runtimeShutdownTimeout)
				default:
					releaseReply()
				}
				err := <-stopped
				switch outcome {
				case "response":
					requireNoError(t, err, "Stop rejected the final shutdown response")
				case "RPC error":
					if err == nil || !strings.Contains(err.Error(), "shutdown rejected") {
						t.Fatalf("Stop error = %v, want the final RPC error", err)
					}
				case "EOF":
					if !errors.Is(err, processErr) {
						t.Fatalf("Stop error = %v, want the process error after EOF", err)
					}
				case "timeout":
					if err == nil || !strings.Contains(err.Error(), "timed out gracefully shutting down runtime") {
						t.Fatalf("Stop error = %v, want the existing shutdown deadline", err)
					}
				}
			})
		})
	}
}

func TestClient_StopStartsIndependentDetachesWithinSharedDeadline(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		rpcClient, server, _ := newRuntimeShutdownRpcPair(t)
		bothDetaching := make(chan struct{})
		release := sync.OnceFunc(func() { close(bothDetaching) })
		var admitted atomic.Int32
		server.SetRequestHandler("session.detach", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
			if admitted.Add(1) == 2 {
				release()
			}
			<-bothDetaching
			return []byte(`{"success":true}`), nil
		})
		client := &Client{
			client: rpcClient,
			RPC:    rpc.NewServerRPC(rpcClient),
			sessions: map[string]*Session{
				"first":  newSession("first", rpcClient, "", false),
				"second": newSession("second", rpcClient, "", false),
			},
		}
		defer func() {
			release()
			client.ForceStop()
			server.Stop()
		}()

		requireNoError(t, client.Stop(), "Stop failed before independent detaches could complete")
		if got := admitted.Load(); got != 2 {
			t.Fatalf("admitted detaches = %d, want 2", got)
		}
		if len(client.sessions) != 0 {
			t.Fatal("Stop did not clear sessions")
		}
	})
}

func TestClient_StopShutsDownRuntimeWhenSessionDetachNeverAnswers(t *testing.T) {
	// The bubble's clock passes the shared deadline only once every goroutine
	// is blocked, so the deadline that expires the detaches cannot also expire
	// the runtime.shutdown request that follows them.
	synctest.Test(t, func(t *testing.T) {
		rpcClient, server, shutdownCalled := newRuntimeShutdownRpcPair(t)
		t.Cleanup(server.Stop)
		release := make(chan struct{})
		t.Cleanup(func() { close(release) })
		server.SetRequestHandler("session.detach", func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
			<-release
			return []byte(`{"success":true}`), nil
		})
		sessions := make(map[string]*Session)
		for _, id := range []string{"session-1", "session-2"} {
			sessions[id] = newSession(id, rpcClient, "", false)
		}
		client := &Client{
			process:     &exec.Cmd{},
			client:      rpcClient,
			RPC:         rpc.NewServerRPC(rpcClient),
			sessions:    sessions,
			processDone: make(chan struct{}),
		}
		close(client.processDone)

		err := client.Stop()

		if !errors.Is(err, context.DeadlineExceeded) {
			t.Fatalf("Stop error = %v, want a session.detach deadline error", err)
		}
		for _, id := range []string{"session-1", "session-2"} {
			if !strings.Contains(err.Error(), "failed to disconnect session "+id) {
				t.Errorf("Stop error = %v, want a disconnect failure for %s", err, id)
			}
		}
		select {
		case <-shutdownCalled:
		default:
			t.Fatal("Stop did not request runtime.shutdown")
		}
		if len(client.sessions) != 0 {
			t.Fatal("Stop did not clear sessions")
		}
	})
}

func TestClient_StopClosesTransportWhenSessionDetachWriteStalls(t *testing.T) {
	for _, transport := range []string{"external TCP", "owned stdio"} {
		t.Run(transport, func(t *testing.T) {
			synctest.Test(t, func(t *testing.T) {
				connection, peer := net.Pipe()
				defer peer.Close()
				rpcClient := jsonrpc2.NewClient(connection, connection)
				rpcClient.Start()
				defer rpcClient.Stop()
				client := &Client{
					client: rpcClient,
					RPC:    rpc.NewServerRPC(rpcClient),
					sessions: map[string]*Session{
						"stalled": newSession("stalled", rpcClient, "", false),
					},
				}
				if transport == "external TCP" {
					client.isExternalServer = true
					client.conn = connection
				} else {
					client.useStdio = true
					client.process = &exec.Cmd{}
					client.processStdin = connection
					client.processDone = make(chan struct{})
					close(client.processDone)
				}

				var stopErr error
				stopped := make(chan struct{})
				go func() {
					stopErr = client.Stop()
					close(stopped)
				}()
				defer func() {
					connection.Close()
					<-stopped
				}()

				// Consume one byte, then hold the detach frame inside Write.
				if _, err := io.ReadFull(peer, make([]byte, 1)); err != nil {
					t.Fatal(err)
				}
				synctest.Wait()
				time.Sleep(runtimeShutdownTimeout)
				if transport == "owned stdio" {
					time.Sleep(runtimeShutdownTimeout)
				}
				synctest.Wait()

				select {
				case <-stopped:
					if stopErr == nil || !strings.Contains(stopErr.Error(), "failed to disconnect session stalled") {
						t.Fatalf("Stop error = %v, want the stalled detach failure", stopErr)
					}
				default:
					t.Fatal("Stop did not close the transport after the shared detach deadline")
				}
				if len(client.sessions) != 0 {
					t.Fatal("Stop did not clear sessions")
				}
				select {
				case <-rpcClient.ConnectionClosed():
				default:
					t.Fatal("Stop did not finish transport cleanup")
				}
			})
		})
	}
}

func TestClient_StopPreservesDetachErrorBeforeRuntimeShutdownError(t *testing.T) {
	rpcClient, server, _ := newRuntimeShutdownRpcPair(t)
	t.Cleanup(server.Stop)
	server.SetRequestHandler("session.detach", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		return nil, &jsonrpc2.Error{Code: -32001, Message: "detach rejected"}
	})
	server.SetRequestHandler("runtime.shutdown", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		return nil, &jsonrpc2.Error{Code: -32002, Message: "shutdown rejected"}
	})
	done := make(chan struct{})
	close(done)
	client := &Client{
		process:     &exec.Cmd{},
		processDone: done,
		useStdio:    true,
		client:      rpcClient,
		RPC:         rpc.NewServerRPC(rpcClient),
		sessions: map[string]*Session{
			"rejected": newSession("rejected", rpcClient, "", false),
		},
	}
	t.Cleanup(func() { client.ForceStop() })

	stopError := client.Stop()
	var first *jsonrpc2.Error
	if !errors.As(stopError, &first) || first.Code != -32001 {
		t.Fatalf("Stop error = %v, first RPC error = %v; want the detach error first", stopError, first)
	}
	if !strings.Contains(stopError.Error(), "shutdown rejected") {
		t.Fatalf("Stop error = %v, want the runtime shutdown error retained", stopError)
	}
}

func newSessionTrackingTestClient(t *testing.T, detachErr *jsonrpc2.Error) *Client {
	t.Helper()
	rpcClient, server, _ := newRuntimeShutdownRpcPair(t)
	t.Cleanup(server.Stop)
	for _, method := range []string{"session.create", "session.resume"} {
		server.SetRequestHandler(method, func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
			return []byte(`{"sessionId":"` + sessionIDFromParams(t, params) + `"}`), nil
		})
	}
	server.SetRequestHandler("session.detach", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		if detachErr != nil {
			return nil, detachErr
		}
		return []byte(`{"success":true}`), nil
	})
	return &Client{
		client:   rpcClient,
		RPC:      rpc.NewServerRPC(rpcClient),
		sessions: make(map[string]*Session),
	}
}

func trackedSession(c *Client, sessionID string) *Session {
	c.sessionsMux.Lock()
	defer c.sessionsMux.Unlock()
	return c.sessions[sessionID]
}

func TestClient_DisconnectStopsTrackingSessionButKeepsResumedReplacement(t *testing.T) {
	client := newSessionTrackingTestClient(t, nil)

	created, err := client.CreateSession(t.Context(), &CreateSessionOptions{})
	requireNoError(t, err, "create session")
	sessionID := created.SessionID
	if trackedSession(client, sessionID) != created {
		t.Fatal("created session is not tracked")
	}
	requireNoError(t, created.Disconnect(), "disconnect session")
	if trackedSession(client, sessionID) != nil {
		t.Fatal("disconnected session is still tracked by the client")
	}

	replaced, err := client.ResumeSession(t.Context(), sessionID, nil)
	requireNoError(t, err, "resume session")
	replacement, err := client.ResumeSession(t.Context(), sessionID, nil)
	requireNoError(t, err, "resume session again")
	if trackedSession(client, sessionID) != replacement {
		t.Fatal("second resume did not replace the tracked session")
	}
	requireNoError(t, replaced.Disconnect(), "disconnect replaced session")
	if trackedSession(client, sessionID) != replacement {
		t.Fatal("disconnecting a replaced session removed its replacement")
	}
	requireNoError(t, replacement.Disconnect(), "disconnect replacement session")
	if trackedSession(client, sessionID) != nil {
		t.Fatal("disconnected replacement is still tracked by the client")
	}
}

func TestClient_FailedDisconnectKeepsSessionTracked(t *testing.T) {
	client := newSessionTrackingTestClient(t, &jsonrpc2.Error{Code: -32000, Message: "detach failed"})

	session, err := client.CreateSession(t.Context(), &CreateSessionOptions{})
	requireNoError(t, err, "create session")
	if err := session.Disconnect(); err == nil || !strings.Contains(err.Error(), "detach failed") {
		t.Fatalf("Disconnect error = %v, want the detach failure", err)
	}
	if trackedSession(client, session.SessionID) != session {
		t.Fatal("a session whose detach failed is no longer tracked, so Stop cannot retry it")
	}
}

func TestClient_FailedResumeDoesNotRestoreDisconnectedSession(t *testing.T) {
	client, server := newTestRPCClient(t)
	server.SetRequestHandler("session.create", func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		return []byte(`{"sessionId":"` + sessionIDFromParams(t, params) + `"}`), nil
	})
	server.SetRequestHandler("session.detach", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		return []byte(`{"success":true}`), nil
	})
	resident, err := client.CreateSession(t.Context(), &CreateSessionOptions{})
	requireNoError(t, err, "create session")
	t.Cleanup(resident.stopEventProcessing)
	server.SetRequestHandler("session.resume", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		if err := resident.Disconnect(); err != nil {
			return nil, &jsonrpc2.Error{Code: -32000, Message: err.Error()}
		}
		return nil, &jsonrpc2.Error{Code: -32000, Message: "resume rejected"}
	})

	_, err = client.ResumeSession(t.Context(), resident.SessionID, nil)
	if err == nil || !strings.Contains(err.Error(), "resume rejected") {
		t.Fatalf("ResumeSession error = %v, want resume rejected", err)
	}
	if trackedSession(client, resident.SessionID) != nil {
		t.Fatal("failed resume restored a disconnected resident")
	}
}

func TestClient_FailedResumeKeepsFailedDetachTracked(t *testing.T) {
	client, server := newTestRPCClient(t)
	server.SetRequestHandler("session.create", func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		return []byte(`{"sessionId":"` + sessionIDFromParams(t, params) + `"}`), nil
	})
	var detaches atomic.Int32
	server.SetRequestHandler("session.detach", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		detaches.Add(1)
		return nil, &jsonrpc2.Error{Code: -32000, Message: "detach failed"}
	})
	server.SetRequestHandler("session.resume", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		return nil, &jsonrpc2.Error{Code: -32000, Message: "resume rejected"}
	})
	resident, err := client.CreateSession(t.Context(), &CreateSessionOptions{})
	requireNoError(t, err, "create session")
	t.Cleanup(resident.stopEventProcessing)
	if err := resident.Disconnect(); err == nil {
		t.Fatal("Disconnect succeeded, want detach failed")
	}
	if _, err := client.ResumeSession(t.Context(), resident.SessionID, nil); err == nil {
		t.Fatal("ResumeSession succeeded, want resume rejected")
	}
	if trackedSession(client, resident.SessionID) != resident {
		t.Fatal("failed resume lost the resident whose detach needs retrying")
	}
	stopError := client.Stop()
	if detaches.Load() != 2 || stopError == nil || !strings.Contains(stopError.Error(), "detach failed") {
		t.Fatalf("Stop: detaches = %d, error = %v; want a detach retry and its failure", detaches.Load(), stopError)
	}
}

func TestClient_DefaultProviderPresence(t *testing.T) {
	name := "named"
	selected := &name
	var cleared *string
	for _, resume := range []bool{false, true} {
		for _, test := range []struct {
			name     string
			value    **string
			expected string
		}{{"omitted", nil, ""}, {"cleared", &cleared, "null"}, {"named", &selected, `"named"`}} {
			t.Run(fmt.Sprintf("resume=%t/%s", resume, test.name), func(t *testing.T) {
				rpcClient, server, _ := newRuntimeShutdownRpcPair(t)
				t.Cleanup(server.Stop)
				client := &Client{client: rpcClient, RPC: rpc.NewServerRPC(rpcClient), sessions: make(map[string]*Session)}
				t.Cleanup(client.ForceStop)
				requests := make(chan json.RawMessage, 1)
				method := "session.create"
				if resume {
					method = "session.resume"
				}
				server.SetRequestHandler(method, func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
					requests <- params
					return []byte(`{"sessionId":"` + sessionIDFromParams(t, params) + `"}`), nil
				})
				inference := SessionInferenceOptions{DefaultProvider: test.value, Providers: []NamedProviderConfig{{Name: name, BaseURL: "https://provider.invalid", Transport: "websockets", APIKeyCommand: "credential-helper"}}}
				github := SessionGitHubOptions{Capi: &CapiSessionOptions{Enabled: Bool(false)}, Token: "identity"}
				var session *Session
				var err error
				if resume {
					session, err = client.ResumeSession(t.Context(), "routing", &ResumeSessionOptions{Inference: inference, GitHub: github})
				} else {
					session, err = client.CreateSession(t.Context(), &CreateSessionOptions{Inference: inference, GitHub: github})
				}
				requireNoError(t, err)
				t.Cleanup(session.stopEventProcessing)
				var payload struct {
					Inference map[string]json.RawMessage `json:"inference"`
					GitHub    struct {
						Capi  map[string]json.RawMessage `json:"capi"`
						Token string                     `json:"token"`
					} `json:"github"`
				}
				requireNoError(t, json.Unmarshal(<-requests, &payload))
				if got := string(payload.Inference["defaultProvider"]); got != test.expected {
					t.Fatalf("defaultProvider = %s; want %s", got, test.expected)
				}
				if _, exists := payload.Inference["provider"]; exists {
					t.Fatal("obsolete provider emitted")
				}
				if string(payload.GitHub.Capi["enabled"]) != "false" || payload.GitHub.Token != "identity" {
					t.Fatalf("github = %+v", payload.GitHub)
				}
			})
		}
	}
}

func TestClient_FailedResumeDoesNotRestoreResidentAfterForceStop(t *testing.T) {
	for _, failedDetach := range []bool{false, true} {
		t.Run(fmt.Sprintf("failedDetach=%t", failedDetach), func(t *testing.T) {
			client, server := newTestRPCClient(t)
			t.Cleanup(client.ForceStop)
			server.SetRequestHandler("session.create", func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				return []byte(`{"sessionId":"` + sessionIDFromParams(t, params) + `"}`), nil
			})
			server.SetRequestHandler("session.detach", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				return nil, &jsonrpc2.Error{Code: -32000, Message: "detach failed"}
			})
			resident, err := client.CreateSession(t.Context(), &CreateSessionOptions{})
			requireNoError(t, err, "create session")
			t.Cleanup(resident.stopEventProcessing)
			if failedDetach {
				if err := resident.Disconnect(); err == nil {
					t.Fatal("Disconnect succeeded, want detach failed")
				}
			}
			forceStopped := make(chan struct{})
			server.SetRequestHandler("session.resume", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				client.ForceStop()
				close(forceStopped)
				return nil, &jsonrpc2.Error{Code: -32000, Message: "resume rejected"}
			})

			if _, err := client.ResumeSession(t.Context(), resident.SessionID, nil); err == nil {
				t.Fatal("ResumeSession succeeded after ForceStop")
			}
			<-forceStopped
			if trackedSession(client, resident.SessionID) != nil {
				t.Fatal("failed resume restored a resident after ForceStop")
			}
			assertSessionEventChannelClosed(t, resident)
			requireNoError(t, client.Stop(), "Stop after ForceStop")
		})
	}
}

func TestClient_FailedResumeKeepsResidentCallbacksUntilStopDetachCompletes(t *testing.T) {
	client, server := newTestRPCClient(t)
	t.Cleanup(client.ForceStop)
	server.SetRequestHandler("session.create", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		return []byte(`{"sessionId":"stopping-session"}`), nil
	})
	detaching := make(chan struct{})
	finishDetach := make(chan struct{})
	releaseDetach := sync.OnceFunc(func() { close(finishDetach) })
	t.Cleanup(releaseDetach)
	server.SetRequestHandler("session.detach", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		close(detaching)
		<-finishDetach
		return []byte(`{"success":true}`), nil
	})
	resumeStarted := make(chan struct{})
	rejectResume := make(chan struct{})
	reject := sync.OnceFunc(func() { close(rejectResume) })
	t.Cleanup(reject)
	server.SetRequestHandler("session.resume", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		close(resumeStarted)
		<-rejectResume
		return nil, &jsonrpc2.Error{Code: -32000, Message: "resume rejected"}
	})
	var hookCalls atomic.Int32
	resident, err := client.CreateSession(t.Context(), &CreateSessionOptions{SessionID: "stopping-session", Hooks: SessionHookOptions{Handlers: &SessionHooks{
		OnSessionEnd: func(SessionEndHookInput, HookInvocation) (*SessionEndHookOutput, error) {
			hookCalls.Add(1)
			return nil, nil
		},
	}},
	})
	requireNoError(t, err)
	t.Cleanup(resident.stopEventProcessing)
	events := make(chan SessionEvent, 1)
	resident.On(func(event SessionEvent) { events <- event })
	resumed := make(chan error, 1)
	go func() {
		_, err := client.ResumeSession(t.Context(), resident.SessionID, nil)
		resumed <- err
	}()
	<-resumeStarted
	stopped := make(chan error, 1)
	go func() { stopped <- client.Stop() }()
	<-detaching

	reject()
	if err := <-resumed; err == nil || !strings.Contains(err.Error(), "resume rejected") {
		t.Fatalf("ResumeSession error = %v, want resume rejected", err)
	}
	if trackedSession(client, resident.SessionID) != resident {
		t.Fatal("failed resume lost resident routing before detach completed")
	}
	client.handleSessionEvent(sessionEventRequest{
		SessionID: resident.SessionID,
		Event:     SessionEvent{Data: &SessionIdleData{}},
	})
	select {
	case event := <-events:
		if _, ok := event.Data.(*SessionIdleData); !ok {
			t.Fatalf("event data = %T, want *SessionIdleData", event.Data)
		}
	case <-time.After(time.Second):
		t.Fatal("resident did not receive the terminal event before detach completed")
	}
	if _, err := client.handleHooksInvoke(hooksInvokeRequest{
		SessionID: resident.SessionID,
		Type:      "sessionEnd",
		Input:     json.RawMessage(`{}`),
	}); err != nil {
		t.Fatalf("resident hook failed before detach completed: %v", err)
	}
	if hookCalls.Load() != 1 {
		t.Fatalf("resident hook calls = %d, want 1", hookCalls.Load())
	}
	releaseDetach()
	requireNoError(t, <-stopped, "Stop failed")
	assertSessionNotRegistered(t, client, resident.SessionID)
	assertSessionEventChannelClosed(t, resident)
}

func TestClient_StopRetiresResidentAfterCanceledResumeAndQueuedCreate(t *testing.T) {
	rpcClient, server, _ := newRuntimeShutdownRpcPair(t)
	t.Cleanup(server.Stop)
	client := &Client{client: rpcClient, RPC: rpc.NewServerRPC(rpcClient), sessions: make(map[string]*Session)}
	t.Cleanup(client.ForceStop)
	release := make(chan struct{})
	defer close(release)
	server.SetRequestHandler("session.create", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		return []byte(`{"sessionId":"stopping-overlap"}`), nil
	})
	resident, err := client.CreateSession(t.Context(), &CreateSessionOptions{SessionID: "stopping-overlap"})
	requireNoError(t, err)
	t.Cleanup(resident.stopEventProcessing)
	resumeStarted := make(chan struct{}, 1)
	server.SetRequestHandler("session.resume", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		resumeStarted <- struct{}{}
		<-release
		return nil, &jsonrpc2.Error{Code: -32000, Message: "resume rejected"}
	})
	detaching := make(chan struct{}, 1)
	finishDetach := make(chan struct{})
	releaseDetach := sync.OnceFunc(func() { close(finishDetach) })
	defer releaseDetach()
	server.SetRequestHandler("session.detach", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		detaching <- struct{}{}
		<-finishDetach
		return []byte(`{"success":true}`), nil
	})
	resumeCtx, cancelResume := context.WithCancel(t.Context())
	defer cancelResume()
	createCtx, cancelCreate := context.WithCancel(t.Context())
	defer cancelCreate()
	createWaiting := &connectionQueryAdmissionContext{Context: createCtx, entered: make(chan struct{})}
	resumed := make(chan error, 1)
	created := make(chan error, 1)
	go func() {
		_, err := client.ResumeSession(resumeCtx, resident.SessionID, nil)
		resumed <- err
	}()
	<-resumeStarted
	go func() {
		_, err := client.CreateSession(createWaiting, &CreateSessionOptions{SessionID: resident.SessionID})
		created <- err
	}()
	waitForClosed(t, createWaiting.entered, "the create waiting behind the active resume")
	stopped := make(chan error, 1)
	go func() { stopped <- client.Stop() }()
	<-detaching
	cancelCreate()
	if err := <-created; !errors.Is(err, context.Canceled) {
		t.Fatalf("create error = %v, want cancellation", err)
	}
	cancelResume()
	if err := <-resumed; !errors.Is(err, context.Canceled) {
		t.Fatalf("resume error = %v, want cancellation", err)
	}
	releaseDetach()
	requireNoError(t, <-stopped, "Stop failed")
	assertSessionEventChannelClosed(t, resident)
}

func TestClient_ForceStopAndExternalStopDoNotRequestRuntimeShutdown(t *testing.T) {
	rpcClient, server, shutdownCalled := newRuntimeShutdownRpcPair(t)
	client := &Client{
		process:  &exec.Cmd{},
		client:   rpcClient,
		RPC:      rpc.NewServerRPC(rpcClient),
		sessions: make(map[string]*Session),
	}

	client.ForceStop()
	assertRuntimeShutdownNotCalled(t, shutdownCalled)
	server.Stop()

	externalRpcClient, externalServer, externalShutdownCalled := newRuntimeShutdownRpcPair(t)
	externalClient := &Client{
		client:           externalRpcClient,
		RPC:              rpc.NewServerRPC(externalRpcClient),
		sessions:         make(map[string]*Session),
		isExternalServer: true,
	}

	requireNoError(t, externalClient.Stop(), "external Stop failed")
	assertRuntimeShutdownNotCalled(t, externalShutdownCalled)
	externalServer.Stop()
}

func TestClient_ForceStopStopsRegisteredSessionEventProcessing(t *testing.T) {
	rpcClient, server, shutdownCalled := newRuntimeShutdownRpcPair(t)
	t.Cleanup(server.Stop)
	sessions := make(map[string]*Session)
	for _, id := range []string{"session-1", "session-2"} {
		session := newSession(id, rpcClient, "", false)
		t.Cleanup(session.stopEventProcessing)
		sessions[id] = session
	}
	client := &Client{
		client:   rpcClient,
		RPC:      rpc.NewServerRPC(rpcClient),
		sessions: sessions,
	}

	client.ForceStop()
	for _, session := range sessions {
		assertSessionEventChannelClosed(t, session)
	}
	client.ForceStop()
	assertRuntimeShutdownNotCalled(t, shutdownCalled)
}

func TestClient_ForceStopCancelsPendingExternalTools(t *testing.T) {
	ctx, cancel := context.WithCancel(context.Background())
	session := &Session{
		eventDone: make(chan struct{}),
		pendingExternalTools: map[string]*pendingExternalTool{
			"request-1": {ctx: ctx, cancel: cancel},
		},
	}

	client := &Client{sessions: map[string]*Session{"session-1": session}}

	client.ForceStop()

	if len(client.sessions) != 0 {
		t.Fatal("ForceStop did not clear sessions")
	}
	select {
	case <-ctx.Done():
	case <-time.After(time.Second):
		t.Fatal("ForceStop did not cancel the pending external tool")
	}
}

func TestClient_ForceStopDropsRemainingEventHandlers(t *testing.T) {
	for _, fromHandler := range []bool{false, true} {
		name := "while handler is blocked"
		if fromHandler {
			name = "from event handler"
		}
		t.Run(name, func(t *testing.T) {
			session := &Session{
				eventCh:   make(chan SessionEvent, 1),
				eventDone: make(chan struct{}),
			}
			client := &Client{sessions: map[string]*Session{"session-1": session}}
			entered := make(chan struct{})
			release := make(chan struct{})
			releaseHandler := sync.OnceFunc(func() { close(release) })
			forceStopped := make(chan struct{})
			consumerExited := make(chan struct{})
			unexpected := make(chan string, 3)
			t.Cleanup(func() {
				session.stopEventProcessing()
				releaseHandler()
				select {
				case <-consumerExited:
				case <-time.After(2 * time.Second):
					t.Error("event consumer did not exit during cleanup")
				}
			})
			session.On(func(event SessionEvent) {
				if _, ok := event.Data.(*SessionIdleData); !ok {
					unexpected <- "queued event"
					return
				}
				close(entered)
				<-release
				if fromHandler {
					client.ForceStop()
					close(forceStopped)
				}
			})
			session.On(func(SessionEvent) { unexpected <- "remaining handler" })
			go func() {
				defer close(consumerExited)
				session.processEvents()
			}()

			session.eventCh <- newTestEvent()
			select {
			case <-entered:
			case <-time.After(2 * time.Second):
				t.Fatal("event handler did not enter its barrier")
			}
			session.eventCh <- SessionEvent{Data: &AssistantMessageData{
				Content:   "queued",
				MessageID: "queued",
			}}
			if fromHandler {
				releaseHandler()
			} else {
				go func() {
					client.ForceStop()
					close(forceStopped)
				}()
			}
			select {
			case <-forceStopped:
			case <-time.After(2 * time.Second):
				t.Fatal("ForceStop waited for the in-flight event handler")
			}
			releaseHandler()
			select {
			case <-consumerExited:
			case <-time.After(2 * time.Second):
				t.Fatal("event consumer did not exit after the handler returned")
			}
			select {
			case callback := <-unexpected:
				t.Fatalf("ForceStop dispatched %s after cancellation", callback)
			default:
			}
		})
	}
}

func TestClient_ConnectionCloseCancelsPendingExternalTools(t *testing.T) {
	rpcClient, server, _ := newRuntimeShutdownRpcPair(t)
	server.SetRequestHandler("session.detach", func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		return []byte(`{"success":true}`), nil
	})
	ctx, cancel := context.WithCancel(context.Background())
	session := newSession("session-1", rpcClient, "", false)
	session.pendingExternalTools = map[string]*pendingExternalTool{
		"request-1": {ctx: ctx, cancel: cancel},
	}
	session.registerMemoryStore(func(context.Context, StoredMemory) error { return nil })
	client := &Client{
		client:           rpcClient,
		RPC:              rpc.NewServerRPC(rpcClient),
		sessions:         map[string]*Session{"session-1": session},
		isExternalServer: true,
	}

	client.handleConnectionClose(client.client)

	if len(client.sessions) != 1 {
		t.Fatal("connection close removed sessions before Stop could clean them up")
	}
	select {
	case <-ctx.Done():
	case <-time.After(time.Second):
		t.Fatal("connection close did not cancel the pending external tool")
	}
	if session.getMemoryStore() != nil {
		t.Fatal("connection close did not clear the memory store")
	}

	requireNoError(t, client.Stop(), "Stop failed after connection close")
	session.toolHandlersM.RLock()
	defer session.toolHandlersM.RUnlock()
	if session.toolHandlers != nil {
		t.Fatal("Stop did not clean up the retained session")
	}
	server.Stop()
}

func TestClient_StopDoesNotDeadlockWithLifecycleHandlerCallingClient(t *testing.T) {
	clientConn, serverConn := net.Pipe()
	t.Cleanup(func() {
		clientConn.Close()
		serverConn.Close()
	})
	rpcClient := jsonrpc2.NewClient(clientConn, clientConn)
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent})
	client.client, client.RPC, client.state = rpcClient, rpc.NewServerRPC(rpcClient), stateConnected
	client.setupNotificationHandler()
	rpcClient.Start()
	// Stop closes the transport only after acquiring startStopMux.
	transportClosed := make(chan struct{})
	go func() {
		defer close(transportClosed)
		_, _ = io.Copy(io.Discard, serverConn)
	}()

	entered := make(chan struct{})
	proceed := make(chan struct{})
	releaseHandler := sync.OnceFunc(func() { close(proceed) })
	t.Cleanup(releaseHandler)
	handlerErr := make(chan error, 1)
	client.On(func(SessionLifecycleEvent) {
		close(entered)
		<-proceed
		ctx, cancel := context.WithCancel(context.Background())
		cancel()
		_, err := client.GetSessionMetadata(ctx, "session-1")
		handlerErr <- err
	})
	body := `{"jsonrpc":"2.0","method":"session.lifecycle","params":{"type":"session.created","sessionId":"session-1"}}`
	if _, err := fmt.Fprintf(serverConn, "Content-Length: %d\r\n\r\n%s", len(body), body); err != nil {
		t.Fatalf("write lifecycle notification: %v", err)
	}
	select {
	case <-entered:
	case <-time.After(5 * time.Second):
		t.Fatal("lifecycle handler was not dispatched")
	}

	stopped := make(chan error, 1)
	go func() { stopped <- client.Stop() }()
	select {
	case <-transportClosed:
	case <-time.After(5 * time.Second):
		t.Fatal("Stop did not close the transport")
	}
	// Stop now holds startStopMux and is joining the reader running this handler.
	releaseHandler()
	select {
	case err := <-stopped:
		requireNoError(t, err, "Stop failed")
	case <-time.After(5 * time.Second):
		t.Fatal("Stop deadlocked with a lifecycle handler calling the client")
	}
	if err := <-handlerErr; !errors.Is(err, context.Canceled) {
		t.Fatalf("GetSessionMetadata error = %v, want %v", err, context.Canceled)
	}
}

func TestClient_FailedStartReleasesLifecycleHandlerWaitingForStartup(t *testing.T) {
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	requireNoError(t, err, "listen")
	t.Cleanup(func() { listener.Close() })
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: TCPConnection{Host: "127.0.0.1", Port: listener.Addr().(*net.TCPAddr).Port}})

	handlerEntered := make(chan struct{})
	handlerErr := make(chan error, 1)
	client.On(func(event SessionLifecycleEvent) {
		close(handlerEntered)
		_, err := client.GetSessionMetadata(context.Background(), event.SessionID)
		handlerErr <- err
	})

	ctx, cancel := context.WithCancel(t.Context())
	defer cancel()
	started := make(chan error, 1)
	go func() { started <- client.Start(ctx) }()
	conn, err := listener.Accept()
	requireNoError(t, err, "accept")
	t.Cleanup(func() { conn.Close() })
	peer := &installationConfirmationPeer{t: t, conn: conn, reader: bufio.NewReader(conn)}
	if method := peer.readMessage().Method; method != "connect" {
		t.Fatalf("first request = %q, want connect", method)
	}
	// On a shared runtime, another client's session can be announced before
	// this connection's handshake response. The handler runs on the reader and
	// waits for startup, so the handshake response can no longer be read.
	peer.notify("session.lifecycle", map[string]string{"type": "session.created", "sessionId": "session-1"})
	waitForClosed(t, handlerEntered, "the lifecycle handler")
	// Start then fails and must release the handler before joining the reader.
	cancel()

	type outcome struct {
		StartCanceled   bool
		HandlerCanceled bool
		Stopped         bool
	}
	var got outcome
	select {
	case err := <-started:
		got.StartCanceled = errors.Is(err, context.Canceled)
	case <-time.After(5 * time.Second):
		t.Fatal("Start deadlocked joining the reader that waits for startup")
	}
	select {
	case err := <-handlerErr:
		got.HandlerCanceled = errors.Is(err, context.Canceled)
	case <-time.After(5 * time.Second):
		t.Fatal("the operation waiting for startup was not released")
	}
	stopped := make(chan struct{})
	go func() {
		defer close(stopped)
		_ = client.Stop()
		client.ForceStop()
	}()
	select {
	case <-stopped:
		got.Stopped = true
	case <-time.After(5 * time.Second):
		t.Fatal("Stop or ForceStop deadlocked after the failed Start")
	}
	if want := (outcome{StartCanceled: true, HandlerCanceled: true, Stopped: true}); got != want {
		t.Fatalf("got %+v, want %+v", got, want)
	}
}

func TestClient_CallAdmittedBeforeStopFailsInsteadOfPanicking(t *testing.T) {
	clientConn, serverConn := net.Pipe()
	t.Cleanup(func() {
		clientConn.Close()
		serverConn.Close()
	})
	rpcClient := jsonrpc2.NewClient(clientConn, clientConn)
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent})
	client.client, client.RPC, client.state = rpcClient, rpc.NewServerRPC(rpcClient), stateConnected
	client.setupNotificationHandler()
	admitted := make(chan struct{})
	proceed := make(chan struct{})
	releaseCall := sync.OnceFunc(func() { close(proceed) })
	t.Cleanup(releaseCall)
	client.testHookTransportAcquired = func() {
		close(admitted)
		<-proceed
	}
	rpcClient.Start()
	transportClosed := make(chan struct{})
	go func() {
		defer close(transportClosed)
		_, _ = io.Copy(io.Discard, serverConn)
	}()

	// Hold the reader so Stop stays in teardown with the transport still published.
	readerBlocked := make(chan struct{})
	unblockReader := make(chan struct{})
	releaseReader := sync.OnceFunc(func() { close(unblockReader) })
	t.Cleanup(releaseReader)
	client.On(func(SessionLifecycleEvent) {
		close(readerBlocked)
		<-unblockReader
	})
	body := `{"jsonrpc":"2.0","method":"session.lifecycle","params":{"type":"session.created","sessionId":"session-1"}}`
	if _, err := fmt.Fprintf(serverConn, "Content-Length: %d\r\n\r\n%s", len(body), body); err != nil {
		t.Fatalf("write lifecycle notification: %v", err)
	}
	select {
	case <-readerBlocked:
	case <-time.After(5 * time.Second):
		t.Fatal("lifecycle handler was not dispatched")
	}
	type callResult struct {
		err      error
		panicked any
	}
	result := make(chan callResult, 1)
	go func() {
		defer func() {
			if r := recover(); r != nil {
				result <- callResult{panicked: r}
			}
		}()
		_, err := client.GetSessionMetadata(context.Background(), "session-1")
		result <- callResult{err: err}
	}()
	select {
	case <-admitted:
	case <-time.After(5 * time.Second):
		t.Fatal("GetSessionMetadata was not admitted before Stop")
	}
	stopped := make(chan error, 1)
	go func() { stopped <- client.Stop() }()
	select {
	case <-transportClosed:
	case <-time.After(5 * time.Second):
		t.Fatal("Stop did not close the transport")
	}
	// Let Stop join the reader and retire the transport before the admitted call uses it.
	releaseReader()
	select {
	case err := <-stopped:
		requireNoError(t, err, "Stop failed")
	case <-time.After(5 * time.Second):
		t.Fatal("Stop did not finish")
	}
	releaseCall()
	select {
	case r := <-result:
		if r.panicked != nil {
			t.Fatalf("GetSessionMetadata panicked after Stop retired the transport: %v", r.panicked)
		}
		if r.err == nil {
			t.Fatal("GetSessionMetadata succeeded on a stopped transport")
		}
	case <-time.After(5 * time.Second):
		t.Fatal("GetSessionMetadata did not fail on a stopped transport")
	}
}

// connectionQueryServer answers the requests Ping, GetStatus, GetAuthStatus and
// ListModels send. With holdConnect, its connect handler closes connected and
// then waits for releaseConnect, keeping Start in progress; a legacy server has
// no connect method, so Start falls back to ping.
type connectionQueryServer struct {
	connection     TCPConnection
	connected      chan struct{}
	releaseConnect func()
	connectCalls   atomic.Int32
	modelsCalls    atomic.Int32
	rejectConnect  atomic.Bool
}

func newConnectionQueryServer(t *testing.T, legacy, holdConnect bool) *connectionQueryServer {
	t.Helper()
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	requireNoError(t, err, "listen")
	release := make(chan struct{})
	s := &connectionQueryServer{
		connection:     TCPConnection{Host: "127.0.0.1", Port: listener.Addr().(*net.TCPAddr).Port},
		connected:      make(chan struct{}),
		releaseConnect: sync.OnceFunc(func() { close(release) }),
	}
	if !holdConnect {
		s.releaseConnect()
	}
	reportConnected := sync.OnceFunc(func() { close(s.connected) })
	reply := func(result string) jsonrpc2.RequestHandler {
		return func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) { return json.RawMessage(result), nil }
	}
	var mux sync.Mutex
	var servers []*jsonrpc2.Client
	t.Cleanup(func() {
		s.releaseConnect()
		listener.Close()
		mux.Lock()
		defer mux.Unlock()
		for _, server := range servers {
			server.Stop()
		}
	})
	go func() {
		for {
			conn, err := listener.Accept()
			if err != nil {
				return
			}
			server := jsonrpc2.NewClient(conn, conn)
			if !legacy {
				server.SetRequestHandler("connect", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
					s.connectCalls.Add(1)
					reportConnected()
					<-release
					if s.rejectConnect.Swap(false) {
						return nil, &jsonrpc2.Error{Code: -32000, Message: "startup rejected"}
					}
					return json.RawMessage(`{"ok":true,"protocolVersion":4,"version":"test"}`), nil
				})
			}
			server.SetRequestHandler("ping", reply(`{"message":"pong","timestamp":"2026-01-01T00:00:00Z","protocolVersion":4}`))
			server.SetRequestHandler("status.get", reply(`{"version":"test","protocolVersion":4}`))
			server.SetRequestHandler("auth.getStatus", reply(`{"isAuthenticated":true}`))
			server.SetRequestHandler("models.list", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				s.modelsCalls.Add(1)
				return json.RawMessage(connectionQueryModelCatalog), nil
			})
			server.SetRequestHandler("decisions.ask", func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				var request struct{ Model string }
				_ = json.Unmarshal(params, &request)
				if request.Model == "plain" {
					return nil, &jsonrpc2.Error{Code: -32000, Message: "plain failure", Data: json.RawMessage(`"detail"`)}
				}
				return nil, &jsonrpc2.Error{Code: -32000, Message: "no decision model", Data: json.RawMessage(`{"kind":"noModel","statusCode":400}`)}
			})
			server.Start()
			mux.Lock()
			servers = append(servers, server)
			mux.Unlock()
		}
	}()
	return s
}

const connectionQueryModelCatalog = `{"models":[{"id":"chat-model","name":"Chat"}],` +
	`"decisionModels":[{"id":"luna","name":"Luna","isDefault":true,"supportsRefusals":false,` +
	`"limits":{"maxJsonDepth":8,"maxLevels":10,"maxOptions":10,"maxQuestions":4,"maxRequestBytes":65536,"minLevels":2,"minOptions":2}}]}`

func connectionQueries(client *Client, ctx context.Context) map[string]func() error {
	return map[string]func() error{
		"Ping":          func() error { _, err := client.Ping(ctx, "x"); return err },
		"GetStatus":     func() error { _, err := client.GetStatus(ctx); return err },
		"GetAuthStatus": func() error { _, err := client.GetAuthStatus(ctx); return err },
		"ListModels":    func() error { _, err := client.ListModels(ctx); return err },
	}
}

func TestClient_ConnectionQueriesLazyStart(t *testing.T) {
	for _, name := range []string{"Ping", "GetStatus", "GetAuthStatus", "ListModels"} {
		t.Run(name, func(t *testing.T) {
			server := newConnectionQueryServer(t, false, false)
			client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: server.connection})
			t.Cleanup(client.ForceStop)
			ctx, cancel := context.WithTimeout(t.Context(), 5*time.Second)
			defer cancel()
			query := connectionQueries(client, ctx)[name]
			for range 2 {
				if err := query(); err != nil {
					t.Fatalf("%s without explicit Start failed: %v", name, err)
				}
			}
			if got := server.connectCalls.Load(); got != 1 {
				t.Fatalf("connect calls = %d, want 1", got)
			}
			if name == "ListModels" && server.modelsCalls.Load() != 1 {
				t.Fatalf("models.list calls = %d, want 1 (cached)", server.modelsCalls.Load())
			}
		})
	}
}

type connectionQueryAdmissionContext struct {
	context.Context
	entered chan struct{}
	release <-chan struct{}
	once    sync.Once
}

func (c *connectionQueryAdmissionContext) Done() <-chan struct{} {
	c.once.Do(func() {
		close(c.entered)
		if c.release != nil {
			<-c.release
		}
	})
	return c.Context.Done()
}

func TestClient_ConnectionQueriesShareFailedStartAndCanRetryLater(t *testing.T) {
	server := newConnectionQueryServer(t, false, true)
	server.rejectConnect.Store(true)
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: server.connection})
	t.Cleanup(client.ForceStop)
	ctx, cancel := context.WithTimeout(t.Context(), 10*time.Second)
	defer cancel()
	started := make(chan error, 1)
	go func() {
		_, err := client.GetStatus(ctx)
		started <- err
	}()
	waitForClosed(t, server.connected, "the initial connect request")

	release := make(chan struct{})
	releaseQueries := sync.OnceFunc(func() { close(release) })
	t.Cleanup(releaseQueries)
	results := make(chan error, 4)
	for _, name := range []string{"Ping", "GetStatus", "GetAuthStatus", "ListModels"} {
		queryCtx := &connectionQueryAdmissionContext{Context: ctx, entered: make(chan struct{}), release: release}
		query := connectionQueries(client, queryCtx)[name]
		go func() { results <- query() }()
		waitForClosed(t, queryCtx.entered, name+" joining the startup attempt")
	}
	server.releaseConnect()
	var startErr error
	select {
	case startErr = <-started:
	case <-ctx.Done():
		t.Fatal("Start did not finish")
	}
	var original *jsonrpc2.Error
	if !errors.As(startErr, &original) || original.Message != "startup rejected" {
		t.Fatalf("Start error = %v, want the handshake rejection", startErr)
	}
	if _, err := client.Ping(ctx, "retry after failure"); err != nil {
		t.Fatalf("fresh query after completed failure failed: %v", err)
	}

	// ListModels must not hold its cache lock while waiting for startup:
	// failed-start cleanup can finish even before the joining queries resume.
	stopped := make(chan struct{})
	go func() {
		client.ForceStop()
		close(stopped)
	}()
	waitForClosed(t, stopped, "failed-start cleanup with queries still waiting")
	releaseQueries()
	for range 4 {
		select {
		case err := <-results:
			if !errors.Is(err, original) {
				t.Errorf("query error = %v, want the original startup failure %v", err, original)
			}
		case <-ctx.Done():
			t.Fatal("a failed-start joiner did not finish")
		}
	}
	if got := server.connectCalls.Load(); got != 2 {
		t.Fatalf("failed-start joiners retried: connect calls = %d, want 2", got)
	}
	if _, err := client.Ping(ctx, "retry"); err != nil {
		t.Fatalf("fresh query after completed failure/cleanup failed: %v", err)
	}
	if got := server.connectCalls.Load(); got != 3 {
		t.Fatalf("connect calls after fresh query = %d, want 3", got)
	}
}

func TestClient_ListModelsKeepsTransportSnapshotAcrossStop(t *testing.T) {
	server := newConnectionQueryServer(t, false, false)
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: server.connection})
	t.Cleanup(client.ForceStop)
	ctx, cancel := context.WithTimeout(t.Context(), 10*time.Second)
	defer cancel()
	requireNoError(t, client.Start(ctx))
	admitted, release := make(chan struct{}), make(chan struct{})
	releaseQuery := sync.OnceFunc(func() { close(release) })
	t.Cleanup(releaseQuery)
	var first atomic.Bool
	client.testHookTransportAcquired = func() {
		if first.CompareAndSwap(false, true) {
			close(admitted)
			<-release
		}
	}
	result := make(chan error, 1)
	go func() {
		_, err := client.ListModels(ctx)
		result <- err
	}()
	waitForClosed(t, admitted, "ListModels acquiring the original transport")
	requireNoError(t, client.Stop())
	if _, err := client.ListModels(ctx); err != nil {
		t.Fatalf("fresh ListModels after Stop failed: %v", err)
	}
	releaseQuery()
	select {
	case err := <-result:
		if err == nil {
			t.Fatal("ListModels on the stopped transport returned the replacement transport's cache")
		}
	case <-ctx.Done():
		t.Fatal("ListModels on the stopped transport did not finish")
	}
	if got := server.connectCalls.Load(); got != 2 {
		t.Fatalf("connect calls = %d, want 2", got)
	}
	if got := server.modelsCalls.Load(); got != 1 {
		t.Fatalf("models.list calls = %d, want 1 on the replacement transport", got)
	}
}

func TestClient_ListDecisionModelsSharesModelsListCache(t *testing.T) {
	server := newConnectionQueryServer(t, false, false)
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: server.connection})
	t.Cleanup(client.ForceStop)
	ctx, cancel := context.WithTimeout(t.Context(), 10*time.Second)
	defer cancel()

	decisionModels, err := client.ListDecisionModels(ctx)
	requireNoError(t, err, "ListDecisionModels failed")
	if len(decisionModels) != 1 || decisionModels[0].ID != "luna" || !decisionModels[0].IsDefault || decisionModels[0].Limits.MaxQuestions != 4 {
		t.Fatalf("decision models = %+v, want luna from decisionModels", decisionModels)
	}
	models, err := client.ListModels(ctx)
	requireNoError(t, err, "ListModels failed")
	if len(models) != 1 || models[0].ID != "chat-model" {
		t.Fatalf("models = %+v, want only chat-model", models)
	}
	if got := server.modelsCalls.Load(); got != 1 {
		t.Fatalf("models.list calls = %d, want 1 shared by both lists", got)
	}
}

func TestClient_ListDecisionModelsKeepsCustomListModelsHandler(t *testing.T) {
	server := newConnectionQueryServer(t, false, false)
	handlerCalls := 0
	client := NewClient(&ClientOptions{
		Mode:    ModeCodingAgent,
		Runtime: server.connection,
		Models: ClientModelOptions{OnListModels: func(context.Context) ([]Model, error) {
			handlerCalls++
			return []Model{{ID: "custom-model"}}, nil
		}},
	})
	t.Cleanup(client.ForceStop)
	ctx, cancel := context.WithTimeout(t.Context(), 10*time.Second)
	defer cancel()

	decisionModels, err := client.ListDecisionModels(ctx)
	requireNoError(t, err, "ListDecisionModels failed")
	if len(decisionModels) != 1 || decisionModels[0].ID != "luna" {
		t.Fatalf("decision models = %+v, want luna from the runtime", decisionModels)
	}
	models, err := client.ListModels(ctx)
	requireNoError(t, err, "ListModels failed")
	if len(models) != 1 || models[0].ID != "custom-model" || handlerCalls != 1 {
		t.Fatalf("models = %+v (handler calls %d), want the custom handler's list", models, handlerCalls)
	}
}

func TestClient_ListModelsHandlerCanCallListDecisionModels(t *testing.T) {
	server := newConnectionQueryServer(t, false, false)
	var client *Client
	var handlerDecisionModels []rpc.DecisionModelInfo
	client = NewClient(&ClientOptions{
		Mode:    ModeCodingAgent,
		Runtime: server.connection,
		Models: ClientModelOptions{OnListModels: func(ctx context.Context) ([]Model, error) {
			decisionModels, err := client.ListDecisionModels(ctx)
			if err != nil {
				return nil, err
			}
			handlerDecisionModels = decisionModels
			return []Model{{ID: "custom-model"}}, nil
		}},
	})
	t.Cleanup(client.ForceStop)
	ctx, cancel := context.WithTimeout(t.Context(), 10*time.Second)
	defer cancel()
	requireNoError(t, client.Start(ctx), "Start failed")

	models, err := client.ListModels(ctx)
	requireNoError(t, err, "ListModels failed")
	if len(models) != 1 || models[0].ID != "custom-model" {
		t.Fatalf("models = %+v, want the custom handler's list", models)
	}
	if len(handlerDecisionModels) != 1 || handlerDecisionModels[0].ID != "luna" {
		t.Fatalf("decision models seen by the handler = %+v, want luna from the runtime", handlerDecisionModels)
	}
}

func TestClient_DecisionsAskMapsDecisionErrorData(t *testing.T) {
	server := newConnectionQueryServer(t, false, false)
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: server.connection})
	t.Cleanup(client.ForceStop)
	ctx, cancel := context.WithTimeout(t.Context(), 10*time.Second)
	defer cancel()
	ask := func(model string) error {
		_, err := client.Decisions().Ask(ctx, &rpc.DecisionsAskRequest{
			Context:   rpc.DecisionContextText{Text: "context"},
			Model:     &model,
			Questions: []rpc.DecisionQuestion{},
		})
		return err
	}

	err := ask("luna")
	var decisionErr *DecisionError
	if !errors.As(err, &decisionErr) {
		t.Fatalf("Ask error = %T %v, want *DecisionError", err, err)
	}
	if decisionErr.Kind != rpc.DecisionErrorKindNoModel || decisionErr.Data.Kind != rpc.DecisionErrorKindNoModel {
		t.Fatalf("kind = %q, data kind = %q, want noModel", decisionErr.Kind, decisionErr.Data.Kind)
	}
	if decisionErr.Data.StatusCode == nil || *decisionErr.Data.StatusCode != 400 {
		t.Fatalf("status code = %v, want 400", decisionErr.Data.StatusCode)
	}
	var rpcErr *RPCError
	if !errors.As(err, &rpcErr) || rpcErr.Message != "no decision model" {
		t.Fatalf("DecisionError does not wrap the RPC error: %v", err)
	}

	err = ask("plain")
	if errors.As(err, &decisionErr) || !errors.As(err, &rpcErr) || rpcErr.Message != "plain failure" {
		t.Fatalf("Ask error without decision data = %T %v, want the unchanged RPC error", err, err)
	}

	constructed := &DecisionError{Kind: rpc.DecisionErrorKindNoModel}
	if got := constructed.Error(); !strings.Contains(got, "noModel") {
		t.Fatalf("Error() without an RPC error = %q, want it to name the kind", got)
	}
	if errors.Unwrap(constructed) != nil {
		t.Fatal("Unwrap() without an RPC error returned a non-nil error")
	}
}

func TestClient_ConnectionQueriesWaitForStart(t *testing.T) {
	server := newConnectionQueryServer(t, false, true)
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: server.connection})
	t.Cleanup(client.ForceStop)
	defer server.releaseConnect()
	var acquired atomic.Bool
	client.testHookTransportAcquired = func() { acquired.Store(true) }
	ctx, cancel := context.WithTimeout(t.Context(), 10*time.Second)
	defer cancel()

	started := make(chan error, 1)
	go func() { started <- client.Start(ctx) }()
	select {
	case <-server.connected:
	case <-ctx.Done():
		t.Fatal("Start did not send connect")
	}

	type queryResult struct {
		name string
		err  error
	}
	names := []string{"Ping", "GetStatus", "GetAuthStatus", "ListModels"}
	results := make(chan queryResult, len(names))
	for _, name := range names {
		admission := &connectionQueryAdmissionContext{Context: ctx, entered: make(chan struct{})}
		query := connectionQueries(client, admission)[name]
		go func() { results <- queryResult{name: name, err: query()} }()
		select {
		case <-admission.entered:
		case result := <-results:
			t.Fatalf("%s returned while Start was in progress: %v", result.name, result.err)
		case <-ctx.Done():
			t.Fatalf("%s did not reach the held startup attempt", name)
		}
	}
	// A request using the transport can also consult Done; distinguish that
	// from a query waiting for the handshake without acquiring the transport.
	if acquired.Load() {
		t.Fatal("a query acquired the transport before the connect reply")
	}

	server.releaseConnect()
	requireNoError(t, <-started, "Start failed")
	for range names {
		select {
		case result := <-results:
			if result.err != nil {
				t.Errorf("%s failed after Start: %v", result.name, result.err)
			}
		case <-ctx.Done():
			t.Fatal("a query did not return after Start")
		}
	}
}

func TestClient_StartWaitingForAnotherStartObservesItsContext(t *testing.T) {
	server := newConnectionQueryServer(t, false, true)
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: server.connection})
	t.Cleanup(client.ForceStop)
	ctx, cancel := context.WithTimeout(t.Context(), 10*time.Second)
	defer cancel()

	started := make(chan error, 1)
	go func() { started <- client.Start(ctx) }()
	select {
	case <-server.connected:
	case <-ctx.Done():
		t.Fatal("Start did not send connect")
	}

	// The first Start is waiting for its connect reply. Two more Starts wait
	// for it, and cancelling one of them ends only that one.
	waiterCtx, cancelWaiter := context.WithCancel(ctx)
	cancelledAdmission := &connectionQueryAdmissionContext{Context: waiterCtx, entered: make(chan struct{})}
	liveAdmission := &connectionQueryAdmissionContext{Context: ctx, entered: make(chan struct{})}
	cancelled := make(chan error, 1)
	go func() { cancelled <- client.Start(cancelledAdmission) }()
	waiting := make(chan error, 1)
	go func() { waiting <- client.Start(liveAdmission) }()
	waitForClosed(t, cancelledAdmission.entered, "cancelled Start joining the queue")
	waitForClosed(t, liveAdmission.entered, "live Start joining the queue")
	cancelWaiter()
	select {
	case err := <-cancelled:
		if !errors.Is(err, context.Canceled) {
			t.Errorf("cancelled Start returned %v, want context.Canceled", err)
		}
	case <-time.After(5 * time.Second):
		t.Fatal("a Start waiting for another Start ignored its cancelled context")
	}
	// The cancelled Start left the queue before returning. Only the handoff
	// goroutine can grant the live one, and only after the first Start
	// releases the lock, so this state is settled rather than racing a wakeup.
	client.startWaitMux.Lock()
	queued := len(client.startWaiters)
	granted := queued == 1 && len(client.startWaiters[0]) > 0
	client.startWaitMux.Unlock()
	if queued != 1 || granted {
		t.Fatalf("cancelling one waiting Start changed the other's place in the queue: %d queued, granted=%t", queued, granted)
	}
	if client.startStopMux.TryLock() {
		client.startStopMux.Unlock()
		t.Fatal("cancelling a waiting Start released the first Start's lock")
	}

	server.releaseConnect()
	for name, result := range map[string]chan error{"first Start": started, "waiting Start": waiting} {
		select {
		case err := <-result:
			if err != nil {
				t.Errorf("%s failed: %v", name, err)
			}
		case <-ctx.Done():
			t.Fatalf("%s did not return after connect was answered", name)
		}
	}
	// The cancelled Start released its claim on the start/stop lock.
	stopped := make(chan error, 1)
	go func() { stopped <- client.Stop() }()
	select {
	case err := <-stopped:
		if err != nil {
			t.Errorf("Stop failed: %v", err)
		}
	case <-ctx.Done():
		t.Fatal("Stop did not return after the cancelled Start")
	}
}

type startWaitGrantContext struct {
	context.Context
	done    chan struct{}
	entered chan struct{}
	release chan struct{}
}

func (c *startWaitGrantContext) Done() <-chan struct{} {
	close(c.entered)
	<-c.release
	return c.done
}

func TestClient_StartWaiterChecksContextAfterGrant(t *testing.T) {
	for _, cancelled := range []bool{false, true} {
		t.Run(fmt.Sprintf("cancelled=%t", cancelled), func(t *testing.T) {
			synctest.Test(t, func(t *testing.T) {
				client := &Client{}
				client.startStopMux.Lock()
				ctx, cancel := context.WithCancel(t.Context())
				defer cancel()
				waitCtx := &startWaitGrantContext{
					Context: ctx,
					done:    make(chan struct{}),
					entered: make(chan struct{}),
					release: make(chan struct{}),
				}
				defer close(waitCtx.done)
				result := make(chan error, 1)
				go func() { result <- client.lockStartStop(waitCtx) }()
				<-waitCtx.entered

				if cancelled {
					cancel()
				}
				client.startStopMux.Unlock()
				synctest.Wait()
				// Resume only after the grant is ready. Context permits Done
				// to close asynchronously after cancellation; delay that signal
				// so select must take the grant and check Err itself.
				close(waitCtx.release)
				synctest.Wait()
				err := <-result
				if err == nil {
					client.startStopMux.Unlock()
				}
				if cancelled && !errors.Is(err, context.Canceled) {
					t.Errorf("cancelled waiter returned %v, want context.Canceled", err)
				} else if !cancelled && err != nil {
					t.Errorf("live waiter returned %v, want nil", err)
				}
				if !client.startStopMux.TryLock() {
					t.Fatal("waiter did not release the start/stop lock")
				}
				client.startStopMux.Unlock()
			})
		})
	}
}

func TestClient_CancelledStartWaitersDoNotAccumulateGoroutines(t *testing.T) {
	client := &Client{}
	client.startStopMux.Lock() // a Start that never finishes
	before := runtime.NumGoroutine()

	const waiters = 200
	var wg sync.WaitGroup
	for range waiters {
		wg.Add(1)
		go func() {
			defer wg.Done()
			ctx, cancel := context.WithTimeout(t.Context(), 20*time.Millisecond)
			defer cancel()
			if err := client.lockStartStop(ctx); !errors.Is(err, context.DeadlineExceeded) {
				t.Errorf("lockStartStop returned %v, want context.DeadlineExceeded", err)
			}
		}()
	}
	wg.Wait()

	client.startWaitMux.Lock()
	queued := len(client.startWaiters)
	client.startWaitMux.Unlock()
	if queued != 0 {
		t.Errorf("%d cancelled waiters are still queued", queued)
	}
	// One shared goroutine keeps waiting on the lock while it is held; the
	// cancelled waiters must not each keep one. Deadline callbacks of the
	// timed-out contexts can still be finishing after wg.Wait, so give that
	// transient teardown time to end before judging, with the lock still held.
	extra := 0
	for deadline := time.Now().Add(5 * time.Second); ; {
		extra = runtime.NumGoroutine() - before
		if extra <= 2 || time.Now().After(deadline) {
			break
		}
		time.Sleep(10 * time.Millisecond)
	}
	if extra > 2 {
		t.Errorf("%d goroutines remain after %d cancelled waiters, want at most 2", extra, waiters)
	}

	// A waiter that is still live gets the lock once the first holder lets go.
	acquired := make(chan error, 1)
	liveAdmission := &connectionQueryAdmissionContext{Context: t.Context(), entered: make(chan struct{})}
	go func() { acquired <- client.lockStartStop(liveAdmission) }()
	waitForClosed(t, liveAdmission.entered, "live waiter joining the queue")
	client.startStopMux.Unlock()
	select {
	case err := <-acquired:
		requireNoError(t, err, "live waiter failed")
	case <-time.After(5 * time.Second):
		t.Fatal("live waiter never acquired the lock")
	}
	client.startStopMux.Unlock()

	// With no waiters left the shared goroutine ends and the lock is free.
	deadline := time.Now().Add(5 * time.Second)
	for {
		client.startWaitMux.Lock()
		running := client.startWaitHandoff
		client.startWaitMux.Unlock()
		if !running && client.startStopMux.TryLock() {
			client.startStopMux.Unlock()
			return
		}
		if time.Now().After(deadline) {
			t.Fatal("start/stop lock handoff did not finish")
		}
		time.Sleep(10 * time.Millisecond)
	}
}

func TestClient_ConnectionQueriesDuringStop(t *testing.T) {
	for _, mode := range []string{"Stop", "ForceStop"} {
		t.Run(mode, func(t *testing.T) {
			server := newConnectionQueryServer(t, false, false)
			client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: server.connection})
			t.Cleanup(client.ForceStop)
			ctx, cancel := context.WithTimeout(t.Context(), 10*time.Second)
			defer cancel()
			requireNoError(t, client.Start(ctx), "Start failed")

			transport := client.client
			// Hold Stop's final cache cleanup after it closes the transport.
			client.modelsCacheMux.Lock()
			releaseCache := sync.OnceFunc(client.modelsCacheMux.Unlock)
			t.Cleanup(releaseCache)
			stopped := make(chan error, 1)
			go func() {
				if mode == "Stop" {
					stopped <- client.Stop()
				} else {
					client.ForceStop()
					stopped <- nil
				}
			}()
			waitForClosed(t, transport.ConnectionClosed(), mode+" closing the transport")

			queries := connectionQueries(client, ctx)
			results := make(chan error, len(queries))
			for _, query := range queries {
				go func() { results <- query() }()
			}
			for range queries {
				select {
				case err := <-results:
					if err == nil {
						t.Errorf("query during %s succeeded", mode)
					}
				case <-ctx.Done():
					t.Fatalf("query blocked or restarted during %s", mode)
				}
			}
			if got := server.connectCalls.Load(); got != 1 {
				t.Fatalf("connect calls during %s = %d, want 1", mode, got)
			}
			releaseCache()
			if err := <-stopped; err != nil {
				t.Fatalf("%s failed: %v", mode, err)
			}
			for name, query := range queries {
				if err := query(); err != nil {
					t.Errorf("fresh %s after completed %s failed: %v", name, mode, err)
				}
			}
			if got := server.connectCalls.Load(); got != 2 {
				t.Fatalf("connect calls after completed %s = %d, want 2", mode, got)
			}
		})
	}
}

func TestClient_RuntimePortDuringStop(t *testing.T) {
	for _, mode := range []string{"Stop", "ForceStop"} {
		t.Run(mode, func(t *testing.T) {
			rpcClient, server, _ := newRuntimeShutdownRpcPair(t)
			t.Cleanup(server.Stop)
			// A client whose own runtime listens on TCP: stopping it clears the port.
			client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: TCPConnection{Host: "127.0.0.1", Port: 4321}})
			client.isExternalServer = false
			client.process = &exec.Cmd{}
			client.client, client.RPC, client.state = rpcClient, rpc.NewServerRPC(rpcClient), stateConnected
			client.processDone = make(chan struct{})
			close(client.processDone)

			var stopped atomic.Bool
			read := make(chan struct{})
			done := make(chan struct{})
			go func() {
				defer close(done)
				first := true
				for !stopped.Load() {
					if client.RuntimePort() == 4321 && first {
						close(read)
						first = false
					}
				}
			}()
			select {
			case <-read:
			case <-time.After(5 * time.Second):
				t.Fatal("RuntimePort did not report the port before stopping")
			}

			if mode == "Stop" {
				if err := client.Stop(); err != nil {
					t.Errorf("Stop failed: %v", err)
				}
			} else {
				client.ForceStop()
			}
			// As above, keep reading for a moment before the flag orders later reads.
			time.Sleep(20 * time.Millisecond)
			stopped.Store(true)
			<-done
			if port := client.RuntimePort(); port != 0 {
				t.Errorf("RuntimePort after %s = %d, want 0", mode, port)
			}
		})
	}
}

func TestClient_StartFallsBackToPingWithoutConnect(t *testing.T) {
	server := newConnectionQueryServer(t, true, false)
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: server.connection})
	t.Cleanup(client.ForceStop)
	ctx, cancel := context.WithTimeout(t.Context(), 10*time.Second)
	defer cancel()
	requireNoError(t, client.Start(ctx), "Start against a server without connect failed")
	if _, err := client.Ping(ctx, "x"); err != nil {
		t.Fatalf("Ping after Start failed: %v", err)
	}
}

func newTestRPCClient(t *testing.T) (*Client, *jsonrpc2.Client) {
	t.Helper()
	rpcClient, server, _ := newRuntimeShutdownRpcPair(t)
	t.Cleanup(server.Stop)
	return &Client{
		client:   rpcClient,
		RPC:      rpc.NewServerRPC(rpcClient),
		sessions: make(map[string]*Session),
	}, server
}

func newRuntimeShutdownRpcPair(t *testing.T) (*jsonrpc2.Client, *jsonrpc2.Client, chan struct{}) {
	t.Helper()
	client, server, shutdown, _ := newRuntimeShutdownRpcPairWithPeer(t)
	return client, server, shutdown
}

func newRuntimeShutdownRpcPairWithPeer(t *testing.T) (*jsonrpc2.Client, *jsonrpc2.Client, chan struct{}, net.Conn) {
	t.Helper()

	clientConn, serverConn := net.Pipe()
	t.Cleanup(func() {
		clientConn.Close()
		serverConn.Close()
	})

	rpcClient := jsonrpc2.NewClient(clientConn, clientConn)
	server := jsonrpc2.NewClient(serverConn, serverConn)
	shutdownCalled := make(chan struct{}, 1)
	server.SetRequestHandler("runtime.shutdown", func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		shutdownCalled <- struct{}{}
		return []byte(`{}`), nil
	})
	rpcClient.Start()
	server.Start()
	return rpcClient, server, shutdownCalled, serverConn
}

func TestClient_ForwardsToolOwnershipToSessionRequests(t *testing.T) {
	tests := []struct {
		name  string
		tools []Tool
	}{
		{name: "omitted"},
		{name: "explicit empty", tools: []Tool{}},
		{name: "handler and declaration", tools: []Tool{
			{Name: "lookup", Handler: func(ToolInvocation) (ToolResult, error) { return ToolResult{}, nil }},
			{Name: "approval"},
		}},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			client, server := newTestRPCClient(t)
			t.Cleanup(func() { client.ForceStop() })

			requests := captureSessionRequests(t, server, "")
			for _, method := range []string{"session.create", "session.resume"} {
				var err error
				if method == "session.create" {
					_, err = client.CreateSession(t.Context(), &CreateSessionOptions{Tools: SessionToolOptions{Definitions: tt.tools}})
				} else {
					_, err = client.ResumeSession(t.Context(), "resumed-tools", &ResumeSessionOptions{Tools: SessionToolOptions{Definitions: tt.tools}})
				}
				if err != nil {
					t.Fatalf("%s failed: %v", method, err)
				}
				var wire map[string]json.RawMessage
				requireNoError(t, json.Unmarshal(<-requests, &wire))
				rawTools, present := sessionWireGroup(wire, "tools")["definitions"]
				if present != (tt.tools != nil) {
					t.Fatalf("%s tools presence = %v, want %v", method, present, tt.tools != nil)
				}
				if !present {
					continue
				}
				var tools []map[string]any
				requireNoError(t, json.Unmarshal(rawTools, &tools))
				if tools == nil || len(tools) != len(tt.tools) {
					t.Fatalf("%s tools = %s, want %d definitions", method, rawTools, len(tt.tools))
				}
				for i, tool := range tools {
					if tool["name"] != tt.tools[i].Name || tool["hasHandler"] != (tt.tools[i].Handler != nil) {
						t.Errorf("%s tool %d = %#v, want name %q and hasHandler %v",
							method, i, tool, tt.tools[i].Name, tt.tools[i].Handler != nil)
					}
					if _, present := tool["handler"]; present {
						t.Errorf("%s tool %d serialized its handler", method, i)
					}
				}
			}
		})
	}
}

// captureSessionRequests answers session.create and session.resume with the requested session
// ID, a workspace path and resultSuffix, and returns each request's params in order.
func captureSessionRequests(t *testing.T, server *jsonrpc2.Client, resultSuffix string) <-chan json.RawMessage {
	t.Helper()
	params := make(chan json.RawMessage, 4)
	for _, method := range []string{"session.create", "session.resume"} {
		server.SetRequestHandler(method, func(raw json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
			params <- append(json.RawMessage(nil), raw...)
			return []byte(`{"sessionId":"` + sessionIDFromParams(t, raw) + `","workspacePath":"/workspace"` + resultSuffix + `}`), nil
		})
	}
	return params
}

// createAndResumeParams creates a session and cold-resumes another against a capturing runtime
// and returns the session.create and session.resume params.
func createAndResumeParams(t *testing.T, clientOptions *ClientOptions, create *CreateSessionOptions, resume *ResumeSessionOptions) (json.RawMessage, json.RawMessage) {
	t.Helper()
	client, server := newTestRPCClient(t)
	if clientOptions != nil {
		client.options = *clientOptions.normalize()
	}
	params := captureSessionRequests(t, server, "")
	_, err := client.CreateSession(t.Context(), create)
	requireNoError(t, err, "CreateSession failed")
	created := <-params
	_, err = client.ResumeSession(t.Context(), "resumed", resume)
	requireNoError(t, err, "ResumeSession failed")
	return created, <-params
}

// assertSessionRequestsWireFields asserts the same wire fields on both session.create and
// session.resume.
func assertSessionRequestsWireFields(t *testing.T, clientOptions *ClientOptions, create *CreateSessionOptions, resume *ResumeSessionOptions, want map[string]any) {
	t.Helper()
	created, resumed := createAndResumeParams(t, clientOptions, create, resume)
	assertWireFields(t, created, want)
	assertWireFields(t, resumed, want)
}

// assertWireFields checks dotted request fields; a nil want asserts the field is omitted.
func assertWireFields(t *testing.T, raw json.RawMessage, want map[string]any) {
	t.Helper()
	var params map[string]any
	requireNoError(t, json.Unmarshal(raw, &params))
	for field, value := range want {
		parts := strings.Split(field, ".")
		group := params
		for _, name := range parts[:len(parts)-1] {
			group = sessionWireGroup(group, name)
		}
		got, present := group[parts[len(parts)-1]]
		if value == nil {
			if present {
				t.Errorf("%s = %v, want omitted", field, got)
			}
		} else if !present || !reflect.DeepEqual(got, value) {
			t.Errorf("%s = %#v (present=%v), want %#v", field, got, present, value)
		}
	}
}

func TestClient_ForwardsCapiOptionsToSessionRequests(t *testing.T) {
	for _, tt := range []struct {
		name string
		capi *CapiSessionOptions
		want any
	}{
		{"omitted", nil, nil},
		{"empty", &CapiSessionOptions{}, map[string]any{}},
		{"efficiency with websocket", &CapiSessionOptions{AutoTier: AutoTierEfficiency, EnableWebSocketResponses: Bool(false)}, map[string]any{"autoTier": "efficiency", "enableWebSocketResponses": false}},
	} {
		t.Run(tt.name, func(t *testing.T) {
			assertSessionRequestsWireFields(t, nil,
				&CreateSessionOptions{Model: "auto", GitHub: SessionGitHubOptions{Capi: tt.capi}},
				&ResumeSessionOptions{Model: "auto", GitHub: SessionGitHubOptions{Capi: tt.capi}},
				map[string]any{"github.capi": tt.want})
		})
	}
}

func TestClient_ForwardsInteractiveUserToSessionRequests(t *testing.T) {
	for _, tt := range []struct {
		name  string
		value *bool
		want  any
	}{
		{"false", Bool(false), false},
		{"omitted", nil, nil},
	} {
		t.Run(tt.name, func(t *testing.T) {
			assertSessionRequestsWireFields(t, nil,
				&CreateSessionOptions{GitHub: SessionGitHubOptions{InteractiveUser: tt.value}},
				&ResumeSessionOptions{GitHub: SessionGitHubOptions{InteractiveUser: tt.value}},
				map[string]any{"github.interactiveUser": tt.want})
		})
	}
}

func TestClient_ForwardsPermissionModeToSessionRequests(t *testing.T) {
	for _, mode := range []rpc.PermissionMode{
		rpc.PermissionModeAssisted,
		"",
	} {
		name := string(mode)
		if name == "" {
			name = "omitted"
		}
		t.Run(name, func(t *testing.T) {
			client, server := newTestRPCClient(t)
			params := captureSessionRequests(t, server, permissionModeResultJSON(mode))
			want := map[string]any{"permissions.mode": nil}
			if mode != "" {
				want["permissions.mode"] = string(mode)
			}

			created, err := client.CreateSession(t.Context(), &CreateSessionOptions{Permissions: SessionPermissionOptions{Mode: mode}})
			requireNoError(t, err, "CreateSession failed")
			assertWireFields(t, <-params, want)
			assertPermissionModeResult(t, created.PermissionModeResult(), mode)

			resumed, err := client.ResumeSession(t.Context(), "permission-mode-resume", &ResumeSessionOptions{Permissions: SessionPermissionOptions{Mode: mode}})
			requireNoError(t, err, "ResumeSession failed")
			assertWireFields(t, <-params, want)
			assertPermissionModeResult(t, resumed.PermissionModeResult(), mode)
		})
	}
}

func TestSessionPermissionModeResultIsIndependentOfSessionState(t *testing.T) {
	reason := "managed_policy"
	session := &Session{permissionModeResult: &rpc.PermissionsSetModeResult{
		Success: false,
		Mode:    rpc.PermissionModeManual,
		Reason:  &reason,
	}}

	*session.PermissionModeResult().Reason = "mutated"

	if got := session.PermissionModeResult().Reason; got == nil || *got != "managed_policy" {
		t.Fatalf("PermissionModeResult().Reason = %v, want managed_policy", got)
	}
}

// permissionModeResultJSON echoes a requested mode as a refused result, so the
// test proves the SDK surfaces the runtime's outcome rather than the request.
func permissionModeResultJSON(mode rpc.PermissionMode) string {
	if mode == "" {
		return ""
	}
	return `,"permissionModeResult":{"success":false,"mode":"manual"}`
}

func assertPermissionModeResult(t *testing.T, got *rpc.PermissionsSetModeResult, requested rpc.PermissionMode) {
	t.Helper()
	if requested == "" {
		if got != nil {
			t.Fatalf("PermissionModeResult() = %+v, want nil", *got)
		}
		return
	}
	if got == nil || got.Success || got.Mode != rpc.PermissionModeManual {
		t.Fatalf("PermissionModeResult() = %+v, want refused manual", got)
	}
}

func TestClient_RefreshCustomInstructionsIsCreateOnly(t *testing.T) {
	if _, ok := reflect.TypeOf(ResumeSessionOptions{}).FieldByName("RefreshCustomInstructions"); ok {
		t.Fatal("ResumeSessionOptions must not expose RefreshCustomInstructions")
	}

	for _, tt := range []struct {
		name    string
		refresh *bool
		want    any
	}{
		{"false", Bool(false), false},
		{"omitted", nil, nil},
	} {
		t.Run(tt.name, func(t *testing.T) {
			client, server := newTestRPCClient(t)
			server.SetRequestHandler("session.detach", func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				return []byte(`{"success":true}`), nil
			})
			t.Cleanup(func() {
				if err := client.Stop(); err != nil {
					t.Errorf("Stop failed: %v", err)
				}
			})
			captured := captureSessionRequests(t, server, "")

			session, err := client.CreateSession(t.Context(), &CreateSessionOptions{Instructions: CreateSessionInstructionOptions{RefreshCustomInstructions: tt.refresh}})
			requireNoError(t, err, "CreateSession failed")
			assertWireFields(t, <-captured, map[string]any{"instructions.refreshCustomInstructions": tt.want})

			requireNoError(t, session.Disconnect(), "Disconnect failed")
			if _, err := client.ResumeSession(t.Context(), session.SessionID, nil); err != nil {
				t.Fatalf("ResumeSession failed: %v", err)
			}
			assertWireFields(t, <-captured, map[string]any{"instructions.refreshCustomInstructions": nil})
		})
	}
}

func TestClient_ForwardsAskUserVariantToSessionRequests(t *testing.T) {
	created, resumed := createAndResumeParams(t, nil,
		&CreateSessionOptions{Interaction: SessionInteractionOptions{AskUserVariant: AskUserVariantElicitation}},
		&ResumeSessionOptions{Interaction: SessionInteractionOptions{AskUserVariant: AskUserVariantLegacy}})
	assertWireFields(t, created, map[string]any{"interaction.askUserVariant": "elicitation"})
	assertWireFields(t, resumed, map[string]any{"interaction.askUserVariant": "legacy"})
	assertSessionRequestsWireFields(t, nil, &CreateSessionOptions{}, nil, map[string]any{"interaction.askUserVariant": nil})
}

func TestClient_EnablesSubagentHooksForCreateAndResume(t *testing.T) {
	for _, tt := range []struct {
		name  string
		hooks *SessionHooks
	}{
		{
			name: "start only",
			hooks: &SessionHooks{
				OnSubagentStart: func(SubagentStartHookInput, HookInvocation) (*SubagentStartHookOutput, error) {
					return nil, nil
				},
			},
		},
		{
			name: "stop only",
			hooks: &SessionHooks{
				OnSubagentStop: func(SubagentStopHookInput, HookInvocation) (*SubagentStopHookOutput, error) {
					return nil, nil
				},
			},
		},
	} {
		t.Run(tt.name, func(t *testing.T) {
			client, server := newTestRPCClient(t)
			requests := captureSessionRequests(t, server, "")
			server.SetRequestHandler("session.detach", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				return []byte(`{"success":true}`), nil
			})

			created, err := client.CreateSession(t.Context(), &CreateSessionOptions{Hooks: SessionHookOptions{Handlers: tt.hooks}})
			requireNoError(t, err, "create session")
			requireNoError(t, created.Disconnect(), "disconnect session")
			resumed, err := client.ResumeSession(t.Context(), created.SessionID, &ResumeSessionOptions{Hooks: SessionHookOptions{Handlers: tt.hooks}})
			requireNoError(t, err, "resume session")
			requireNoError(t, resumed.Disconnect(), "disconnect resumed session")

			for _, method := range []string{"session.create", "session.resume"} {
				var request map[string]any
				if err := json.Unmarshal(<-requests, &request); err != nil {
					t.Fatalf("decode %s request: %v", method, err)
				}
				if sessionWireGroup(request, "hooks")["hasHandlers"] != true {
					t.Errorf("%s hooks = %v, want true", method, sessionWireGroup(request, "hooks")["hasHandlers"])
				}
			}
		})
	}
}

func TestClient_ForwardsDiagnosticsToSessionRequests(t *testing.T) {
	mcpLevel := func(level string) map[string]any {
		return map[string]any{"sources": map[string]any{"mcp": map[string]any{"level": level}}}
	}
	created, resumed := createAndResumeParams(t, nil,
		&CreateSessionOptions{Diagnostics: diagnosticsConfiguration(rpc.DiagnosticLogLevelDebug)},
		&ResumeSessionOptions{Diagnostics: diagnosticsConfiguration(rpc.DiagnosticLogLevelTrace)})
	assertWireFields(t, created, map[string]any{"diagnostics": mcpLevel("debug")})
	assertWireFields(t, resumed, map[string]any{"diagnostics": mcpLevel("trace")})
	assertSessionRequestsWireFields(t, nil, &CreateSessionOptions{}, nil, map[string]any{"diagnostics": nil})
}

func diagnosticsConfiguration(level rpc.DiagnosticLogLevel) *rpc.DiagnosticsConfiguration {
	return &rpc.DiagnosticsConfiguration{
		Sources: rpc.DiagnosticSourcesConfiguration{
			MCP: &rpc.MCPDiagnosticSourceConfiguration{Level: level},
		},
	}
}

func TestClient_RejectsInvalidAskUserVariant(t *testing.T) {
	client := &Client{}

	if _, err := client.CreateSession(t.Context(), &CreateSessionOptions{Interaction: SessionInteractionOptions{AskUserVariant: AskUserVariant("unknown")}}); err == nil || !strings.Contains(err.Error(), "AskUserVariant") {
		t.Fatalf("CreateSession error = %v, want invalid AskUserVariant error", err)
	}
	if _, err := client.ResumeSession(t.Context(), "cold-resume", &ResumeSessionOptions{Interaction: SessionInteractionOptions{AskUserVariant: AskUserVariant("unknown")}}); err == nil || !strings.Contains(err.Error(), "AskUserVariant") {
		t.Fatalf("ResumeSession error = %v, want invalid AskUserVariant error", err)
	}
}

func TestClient_RejectsInvalidWorkingDirectoryTrustBeforeConnecting(t *testing.T) {
	client := &Client{}
	if _, err := client.CreateSession(t.Context(), &CreateSessionOptions{Filesystem: CreateSessionFilesystemOptions{TrustWorkingDirectory: WorkingDirectoryTrust("unknown")}}); err == nil || !strings.Contains(err.Error(), "TrustWorkingDirectory") {
		t.Fatalf("CreateSession error = %v, want invalid TrustWorkingDirectory error", err)
	}
}

func TestClient_ForwardsAdditionalDirectoriesToSessionRequests(t *testing.T) {
	created, resumed := createAndResumeParams(t, nil,
		&CreateSessionOptions{Filesystem: CreateSessionFilesystemOptions{AdditionalDirectories: []string{"/repo/shared", "/repo/generated"}}},
		&ResumeSessionOptions{Filesystem: SessionFilesystemOptions{AdditionalDirectories: []string{"/repo/resumed"}}})
	assertWireFields(t, created, map[string]any{"filesystem.additionalDirectories": []any{"/repo/shared", "/repo/generated"}})
	assertWireFields(t, resumed, map[string]any{"filesystem.additionalDirectories": []any{"/repo/resumed"}})
}

func TestClient_ForwardsCanvasProviderToSessionRequests(t *testing.T) {
	created, resumed := createAndResumeParams(t, nil,
		&CreateSessionOptions{Extensions: SessionExtensionOptions{Identity: &ExtensionInfo{Source: "github-app", Name: "counter-provider"}}, Canvases: SessionCanvasOptions{Provider: &CanvasProviderIdentity{ID: "app:builtin:window-1", Name: String("Built-in")}}},
		&ResumeSessionOptions{Canvases: ResumeSessionCanvasOptions{Provider: &CanvasProviderIdentity{ID: "app:builtin:window-1"}}})
	assertWireFields(t, created, map[string]any{
		"canvases.provider.id":     "app:builtin:window-1",
		"canvases.provider.name":   "Built-in",
		"extensions.identity.name": "counter-provider",
	})
	assertWireFields(t, resumed, map[string]any{"canvases.provider.id": "app:builtin:window-1", "canvases.provider.name": nil})
}

func TestClient_ForwardsNewSessionOptionsToSessionRequests(t *testing.T) {
	zeroContinues, twoContinues := int64(0), int64(2)
	sandbox := func(enabled bool) *rpc.SandboxConfig {
		return &rpc.SandboxConfig{Enabled: enabled, AddCurrentWorkingDirectory: Bool(false), SandboxMCPServers: Bool(true)}
	}
	wireSandbox := func(enabled bool) map[string]any {
		return map[string]any{"enabled": enabled, "addCurrentWorkingDirectory": false, "sandboxMcpServers": true}
	}
	created, resumed := createAndResumeParams(t, nil,
		&CreateSessionOptions{Agents: SessionAgentOptions{ExcludedBuiltinAgents: []string{"explore"}}, Inference: SessionInferenceOptions{AllowMultipleToolCalls: Bool(false), EnableCitations: Bool(true)}, Filesystem: CreateSessionFilesystemOptions{TrackFileChanges: Bool(true)}, Execution: SessionExecutionOptions{Limits: &rpc.SessionLimitsConfig{MaxAiCredits: Float64(30)}, Autopilot: &rpc.AutopilotOptions{ContinuationEnabled: Bool(false), MaxContinues: &zeroContinues}}, Permissions: SessionPermissionOptions{Sandbox: sandbox(true)}},
		&ResumeSessionOptions{Agents: SessionAgentOptions{ExcludedBuiltinAgents: []string{"task"}}, Inference: SessionInferenceOptions{AllowMultipleToolCalls: Bool(true), EnableCitations: Bool(false)}, Filesystem: SessionFilesystemOptions{TrackFileChanges: Bool(false)}, Execution: SessionExecutionOptions{Limits: &rpc.SessionLimitsConfig{MaxAiCredits: Float64(15)}, Autopilot: &rpc.AutopilotOptions{MaxContinues: &twoContinues}}, Permissions: SessionPermissionOptions{Sandbox: sandbox(false)}})
	assertWireFields(t, created, map[string]any{
		"inference.allowMultipleToolCalls": false,
		"inference.enableCitations":        true,
		"filesystem.trackFileChanges":      true,
		"agents.excludedBuiltinAgents":     []any{"explore"},
		"execution.limits.maxAiCredits":    float64(30),
		"execution.autopilot":              map[string]any{"continuationEnabled": false, "maxContinues": float64(0)},
		"permissions.sandbox":              wireSandbox(true),
	})
	assertWireFields(t, resumed, map[string]any{
		"inference.allowMultipleToolCalls": true,
		"inference.enableCitations":        false,
		"filesystem.trackFileChanges":      false,
		"agents.excludedBuiltinAgents":     []any{"task"},
		"execution.limits.maxAiCredits":    float64(15),
		"execution.autopilot":              map[string]any{"maxContinues": float64(2)},
		"permissions.sandbox":              wireSandbox(false),
	})
}

func TestClient_SendsDisabledSkillsAndExcludedToolsOnResume(t *testing.T) {
	// The runtime replaces a loaded session's disabled skills, excluded tools and excluded agents
	// whenever the key is present, so an empty list must reach it to clear them;
	// nil keeps them.
	for _, tc := range []struct {
		name  string
		names []string
		want  any
	}{
		{"omitted", nil, nil},
		{"empty", []string{}, []any{}},
		{"subset", []string{"foo"}, []any{"foo"}},
	} {
		t.Run(tc.name, func(t *testing.T) {
			client, server := newTestRPCClient(t)
			params := captureSessionRequests(t, server, "")
			if _, err := client.ResumeSession(t.Context(), "s1", &ResumeSessionOptions{
				Skills: SessionSkillOptions{DisabledSkills: tc.names},
				Tools:  SessionToolOptions{ExcludedTools: tc.names},
				Agents: SessionAgentOptions{ExcludedBuiltinAgents: tc.names},
			}); err != nil {
				t.Fatal(err)
			}
			assertWireFields(t, <-params, map[string]any{"skills.disabledSkills": tc.want, "tools.excludedTools": tc.want, "agents.excludedBuiltinAgents": tc.want})
		})
	}
}

func TestClient_PreservesIncludedBuiltInAgentsOnCreateAndResume(t *testing.T) {
	for _, tc := range []struct {
		name   string
		agents []string
		want   any
	}{
		{"omitted", nil, nil},
		{"empty", []string{}, []any{}},
		{"subset", []string{"explore"}, []any{"explore"}},
	} {
		t.Run(tc.name, func(t *testing.T) {
			client, server := newTestRPCClient(t)
			params := captureSessionRequests(t, server, "")
			session, err := client.CreateSession(t.Context(), &CreateSessionOptions{Agents: SessionAgentOptions{IncludedBuiltinAgents: tc.agents}})
			requireNoError(t, err)
			_, err = client.ResumeSession(t.Context(), session.SessionID, &ResumeSessionOptions{Agents: SessionAgentOptions{IncludedBuiltinAgents: tc.agents}})
			requireNoError(t, err)
			for range 2 {
				assertWireFields(t, <-params, map[string]any{"agents.includedBuiltinAgents": tc.want})
			}
		})
	}
}

func sessionIDFromParams(t *testing.T, params json.RawMessage) string {
	t.Helper()

	var decoded struct {
		SessionID string `json:"sessionId"`
	}
	requireNoError(t, json.Unmarshal(params, &decoded), "failed to unmarshal request params")
	if decoded.SessionID == "" {
		t.Fatal("expected generated sessionId in request params")
	}
	return decoded.SessionID
}

func TestClient_SessionOpenFailureClosesRegisteredSession(t *testing.T) {
	tests := []struct {
		name       string
		method     string
		sessionID  string
		response   json.RawMessage
		rpcError   *jsonrpc2.Error
		wantErrSub string
	}{
		{"create/RPC failure", "session.create", "failed-session", nil,
			&jsonrpc2.Error{Code: -32000, Message: "session creation failed"}, "failed to create session"},
		{"create/invalid response", "session.create", "failed-session", json.RawMessage(`"invalid"`), nil, "failed to unmarshal response"},
		{"create/session ID mismatch", "session.create", "failed-session", json.RawMessage(`{"sessionId":"different-session"}`), nil,
			"but the caller requested failed-session"},
		{"resume/RPC failure", "session.resume", "resumed-session", nil,
			&jsonrpc2.Error{Code: -32000, Message: "session resume failed"}, "failed to resume session"},
		{"resume/invalid response", "session.resume", "resumed-session", json.RawMessage(`"invalid"`), nil, "failed to unmarshal response"},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			client, server := newTestRPCClient(t)

			captured := make(chan *Session, 1)
			server.SetRequestHandler(tt.method, func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				sessionID := sessionIDFromParams(t, params)
				client.sessionsMux.Lock()
				session := client.sessions[sessionID]
				client.sessionsMux.Unlock()
				captured <- session
				return tt.response, tt.rpcError
			})

			var err error
			switch tt.method {
			case "session.create":
				_, err = client.CreateSession(t.Context(), &CreateSessionOptions{SessionID: tt.sessionID})
			case "session.resume":
				_, err = client.ResumeSession(t.Context(), tt.sessionID, &ResumeSessionOptions{})
			default:
				t.Fatalf("unexpected method %q", tt.method)
			}
			if err == nil || !strings.Contains(err.Error(), tt.wantErrSub) {
				t.Fatalf("%s error = %v, want substring %q", tt.method, err, tt.wantErrSub)
			}

			session := <-captured
			if session == nil {
				t.Fatalf("session was not registered before %s", tt.method)
			}
			assertSessionEventChannelClosed(t, session)
			assertSessionNotRegistered(t, client, tt.sessionID)
		})
	}
}

func TestClient_UnopenedSessionFSProviderValidatesCapabilities(t *testing.T) {
	for _, tc := range []struct {
		name string
		caps *SessionFSCapabilities
		want string
	}{
		{"binary", &SessionFSCapabilities{Binary: true}, "SessionFSBinaryProvider"},
		{"range", &SessionFSCapabilities{ReadFileRange: true}, "SessionFSReadFileRangeProvider"},
		{"sqlite", &SessionFSCapabilities{Sqlite: true}, "SessionFSSqliteProvider"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			transport, runtime, _ := newRuntimeShutdownRpcPair(t)
			t.Cleanup(transport.Stop)
			t.Cleanup(runtime.Stop)
			var resolved []string
			client := &Client{
				client:   transport,
				sessions: make(map[string]*Session),
				options: *(&ClientOptions{
					Mode:      ModeCodingAgent,
					SessionFS: &SessionFSConfig{Capabilities: tc.caps},
					ResolveSessionFSProvider: func(sessionID string) SessionFSProvider {
						resolved = append(resolved, sessionID)
						return noSQLiteSessionFSProvider{}
					},
				}).normalize(),
			}
			client.setupNotificationHandler()
			_, err := runtime.Request(t.Context(), "canvas.close", map[string]any{
				"sessionId": "unopened", "instanceId": "canvas", "canvasId": "canvas", "extensionId": "extension",
			})
			if err == nil || !strings.Contains(err.Error(), "No canvas handler") {
				t.Fatalf("canvas error = %v", err)
			}
			if len(resolved) != 0 {
				t.Fatalf("canvas activated filesystem resolver: %v", resolved)
			}
			_, err = runtime.Request(t.Context(), "sessionFs.readFile", map[string]any{
				"sessionId": "unopened", "path": "/file",
			})
			if err == nil || !strings.Contains(err.Error(), tc.want) {
				t.Fatalf("read error = %v, want %s", err, tc.want)
			}
			if !slices.Equal(resolved, []string{"unopened"}) {
				t.Fatalf("resolved = %v", resolved)
			}
		})
	}
}

func newSQLiteSessionFSClient(t *testing.T) *Client {
	t.Helper()
	client, _ := newTestRPCClient(t)
	client.options = *(&ClientOptions{Mode: ModeCodingAgent, SessionFS: &SessionFSConfig{
		InitialWorkingDirectory: "/",
		SessionStatePath:        "/session-state",
		Conventions:             rpc.SessionFSSetProviderConventionsPosix,
		Capabilities:            &SessionFSCapabilities{Sqlite: true},
	}}).normalize()
	return client
}

func TestClient_CreateSessionInitializationFailureClosesRegisteredSession(t *testing.T) {
	client := newSQLiteSessionFSClient(t)
	var captured *Session
	_, err := client.CreateSession(t.Context(), &CreateSessionOptions{SessionID: "failed-session-fs", State: SessionStateOptions{CreateSessionFSProvider: func(session *Session) SessionFSProvider {
		captured = session
		return noSQLiteSessionFSProvider{}
	}},
	})
	if err == nil || !strings.Contains(err.Error(), "does not implement SessionFSSqliteProvider") {
		t.Fatalf("CreateSession error = %v, want SQLite provider validation error", err)
	}
	if captured == nil {
		t.Fatal("CreateSessionFSProvider did not receive the registered session")
	}
	assertSessionEventChannelClosed(t, captured)
	assertSessionNotRegistered(t, client, "failed-session-fs")
}

func TestClient_ResumeSessionInitializationFailureClosesRegisteredSession(t *testing.T) {
	client := newSQLiteSessionFSClient(t)
	var captured *Session
	_, err := client.ResumeSession(t.Context(), "resumed-session-fs", &ResumeSessionOptions{State: SessionStateOptions{CreateSessionFSProvider: func(session *Session) SessionFSProvider {
		captured = session
		return noSQLiteSessionFSProvider{}
	}},
	})
	if err == nil || !strings.Contains(err.Error(), "does not implement SessionFSSqliteProvider") {
		t.Fatalf("ResumeSession error = %v, want SQLite provider validation error", err)
	}
	if captured == nil {
		t.Fatal("CreateSessionFSProvider did not receive the registered session")
	}
	assertSessionEventChannelClosed(t, captured)
	assertSessionNotRegistered(t, client, "resumed-session-fs")
}

func TestClient_SessionFSProviderInitializationKeepsRegisteredHandlers(t *testing.T) {
	for _, method := range []string{"session.create", "session.resume"} {
		t.Run(method, func(t *testing.T) {
			rpcClient, server, _ := newRuntimeShutdownRpcPair(t)
			t.Cleanup(server.Stop)
			const sessionID = "session-fs-initializing"
			previous := newSession(sessionID, rpcClient, "", false)
			previous.clientSessionAPIs.SessionFS = newSessionFSAdapter(noSQLiteSessionFSProvider{})
			t.Cleanup(previous.stopEventProcessing)
			client := &Client{
				client:   rpcClient,
				RPC:      rpc.NewServerRPC(rpcClient),
				sessions: map[string]*Session{sessionID: previous},
				options:  *(&ClientOptions{Mode: ModeCodingAgent, SessionFS: &SessionFSConfig{}}).normalize(),
			}
			client.setupNotificationHandler()
			readFile := func() error {
				_, err := server.Request(t.Context(), "sessionFs.readFile", map[string]any{
					"sessionId": sessionID,
					"path":      "/events.jsonl",
				})
				return err
			}
			server.SetRequestHandler(method, func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				if err := readFile(); err != nil {
					return nil, &jsonrpc2.Error{Code: -32603, Message: err.Error()}
				}
				return json.RawMessage(`{"sessionId":"session-fs-initializing"}`), nil
			})

			// Outstanding runtime callbacks can arrive while the replacement provider is constructed.
			var duringInitialization error
			providerCalled := false
			provider := func(session *Session) SessionFSProvider {
				providerCalled = true
				t.Cleanup(session.stopEventProcessing)
				duringInitialization = readFile()
				return noSQLiteSessionFSProvider{}
			}
			var err error
			if method == "session.create" {
				_, err = client.CreateSession(t.Context(), &CreateSessionOptions{SessionID: sessionID, State: SessionStateOptions{CreateSessionFSProvider: provider}})
			} else {
				_, err = client.ResumeSession(t.Context(), sessionID, &ResumeSessionOptions{State: SessionStateOptions{CreateSessionFSProvider: provider}})
			}
			if !providerCalled {
				t.Fatal("CreateSessionFSProvider was not called")
			}
			if duringInitialization != nil {
				t.Errorf("existing SessionFS callback failed during provider initialization: %v", duringInitialization)
			}
			if err != nil {
				t.Fatalf("%s failed: %v", method, err)
			}
		})
	}
}

func assertSessionEventChannelClosed(t *testing.T, session *Session) {
	t.Helper()
	select {
	case <-session.eventDone:
	case <-time.After(time.Second):
		t.Fatal("timed out waiting for session event processing to stop")
	}
}

func assertSessionNotRegistered(t *testing.T, client *Client, sessionID string) {
	t.Helper()
	client.sessionsMux.Lock()
	defer client.sessionsMux.Unlock()
	if _, ok := client.sessions[sessionID]; ok {
		t.Fatalf("session %q is still registered", sessionID)
	}
}

type noSQLiteSessionFSProvider struct{}

func (noSQLiteSessionFSProvider) ReadFile(string) (string, error)         { return "", nil }
func (noSQLiteSessionFSProvider) WriteFile(string, string, *int) error    { return nil }
func (noSQLiteSessionFSProvider) AppendFile(string, string, *int) error   { return nil }
func (noSQLiteSessionFSProvider) Exists(string) (bool, error)             { return false, nil }
func (noSQLiteSessionFSProvider) Stat(string) (*SessionFSFileInfo, error) { return nil, nil }
func (noSQLiteSessionFSProvider) MakeDirectory(string, bool, *int) error  { return nil }
func (noSQLiteSessionFSProvider) ReadDirectory(string) ([]string, error)  { return nil, nil }
func (noSQLiteSessionFSProvider) ReadDirectoryWithTypes(string) ([]rpc.SessionFSReaddirWithTypesEntry, error) {
	return nil, nil
}
func (noSQLiteSessionFSProvider) Remove(string, bool, bool) error { return nil }
func (noSQLiteSessionFSProvider) Rename(string, string) error     { return nil }

type oversizedBinarySessionFSProvider struct{ noSQLiteSessionFSProvider }

func (oversizedBinarySessionFSProvider) ReadFileBytes(string) ([]byte, error) {
	return make([]byte, maxSessionFSBinaryBytes+1), nil
}

func (oversizedBinarySessionFSProvider) WriteFileBytes(string, []byte, *int) error { return nil }

type recordingBinarySessionFSProvider struct {
	noSQLiteSessionFSProvider
	content []byte
	mode    *int
}

func (p *recordingBinarySessionFSProvider) ReadFileBytes(string) ([]byte, error) {
	return p.content, nil
}
func (p *recordingBinarySessionFSProvider) WriteFileBytes(_ string, content []byte, mode *int) error {
	p.content, p.mode = content, mode
	return nil
}

func TestSessionFSAdapterWritesExactBytesAndRejectsInvalidInput(t *testing.T) {
	provider := &recordingBinarySessionFSProvider{}
	adapter := newSessionFSAdapter(provider)
	mode := int64(0o600)
	write := &rpc.SessionFSWriteFileBytesRequest{
		SessionID: "session", Path: "/image.png", Content: "AP/+AQ==", Mode: &mode,
	}
	result, err := adapter.WriteFileBytes(write)
	if err != nil || result != nil || !bytes.Equal(provider.content, []byte{0, 255, 254, 1}) ||
		provider.mode == nil || *provider.mode != 0o600 {
		t.Fatalf("binary write lost content/mode: result=%v err=%v bytes=%v mode=%v", result, err, provider.content, provider.mode)
	}
	for _, content := range []string{"AA==AAAA", "AA==\r\n", strings.Repeat("A", maxSessionFSBinaryContentLength+1)} {
		result, err := adapter.WriteFileBytes(&rpc.SessionFSWriteFileBytesRequest{
			SessionID: "session", Path: "/image.png", Content: content,
		})
		if err != nil || result == nil || !bytes.Equal(provider.content, []byte{0, 255, 254, 1}) {
			t.Fatalf("invalid binary write modified file: result=%v err=%v bytes=%v", result, err, provider.content)
		}
	}
}

func TestSessionFSAdapterRejectsOversizedBinaryRead(t *testing.T) {
	result, err := newSessionFSAdapter(oversizedBinarySessionFSProvider{}).ReadFileBytes(
		&rpc.SessionFSReadFileBytesRequest{SessionID: "session", Path: "/image.png"},
	)
	requireNoError(t, err, "ReadFileBytes returned a transport error")
	if result.Content != "" || result.Error == nil || result.Error.Code != rpc.SessionFSErrorCodeUNKNOWN ||
		result.Error.Message == nil || !strings.Contains(*result.Error.Message, "binary read limit") {
		t.Fatalf("expected a filesystem error without encoded bytes, got %+v", result)
	}
}

func assertRuntimeShutdownNotCalled(t *testing.T, shutdownCalled <-chan struct{}) {
	t.Helper()
	select {
	case <-shutdownCalled:
		t.Fatal("runtime.shutdown should not have been requested")
	default:
	}
}

// recoverPanic runs fn and returns the value it panicked with, or nil.
func recoverPanic(fn func()) (recovered any) {
	defer func() { recovered = recover() }()
	fn()
	return nil
}

func TestClient_SessionFSConfig(t *testing.T) {
	for _, tc := range []struct {
		missing string
		config  SessionFSConfig
	}{
		{"InitialWorkingDirectory", SessionFSConfig{SessionStatePath: "/session-state", Conventions: rpc.SessionFSSetProviderConventionsPosix}},
		{"SessionStatePath", SessionFSConfig{InitialWorkingDirectory: "/", Conventions: rpc.SessionFSSetProviderConventionsPosix}},
	} {
		t.Run("panics when "+tc.missing+" is missing", func(t *testing.T) {
			r := recoverPanic(func() { NewClient(&ClientOptions{Mode: ModeCodingAgent, SessionFS: &tc.config}) })
			if msg, _ := r.(string); !strings.Contains(msg, "SessionFS."+tc.missing+" is required") {
				t.Errorf("Expected panic about SessionFS.%s, got: %v", tc.missing, r)
			}
		})
	}
}

func TestClient_CreateSessionDeletesCloudSessionWhenBinaryProviderValidationFails(t *testing.T) {
	client, requests, cleanup := newInMemoryClientWithOptions(t, &ClientOptions{Mode: ModeCodingAgent,
		SessionFS: &SessionFSConfig{
			InitialWorkingDirectory: "/",
			SessionStatePath:        "/state",
			Conventions:             rpc.SessionFSSetProviderConventionsPosix,
			Capabilities:            &SessionFSCapabilities{Binary: true},
		},
	})
	defer cleanup()

	_, err := client.CreateSession(t.Context(), &CreateSessionOptions{Cloud: &CloudSessionOptions{
		Repository: &CloudSessionRepository{Owner: "github", Name: "copilot-sdk", Branch: "main"},
	}, Permissions: SessionPermissionOptions{OnRequest: PermissionHandler.ApproveAll}, State: SessionStateOptions{CreateSessionFSProvider: func(*Session) SessionFSProvider {
		return noSQLiteSessionFSProvider{}
	}},
	})
	if err == nil || !strings.Contains(err.Error(), "does not implement SessionFSBinaryProvider") {
		t.Fatalf("expected binary provider validation error, got %v", err)
	}
	snapshot := requests.snapshot()
	if len(snapshot) != 2 || snapshot[0].Method != "session.create" || snapshot[1].Method != "session.delete" {
		t.Fatalf("expected create then orphan cleanup, got %+v", snapshot)
	}
	if snapshot[1].Params["sessionId"] != "server-assigned-session-1" {
		t.Fatalf("expected cleanup of server-assigned session, got %+v", snapshot[1])
	}
	client.sessionsMux.Lock()
	defer client.sessionsMux.Unlock()
	if len(client.sessions) != 0 {
		t.Fatalf("failed creation left %d active sessions", len(client.sessions))
	}
}

func TestClient_CreateSessionDeletesCloudSessionWhenProviderValidationFailsAfterCancellation(t *testing.T) {
	client, requests, cleanup := newInMemoryClientWithOptions(t, &ClientOptions{Mode: ModeCodingAgent,
		SessionFS: &SessionFSConfig{
			InitialWorkingDirectory: "/",
			SessionStatePath:        "/state",
			Conventions:             rpc.SessionFSSetProviderConventionsPosix,
			Capabilities:            &SessionFSCapabilities{Binary: true},
		},
	})
	defer cleanup()
	requests.notify = make(chan struct{}, 1)

	providerStarted := make(chan struct{})
	releaseProvider := make(chan struct{})
	release := sync.OnceFunc(func() { close(releaseProvider) })
	defer release()

	ctx, cancel := context.WithCancel(t.Context())
	defer cancel()
	createDone := make(chan error, 1)
	go func() {
		_, err := client.CreateSession(ctx, &CreateSessionOptions{Cloud: &CloudSessionOptions{Repository: &CloudSessionRepository{Owner: "github", Name: "copilot-sdk", Branch: "main"}}, Permissions: SessionPermissionOptions{OnRequest: PermissionHandler.ApproveAll}, State: SessionStateOptions{CreateSessionFSProvider: func(*Session) SessionFSProvider {
			close(providerStarted)
			<-releaseProvider
			return noSQLiteSessionFSProvider{}
		}},
		})
		createDone <- err
	}()

	deadline := time.NewTimer(5 * time.Second)
	defer deadline.Stop()
	select {
	case <-providerStarted:
	case <-deadline.C:
		t.Fatal("session.create did not reach the provider factory")
	}
	cancel()
	select {
	case err := <-createDone:
		if !errors.Is(err, context.Canceled) {
			t.Fatalf("CreateSession error = %v, want context cancellation", err)
		}
	case <-deadline.C:
		t.Fatal("CreateSession did not return after cancellation")
	}
	release()

	for {
		snapshot := requests.snapshot()
		if len(snapshot) >= 2 {
			if len(snapshot) != 2 || snapshot[0].Method != "session.create" || snapshot[1].Method != "session.delete" {
				t.Fatalf("expected one create and one orphan cleanup, got %+v", snapshot)
			}
			if snapshot[1].Params["sessionId"] != "server-assigned-session-1" {
				t.Fatalf("expected cleanup of server-assigned session, got %+v", snapshot[1])
			}
			return
		}
		select {
		case <-requests.notify:
		case <-deadline.C:
			t.Fatalf("cloud session was not deleted after provider validation failed; requests: %+v", snapshot)
		}
	}
}

func TestClient_AuthOptions(t *testing.T) {
	t.Run("token disables logged-in user unless explicitly enabled", func(t *testing.T) {
		for _, tc := range []struct {
			useLoggedInUser *bool
			want            []string
		}{
			{nil, []string{"--auth-token-env", "COPILOT_SDK_AUTH_TOKEN", "--no-auto-login"}},
			{Bool(true), []string{"--auth-token-env", "COPILOT_SDK_AUTH_TOKEN"}},
		} {
			client := NewClient(&ClientOptions{Mode: ModeCodingAgent, GitHub: ClientGitHubOptions{Token: "gho_test_token", UseLoggedInUser: tc.useLoggedInUser}, Runtime: InProcessConnection{}})
			if got := client.inProcessHostConfig("").Args; !reflect.DeepEqual(got, tc.want) {
				t.Errorf("UseLoggedInUser=%v args = %v, want %v", tc.useLoggedInUser, got, tc.want)
			}
		}
	})

	t.Run("should panic when GitHubToken is used with TCPConnection", func(t *testing.T) {
		r := recoverPanic(func() {
			NewClient(&ClientOptions{Mode: ModeCodingAgent, GitHub: ClientGitHubOptions{Token: "gho_test_token"}, Runtime: TCPConnection{Host: "localhost", Port: 8080}})
		})
		if msg, _ := r.(string); !strings.Contains(msg, "GitHub.Token cannot be used with TCPConnection") {
			t.Errorf("Expected panic message about auth options, got: %v", r)
		}
	})
}

func TestClient_TCPRejectsRuntimeOnlyOptionsByName(t *testing.T) {
	tests := []struct {
		name      string
		configure func(*ClientOptions)
	}{
		{"GitHub.Token", func(options *ClientOptions) { options.GitHub.Token = "token" }},
		{"GitHub.UseLoggedInUser", func(options *ClientOptions) { options.GitHub.UseLoggedInUser = Bool(false) }},
		{"Observability.LogLevel", func(options *ClientOptions) { options.Observability.LogLevel = "none" }},
		{"Observability.Telemetry", func(options *ClientOptions) { options.Observability.Telemetry = &TelemetryConfig{} }},
	}
	for _, test := range tests {
		t.Run(test.name, func(t *testing.T) {
			options := &ClientOptions{
				Mode:    ModeCodingAgent,
				Runtime: TCPConnection{Host: "localhost", Port: 9000},
			}
			test.configure(options)
			defer func() {
				recovered := recover()
				if recovered == nil || !strings.Contains(fmt.Sprint(recovered), test.name) {
					t.Fatalf("expected validation naming %s, got %v", test.name, recovered)
				}
			}()
			NewClient(options)
		})
	}
}

func TestClient_TCPOmitsOwnedStartupOptions(t *testing.T) {
	for _, field := range []string{"BaseDirectory", "SessionIdleTimeoutSeconds"} {
		for _, value := range []any{ClientOptions{}, TCPConnection{}} {
			if _, exists := reflect.TypeOf(value).FieldByName(field); exists {
				t.Fatalf("%T exposes owned startup option %s", value, field)
			}
		}
		for _, value := range []any{SpawnedStdioConnection{}, SpawnedTCPConnection{}, InProcessConnection{}} {
			if _, exists := reflect.TypeOf(value).FieldByName(field); !exists {
				t.Fatalf("%T omits owned startup option %s", value, field)
			}
		}
	}
}

func TestClient_TCPAllowsClientCallbacksWithDefaultRuntimeOptions(t *testing.T) {
	client := NewClient(&ClientOptions{
		Mode:    ModeEmpty,
		Runtime: TCPConnection{Host: "localhost", Port: 9000},
		Models: ClientModelOptions{OnListModels: func(context.Context) ([]Model, error) {
			return []Model{{ID: "host-model"}}, nil
		}},
	})
	models, err := client.ListModels(t.Context())
	if err != nil || len(models) != 1 || models[0].ID != "host-model" {
		t.Fatalf("client model callback with default runtime settings = %v, %v", models, err)
	}
}

func TestClient_EnvOptions(t *testing.T) {
	t.Run("should default to inherit from current process", func(t *testing.T) {
		client := NewClient(&ClientOptions{Mode: ModeCodingAgent})

		if want := os.Environ(); !reflect.DeepEqual(client.environment, want) {
			t.Errorf("Expected Env to be %v, got %v", want, client.environment)
		}
	})

	t.Run("should allow empty environment", func(t *testing.T) {
		client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: SpawnedStdioConnection{Env: []string{}}})

		if client.environment == nil {
			t.Error("Expected Env to be non-nil empty slice")
		}
		if len(client.environment) != 0 {
			t.Errorf("Expected 0 environment variables, got %d", len(client.environment))
		}
	})
}

func TestClient_ProcessFileLoggingEnvironment(t *testing.T) {
	for _, tc := range []struct {
		name string
		mode ClientMode
		env  []string
		want string
	}{
		{name: "coding-agent mode enables process logs", mode: ModeCodingAgent, env: []string{"COPILOT_RUNTIME_PROCESS_FILE_LOGGING=0"}, want: "1"},
		{name: "empty mode preserves caller opt-in", mode: ModeEmpty, env: []string{"COPILOT_RUNTIME_PROCESS_FILE_LOGGING=1"}, want: "1"},
		{name: "empty mode preserves caller opt-out", mode: ModeEmpty, env: []string{"COPILOT_RUNTIME_PROCESS_FILE_LOGGING=0"}, want: "0"},
		{name: "empty mode leaves logging unset", mode: ModeEmpty, env: []string{}, want: ""},
	} {
		t.Run(tc.name, func(t *testing.T) {
			client := NewClient(&ClientOptions{Mode: tc.mode, Runtime: SpawnedStdioConnection{Path: os.Args[0], BaseDirectory: t.TempDir(), WorkingDirectory: filepath.Join(t.TempDir(), "missing"), Env: tc.env}})

			err := client.startCLIServer(context.Background())
			if err == nil || !strings.Contains(err.Error(), "failed to start CLI server") {
				t.Fatalf("expected process start to fail in missing working directory, got %v", err)
			}
			if got := getEnvValue(client.process.Env, "COPILOT_RUNTIME_PROCESS_FILE_LOGGING"); got != tc.want {
				t.Errorf("process file logging environment = %q, want %q", got, tc.want)
			}
		})
	}
}

func TestClient_StartFailureNamesAWorkingDirectoryThatIsAFile(t *testing.T) {
	file := filepath.Join(t.TempDir(), "file")
	requireNoError(t, os.WriteFile(file, nil, 0o600))
	missingParent := t.TempDir()
	for _, tc := range []struct {
		name string
		dir  string
		want string
	}{
		{name: "file", dir: file, want: "working directory " + file + " does not exist or is not a directory"},
		{name: "below a file", dir: filepath.Join(file, "child"), want: "working directory " + filepath.Join(file, "child") + " does not exist or is not a directory"},
		{name: "missing", dir: filepath.Join(missingParent, "missing"), want: "working directory " + filepath.Join(missingParent, "missing") + " does not exist or is not a directory"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			for _, connection := range []RuntimeConnection{SpawnedStdioConnection{Path: os.Args[0]}, SpawnedTCPConnection{Path: os.Args[0]}} {
				switch conn := connection.(type) {
				case SpawnedStdioConnection:
					conn.BaseDirectory, conn.WorkingDirectory = t.TempDir(), tc.dir
					connection = conn
				case SpawnedTCPConnection:
					conn.BaseDirectory, conn.WorkingDirectory = t.TempDir(), tc.dir
					connection = conn
				}
				client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: connection})
				err := client.startCLIServer(context.Background())
				if err == nil || !strings.Contains(err.Error(), "failed to start CLI server") || !strings.Contains(err.Error(), tc.want) {
					t.Fatalf("%T: expected an error containing %q, got %v", connection, tc.want, err)
				}
			}
		})
	}
}

func TestClient_TelemetryCaptureOverridesEnvironment(t *testing.T) {
	for _, capture := range []bool{false, true} {
		t.Run(strconv.FormatBool(capture), func(t *testing.T) {
			client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Observability: ClientObservabilityOptions{Telemetry: &TelemetryConfig{CaptureContent: Bool(capture)}}, Runtime: SpawnedStdioConnection{Path: os.Args[0], BaseDirectory: t.TempDir(), WorkingDirectory: filepath.Join(t.TempDir(), "missing"), Env: []string{"OTEL_INSTRUMENTATION_GENAI_CAPTURE_CONTENT=SPAN_AND_EVENT"}}})
			err := client.startCLIServer(context.Background())
			if err == nil || !strings.Contains(err.Error(), "failed to start CLI server") {
				t.Fatalf("expected process start to fail in missing working directory, got %v", err)
			}
			want := "NO_CONTENT"
			if capture {
				want = "SPAN_ONLY"
			}
			if got := getEnvValue(client.process.Env, "OTEL_INSTRUMENTATION_GENAI_CAPTURE_CONTENT"); got != want {
				t.Errorf("content capture mode = %q, want %q", got, want)
			}
			if got := getEnvValue(client.process.Env, "OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT"); got != strconv.FormatBool(capture) {
				t.Errorf("legacy content capture = %q, want %q", got, strconv.FormatBool(capture))
			}
		})
	}
}

func TestClient_InternalTestOptions(t *testing.T) {
	api, github, proxy, noProxy, ca := "http://replay", "http://github-replay", "http://interception", "", "/test/ca.pem"
	inherited := []string{"HTTP_PROXY=inherited", "UNRELATED=preserved"}
	opts := &InternalTestOptions{
		CopilotAPIURL: &api, GitHubAPIURL: &github, ProxyURL: &proxy, NoProxy: &noProxy, CACertificatePath: &ca,
	}
	for _, transport := range []string{"stdio", "inprocess"} {
		t.Run(transport, func(t *testing.T) {
			client := NewClient(&ClientOptions{Mode: ModeCodingAgent, InternalTestOptions: opts, Runtime: SpawnedStdioConnection{Path: os.Args[0], WorkingDirectory: filepath.Join(t.TempDir(), "missing"), Env: inherited}})
			var environment map[string]string
			if transport == "stdio" {
				if err := client.startCLIServer(context.Background()); err == nil {
					t.Fatal("expected process start to fail in missing working directory")
				}
				environment = make(map[string]string)
				for _, entry := range client.process.Env {
					key, value, _ := strings.Cut(entry, "=")
					environment[key] = value
				}
			} else {
				environment = client.inProcessHostConfig("").Environment
			}
			for key, value := range map[string]string{
				"COPILOT_API_URL": api, "COPILOT_DEBUG_GITHUB_API_URL": github,
				"HTTP_PROXY": proxy, "HTTPS_PROXY": proxy,
				"NO_PROXY":            noProxy,
				"NODE_EXTRA_CA_CERTS": ca, "SSL_CERT_FILE": ca, "REQUESTS_CA_BUNDLE": ca,
				"CURL_CA_BUNDLE": ca, "GIT_SSL_CAINFO": ca,
			} {
				if runtime.GOOS == "windows" {
					key = strings.ToUpper(key)
				}
				if environment[key] != value {
					t.Errorf("%s = %q, want %q", key, environment[key], value)
				}
			}
			if environment["UNRELATED"] != "preserved" || inherited[0] != "HTTP_PROXY=inherited" {
				t.Fatal("test options changed inherited configuration")
			}
		})
	}
	t.Run("external runtime rejected", func(t *testing.T) {
		got := recoverPanic(func() {
			NewClient(&ClientOptions{Mode: ModeCodingAgent, InternalTestOptions: opts, Runtime: TCPConnection{Host: "localhost", Port: 8080}})
		})
		if got != "InternalTestOptions requires a runtime owned by this client" {
			t.Fatalf("unexpected panic: %v", got)
		}
	})
}

func TestClient_NativeFreeBuild(t *testing.T) {
	dir := t.TempDir()
	source := filepath.Join(dir, "main.go")
	if err := os.WriteFile(source, []byte(`package main

import (
	"fmt"
	copilot "github.com/microsoft/copilot-sdk/go/v2"
)

func main() {
	client := copilot.NewClient(&copilot.ClientOptions{
		Mode: copilot.ModeCodingAgent,
		Runtime: copilot.TCPConnection{Host: "localhost", Port: 1234},
	})
	fmt.Printf("%T\n", client)
}
`), 0600); err != nil {
		t.Fatal(err)
	}

	binary := filepath.Join(dir, "consumer")
	cmd := exec.CommandContext(t.Context(), "go", "build", "-tags", "copilot_no_inprocess", "-o", binary, source)
	if output, err := cmd.CombinedOutput(); err != nil {
		t.Fatalf("build native-free consumer: %v\n%s", err, output)
	}

	// Preserve the toolchain's cgo/crypto policy; the opt-out removes the SDK's
	// FFI dependency, not native dependencies imposed by the standard library.
	cmd = exec.CommandContext(t.Context(), "go", "list", "-tags", "copilot_no_inprocess", "-deps", source)
	output, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("list native-free consumer dependencies: %v\n%s", err, output)
	}
	if strings.Contains(string(output), "github.com/ebitengine/purego") {
		t.Fatalf("native-free consumer includes the SDK's FFI dependency:\n%s", output)
	}
}

func TestClient_InProcessConnection(t *testing.T) {
	t.Run("excludes child-process configuration", func(t *testing.T) {
		for _, field := range []string{"Env", "WorkingDirectory"} {
			if _, found := reflect.TypeFor[InProcessConnection]().FieldByName(field); found {
				t.Fatalf("in-process runtime unexpectedly exposes %s", field)
			}
		}
	})

	t.Run("rejects unavailable native hosting", func(t *testing.T) {
		if inProcessAvailable {
			t.Skip("in-process transport is enabled")
		}

		t.Setenv("COPILOT_SDK_DEFAULT_CONNECTION", "")
		for name, connection := range map[string]RuntimeConnection{"default": nil, "explicit": InProcessConnection{}} {
			t.Run(name, func(t *testing.T) {
				client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: connection})
				err := client.Start(t.Context())
				if err == nil || !strings.Contains(err.Error(), "copilot_no_inprocess") {
					t.Fatalf("Expected unavailable-transport error explaining the build tag, got %v", err)
				}
			})
		}
	})

	t.Run("uses in-process transport", func(t *testing.T) {
		client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: InProcessConnection{}})
		if !client.useInProcess {
			t.Error("Expected useInProcess=true for InProcessConnection")
		}
		if client.useStdio {
			t.Error("Expected useStdio=false for InProcessConnection")
		}
		if client.isExternalServer {
			t.Error("Expected isExternalServer=false for InProcessConnection")
		}
		if client.cliPath != "" {
			t.Errorf("Expected in-process cliPath to stay empty at construction, got %q", client.cliPath)
		}
	})

	t.Run("does not resolve COPILOT_CLI_PATH into cliPath at construction", func(t *testing.T) {
		t.Setenv("COPILOT_CLI_PATH", "/from/env/copilot")
		client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: InProcessConnection{}})
		if client.cliPath != "" {
			t.Errorf("Expected in-process cliPath to stay empty at construction, got %q", client.cliPath)
		}
	})

	t.Run("snapshots inherited environment without changing the process", func(t *testing.T) {
		t.Setenv("SDK_ENV_SNAPSHOT", "first")
		first := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: InProcessConnection{}})
		t.Setenv("SDK_ENV_SNAPSHOT", "second")
		second := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: InProcessConnection{}})
		before := os.Environ()
		if got := first.inProcessHostConfig("").Environment["SDK_ENV_SNAPSHOT"]; got != "first" {
			t.Fatalf("First host inherited value = %q; want first", got)
		}
		if got := second.inProcessHostConfig("").Environment["SDK_ENV_SNAPSHOT"]; got != "second" {
			t.Fatalf("Second host inherited value = %q; want second", got)
		}
		if !reflect.DeepEqual(os.Environ(), before) {
			t.Fatal("Creating native host configurations changed the process environment")
		}
	})

	t.Run("rejects non-UTF-8 telemetry file paths", func(t *testing.T) {
		got := recoverPanic(func() {
			NewClient(&ClientOptions{Mode: ModeCodingAgent, Observability: ClientObservabilityOptions{Telemetry: &TelemetryConfig{FilePath: filepath.Join(t.TempDir(), "telemetry-\xff.jsonl")}}, Runtime: InProcessConnection{}})
		})
		if got != "Telemetry.FilePath must be valid UTF-8 with InProcessConnection" {
			t.Fatalf("Expected non-UTF-8 telemetry path rejection, got %v", got)
		}
	})

	t.Run("preserves non-UTF-8 telemetry file paths for subprocesses", func(t *testing.T) {
		path := filepath.Join(t.TempDir(), "telemetry-\xff.jsonl")
		client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Observability: ClientObservabilityOptions{Telemetry: &TelemetryConfig{FilePath: path}}, Runtime: SpawnedStdioConnection{Path: os.Args[0], WorkingDirectory: filepath.Join(t.TempDir(), "missing")}})
		if err := client.startCLIServer(context.Background()); err == nil {
			t.Fatal("expected process start to fail in missing working directory")
		}
		if got := getEnvValue(client.process.Env, "COPILOT_OTEL_FILE_EXPORTER_PATH"); got != path {
			t.Fatalf("Telemetry file path = %q; want %q", got, path)
		}
	})

	t.Run("snapshots telemetry configuration", func(t *testing.T) {
		path := filepath.Join(t.TempDir(), "telemetry.jsonl")
		captureContent := false
		telemetry := &TelemetryConfig{FilePath: path, CaptureContent: &captureContent}
		client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Observability: ClientObservabilityOptions{Telemetry: telemetry}, Runtime: InProcessConnection{}})
		telemetry.FilePath = filepath.Join(t.TempDir(), "telemetry-\xff.jsonl")
		captureContent = true
		environment := client.inProcessHostConfig("").Environment
		if got := environment["COPILOT_OTEL_FILE_EXPORTER_PATH"]; got != path {
			t.Fatalf("Telemetry file path = %q; want validated path %q", got, path)
		}
		if got := environment["OTEL_INSTRUMENTATION_GENAI_CAPTURE_CONTENT"]; got != "NO_CONTENT" {
			t.Fatalf("Telemetry content capture = %q; want NO_CONTENT", got)
		}
	})

	t.Run("configures per-runtime telemetry without changing the process", func(t *testing.T) {
		before := os.Environ()
		client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Observability: ClientObservabilityOptions{Telemetry: &TelemetryConfig{
			OTLPEndpoint:   "http://collector:4318",
			OTLPProtocol:   "http/protobuf",
			FilePath:       "/telemetry-\u00e9.jsonl",
			ExporterType:   "file",
			SourceName:     "inprocess-sdk",
			CaptureContent: Bool(false),
		}}, Runtime: InProcessConnection{},
		})
		expected := map[string]string{
			"COPILOT_OTEL_ENABLED":                               "true",
			"OTEL_EXPORTER_OTLP_ENDPOINT":                        "http://collector:4318",
			"OTEL_EXPORTER_OTLP_PROTOCOL":                        "http/protobuf",
			"COPILOT_OTEL_FILE_EXPORTER_PATH":                    "/telemetry-\u00e9.jsonl",
			"COPILOT_OTEL_EXPORTER_TYPE":                         "file",
			"COPILOT_OTEL_SOURCE_NAME":                           "inprocess-sdk",
			"OTEL_INSTRUMENTATION_GENAI_CAPTURE_CONTENT":         "NO_CONTENT",
			"OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT": "false",
		}
		environment := client.inProcessHostConfig("").Environment
		for key, want := range expected {
			if got := environment[key]; got != want {
				t.Fatalf("Telemetry environment %s = %q; want %q", key, got, want)
			}
		}
		if !reflect.DeepEqual(os.Environ(), before) {
			t.Fatal("Telemetry configuration changed the process environment")
		}
	})

	t.Run("forwards typed runtime options", func(t *testing.T) {
		apiURL, proxyURL := "http://127.0.0.1:1234", "http://typed-proxy"
		client := NewClient(&ClientOptions{GitHub: ClientGitHubOptions{Token: "test-token", UseLoggedInUser: Bool(false)}, Observability: ClientObservabilityOptions{LogLevel: "debug"}, Mode: ModeEmpty, InternalTestOptions: &InternalTestOptions{
			CopilotAPIURL: &apiURL,
			ProxyURL:      &proxyURL,
		}, Runtime: InProcessConnection{BaseDirectory: "/copilot-home", SessionIdleTimeoutSeconds: 30},
		})

		config := client.inProcessHostConfig("")
		expectedArgs := []string{
			"--log-level", "debug",
			"--auth-token-env", "COPILOT_SDK_AUTH_TOKEN",
			"--no-auto-login",
			"--session-idle-timeout", "30",
		}
		if !reflect.DeepEqual(config.Args, expectedArgs) {
			t.Fatalf("Expected managed arguments %v, got %v", expectedArgs, config.Args)
		}
		expectedEnvironment := map[string]string{
			"COPILOT_SDK_AUTH_TOKEN": "test-token",
			"COPILOT_HOME":           "/copilot-home",
			"COPILOT_CACHE_HOME":     filepath.Join("/copilot-home", "cache"),
			"COPILOT_DISABLE_KEYTAR": "1",
			"COPILOT_API_URL":        "http://127.0.0.1:1234",
			"HTTP_PROXY":             proxyURL,
			"HTTPS_PROXY":            proxyURL,
		}
		if runtime.GOOS != "windows" {
			expectedEnvironment["http_proxy"] = proxyURL
			expectedEnvironment["https_proxy"] = proxyURL
		}
		for key, want := range expectedEnvironment {
			if got := config.Environment[key]; got != want {
				t.Fatalf("Managed environment %s = %q; want %q", key, got, want)
			}
		}
	})

	// Both supported and third-party integrations are forwarded; the runtime validates them.
	for _, integration := range []string{"microsoft/vscode", "third-party/integration"} {
		t.Run("forwards CLI login sync integration "+integration, func(t *testing.T) {
			t.Setenv("GITHUB_COPILOT_INTEGRATION_ID", integration)
			client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: InProcessConnection{}})
			t.Setenv("GITHUB_COPILOT_INTEGRATION_ID", "changed/after-construction")

			config := client.inProcessHostConfig(getEnvValue(client.environment, "GITHUB_COPILOT_INTEGRATION_ID"))
			if expectedArgs := []string{"--cli-login-sync-integration-id=" + integration}; !reflect.DeepEqual(config.Args, expectedArgs) {
				t.Fatalf("Expected CLI login sync arguments %v, got %v", expectedArgs, config.Args)
			}
		})
	}
}

func TestClient_InProcessEnvironmentEncoding(t *testing.T) {
	t.Parallel()

	inherited := []string{
		"HOME=/home/\xff",
		"INVALID_\xff_KEY=ignored",
		"SDK_UNCHANGED=/home/\u00e9",
		"EMPTY=",
	}
	expected := map[string]string{
		"SDK_UNCHANGED": "/home/\u00e9",
		"EMPTY":         "",
	}
	for _, key := range []string{
		"http_proxy", "HTTP_PROXY", "https_proxy", "HTTPS_PROXY",
		"COPILOT_PROXY_KERBEROS_SPN", "TMPDIR",
	} {
		inherited = append(inherited, key+"=before\xffafter\xfe")
		if runtime.GOOS == "windows" {
			key = strings.ToUpper(key)
		}
		expected[key] = "\uFFFD"
	}
	client := &Client{options: *(&ClientOptions{Mode: ModeCodingAgent}).normalize(), environment: inherited}
	encoded, err := json.Marshal(client.inProcessHostConfig("").Environment)
	requireNoError(t, err)
	var environment map[string]string
	requireNoError(t, json.Unmarshal(encoded, &environment))
	if !reflect.DeepEqual(environment, expected) {
		t.Fatalf("serialized inherited environment = %q; want %q", environment, expected)
	}

	proxyURL := "http://typed-proxy"
	client.options.BaseDirectory = "typed-home"
	client.options.InternalTestOptions = &InternalTestOptions{ProxyURL: &proxyURL}
	expected["COPILOT_HOME"] = "typed-home"
	expected["COPILOT_CACHE_HOME"] = filepath.Join("typed-home", "cache")
	for _, key := range []string{"http_proxy", "HTTP_PROXY", "https_proxy", "HTTPS_PROXY"} {
		if runtime.GOOS == "windows" {
			key = strings.ToUpper(key)
		}
		expected[key] = proxyURL
	}
	if got := client.inProcessHostConfig("").Environment; !reflect.DeepEqual(got, expected) {
		t.Fatalf("typed startup environment = %q; want %q", got, expected)
	}
}

func TestClient_DefaultConnection(t *testing.T) {
	for _, tc := range []struct {
		name      string
		override  string
		wantStdio bool
	}{
		{"defaults to in-process when override is unset", "", false},
		{"selects in-process case-insensitively", "InPrOcEsS", false},
		{"accepts explicit stdio override", "STDIO", true},
	} {
		t.Run(tc.name, func(t *testing.T) {
			t.Setenv(defaultConnectionEnvVar, tc.override)
			client := NewClient(&ClientOptions{Mode: ModeCodingAgent})
			if client.useStdio != tc.wantStdio || client.useInProcess == tc.wantStdio {
				t.Fatalf("Expected stdio=%v, got useStdio=%v useInProcess=%v", tc.wantStdio, client.useStdio, client.useInProcess)
			}
		})
	}

	t.Run("matches environment keys using platform casing", func(t *testing.T) {
		lowerKey := strings.ToLower(defaultConnectionEnvVar)
		for _, tc := range []struct {
			env       []string
			wantStdio bool
		}{
			{[]string{lowerKey + "=stdio"}, runtime.GOOS == "windows"},
			{[]string{defaultConnectionEnvVar + "=inprocess", lowerKey + "=stdio"}, runtime.GOOS == "windows"},
			{[]string{lowerKey + "=inprocess", defaultConnectionEnvVar + "=stdio"}, true},
		} {
			_, stdio := resolveDefaultConnection(tc.env).(SpawnedStdioConnection)
			if stdio != tc.wantStdio {
				t.Fatalf("environment %q: stdio = %v, want %v on %s", tc.env, stdio, tc.wantStdio, runtime.GOOS)
			}
		}
	})

	t.Run("child environment does not change the resolved transport", func(t *testing.T) {
		t.Setenv(defaultConnectionEnvVar, "stdio")
		connection := ForDefault(nil).(SpawnedStdioConnection)
		connection.Env = []string{defaultConnectionEnvVar + "=inprocess", "FOO=bar"}
		client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: connection})
		if !client.useStdio || client.useInProcess {
			t.Fatalf("Expected the captured stdio transport, got useStdio=%v useInProcess=%v", client.useStdio, client.useInProcess)
		}
		if !reflect.DeepEqual(client.environment, connection.Env) {
			t.Fatalf("Child environment = %v; want %v", client.environment, connection.Env)
		}
	})

	t.Run("explicit connection takes precedence", func(t *testing.T) {
		t.Setenv(defaultConnectionEnvVar, "inprocess")

		client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: SpawnedTCPConnection{Port: 1234}})

		if client.useInProcess || client.useStdio || client.port != 1234 {
			t.Fatalf("Expected explicit TCP connection to win, got useStdio=%v useInProcess=%v port=%d", client.useStdio, client.useInProcess, client.port)
		}
	})

	t.Run("panics for invalid override", func(t *testing.T) {
		t.Setenv(defaultConnectionEnvVar, "tcp")
		if recoverPanic(func() { NewClient(&ClientOptions{Mode: ModeCodingAgent}) }) == nil {
			t.Fatal("Expected invalid default connection override to panic")
		}
	})

	t.Run("explicit connections ignore invalid override", func(t *testing.T) {
		t.Setenv(defaultConnectionEnvVar, "invalid")
		for _, connection := range []RuntimeConnection{
			InProcessConnection{}, SpawnedStdioConnection{}, SpawnedTCPConnection{},
			TCPConnection{Host: "localhost", Port: 1234},
		} {
			NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: connection})
		}
	})

}

func TestClient_ConnectionLevelEnv(t *testing.T) {
	t.Run("snapshots the child environment", func(t *testing.T) {
		env := []string{"A=1"}
		client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: SpawnedStdioConnection{Env: env}})
		env[0] = "A=2"
		if got := getEnvValue(client.environment, "A"); got != "1" {
			t.Fatalf("environment changed after construction: %q", got)
		}
	})

	for _, connection := range []RuntimeConnection{
		SpawnedStdioConnection{Env: []string{"ONLY=conn"}},
		SpawnedTCPConnection{Port: 9000, Env: []string{"ONLY=conn"}},
	} {
		client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: connection})
		if len(client.environment) != 1 || client.environment[0] != "ONLY=conn" {
			t.Errorf("%T: expected connection-level Env to be used, got %v", connection, client.environment)
		}
	}
}

func findCLIPathForTest(t *testing.T) string {
	t.Helper()

	if cliPath := os.Getenv("COPILOT_CLI_PATH"); cliPath != "" {
		if info, err := os.Stat(cliPath); err == nil && !info.IsDir() {
			return cliPath
		}
		t.Fatalf("COPILOT_CLI_PATH does not point to a file: %s", cliPath)
	}

	nodeDir, err := filepath.Abs("../nodejs")
	requireNoError(t, err)
	command := exec.Command(
		"node",
		"node_modules/tsx/dist/cli.mjs",
		"scripts/prepare-runtime.ts",
		"--print-path",
	)
	command.Dir = nodeDir
	output, err := command.CombinedOutput()
	if err != nil {
		t.Fatalf("failed to prepare pinned Copilot CLI: %v\n%s", err, output)
	}
	cliPath := strings.TrimSpace(string(output))
	if info, err := os.Stat(cliPath); err != nil || info.IsDir() {
		t.Fatalf("prepared Copilot CLI path is not a file: %q", cliPath)
	}
	return cliPath
}

// requestWireJSON marshals a session request so assertWireFields can inspect its wire shape.
func requestWireJSON(t *testing.T, request any) json.RawMessage {
	t.Helper()
	data, err := json.Marshal(request)
	requireNoError(t, err, "Failed to marshal")
	return data
}

// One populated and one empty request per direction pin each field's wire name, session group
// placement and presence semantics: explicit false is kept, unset fields are omitted.
func TestSessionRequests_FieldWireFormat(t *testing.T) {
	check := func(t *testing.T, populated, empty any, want map[string]any) {
		t.Helper()
		assertWireFields(t, requestWireJSON(t, populated), want)
		omitted := make(map[string]any, len(want))
		for field := range want {
			omitted[field] = nil
		}
		assertWireFields(t, requestWireJSON(t, empty), omitted)
	}
	t.Run("create", func(t *testing.T) {
		flexTimeout := int64(120)
		check(t, createSessionRequest{
			ClientName:                         "my-app",
			Name:                               "named at create",
			ReasoningSummary:                   ReasoningSummaryConcise,
			ContextTier:                        ContextTierLongContext,
			ServiceTier:                        &ServiceTierOptions{Tier: rpc.ServiceTierFlex, TimeoutSeconds: &flexTimeout},
			EnableConfigDiscovery:              Bool(false),
			Memory:                             &MemoryConfiguration{Enabled: true, Mode: MemoryModeUserPrompt},
			Agent:                              "test-agent",
			InstructionDirectories:             []string{`C:\extra-instructions`, `C:\more-instructions`},
			MCPOAuthTokenStorage:               "in-memory",
			RequestElicitation:                 Bool(true),
			RequestExitPlanMode:                Bool(true),
			RequestAutoModeSwitch:              Bool(true),
			RequestMCPApps:                     Bool(true),
			IsExperimentalMode:                 Bool(false),
			EnableSessionTelemetry:             Bool(false),
			EnableOnDemandInstructionDiscovery: Bool(false),
			MaxImagesRetained:                  Int(4),
		}, createSessionRequest{}, map[string]any{
			"clientName":                         "my-app",
			"name":                               "named at create",
			"inference.reasoningSummary":         "concise",
			"inference.contextTier":              "long_context",
			"inference.serviceTier":              map[string]any{"tier": "flex", "timeoutSeconds": float64(120)},
			"enableConfigDiscovery":              false,
			"state.memory":                       map[string]any{"enabled": true, "mode": "user-prompt"},
			"agents.selected":                    "test-agent",
			"instructions.directories":           []any{`C:\extra-instructions`, `C:\more-instructions`},
			"mcp.oauthTokenStorage":              "in-memory",
			"interaction.requestElicitation":     true,
			"interaction.requestExitPlanMode":    true,
			"interaction.requestAutoModeSwitch":  true,
			"mcp.enableApps":                     true,
			"experiments.enableExperimentalMode": false,
			"github.telemetryEnabled":            false,
			"instructions.onDemandDiscovery":     false,
			"state.maxImagesRetained":            float64(4),
		})
	})

	t.Run("resume", func(t *testing.T) {
		check(t, resumeSessionRequest{
			SessionID:                          "s1",
			ClientName:                         "my-app",
			ReasoningSummary:                   ReasoningSummaryNone,
			ContextTier:                        ContextTierDefault,
			ServiceTier:                        &ServiceTierOptions{Tier: rpc.ServiceTierDefault},
			EnableConfigDiscovery:              Bool(false),
			Memory:                             &MemoryConfiguration{Enabled: false, Mode: MemoryModeSystemPrompt},
			Agent:                              "test-agent",
			InstructionDirectories:             []string{`C:\resume-instructions`},
			MCPOAuthTokenStorage:               "persistent",
			RequestElicitation:                 Bool(true),
			RequestExitPlanMode:                Bool(true),
			RequestAutoModeSwitch:              Bool(true),
			RequestMCPApps:                     Bool(true),
			IsExperimentalMode:                 Bool(true),
			ContinuePendingWork:                Bool(false),
			EnableSessionTelemetry:             Bool(false),
			EnableOnDemandInstructionDiscovery: Bool(true),
			MaxImagesRetained:                  Int(4),
		}, resumeSessionRequest{SessionID: "s1"}, map[string]any{
			"clientName":                         "my-app",
			"inference.reasoningSummary":         "none",
			"inference.contextTier":              "default",
			"inference.serviceTier":              map[string]any{"tier": "default"},
			"enableConfigDiscovery":              false,
			"state.memory":                       map[string]any{"enabled": false, "mode": "system-prompt"},
			"agents.selected":                    "test-agent",
			"instructions.directories":           []any{`C:\resume-instructions`},
			"mcp.oauthTokenStorage":              "persistent",
			"interaction.requestElicitation":     true,
			"interaction.requestExitPlanMode":    true,
			"interaction.requestAutoModeSwitch":  true,
			"mcp.enableApps":                     true,
			"experiments.enableExperimentalMode": true,
			"continuePendingWork":                false,
			"github.telemetryEnabled":            false,
			"instructions.onDemandDiscovery":     true,
			"state.maxImagesRetained":            float64(4),
		})
	})
}

func TestCreateSessionRequest_TrustAndCustomAgentModelPolicy(t *testing.T) {
	for _, scope := range []WorkingDirectoryTrust{"", WorkingDirectoryTrustUser} {
		t.Run(string(scope), func(t *testing.T) {
			policy := AgentModelPolicy("")
			if scope != "" {
				policy = AgentModelPolicyRequired
			}
			config := CreateSessionOptions{Filesystem: CreateSessionFilesystemOptions{TrustWorkingDirectory: scope}}
			req := createSessionRequest{
				TrustWorkingDirectory: string(config.Filesystem.TrustWorkingDirectory),
				CustomAgents: []CustomAgentConfig{{
					Name: "policy-agent", Prompt: "Use the authored model.", ModelPolicy: policy,
				}},
			}
			data, err := json.Marshal(req)
			requireNoError(t, err)
			var wire map[string]json.RawMessage
			requireNoError(t, json.Unmarshal(data, &wire))
			var agents []map[string]json.RawMessage
			requireNoError(t, json.Unmarshal(sessionWireGroup(wire, "agents")["definitions"], &agents))
			if scope == "" {
				if _, ok := sessionWireGroup(wire, "filesystem")["trustWorkingDirectory"]; ok {
					t.Fatal("unset trustWorkingDirectory must be omitted")
				}
				if _, ok := agents[0]["modelPolicy"]; ok {
					t.Fatal("unset modelPolicy must be omitted")
				}
			} else {
				if string(sessionWireGroup(wire, "filesystem")["trustWorkingDirectory"]) != `"`+string(scope)+`"` {
					t.Fatalf("unexpected trust scope: %s", sessionWireGroup(wire, "filesystem")["trustWorkingDirectory"])
				}
				if string(agents[0]["modelPolicy"]) != `"`+string(policy)+`"` {
					t.Fatalf("unexpected model policy: %s", agents[0]["modelPolicy"])
				}
			}
		})
	}
}

func TestClient_ForwardsResumeSessionTrust(t *testing.T) {
	for _, tt := range []struct {
		trust ResumeWorkingDirectoryTrust
		want  any
	}{{"", nil}, {ResumeWorkingDirectoryTrustSession, "session"}} {
		t.Run(string(tt.trust), func(t *testing.T) {
			client, server := newTestRPCClient(t)
			resumeParams := captureSessionRequests(t, server, "")
			if _, err := client.ResumeSession(t.Context(), "resume-trust", &ResumeSessionOptions{
				Filesystem: SessionFilesystemOptions{TrustWorkingDirectory: tt.trust},
			}); err != nil {
				t.Fatal(err)
			}
			assertWireFields(t, <-resumeParams, map[string]any{"filesystem.trustWorkingDirectory": tt.want})
		})
	}
}

func TestSessionRequests_PluginDirectoriesAndLargeOutput(t *testing.T) {
	pluginDirs := []string{"/tmp/plugins/a", "/tmp/plugins/b"}
	enabled := true
	maxBytes := int64(1024)
	largeOutput := &LargeToolOutputConfig{Enabled: &enabled, MaxSizeBytes: &maxBytes, OutputDirectory: "/tmp/large-output"}
	disabledMCPServers := []string{"local-files", "remote-github"}
	emptyList := []string{}
	set := map[string]any{
		"plugins.directories": []any{"/tmp/plugins/a", "/tmp/plugins/b"},
		"mcp.disabledServers": []any{"local-files", "remote-github"},
		"tools.largeOutput":   map[string]any{"enabled": true, "maxSizeBytes": float64(1024), "outputDir": "/tmp/large-output"},
	}
	// An explicitly empty list must reach the runtime: on resume it unloads the plugins the
	// session mounted from these directories, which omitting the key cannot express.
	empty := map[string]any{"plugins.directories": []any{}, "mcp.disabledServers": []any{}}
	for _, tt := range []struct {
		name    string
		request any
		want    map[string]any
	}{
		{"create set", createSessionRequest{PluginDirectories: pluginDirs, DisabledMCPServers: &disabledMCPServers, LargeOutput: largeOutput}, set},
		{"resume set", resumeSessionRequest{SessionID: "s1", PluginDirectories: pluginDirs, DisabledMCPServers: &disabledMCPServers, LargeOutput: largeOutput}, set},
		{"create empty", createSessionRequest{PluginDirectories: emptyList, DisabledMCPServers: &emptyList}, empty},
		{"resume empty", resumeSessionRequest{SessionID: "s1", PluginDirectories: emptyList, DisabledMCPServers: &emptyList}, empty},
		{"create nil", createSessionRequest{}, map[string]any{"plugins.directories": nil, "mcp.disabledServers": nil, "tools.largeOutput": nil}},
		{"resume nil", resumeSessionRequest{SessionID: "s1"}, map[string]any{"plugins.directories": nil, "mcp.disabledServers": nil}},
	} {
		t.Run(tt.name, func(t *testing.T) {
			assertWireFields(t, requestWireJSON(t, tt.request), tt.want)
		})
	}
}

func TestClient_ForwardsCustomAgentsPresenceToSessionRequests(t *testing.T) {
	tests := []struct {
		name   string
		agents []CustomAgentConfig
		want   any
	}{
		{"omitted", nil, nil},
		// An explicitly empty list must reach the runtime: on resume it replaces the
		// session's custom agents with none, which omitting the key cannot express.
		{"empty", []CustomAgentConfig{}, []any{}},
		{"one agent", []CustomAgentConfig{{Name: "alpha", Prompt: "you are alpha"}},
			[]any{map[string]any{"name": "alpha", "prompt": "you are alpha"}}},
		{"agent MCP servers", []CustomAgentConfig{{
			Name: "alpha", Prompt: "you are alpha",
			MCPServers: map[string]MCPServerConfig{
				"authored": mcpRawServerConfig{"command": "review-tools", "type": "stdio", "revision": json.Number("9007199254740993")},
				"typed":    MCPStdioServerConfig{Command: "typed-tools", Tools: []string{}},
			},
		}}, []any{map[string]any{
			"name": "alpha", "prompt": "you are alpha",
			"mcpServers": map[string]any{
				"authored": map[string]any{"command": "review-tools", "type": "stdio", "revision": json.Number("9007199254740993")},
				"typed":    map[string]any{"command": "typed-tools", "type": "stdio", "tools": []any{}},
			},
		}}},
	}

	// Decodes with UseNumber so integers beyond float64 precision compare exactly.
	assertCustomAgents := func(t *testing.T, params json.RawMessage, want any) {
		t.Helper()
		var payload struct {
			Agents map[string]any `json:"agents"`
		}
		decoder := json.NewDecoder(bytes.NewReader(params))
		decoder.UseNumber()
		requireNoError(t, decoder.Decode(&payload), "Failed to unmarshal")
		got, ok := payload.Agents["definitions"]
		if want == nil {
			if ok {
				t.Errorf("Expected customAgents to be omitted, got %v", got)
			}
			return
		}
		if !ok || !reflect.DeepEqual(got, want) {
			t.Errorf("Expected customAgents %v, got %v (present=%v)", want, got, ok)
		}
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			created, resumed := createAndResumeParams(t, nil,
				&CreateSessionOptions{Model: "auto", Agents: SessionAgentOptions{Definitions: tt.agents}},
				&ResumeSessionOptions{Model: "auto", Agents: SessionAgentOptions{Definitions: tt.agents}})
			assertCustomAgents(t, created, tt.want)
			assertCustomAgents(t, resumed, tt.want)
		})
	}
}

// An explicitly empty collection must reach the runtime: on resume it replaces the session's
// MCP servers, tools or commands with none, which omitting the key cannot express.
func TestClient_ForwardsCollectionPresenceToSessionRequests(t *testing.T) {
	noop := func(CommandContext) error { return nil }
	tests := []struct {
		name  string
		field string
		set   func(*SessionMCPOptions, *SessionToolOptions, *SessionInteractionOptions)
		want  any
	}{
		{"mcp omitted", "mcp.servers", func(m *SessionMCPOptions, _ *SessionToolOptions, _ *SessionInteractionOptions) {}, nil},
		{"mcp empty", "mcp.servers", func(m *SessionMCPOptions, _ *SessionToolOptions, _ *SessionInteractionOptions) {
			m.Servers = map[string]MCPServerConfig{}
		}, map[string]any{}},
		{"mcp one server", "mcp.servers", func(m *SessionMCPOptions, _ *SessionToolOptions, _ *SessionInteractionOptions) {
			m.Servers = map[string]MCPServerConfig{"local": MCPStdioServerConfig{Command: "echo", Tools: []string{"*"}}}
		}, map[string]any{"local": map[string]any{"type": "stdio", "command": "echo", "tools": []any{"*"}}}},
		{"tools omitted", "tools.definitions", func(*SessionMCPOptions, *SessionToolOptions, *SessionInteractionOptions) {}, nil},
		{"tools empty", "tools.definitions", func(_ *SessionMCPOptions, tl *SessionToolOptions, _ *SessionInteractionOptions) {
			tl.Definitions = []Tool{}
		}, []any{}},
		{"tools one tool", "tools.definitions", func(_ *SessionMCPOptions, tl *SessionToolOptions, _ *SessionInteractionOptions) {
			tl.Definitions = []Tool{{Name: "probe_echo", Description: "echo"}}
		}, []any{map[string]any{"name": "probe_echo", "description": "echo", "hasHandler": false}}},
		{"commands omitted", "interaction.commands", func(*SessionMCPOptions, *SessionToolOptions, *SessionInteractionOptions) {}, nil},
		{"commands empty", "interaction.commands", func(_ *SessionMCPOptions, _ *SessionToolOptions, i *SessionInteractionOptions) {
			i.Commands = []CommandDefinition{}
		}, []any{}},
		// Description is not omitempty: an empty description still reaches the runtime.
		{"commands one command", "interaction.commands", func(_ *SessionMCPOptions, _ *SessionToolOptions, i *SessionInteractionOptions) {
			i.Commands = []CommandDefinition{{Name: "deploy", Handler: noop}}
		}, []any{map[string]any{"name": "deploy", "description": ""}}},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			create := &CreateSessionOptions{Model: "auto"}
			tt.set(&create.MCP, &create.Tools, &create.Interaction)
			resume := &ResumeSessionOptions{Model: "auto"}
			tt.set(&resume.MCP, &resume.Tools, &resume.Interaction)
			assertSessionRequestsWireFields(t, nil, create, resume, map[string]any{tt.field: tt.want})
		})
	}
}

func TestSessionRequests_SandboxConfig(t *testing.T) {
	for _, enabled := range []bool{true, false} {
		sandboxConfig := &rpc.SandboxConfig{Enabled: enabled, AddCurrentWorkingDirectory: Bool(false), SandboxMCPServers: Bool(true)}
		expected := map[string]any{"enabled": enabled, "addCurrentWorkingDirectory": false, "sandboxMcpServers": true}
		for name, request := range map[string]any{
			"create": createSessionRequest{SandboxConfig: sandboxConfig},
			"resume": resumeSessionRequest{SessionID: "s1", SandboxConfig: sandboxConfig},
		} {
			t.Run(fmt.Sprintf("%s enabled=%t", name, enabled), func(t *testing.T) {
				if got := sessionWireGroup(wireObject(t, request), "permissions")["sandbox"]; !reflect.DeepEqual(got, expected) {
					t.Errorf("Expected sandboxConfig %v, got %v", expected, got)
				}
			})
		}
	}
	for name, request := range map[string]any{
		"create": createSessionRequest{},
		"resume": resumeSessionRequest{SessionID: "s1"},
	} {
		t.Run(name+" omits unset sandboxConfig", func(t *testing.T) {
			if got, ok := sessionWireGroup(wireObject(t, request), "permissions")["sandbox"]; ok {
				t.Errorf("Expected sandboxConfig to be omitted, got %v", got)
			}
		})
	}
}

func TestToolDefinitionOptionalFieldsWireFormat(t *testing.T) {
	m := wireObject(t, Tool{
		Name:                 "grep",
		Description:          "Custom grep",
		OverridesBuiltInTool: true,
		IsTerminal:           true,
		Defer:                ToolDeferAuto,
		Metadata: map[string]any{
			"github.com/copilot:safeForTelemetry": map[string]any{"name": true, "inputsNames": false},
		},
		Namespace: &ToolNamespace{Name: "word"},
		Handler:   func(_ ToolInvocation) (ToolResult, error) { return ToolResult{}, nil },
	})
	if m["overridesBuiltInTool"] != true || m["isTerminal"] != true || m["defer"] != "auto" {
		t.Errorf("expected overridesBuiltInTool=true, isTerminal=true, defer=auto, got %v", m)
	}
	meta, ok := m["metadata"].(map[string]any)
	if !ok {
		t.Fatalf("expected metadata object, got %v", m)
	}
	if _, ok := meta["github.com/copilot:safeForTelemetry"]; !ok {
		t.Errorf("expected namespaced key preserved, got %v", meta)
	}
	// The empty namespace description must be omitted.
	if !reflect.DeepEqual(m["namespace"], map[string]any{"name": "word"}) {
		t.Fatalf("expected namespace {name: word}, got %v", m["namespace"])
	}

	plain := wireObject(t, Tool{
		Name:        "custom_tool",
		Description: "A custom tool",
		Handler:     func(_ ToolInvocation) (ToolResult, error) { return ToolResult{}, nil },
	})
	for _, key := range []string{"overridesBuiltInTool", "isTerminal", "defer", "metadata", "namespace"} {
		if _, ok := plain[key]; ok {
			t.Errorf("expected %s to be omitted when unset, got %v", key, plain)
		}
	}
}

func TestClient_SessionRequests_AllowMissingPermissionHandler(t *testing.T) {
	for name, call := range map[string]func(context.Context, *Client) error{
		"create nil config": func(ctx context.Context, c *Client) error { _, err := c.CreateSession(ctx, nil); return err },
		"create missing OnPermissionRequest": func(ctx context.Context, c *Client) error {
			_, err := c.CreateSession(ctx, &CreateSessionOptions{})
			return err
		},
		"resume nil config": func(ctx context.Context, c *Client) error { _, err := c.ResumeSession(ctx, "some-id", nil); return err },
	} {
		t.Run(name, func(t *testing.T) {
			client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: SpawnedStdioConnection{Path: "/__nonexistent_copilot_binary__"}})
			err := call(t.Context(), client)
			if err == nil {
				t.Fatal("Expected error when client is not connected")
			}
			if strings.Contains(err.Error(), "OnPermissionRequest") {
				t.Errorf("Did not expect permission handler validation error, got: %v", err)
			}
		})
	}
}

func TestModelInfoPreservesProviderMetadata(t *testing.T) {
	var model Model
	if err := json.Unmarshal([]byte(`{
		"id":"provider/model",
		"name":"Provider Model",
		"capabilities":{"supports":{},"limits":{}},
		"metadata":{"provider":"acme","contextWindow":200000}
	}`), &model); err != nil {
		t.Fatalf("unmarshal model info: %v", err)
	}
	if model.Metadata["provider"] != "acme" || model.Metadata["contextWindow"] != float64(200000) {
		t.Fatalf("metadata = %#v", model.Metadata)
	}
}

func TestModelInfoPreservesMaxOutputTokens(t *testing.T) {
	wireLimits := `{"max_prompt_tokens":128000,"max_output_tokens":16384,"max_context_window_tokens":144384}`
	var model Model
	requireNoError(t, json.Unmarshal([]byte(`{"id":"m","name":"M","capabilities":{"supports":{},"limits":`+wireLimits+`}}`), &model), "unmarshal model info")
	limits := model.Capabilities.Limits
	if limits.MaxOutputTokens == nil || *limits.MaxOutputTokens != 16384 {
		t.Fatalf("MaxOutputTokens = %v, want 16384", limits.MaxOutputTokens)
	}
	encoded, err := json.Marshal(limits)
	requireNoError(t, err, "marshal limits")
	var actual, expected map[string]any
	requireNoError(t, json.Unmarshal(encoded, &actual), "unmarshal encoded limits")
	requireNoError(t, json.Unmarshal([]byte(wireLimits), &expected), "unmarshal wire limits")
	if !reflect.DeepEqual(actual, expected) {
		t.Fatalf("encoded limits = %s, want %s", encoded, wireLimits)
	}
}

func TestModelInfoPreservesNativeProvider(t *testing.T) {
	for _, provider := range []string{
		`{"id":"copilot","kind":"copilot","label":"GitHub Copilot"}`,
		`{"id":"loki:opaque","kind":"loki","label":"Microsoft 365 Copilot"}`,
		`null`,
	} {
		t.Run(provider, func(t *testing.T) {
			var model Model
			requireNoError(t, json.Unmarshal([]byte(`{"id":"shared-model","name":"Shared Model","capabilities":{},"provider":`+provider+`}`), &model))
			var expected *rpc.ModelProviderRef
			requireNoError(t, json.Unmarshal([]byte(provider), &expected))
			if !reflect.DeepEqual(model.Provider, expected) {
				t.Fatalf("provider = %#v, want %#v", model.Provider, expected)
			}
			encoded, err := json.Marshal(model)
			requireNoError(t, err)
			var wire map[string]json.RawMessage
			requireNoError(t, json.Unmarshal(encoded, &wire))
			if expected == nil {
				if _, present := wire["provider"]; present {
					t.Fatal("unattributed model must omit provider")
				}
			} else {
				var actual rpc.ModelProviderRef
				if err := json.Unmarshal(wire["provider"], &actual); err != nil || !reflect.DeepEqual(actual, *expected) {
					t.Fatalf("encoded provider = %s, want %s: %v", wire["provider"], provider, err)
				}
			}
		})
	}
}

func TestListModelsWithCustomHandler(t *testing.T) {
	customModels := []Model{
		{
			ID:   "my-custom-model",
			Name: "My Custom Model",
			Capabilities: ModelCapabilities{
				Supports: &ModelCapabilitiesSupports{Vision: Bool(false), ReasoningEffort: Bool(false)},
				Limits:   &ModelCapabilitiesLimits{MaxContextWindowTokens: new(int64(128000))},
			},
		},
	}

	callCount := 0
	handler := func(ctx context.Context) ([]Model, error) {
		callCount++
		return customModels, nil
	}

	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Models: ClientModelOptions{OnListModels: handler}})

	models, err := client.ListModels(t.Context())
	requireNoError(t, err, "ListModels failed")
	if callCount != 1 {
		t.Errorf("expected handler called once, got %d", callCount)
	}
	if len(models) != 1 || models[0].ID != "my-custom-model" {
		t.Errorf("unexpected models: %+v", models)
	}
	if _, err := client.ListModels(t.Context()); err != nil || callCount != 1 {
		t.Errorf("expected cached second ListModels, got err=%v calls=%d", err, callCount)
	}
	if client.RPC != nil || client.state != stateDisconnected {
		t.Fatal("custom OnListModels started the runtime")
	}
}

func TestModelBillingTokenPricesJSON(t *testing.T) {
	wire := `{"multiplier":1.5,"tokenPrices":{"inputPrice":2.0,"outputPrice":8.0,"cacheReadPrice":0.5,"batchSize":1000000,"maxPromptTokens":128000,
		"longContext":{"inputPrice":4.0,"outputPrice":16.0,"cacheReadPrice":1.0,"maxPromptTokens":1000000}}}`
	expected := rpc.ModelBillingTokenPrices{
		InputPrice:      Float64(2.0),
		OutputPrice:     Float64(8.0),
		CacheReadPrice:  Float64(0.5),
		BatchSize:       new(int64(1000000)),
		MaxPromptTokens: new(int64(128000)),
		LongContext: &rpc.ModelBillingTokenPricesLongContext{
			InputPrice:      Float64(4.0),
			OutputPrice:     Float64(16.0),
			CacheReadPrice:  Float64(1.0),
			MaxPromptTokens: new(int64(1000000)),
		},
	}

	var billing ModelBilling
	requireNoError(t, json.Unmarshal([]byte(wire), &billing), "unmarshal failed")
	if billing.TokenPrices == nil || !reflect.DeepEqual(*billing.TokenPrices, expected) {
		t.Errorf("unexpected TokenPrices: %+v", billing.TokenPrices)
	}
}

func TestClient_PublicSettingsRedactionPreservesExactNumbers(t *testing.T) {
	home := t.TempDir()
	client := NewClient(&ClientOptions{
		Mode:    ModeCodingAgent,
		Runtime: SpawnedStdioConnection{Path: findCLIPathForTest(t), BaseDirectory: home},
	})
	t.Cleanup(func() { client.ForceStop() })
	requireNoError(t, client.Start(t.Context()))
	file := filepath.Join(home, "settings.json")
	for _, integer := range []string{"9007199254740993", "-9007199254740993", "18446744073709551615"} {
		original := `{"statusLine":{"command":"echo before","padding":` + integer + `}}`
		requireNoError(t, os.WriteFile(file, []byte(original), 0o600))
		snapshot, err := client.RPC.User.Settings().Get(t.Context())
		requireNoError(t, err)
		value := snapshot.Settings["statusLine"].Value
		before, err := json.Marshal(value)
		requireNoError(t, err)
		if !bytes.Contains(before, []byte(integer)) {
			t.Fatalf("public settings read changed %s: %s", integer, before)
		}
		padding := value.(map[string]any)["padding"]
		for _, input := range []any{value, padding} {
			result, err := client.internalRPC.Settings.RedactValueForDisplay(t.Context(), &rpc.SettingsRedactValueForDisplayRequest{
				Value:    input,
				BasePath: []string{"statusLine"},
			})
			requireNoError(t, err)
			want, err := json.Marshal(input)
			requireNoError(t, err)
			actual, err := json.Marshal(result.Value)
			requireNoError(t, err)
			t.Logf("public settings display: before=%s displayed=%s", want, actual)
			if !bytes.Equal(actual, want) {
				t.Fatalf("redaction changed an exact public settings value:\ngot: %s\nwant: %s", actual, want)
			}
		}
		secret, err := client.internalRPC.Settings.RedactValueForDisplay(t.Context(), &rpc.SettingsRedactValueForDisplayRequest{
			Value:    padding,
			BasePath: []string{"api", "copilot", "token"},
		})
		requireNoError(t, err)
		if secret.Value != "******" {
			t.Fatalf("numeric secret was not masked: %#v", secret.Value)
		}
		after, err := json.Marshal(value)
		requireNoError(t, err)
		if !bytes.Equal(after, before) {
			t.Fatalf("redaction changed the caller: before=%s after=%s", before, after)
		}
		persisted, err := os.ReadFile(file)
		requireNoError(t, err)
		if string(persisted) != original {
			t.Fatalf("redaction changed the settings file: %s", persisted)
		}
	}
	result, err := client.internalRPC.Settings.RedactValueForDisplay(t.Context(), &rpc.SettingsRedactValueForDisplayRequest{
		Value:    nil,
		BasePath: []string{},
	})
	requireNoError(t, err)
	if result.Value != nil {
		t.Fatalf("redaction changed null: %#v", result.Value)
	}
}

func TestClient_StartContextCancellationDoesNotKillProcess(t *testing.T) {
	cliPath := findCLIPathForTest(t)

	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: SpawnedStdioConnection{Path: cliPath}})
	t.Cleanup(func() { client.ForceStop() })

	// Start with a context, then cancel it after the client is connected.
	ctx, cancel := context.WithCancel(t.Context())
	requireNoError(t, client.Start(ctx), "Start failed")
	cancel() // cancel the context that was used for Start

	// The CLI process should still be alive and responsive.
	resp, err := client.Ping(t.Context(), "still alive")
	requireNoError(t, err, "Ping after context cancellation failed")
	if resp == nil {
		t.Fatal("expected non-nil ping response")
	}
}

func TestClient_StartStopRace(t *testing.T) {
	cliPath := findCLIPathForTest(t)
	client := NewClient(&ClientOptions{Mode: ModeCodingAgent, Runtime: SpawnedStdioConnection{Path: cliPath}})
	defer client.ForceStop()
	errChan := make(chan error)
	wg := sync.WaitGroup{}
	for range 10 {
		wg.Add(3)
		go func() {
			defer wg.Done()
			if err := client.Start(t.Context()); err != nil {
				select {
				case errChan <- err:
				default:
				}
			}
		}()
		go func() {
			defer wg.Done()
			if err := client.Stop(); err != nil {
				select {
				case errChan <- err:
				default:
				}
			}
		}()
		go func() {
			defer wg.Done()
			client.ForceStop()
		}()
	}
	wg.Wait()
	close(errChan)
	requireNoError(t, <-errChan)
}

func TestClient_MCPAuthInterestRegistration(t *testing.T) {
	t.Run("create skips MCP OAuth interest without auth handler", func(t *testing.T) {
		client, requests, cleanup := newInMemoryClient(t)
		defer cleanup()

		session, err := client.CreateSession(t.Context(), &CreateSessionOptions{Permissions: SessionPermissionOptions{OnRequest: PermissionHandler.ApproveAll}, Events: SessionEventOptions{OnEvent: func(SessionEvent) {}}})
		requireNoError(t, err, "CreateSession failed")
		defer session.Disconnect()

		assertNoMCPAuthInterest(t, requests.snapshot())
		assertRequestMethod(t, requests.snapshot(), "session.create")
		assertCreateRequestPermission(t, requests.snapshot())
	})

	t.Run("create registers MCP OAuth interest after local session create when auth handler is configured", func(t *testing.T) {
		client, requests, cleanup := newInMemoryClient(t)
		defer cleanup()

		session, err := client.CreateSession(t.Context(), &CreateSessionOptions{Permissions: SessionPermissionOptions{OnRequest: PermissionHandler.ApproveAll}, MCP: SessionMCPOptions{OnAuthRequest: func(MCPAuthRequest, MCPAuthInvocation) (*MCPAuthResult, error) {
			return MCPAuthResultCancelled(), nil
		}},
		})
		requireNoError(t, err, "CreateSession failed")
		defer session.Disconnect()

		snapshot := requests.snapshot()
		assertRequestMethod(t, snapshot, "session.eventLog.registerInterest")
		if snapshot[0].Method != "session.create" {
			t.Fatalf("expected session.create before MCP auth interest, got %s", snapshot[0].Method)
		}
		if snapshot[1].Method != "session.eventLog.registerInterest" {
			t.Fatalf("expected MCP auth interest after session.create, got %s", snapshot[1].Method)
		}
		assertMCPAuthInterest(t, snapshot[1])
		assertCreateRequestPermission(t, snapshot)
	})

	t.Run("cloud create registers MCP OAuth interest after server assigns id only when auth handler is configured", func(t *testing.T) {
		client, requests, cleanup := newInMemoryClient(t)
		defer cleanup()

		withoutAuth, err := client.CreateSession(t.Context(), &CreateSessionOptions{Permissions: SessionPermissionOptions{OnRequest: PermissionHandler.ApproveAll}, Cloud: &CloudSessionOptions{
			Repository: &CloudSessionRepository{Owner: "github", Name: "copilot-sdk", Branch: "main"},
		},
		})
		requireNoError(t, err, "CreateSession without auth failed")
		defer withoutAuth.Disconnect()

		assertNoMCPAuthInterest(t, requests.snapshot())
		requests.clear()

		withAuth, err := client.CreateSession(t.Context(), &CreateSessionOptions{Permissions: SessionPermissionOptions{OnRequest: PermissionHandler.ApproveAll}, MCP: SessionMCPOptions{OnAuthRequest: func(MCPAuthRequest, MCPAuthInvocation) (*MCPAuthResult, error) {
			return MCPAuthResultCancelled(), nil
		}}, Cloud: &CloudSessionOptions{
			Repository: &CloudSessionRepository{Owner: "github", Name: "copilot-sdk", Branch: "main"},
		},
		})
		requireNoError(t, err, "CreateSession with auth failed")
		defer withAuth.Disconnect()

		snapshot := requests.snapshot()
		if snapshot[0].Method != "session.create" {
			t.Fatalf("expected cloud session.create before MCP auth interest, got %s", snapshot[0].Method)
		}
		if snapshot[1].Method != "session.eventLog.registerInterest" {
			t.Fatalf("expected MCP auth interest after cloud session.create, got %s", snapshot[1].Method)
		}
		assertMCPAuthInterest(t, snapshot[1])
	})

	t.Run("resume conditionally registers MCP OAuth interest after session resume", func(t *testing.T) {
		client, requests, cleanup := newInMemoryClient(t)
		defer cleanup()

		withoutAuth, err := client.ResumeSession(t.Context(), "session-without-auth", &ResumeSessionOptions{Permissions: SessionPermissionOptions{OnRequest: PermissionHandler.ApproveAll}, Events: SessionEventOptions{OnEvent: func(SessionEvent) {}}})
		requireNoError(t, err, "ResumeSession without auth failed")
		defer withoutAuth.Disconnect()

		assertNoMCPAuthInterest(t, requests.snapshot())
		assertRequestMethod(t, requests.snapshot(), "session.resume")
		requests.clear()

		withAuth, err := client.ResumeSession(t.Context(), "session-with-auth", &ResumeSessionOptions{Permissions: SessionPermissionOptions{OnRequest: PermissionHandler.ApproveAll}, MCP: SessionMCPOptions{OnAuthRequest: func(MCPAuthRequest, MCPAuthInvocation) (*MCPAuthResult, error) {
			return MCPAuthResultCancelled(), nil
		}},
		})
		requireNoError(t, err, "ResumeSession with auth failed")
		defer withAuth.Disconnect()

		snapshot := requests.snapshot()
		if snapshot[0].Method != "session.resume" {
			t.Fatalf("expected session.resume before MCP auth interest, got %s", snapshot[0].Method)
		}
		if snapshot[1].Method != "session.eventLog.registerInterest" {
			t.Fatalf("expected MCP auth interest after session.resume, got %s", snapshot[1].Method)
		}
		assertMCPAuthInterest(t, snapshot[1])
	})
}

func TestClient_MCPAuthRuntimeRefreshRegistration(t *testing.T) {
	for _, mode := range []string{"create", "cloud create", "cold resume", "warm resume"} {
		t.Run(mode, func(t *testing.T) {
			client, requests, cleanup := newInMemoryClient(t)
			defer cleanup()

			legacyCalls := 0
			legacyHandler := func(MCPAuthRequest, MCPAuthInvocation) (*MCPAuthResult, error) {
				legacyCalls++
				return MCPAuthResultCancelled(), nil
			}
			calls := 0
			var observedCapability bool
			refreshHandler := func(request MCPAuthRequest, invocation MCPAuthInvocation, supported bool) (*MCPAuthResult, error) {
				calls++
				observedCapability = supported
				if request.RequestID != "auth-request" || request.Reason != MCPOauthRequestReasonRefresh || invocation.SessionID == "" {
					t.Errorf("incorrect opt-in invocation: %+v, %+v", request, invocation)
				}
				if supported && request.Reason == MCPOauthRequestReasonRefresh {
					return MCPAuthResultRuntimeRefresh(), nil
				}
				return MCPAuthResultToken(&MCPAuthToken{AccessToken: "host-token"}), nil
			}

			var session *Session
			var err error
			if strings.Contains(mode, "resume") {
				if mode == "warm resume" {
					previous, createErr := client.CreateSession(t.Context(), &CreateSessionOptions{SessionID: "existing-session"})
					if createErr != nil {
						t.Fatal(createErr)
					}
					defer previous.Disconnect()
					requests.clear()
				}
				config := &ResumeSessionOptions{MCP: SessionMCPOptions{OnAuthRequest: legacyHandler}}
				if mode == "warm resume" {
					config.MCP.OnAuthRequest = nil
				}
				config.MCP.OnAuthRuntimeRefresh = refreshHandler
				session, err = client.ResumeSession(t.Context(), "existing-session", config)
			} else {
				config := &CreateSessionOptions{MCP: SessionMCPOptions{OnAuthRequest: legacyHandler}}
				if mode == "cloud create" {
					config.MCP.OnAuthRequest = nil
					config.Cloud = &CloudSessionOptions{Repository: &CloudSessionRepository{
						Owner: "github", Name: "copilot-sdk", Branch: "main",
					}}
				}
				config.MCP.OnAuthRuntimeRefresh = refreshHandler
				session, err = client.CreateSession(t.Context(), config)
			}
			requireNoError(t, err)
			defer session.Disconnect()

			snapshot := requests.snapshot()
			if len(snapshot) < 2 || (snapshot[0].Method != "session.create" && snapshot[0].Method != "session.resume") {
				t.Fatalf("missing session initialization before interest: %+v", snapshot)
			}
			assertMCPAuthInterest(t, snapshot[1])
			if snapshot[1].Params["sessionId"] != session.SessionID {
				t.Fatalf("interest registered for wrong session: %+v", snapshot[1])
			}

			for i, capability := range []*bool{Bool(true), Bool(false), nil} {
				requests.clear()
				session.handleBroadcastEvent(SessionEvent{Data: &MCPOauthRequiredData{
					RequestID:               "auth-request",
					ServerName:              "oauth-server",
					ServerURL:               "https://example.com/mcp",
					Reason:                  rpc.MCPOauthRequestReasonRefresh,
					RuntimeRefreshSupported: capability,
				}}, nil)
				if calls != i+1 || legacyCalls != 0 || observedCapability != (capability != nil && *capability) {
					t.Fatalf("opt-in dispatch calls=%d legacy=%d capability=%v", calls, legacyCalls, observedCapability)
				}
				result, ok := findRequest(requests.snapshot(), "session.mcp.oauth.handlePendingRequest")
				if !ok || result.Params["requestId"] != "auth-request" || result.Params["sessionId"] != session.SessionID {
					t.Fatalf("missing correlated OAuth response: %+v", requests.snapshot())
				}
				expected := "token"
				if observedCapability {
					expected = "runtimeRefresh"
				}
				wireResult, ok := result.Params["result"].(map[string]any)
				if !ok || wireResult["kind"] != expected {
					t.Fatalf("expected %s, got %+v", expected, result.Params["result"])
				}
			}
		})
	}

	for _, mode := range []string{"create", "resume"} {
		t.Run(mode+" nil opt-in retains legacy handler", func(t *testing.T) {
			client, requests, cleanup := newInMemoryClient(t)
			defer cleanup()
			calls := 0
			handler := func(MCPAuthRequest, MCPAuthInvocation) (*MCPAuthResult, error) {
				calls++
				return MCPAuthResultCancelled(), nil
			}
			var session *Session
			var err error
			if mode == "create" {
				session, err = client.CreateSession(t.Context(), &CreateSessionOptions{MCP: SessionMCPOptions{OnAuthRuntimeRefresh: nil, OnAuthRequest: handler}})
			} else {
				session, err = client.ResumeSession(t.Context(), "existing-session", &ResumeSessionOptions{MCP: SessionMCPOptions{OnAuthRuntimeRefresh: nil, OnAuthRequest: handler}})
			}
			requireNoError(t, err)
			defer session.Disconnect()
			assertRequestMethod(t, requests.snapshot(), "session.eventLog.registerInterest")
			session.handleBroadcastEvent(SessionEvent{Data: &MCPOauthRequiredData{
				RequestID: "legacy-request", Reason: rpc.MCPOauthRequestReasonRefresh, RuntimeRefreshSupported: Bool(true),
			}}, nil)
			result, ok := findRequest(requests.snapshot(), "session.mcp.oauth.handlePendingRequest")
			if !ok || calls != 1 || result.Params["result"].(map[string]any)["kind"] != "cancelled" {
				t.Fatalf("legacy handler changed: calls=%d requests=%+v", calls, requests.snapshot())
			}
		})
	}
}

func findRequest(requests []recordedRequest, method string) (recordedRequest, bool) {
	for _, r := range requests {
		if r.Method == method {
			return r, true
		}
	}
	return recordedRequest{}, false
}

func TestClient_EmptyModeIncludedBuiltinSkills(t *testing.T) {
	approve := SessionPermissionOptions{OnRequest: PermissionHandler.ApproveAll}
	noTools := SessionToolOptions{AvailableTools: []string{}}
	codeReview := SessionSkillOptions{IncludedBuiltinSkills: []string{"code-review"}}
	for _, tt := range []struct {
		name string
		open func(context.Context, *Client) (*Session, error)
		want []any
	}{
		{"create post-patch sends empty includedBuiltinSkills", func(ctx context.Context, c *Client) (*Session, error) {
			return c.CreateSession(ctx, &CreateSessionOptions{Permissions: approve, Events: SessionEventOptions{OnEvent: func(SessionEvent) {}}, Tools: noTools})
		}, []any{}},
		{"resume preserves explicit built-in skill allowlist", func(ctx context.Context, c *Client) (*Session, error) {
			return c.ResumeSession(ctx, "resume-skills", &ResumeSessionOptions{Permissions: approve, Tools: noTools, Skills: codeReview})
		}, []any{"code-review"}},
		{"explicit built-in skill allowlist is preserved in empty mode", func(ctx context.Context, c *Client) (*Session, error) {
			return c.CreateSession(ctx, &CreateSessionOptions{Permissions: approve, Tools: noTools, Skills: codeReview})
		}, []any{"code-review"}},
	} {
		t.Run(tt.name, func(t *testing.T) {
			client, requests, cleanup := newInMemoryClientWithOptions(t, &ClientOptions{Mode: ModeEmpty, Runtime: SpawnedStdioConnection{BaseDirectory: "/tmp/copilot-test"}})
			defer cleanup()

			session, err := tt.open(t.Context(), client)
			requireNoError(t, err, "opening session failed")
			defer session.Disconnect()

			update, ok := findRequest(requests.snapshot(), "session.options.update")
			if !ok {
				t.Fatalf("expected session.options.update in %+v", requests.snapshot())
			}
			if skills, present := sessionWireGroup(update.Params, "skills")["includedBuiltinSkills"]; !present || !reflect.DeepEqual(skills, tt.want) {
				t.Fatalf("expected includedBuiltinSkills=%#v, got %#v (present=%v)", tt.want, skills, present)
			}
		})
	}

	t.Run("coding-agent mode does not inject includedBuiltinSkills", func(t *testing.T) {
		client, requests, cleanup := newInMemoryClient(t)
		defer cleanup()

		session, err := client.CreateSession(t.Context(), &CreateSessionOptions{Permissions: SessionPermissionOptions{OnRequest: PermissionHandler.ApproveAll}, Events: SessionEventOptions{OnEvent: func(SessionEvent) {}}})
		requireNoError(t, err, "CreateSession failed")
		defer session.Disconnect()

		for _, r := range requests.snapshot() {
			if _, present := sessionWireGroup(r.Params, "skills")["includedBuiltinSkills"]; present {
				t.Fatalf("did not expect includedBuiltinSkills in %s params %+v", r.Method, r.Params)
			}
		}
	})
}

type recordedRequest struct {
	Method string
	Params map[string]any
}

type requestRecorder struct {
	mu       sync.Mutex
	requests []recordedRequest
	notify   chan struct{}
}

func (r *requestRecorder) append(request recordedRequest) {
	r.mu.Lock()
	defer r.mu.Unlock()
	r.requests = append(r.requests, request)
	if r.notify != nil {
		select {
		case r.notify <- struct{}{}:
		default:
		}
	}
}

func (r *requestRecorder) snapshot() []recordedRequest {
	r.mu.Lock()
	defer r.mu.Unlock()
	out := make([]recordedRequest, len(r.requests))
	copy(out, r.requests)
	return out
}

func (r *requestRecorder) clear() {
	r.mu.Lock()
	defer r.mu.Unlock()
	r.requests = nil
}

func newInMemoryClient(t *testing.T) (*Client, *requestRecorder, func()) {
	t.Helper()
	return newInMemoryClientWithOptions(t, &ClientOptions{Mode: ModeCodingAgent})
}

func newInMemoryClientWithOptions(t *testing.T, opts *ClientOptions) (*Client, *requestRecorder, func()) {
	t.Helper()

	stdinR, stdinW := io.Pipe()
	stdoutR, stdoutW := io.Pipe()
	rpcClient := jsonrpc2.NewClient(stdinW, stdoutR)
	rpcClient.Start()

	client := NewClient(opts)
	client.client = rpcClient
	client.RPC = rpc.NewServerRPC(rpcClient)
	client.state = stateConnected

	requests := &requestRecorder{}
	done := make(chan struct{})
	go serveInMemoryRuntime(t, stdinR, stdoutW, requests, done)

	cleanup := func() {
		rpcClient.Stop()
		stdinR.Close()
		stdinW.Close()
		stdoutR.Close()
		stdoutW.Close()
		<-done
	}
	return client, requests, cleanup
}

func serveInMemoryRuntime(t *testing.T, stdinR *io.PipeReader, stdoutW *io.PipeWriter, requests *requestRecorder, done chan<- struct{}) {
	t.Helper()
	defer close(done)

	serverAssignedSessions := 0
	for {
		frame, err := readTestJSONRPCFrame(stdinR)
		if err != nil {
			return
		}

		var request struct {
			ID     json.RawMessage `json:"id"`
			Method string          `json:"method"`
			Params map[string]any  `json:"params"`
		}
		if err := json.Unmarshal(frame, &request); err != nil {
			t.Errorf("failed to unmarshal JSON-RPC request: %v", err)
			return
		}
		requests.append(recordedRequest{Method: request.Method, Params: request.Params})

		var result map[string]any
		switch request.Method {
		case "session.create", "session.resume":
			sessionID, _ := request.Params["sessionId"].(string)
			if sessionID == "" {
				serverAssignedSessions++
				sessionID = fmt.Sprintf("server-assigned-session-%d", serverAssignedSessions)
			}
			result = map[string]any{"sessionId": sessionID, "workspacePath": nil}
		case "session.eventLog.registerInterest":
			result = map[string]any{"id": "interest-1"}
		case "session.options.update", "session.mcp.oauth.handlePendingRequest":
			result = map[string]any{"success": true}
		case "session.skills.reload":
			result = map[string]any{}
		case "session.detach":
			result = map[string]any{"success": true}
		case "session.delete":
			result = map[string]any{"success": true}
		default:
			t.Errorf("unexpected JSON-RPC method %s", request.Method)
			return
		}

		response := map[string]any{
			"jsonrpc": "2.0",
			"id":      json.RawMessage(request.ID),
			"result":  result,
		}
		data, err := json.Marshal(response)
		if err != nil {
			t.Errorf("failed to marshal JSON-RPC response: %v", err)
			return
		}
		if _, err := fmt.Fprintf(stdoutW, "Content-Length: %d\r\n\r\n%s", len(data), data); err != nil {
			return
		}
	}
}

func assertRequestMethod(t *testing.T, requests []recordedRequest, method string) {
	t.Helper()
	for _, request := range requests {
		if request.Method == method {
			return
		}
	}
	t.Fatalf("expected %s request in %+v", method, requests)
}

func assertNoMCPAuthInterest(t *testing.T, requests []recordedRequest) {
	t.Helper()
	for _, request := range requests {
		if request.Method == "session.eventLog.registerInterest" && request.Params["eventType"] == "mcp.oauth_required" {
			t.Fatalf("did not expect MCP auth interest registration in %+v", requests)
		}
	}
}

func assertMCPAuthInterest(t *testing.T, request recordedRequest) {
	t.Helper()
	if request.Method != "session.eventLog.registerInterest" {
		t.Fatalf("expected registerInterest request, got %s", request.Method)
	}
	if request.Params["eventType"] != "mcp.oauth_required" {
		t.Fatalf("expected mcp.oauth_required interest, got %v", request.Params["eventType"])
	}
}

func assertCreateRequestPermission(t *testing.T, requests []recordedRequest) {
	t.Helper()
	for _, request := range requests {
		if request.Method == "session.create" {
			if sessionWireGroup(request.Params, "permissions")["request"] != true {
				t.Fatalf("expected create requestPermission=true, got %v", sessionWireGroup(request.Params, "permissions")["request"])
			}
			return
		}
	}
	t.Fatalf("session.create request not found in %+v", requests)
}

func TestCreateSessionRequest_Cloud(t *testing.T) {
	assertWireFields(t, requestWireJSON(t, createSessionRequest{Cloud: &CloudSessionOptions{
		Repository: &CloudSessionRepository{Owner: "github", Name: "copilot-sdk", Branch: "main"},
	}}), map[string]any{"cloud.repository.owner": "github", "cloud.repository.name": "copilot-sdk", "cloud.repository.branch": "main"})
	assertWireFields(t, requestWireJSON(t, createSessionRequest{}), map[string]any{"cloud": nil})
}

func TestProviderConfig_Transport(t *testing.T) {
	assertWireFields(t, requestWireJSON(t, ProviderConfig{BaseURL: "https://example.com", Transport: "websockets"}), map[string]any{"transport": "websockets"})
	assertWireFields(t, requestWireJSON(t, ProviderConfig{BaseURL: "https://example.com"}), map[string]any{"transport": nil})
}

func TestSessionRequests_GitHubMCPToolConfig(t *testing.T) {
	config := &GitHubMCPToolConfig{
		EnableAllTools:      Bool(true),
		AdditionalToolsets:  []string{"repos"},
		AdditionalTools:     []string{"get_issue"},
		EnableInsidersMode:  Bool(true),
		DisableFormDeferral: Bool(true),
	}
	expected := map[string]any{
		"enableAllTools":      true,
		"additionalToolsets":  []any{"repos"},
		"additionalTools":     []any{"get_issue"},
		"enableInsidersMode":  true,
		"disableFormDeferral": true,
	}
	for name, tt := range map[string]struct {
		request any
		want    any
	}{
		"create":           {createSessionRequest{GitHubMCPToolConfig: config}, expected},
		"resume":           {resumeSessionRequest{SessionID: "s1", GitHubMCPToolConfig: config}, expected},
		"unset is omitted": {createSessionRequest{}, nil},
	} {
		t.Run(name, func(t *testing.T) {
			assertWireFields(t, requestWireJSON(t, tt.request), map[string]any{"github.mcp": tt.want})
		})
	}
}

func TestModeCallbackRequestHandlers(t *testing.T) {
	session := &Session{SessionID: "s1"}
	client := &Client{sessions: map[string]*Session{"s1": session}}

	expectedSummary := "Review the plan"
	expectedPlanContent := "Plan body"
	expectedActions := []string{"interactive", "autopilot"}
	expectedRecommendedAction := "autopilot"
	session.registerExitPlanModeHandler(func(request ExitPlanModeRequest, invocation ExitPlanModeInvocation) (ExitPlanModeResult, error) {
		if invocation.SessionID != "s1" {
			t.Fatalf("Expected session ID s1, got %s", invocation.SessionID)
		}
		if request.Summary != expectedSummary {
			t.Fatalf("Expected summary, got %q", request.Summary)
		}
		if request.PlanContent != expectedPlanContent {
			t.Fatalf("Expected plan content, got %q", request.PlanContent)
		}
		if !reflect.DeepEqual(request.Actions, expectedActions) {
			t.Fatalf("Expected actions to round-trip, got %#v", request.Actions)
		}
		if request.RecommendedAction != expectedRecommendedAction {
			t.Fatalf("Expected recommended action, got %q", request.RecommendedAction)
		}
		return ExitPlanModeResult{
			Approved:       true,
			SelectedAction: "interactive",
			Feedback:       "Looks good",
		}, nil
	})

	errorCode := "user_weekly_rate_limited"
	retryAfter := float64(3600)
	session.registerAutoModeSwitchHandler(func(request AutoModeSwitchRequest, invocation AutoModeSwitchInvocation) (AutoModeSwitchResponse, error) {
		if invocation.SessionID != "s1" {
			t.Fatalf("Expected session ID s1, got %s", invocation.SessionID)
		}
		if request.ErrorCode == nil || *request.ErrorCode != errorCode {
			t.Fatalf("Expected error code %q, got %#v", errorCode, request.ErrorCode)
		}
		if request.RetryAfterSeconds == nil || *request.RetryAfterSeconds != retryAfter {
			t.Fatalf("Expected retry-after %v, got %#v", retryAfter, request.RetryAfterSeconds)
		}
		return AutoModeSwitchResponseYesAlways, nil
	}, false)

	exitResult, rpcErr := client.handleExitPlanModeRequest(exitPlanModeRequest{
		SessionID:         "s1",
		Summary:           "Review the plan",
		PlanContent:       "Plan body",
		Actions:           []string{"interactive", "autopilot"},
		RecommendedAction: "autopilot",
	})
	if rpcErr != nil {
		t.Fatalf("Unexpected RPC error: %v", rpcErr)
	}
	if !exitResult.Approved || exitResult.SelectedAction != "interactive" || exitResult.Feedback != "Looks good" {
		t.Fatalf("Unexpected exit-plan-mode result: %#v", exitResult)
	}

	expectedSummary = ""
	expectedPlanContent = ""
	expectedActions = nil
	expectedRecommendedAction = "autopilot"
	exitResult, rpcErr = client.handleExitPlanModeRequest(exitPlanModeRequest{
		SessionID: "s1",
	})
	if rpcErr != nil {
		t.Fatalf("Unexpected RPC error for minimal exit-plan-mode request: %v", rpcErr)
	}
	if !exitResult.Approved {
		t.Fatalf("Unexpected minimal exit-plan-mode result: %#v", exitResult)
	}

	autoResult, rpcErr := client.handleAutoModeSwitchRequest(autoModeSwitchRequest{
		SessionID:         "s1",
		ErrorCode:         &errorCode,
		RetryAfterSeconds: &retryAfter,
	})
	if rpcErr != nil {
		t.Fatalf("Unexpected RPC error: %v", rpcErr)
	}
	if autoResult.Response != AutoModeSwitchResponseYesAlways {
		t.Fatalf("Expected yes_always, got %q", autoResult.Response)
	}
}

func TestUserInputRequestCallbackRequestID(t *testing.T) {
	session := &Session{SessionID: "s1"}
	client := &Client{sessions: map[string]*Session{"s1": session}}
	var got *UserInputRequest
	session.registerUserInputHandler(func(request UserInputRequest, _ UserInputInvocation) (UserInputResponse, error) {
		got = &request
		return UserInputResponse{Answer: "yes"}, nil
	})
	handler := jsonrpc2.RequestHandlerFor(client.handleUserInputRequest)
	if _, rpcErr := handler(json.RawMessage(`{"sessionId":"s1","question":"Continue?","requestId":"req-user-1"}`)); rpcErr != nil {
		t.Fatalf("Unexpected RPC error: %v", rpcErr)
	}
	if got == nil || got.RequestID != "req-user-1" || got.Question != "Continue?" {
		t.Fatalf("Expected RequestID and question to round-trip, got %+v", got)
	}
}

func TestExitPlanModeRequestCallbackRequestID(t *testing.T) {
	session := &Session{SessionID: "s1"}
	client := &Client{sessions: map[string]*Session{"s1": session}}
	var got *ExitPlanModeRequest
	session.registerExitPlanModeHandler(func(request ExitPlanModeRequest, _ ExitPlanModeInvocation) (ExitPlanModeResult, error) {
		got = &request
		return ExitPlanModeResult{Approved: true}, nil
	})
	handler := jsonrpc2.RequestHandlerFor(client.handleExitPlanModeRequest)
	if _, rpcErr := handler(json.RawMessage(`{"sessionId":"s1","summary":"Plan","actions":["autopilot"],"recommendedAction":"autopilot","requestId":"req-plan-1"}`)); rpcErr != nil {
		t.Fatalf("Unexpected RPC error: %v", rpcErr)
	}
	if got == nil || got.RequestID != "req-plan-1" || got.Summary != "Plan" {
		t.Fatalf("Expected RequestID and summary to round-trip, got %+v", got)
	}
}

func TestResumeTranscriptRecoveryDefaultsAndReport(t *testing.T) {
	for _, tc := range []struct {
		name     string
		mode     ClientMode
		explicit *bool
		want     *bool
	}{
		{"CLI default", ModeCodingAgent, nil, nil},
		{"CLI strict", ModeCodingAgent, Bool(false), Bool(false)},
		{"empty recovery", ModeEmpty, Bool(true), Bool(true)},
	} {
		t.Run(tc.name, func(t *testing.T) {
			rpcClient, server, _ := newRuntimeShutdownRpcPair(t)
			t.Cleanup(server.Stop)
			client := &Client{
				options:  *(&ClientOptions{Mode: tc.mode}).normalize(),
				client:   rpcClient,
				RPC:      rpc.NewServerRPC(rpcClient),
				sessions: make(map[string]*Session),
			}
			resumeParams := make(chan json.RawMessage, 2)
			server.SetRequestHandler("session.resume", func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				resumeParams <- append(json.RawMessage(nil), params...)
				if sessionIDFromParams(t, params) == "unrepaired" {
					return []byte(`{"sessionId":"unrepaired"}`), nil
				}
				return []byte(`{"sessionId":"s1","transcriptRecovery":{"plannedBackupPath":"backup.jsonl","invalidLineNumbers":[3,4],"sessionStartMoved":true}}`), nil
			})
			server.SetRequestHandler("session.options.update", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				return []byte(`{"success":true}`), nil
			})
			server.SetRequestHandler("session.detach", func(json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				return []byte(`{"success":true}`), nil
			})
			session, err := client.ResumeSession(t.Context(), "s1", &ResumeSessionOptions{AllowTranscriptRecovery: tc.explicit, Tools: SessionToolOptions{AvailableTools: []string{}}})
			requireNoError(t, err, "ResumeSession failed")
			t.Cleanup(func() {
				if err := session.Disconnect(); err != nil {
					t.Errorf("session disconnect failed: %v", err)
				}
			})
			var wire map[string]any
			requireNoError(t, json.Unmarshal(<-resumeParams, &wire))
			value, present := wire["allowTranscriptRecovery"]
			if tc.want == nil {
				if present {
					t.Fatalf("unexpected allowTranscriptRecovery: %v", value)
				}
			} else if !present || value != *tc.want {
				t.Fatalf("allowTranscriptRecovery = %v (present %v), want %v", value, present, *tc.want)
			}
			report := session.TranscriptRecovery()
			if report == nil || report.PlannedBackupPath != "backup.jsonl" || !reflect.DeepEqual(report.InvalidLineNumbers, []int{3, 4}) || !report.SessionStartMoved {
				t.Fatalf("unexpected returned transcript recovery report: %+v", report)
			}
			unrepaired, err := client.ResumeSession(t.Context(), "unrepaired", &ResumeSessionOptions{Tools: SessionToolOptions{AvailableTools: []string{}}})
			requireNoError(t, err, "unrepaired ResumeSession failed")
			t.Cleanup(func() {
				if err := unrepaired.Disconnect(); err != nil {
					t.Errorf("unrepaired session disconnect failed: %v", err)
				}
			})
			if unrepaired.TranscriptRecovery() != nil {
				t.Fatalf("unexpected recovery report on unrepaired session: %+v", unrepaired.TranscriptRecovery())
			}
		})
	}
}

func TestTranscriptRecoveryReportCopyIsolation(t *testing.T) {
	session := &Session{transcriptRecovery: &TranscriptRecoveryReport{
		PlannedBackupPath:  "backup.jsonl",
		InvalidLineNumbers: []int{3, 4},
		SessionStartMoved:  true,
	}}
	report := session.TranscriptRecovery()
	if report == nil || report.PlannedBackupPath != "backup.jsonl" || !reflect.DeepEqual(report.InvalidLineNumbers, []int{3, 4}) || !report.SessionStartMoved {
		t.Fatalf("unexpected transcript recovery report: %+v", report)
	}
	report.InvalidLineNumbers[0] = 99
	if session.TranscriptRecovery().InvalidLineNumbers[0] != 3 {
		t.Fatal("report should not expose the session's slice")
	}
	if (&Session{}).TranscriptRecovery() != nil {
		t.Fatal("new session should have no recovery report")
	}
}

func TestClient_ForwardsGitHubTelemetryForwardingToSessionRequests(t *testing.T) {
	for _, tt := range []struct {
		name        string
		onTelemetry func(*rpc.GitHubTelemetryNotification)
		want        any
	}{
		{"handler", func(*rpc.GitHubTelemetryNotification) {}, true},
		{"no handler", nil, nil},
	} {
		t.Run(tt.name, func(t *testing.T) {
			assertSessionRequestsWireFields(t,
				&ClientOptions{Mode: ModeCodingAgent, GitHub: ClientGitHubOptions{OnTelemetry: tt.onTelemetry}},
				&CreateSessionOptions{}, &ResumeSessionOptions{},
				map[string]any{"github.telemetryForwarding": tt.want})
		})
	}
}

func TestClient_ForwardsGitHubTelemetryForwardingOnConnect(t *testing.T) {
	for _, tt := range []struct {
		name        string
		onTelemetry func(*rpc.GitHubTelemetryNotification)
		want        any
	}{
		{"handler", func(*rpc.GitHubTelemetryNotification) {}, true},
		{"no handler", nil, nil},
	} {
		t.Run(tt.name, func(t *testing.T) {
			client, server := newTestRPCClient(t)
			client.internalRPC = rpc.NewInternalServerRPC(client.client)
			client.options = *(&ClientOptions{Mode: ModeCodingAgent, GitHub: ClientGitHubOptions{OnTelemetry: tt.onTelemetry}}).normalize()

			connectParams := make(chan json.RawMessage, 1)
			server.SetRequestHandler("connect", func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				connectParams <- append(json.RawMessage(nil), params...)
				return []byte(`{"ok":true,"protocolVersion":4,"version":"test"}`), nil
			})

			requireNoError(t, client.verifyProtocolVersion(t.Context()), "verifyProtocolVersion failed")
			params := <-connectParams
			assertWireFields(t, params, map[string]any{"enableGitHubTelemetryForwarding": tt.want})
			if tt.onTelemetry != nil {
				assertWireFields(t, params, map[string]any{"supportedTaskKinds": []any{string(rpc.TaskKindAgent), string(rpc.TaskKindClient), string(rpc.TaskKindShell)}})
			}
		})
	}
}

func TestGitHubTelemetryNotificationRoutesToCallback(t *testing.T) {
	// The runtime forwards telemetry via a JSON-RPC *notification* (no id).
	// Drive a real Content-Length-framed notification through the transport and
	// verify that a real Client wired with OnGitHubTelemetry routes it to the
	// callback through the client's own client-global handler registration
	// (setupNotificationHandler), rather than registering the adapter by hand.
	clientConn, serverConn := net.Pipe()
	defer clientConn.Close()
	defer serverConn.Close()

	rpcClient := jsonrpc2.NewClient(clientConn, clientConn)
	rpcClient.Start()
	defer rpcClient.Stop()

	// Drain the client->server direction so net.Pipe writes never block.
	go func() {
		buf := make([]byte, 4096)
		for {
			if _, err := serverConn.Read(buf); err != nil {
				return
			}
		}
	}()

	received := make(chan *rpc.GitHubTelemetryNotification, 1)
	client := &Client{
		client:   rpcClient,
		RPC:      rpc.NewServerRPC(rpcClient),
		sessions: make(map[string]*Session),
		options:  *(&ClientOptions{Mode: ModeCodingAgent, GitHub: ClientGitHubOptions{OnTelemetry: func(n *rpc.GitHubTelemetryNotification) { received <- n }}}).normalize(),
	}
	// setupNotificationHandler is what registers the gitHubTelemetryAdapter when
	// OnGitHubTelemetry is set; exercising it here covers the real client wiring.
	client.setupNotificationHandler()

	notification := map[string]any{
		"jsonrpc": "2.0",
		"method":  "gitHubTelemetry.event",
		"params": map[string]any{
			"sessionId":  "sess-telemetry",
			"restricted": true,
			"event": map[string]any{
				"kind":       "tool_call_executed",
				"metrics":    map[string]any{"duration_ms": 12.5},
				"properties": map[string]any{"tool": "shell"},
			},
		},
	}
	data, err := json.Marshal(notification)
	requireNoError(t, err, "marshal notification")
	go func() {
		_, _ = fmt.Fprintf(serverConn, "Content-Length: %d\r\n\r\n%s", len(data), data)
	}()

	select {
	case n := <-received:
		sessionID := ""
		if n.SessionID != nil {
			sessionID = *n.SessionID
		}
		if sessionID != "sess-telemetry" {
			t.Errorf("session id = %q, want sess-telemetry", sessionID)
		}
		if !n.Restricted {
			t.Error("expected restricted to be true")
		}
		if n.Event.Kind != "tool_call_executed" {
			t.Errorf("kind = %q, want tool_call_executed", n.Event.Kind)
		}
		if n.Event.Metrics["duration_ms"] != 12.5 {
			t.Errorf("metrics[duration_ms] = %v, want 12.5", n.Event.Metrics["duration_ms"])
		}
		if n.Event.Properties["tool"] != "shell" {
			t.Errorf("properties[tool] = %q, want shell", n.Event.Properties["tool"])
		}
	case <-time.After(2 * time.Second):
		t.Fatal("timed out waiting for telemetry notification")
	}
}

func TestCreateSessionResponse_Capabilities(t *testing.T) {
	var response createSessionResponse
	requireNoError(t, json.Unmarshal([]byte(`{"sessionId":"s1","workspacePath":"/tmp","capabilities":{"ui":{"elicitation":true}}}`), &response), "Failed to unmarshal")
	if response.Capabilities == nil || response.Capabilities.UI == nil || !response.Capabilities.UI.Elicitation {
		t.Fatalf("Expected capabilities.UI.Elicitation to be true, got %+v", response.Capabilities)
	}
}

// TestHelperProcess is a helper used by tests that need to spawn a process
// which writes to stderr and exits with a given status. It is invoked
// via "go test" by running the test binary itself with -test.run.
// The stderr message and exit code are passed via environment variables
// HELPER_STDERR_MSG and HELPER_EXIT_CODE (defaulting to "" and 1).
func TestHelperProcess(t *testing.T) {
	if os.Getenv("GO_WANT_HELPER_PROCESS") != "1" {
		// Not in helper process mode; let the test run normally.
		return
	}

	if msg := os.Getenv("HELPER_STDERR_MSG"); msg != "" {
		_, _ = os.Stderr.WriteString(msg + "\n")
	}

	exitCode := 1
	if ec := os.Getenv("HELPER_EXIT_CODE"); ec != "" {
		if v, err := strconv.Atoi(ec); err == nil {
			exitCode = v
		}
	}
	os.Exit(exitCode)
}

// newStderrTestCommand constructs a command that re-invokes the current test
// binary to run TestHelperProcess with the provided stderr message and exit
// code. This avoids any dependency on a shell like "sh" and is portable.
func newStderrTestCommand(stderrMsg string, exitCode int) *exec.Cmd {
	cmd := exec.Command(os.Args[0], "-test.run=TestHelperProcess")
	cmd.Env = append(os.Environ(),
		"GO_WANT_HELPER_PROCESS=1",
		"HELPER_STDERR_MSG="+stderrMsg,
		"HELPER_EXIT_CODE="+strconv.Itoa(exitCode),
	)
	return cmd
}

// TestMonitorProcess_StderrCaptured validates that when the CLI process writes to stderr and
// exits, even with code 0, the stderr content is included in the process error.
func TestMonitorProcess_StderrCaptured(t *testing.T) {
	for _, tt := range []struct {
		stderrMsg string
		exitCode  int
	}{
		{"error: authentication failed: invalid token", 1},
		{"warning: version mismatch, shutting down", 0},
	} {
		t.Run(strconv.Itoa(tt.exitCode), func(t *testing.T) {
			client := &Client{sessions: make(map[string]*Session)}
			client.process = newStderrTestCommand(tt.stderrMsg, tt.exitCode)
			// Replicate what startCLIServer does: capture stderr.
			client.process.Stderr = truncbuffer.NewTruncBuffer(stderrBufferSize)
			requireNoError(t, client.process.Start(), "failed to start test process")

			client.monitorProcess()
			<-client.processDone

			processError := *client.processErrorPtr
			if processError == nil {
				t.Fatal("expected a process error after exit, got nil")
			}
			if !strings.Contains(processError.Error(), tt.stderrMsg) {
				t.Errorf("stderr output not included in process error: got %q, want error containing %q", processError.Error(), tt.stderrMsg)
			}
		})
	}
}

func TestSessionRequests_ExpAssignments(t *testing.T) {
	assignments := &CopilotExpAssignmentResponse{
		Features: []string{"copilot_exp_flag"},
		Flights:  map[string]string{"copilot_exp_flag": "treatment"},
		Configs: []ExpConfigEntry{
			{ID: "cfg-1", Parameters: map[string]ExpFlagValue{"threshold": 5, "enabled": true}},
		},
		AssignmentContext: "ctx-123",
	}
	for _, tc := range []struct {
		name string
		req  any
		want map[string]any
	}{
		{"create set", createSessionRequest{ExpAssignments: assignments}, map[string]any{"experiments.assignments.AssignmentContext": "ctx-123"}},
		{"resume set", resumeSessionRequest{SessionID: "s1", ExpAssignments: assignments}, map[string]any{"experiments.assignments.AssignmentContext": "ctx-123"}},
		{"create nil", createSessionRequest{}, map[string]any{"experiments.assignments": nil}},
		{"resume nil", resumeSessionRequest{SessionID: "s1"}, map[string]any{"experiments.assignments": nil}},
	} {
		t.Run(tc.name, func(t *testing.T) {
			assertWireFields(t, requestWireJSON(t, tc.req), tc.want)
		})
	}
}

func TestCopilotExpAssignmentResponse_MarshalNormalizesNilCollections(t *testing.T) {
	// A response left with zero-value collections must still serialize the
	// required fields as JSON arrays/objects, not null, so the runtime does not
	// treat the payload as malformed.
	data, err := json.Marshal(&CopilotExpAssignmentResponse{AssignmentContext: "ctx"})
	requireNoError(t, err, "Failed to marshal")
	var m map[string]json.RawMessage
	requireNoError(t, json.Unmarshal(data, &m), "Failed to unmarshal")
	for _, tc := range []struct{ key, want string }{
		{"Features", "[]"},
		{"Flights", "{}"},
		{"Configs", "[]"},
		{"AssignmentContext", `"ctx"`},
	} {
		if got := string(m[tc.key]); got != tc.want {
			t.Errorf("Expected %s to serialize as %s, got %s", tc.key, tc.want, got)
		}
	}

	// A nil Parameters map on an entry must likewise serialize as {}.
	entryData, err := json.Marshal(ExpConfigEntry{ID: "cfg"})
	requireNoError(t, err, "Failed to marshal entry")
	requireNoError(t, json.Unmarshal(entryData, &m), "Failed to unmarshal entry")
	if got := string(m["Parameters"]); got != "{}" {
		t.Errorf("Expected Parameters to serialize as {}, got %s", got)
	}
}

func TestSessionRequests_FeatureFlags(t *testing.T) {
	featureFlags := map[string]bool{"ENABLED_TEST_FLAG": true, "DISABLED_TEST_FLAG": false}
	wantFlags := map[string]any{"ENABLED_TEST_FLAG": true, "DISABLED_TEST_FLAG": false}
	emptyFlags := map[string]bool{}
	for _, tc := range []struct {
		name string
		req  any
		want any
	}{
		{"create", createSessionRequest{FeatureFlags: &featureFlags}, wantFlags},
		{"resume", resumeSessionRequest{SessionID: "s1", FeatureFlags: &featureFlags}, wantFlags},
		{"create empty", createSessionRequest{FeatureFlags: &emptyFlags}, map[string]any{}},
		{"resume empty", resumeSessionRequest{SessionID: "s1", FeatureFlags: &emptyFlags}, map[string]any{}},
		{"create unset", createSessionRequest{}, nil},
		{"resume unset", resumeSessionRequest{SessionID: "s1"}, nil},
	} {
		t.Run(tc.name, func(t *testing.T) {
			assertWireFields(t, requestWireJSON(t, tc.req), map[string]any{"experiments.flags": tc.want})
		})
	}
}

func TestSessionRequests_ManagedSettings(t *testing.T) {
	settings := &ManagedSettings{
		Permissions: &ManagedSettingsPermissions{
			DisableBypassPermissionsMode:   DisableBypassPermissionsModeDisable,
			DisableAssistedPermissionsMode: Bool(true),
			Deny:                           []string{"Shell(git push)"},
			Ask:                            []string{"Domain(publish.example)"},
			Allow:                          []string{"Read(**)"},
			LimitTo:                        []string{"Domain(github.com)"},
		},
	}

	t.Run("direct injection enables managed safeguards", func(t *testing.T) {
		if !hasManagedSettings(nil, settings) {
			t.Fatal("expected injected managed settings to enable managed safeguards")
		}
		if hasManagedSettings(nil, nil) {
			t.Fatal("expected an ordinary session to remain unmanaged")
		}
	})

	t.Run("includes managedSettings on create when set", func(t *testing.T) {
		assertWireFields(t, requestWireJSON(t, createSessionRequest{
			EnableManagedSettings:       Bool(true),
			ExcludedManagedSettings:     []string{"sandbox", "allowedMcpServers"},
			EnforceManagedModelDefaults: Bool(true),
			ManagedSettings:             settings,
		}), map[string]any{
			"github.fetchManagedSettings":        true,
			"policy.excludedManagedSettings":     []any{"sandbox", "allowedMcpServers"},
			"policy.enforceManagedModelDefaults": true,
			"policy.managedSettings.permissions": map[string]any{
				"disableBypassPermissionsMode":   "disable",
				"disableAssistedPermissionsMode": true,
				"deny":                           []any{"Shell(git push)"},
				"ask":                            []any{"Domain(publish.example)"},
				"allow":                          []any{"Read(**)"},
				"limitTo":                        []any{"Domain(github.com)"},
			},
		})
	})

	t.Run("includes managedSettings on resume when set", func(t *testing.T) {
		raw := requestWireJSON(t, resumeSessionRequest{SessionID: "s1", ManagedSettings: settings, ExcludedManagedSettings: []string{"deniedMcpServers"}})
		assertWireFields(t, raw, map[string]any{"policy.excludedManagedSettings": []any{"deniedMcpServers"}})
		var m map[string]any
		requireNoError(t, json.Unmarshal(raw, &m))
		if _, ok := sessionWireGroup(m, "policy")["managedSettings"].(map[string]any); !ok {
			t.Fatalf("Expected managedSettings object, got %v", sessionWireGroup(m, "policy")["managedSettings"])
		}
	})

	t.Run("omits managedSettings when nil", func(t *testing.T) {
		assertWireFields(t, requestWireJSON(t, createSessionRequest{}), map[string]any{"policy.managedSettings": nil})
	})

	// A non-nil empty allow list is restrictive: it admits no operations, while an absent
	// (nil) list imposes no restriction. The wire must keep explicit empty arrays and omit nil ones.
	t.Run("preserves explicit empty permission arrays", func(t *testing.T) {
		assertWireFields(t, requestWireJSON(t, createSessionRequest{ManagedSettings: &ManagedSettings{
			Permissions: &ManagedSettingsPermissions{
				DisableBypassPermissionsMode: DisableBypassPermissionsModeDisable,
				Deny:                         []string{},
				Ask:                          []string{},
				Allow:                        []string{},
				LimitTo:                      []string{},
			},
		}}), map[string]any{
			"policy.managedSettings.permissions.disableBypassPermissionsMode": "disable",
			"policy.managedSettings.permissions.deny":                         []any{},
			"policy.managedSettings.permissions.ask":                          []any{},
			"policy.managedSettings.permissions.allow":                        []any{},
			"policy.managedSettings.permissions.limitTo":                      []any{},
		})
	})

	t.Run("distinguishes explicit empty allow from an absent allow", func(t *testing.T) {
		assertWireFields(t, requestWireJSON(t, createSessionRequest{ManagedSettings: &ManagedSettings{
			Permissions: &ManagedSettingsPermissions{Allow: []string{}},
		}}), map[string]any{
			"policy.managedSettings.permissions.allow": []any{},
			"policy.managedSettings.permissions.deny":  nil,
			"policy.managedSettings.permissions.ask":   nil,
		})
	})

	t.Run("serializes boolean default and sandbox override on create and resume", func(t *testing.T) {
		for _, disabled := range []bool{true, false} {
			sandboxDisabled := !disabled
			settings := &ManagedSettings{
				Permissions: &ManagedSettingsPermissions{DisableBypassPermissions: &disabled},
				Sandbox: &ManagedSettingsSandbox{
					Permissions: &ManagedSettingsSandboxPermissions{DisableBypassPermissionsMode: &sandboxDisabled},
				},
			}
			for _, req := range []any{createSessionRequest{ManagedSettings: settings}, resumeSessionRequest{SessionID: "s1", ManagedSettings: settings}} {
				assertWireFields(t, requestWireJSON(t, req), map[string]any{
					"policy.managedSettings.permissions.disableBypassPermissionsMode":         disabled,
					"policy.managedSettings.sandbox.permissions.disableBypassPermissionsMode": sandboxDisabled,
				})
			}
		}
	})

	t.Run("round-trips deserialized boolean and sandbox override and rejects conflicting bypass fields", func(t *testing.T) {
		var settings ManagedSettings
		input := `{"permissions":{"disableBypassPermissionsMode":true,"deny":["Shell(rm *)"]},"sandbox":{"permissions":{"disableBypassPermissionsMode":false}}}`
		requireNoError(t, json.Unmarshal([]byte(input), &settings), "unmarshal")
		if settings.Permissions == nil || settings.Permissions.DisableBypassPermissions == nil || !*settings.Permissions.DisableBypassPermissions {
			t.Fatalf("expected boolean true, got %+v", settings.Permissions)
		}
		if settings.Sandbox == nil || settings.Sandbox.Permissions == nil || settings.Sandbox.Permissions.DisableBypassPermissionsMode == nil || *settings.Sandbox.Permissions.DisableBypassPermissionsMode {
			t.Fatalf("expected sandbox boolean false, got %+v", settings.Sandbox)
		}
		conflict := true
		bad := ManagedSettingsPermissions{
			DisableBypassPermissionsMode: DisableBypassPermissionsModeDisable,
			DisableBypassPermissions:     &conflict,
		}
		if _, err := json.Marshal(bad); err == nil {
			t.Fatal("expected error when both DisableBypassPermissions and DisableBypassPermissionsMode are set")
		}
	})
}
