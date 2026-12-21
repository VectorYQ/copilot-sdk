// Copyright (c) Microsoft Corporation. All rights reserved.

package copilot

import (
	"bufio"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/textproto"
	"os"
	"os/exec"
	"path/filepath"
	"strconv"
	"strings"
	"sync"
	"testing"
	"testing/synctest"
	"time"
)

const (
	startAfterExitRoleEnv  = "GO_START_AFTER_EXIT_ROLE"
	startAfterExitDirEnv   = "GO_START_AFTER_EXIT_DIR"
	startAfterExitStateEnv = "GO_START_AFTER_EXIT_STATE"
	stderrOnlyState        = "exited, a process it started holds its stderr"
	exitDiagnostic         = "runtime exited before replying"
)

// TestStartAfterRuntimeExitHelper is the stand-in runtime and the process it
// leaves behind; it does nothing when the test binary runs normally.
func TestStartAfterRuntimeExitHelper(t *testing.T) {
	dir := os.Getenv(startAfterExitDirEnv)
	switch os.Getenv(startAfterExitRoleEnv) {
	case "runtime":
		os.Exit(runStartAfterExitRuntime(dir, os.Getenv(startAfterExitStateEnv)))
	case "descendant":
		// Hold the inherited output until the test releases it, then report
		// that this process is about to exit.
		waitForStartAfterExitFile(dir, "release")
		_ = os.WriteFile(filepath.Join(dir, "descendant-done"), nil, 0o600)
		os.Exit(0)
	}
}

// waitForStartAfterExitFile reports whether the test created name in dir
// within 30 seconds.
func waitForStartAfterExitFile(dir, name string) bool {
	deadline := time.Now().Add(30 * time.Second)
	for time.Now().Before(deadline) {
		if _, err := os.Stat(filepath.Join(dir, name)); err == nil {
			return true
		}
		time.Sleep(20 * time.Millisecond)
	}
	return false
}

// runStartAfterExitRuntime answers JSON-RPC requests on stdio. The first
// instance answers its first ping, waits until the test has received that
// reply, then does what state asks of it; later instances keep serving.
func runStartAfterExitRuntime(dir, state string) int {
	instance := 1
	for ; ; instance++ {
		file, err := os.OpenFile(filepath.Join(dir, "instance-"+strconv.Itoa(instance)), os.O_CREATE|os.O_EXCL, 0o600)
		if err == nil {
			file.Close()
			break
		}
	}
	reader := textproto.NewReader(bufio.NewReader(os.Stdin))
	for {
		header, err := reader.ReadMIMEHeader()
		if err != nil {
			return 0
		}
		length, err := strconv.Atoi(header.Get("Content-Length"))
		if err != nil {
			return 2
		}
		body := make([]byte, length)
		if _, err := io.ReadFull(reader.R, body); err != nil {
			return 0
		}
		var request struct {
			ID     json.RawMessage `json:"id"`
			Method string          `json:"method"`
		}
		if err := json.Unmarshal(body, &request); err != nil {
			return 2
		}
		if request.ID == nil {
			continue
		}
		var result any = map[string]any{}
		switch request.Method {
		case "connect":
			result = map[string]any{"ok": true, "protocolVersion": SDKProtocolVersion, "version": "test"}
		case "ping":
			result = map[string]any{"message": fmt.Sprintf("pong %d", instance), "timestamp": time.Now()}
		case "runtime.shutdown":
			if state == "buffered-shutdown" {
				gate := `{"jsonrpc":"2.0","method":"session.lifecycle","params":{"type":"session.updated","sessionId":"shutdown-gate"}}`
				if _, err := fmt.Fprintf(os.Stdout, "Content-Length: %d\r\n\r\n%s", len(gate), gate); err != nil {
					return 2
				}
				if !waitForStartAfterExitFile(dir, "flush") {
					return 2
				}
				event := `{"jsonrpc":"2.0","method":"session.lifecycle","params":{"type":"session.updated","sessionId":"shutdown-drain"}}`
				if _, err := fmt.Fprintf(os.Stdout, "Content-Length: %d\r\n\r\n%s", len(event), event); err != nil {
					return 2
				}
			}
		}
		exitBeforeReply := request.Method == "ping" && instance == 1 && state == stderrOnlyState
		if exitBeforeReply {
			if _, err := fmt.Fprintln(os.Stderr, exitDiagnostic); err != nil {
				return 2
			}
		} else {
			response, _ := json.Marshal(map[string]any{"jsonrpc": "2.0", "id": request.ID, "result": result})
			if _, err := fmt.Fprintf(os.Stdout, "Content-Length: %d\r\n\r\n%s", len(response), response); err != nil {
				return 2
			}
		}
		if request.Method == "runtime.shutdown" && state == "buffered-shutdown" {
			return 0
		}
		if request.Method != "ping" || instance != 1 || state == "running" {
			continue
		}
		if !exitBeforeReply && !waitForStartAfterExitFile(dir, "exit") {
			return 2
		}
		if state != "exited" {
			descendant := exec.Command(os.Args[0], "-test.run=^TestStartAfterRuntimeExitHelper$")
			descendant.Env = append(os.Environ(), startAfterExitRoleEnv+"=descendant")
			if state != stderrOnlyState {
				descendant.Stdout = os.Stdout
			}
			if state == stderrOnlyState || state == "exited, a process it started holds its stdout and stderr" {
				descendant.Stderr = os.Stderr
			}
			if err := descendant.Start(); err != nil {
				return 2
			}
		}
		return 3
	}
}

func TestSpawnedStdioDrainsBufferedOutputAfterExit(t *testing.T) {
	dir := t.TempDir()
	client := NewClient(&ClientOptions{
		Mode: ModeCodingAgent,
		Runtime: SpawnedStdioConnection{
			Path: os.Args[0],
			Args: []string{"-test.run=^TestStartAfterRuntimeExitHelper$", "--"},
			Env: append(os.Environ(),
				startAfterExitRoleEnv+"=runtime",
				startAfterExitDirEnv+"="+dir,
				startAfterExitStateEnv+"=buffered-shutdown",
			),
		},
	})
	t.Cleanup(client.ForceStop)
	entered, release, delivered := make(chan struct{}), make(chan struct{}), make(chan struct{})
	releaseReader := sync.OnceFunc(func() { close(release) })
	t.Cleanup(releaseReader)
	client.On(func(event SessionLifecycleEvent) {
		switch event.SessionID {
		case "shutdown-gate":
			close(entered)
			<-release
		case "shutdown-drain":
			close(delivered)
		}
	})
	ctx, cancel := context.WithTimeout(t.Context(), 30*time.Second)
	defer cancel()
	if err := client.Start(ctx); err != nil {
		t.Fatal("Start:", err)
	}
	proc := client.process
	completed := make(chan error, 1)
	go func() {
		_, err := client.RPC.Runtime.Shutdown(ctx)
		completed <- err
	}()
	select {
	case <-entered:
	case err := <-completed:
		t.Fatalf("shutdown completed before its reader gate: %v", err)
	case <-ctx.Done():
		t.Fatal("reader gate not reached:", ctx.Err())
	}
	// Produce the final frames only after the reader is inside the callback,
	// so they cannot have been prefetched into its userspace buffer.
	requireNoError(t, os.WriteFile(filepath.Join(dir, "flush"), nil, 0o600))
	select {
	case <-client.processDone:
	case <-ctx.Done():
		t.Fatal("runtime did not exit:", ctx.Err())
	}
	if !proc.ProcessState.Success() {
		t.Fatal("runtime failed to flush its final frames:", proc.ProcessState)
	}
	releaseReader()
	select {
	case err := <-completed:
		requireNoError(t, err, "shutdown lost flushed output after child exit")
	case <-ctx.Done():
		t.Fatal("shutdown did not complete:", ctx.Err())
	}
	select {
	case <-delivered:
	default:
		t.Fatal("shutdown completed before its final lifecycle callback")
	}
}

func TestProcessStdoutDrainsAfterDelayedReader(t *testing.T) {
	synctest.Test(t, func(t *testing.T) {
		done := make(chan struct{})
		stdout, writer := io.Pipe()
		t.Cleanup(func() { _ = writer.Close() })
		written := make(chan error, 1)
		go func() {
			_, err := io.WriteString(writer, "flushed")
			_ = writer.Close()
			written <- err
		}()
		reader := newProcessStdout(stdout, done)
		t.Cleanup(func() { _ = reader.Close() })
		first := make([]byte, 1)
		if _, err := io.ReadFull(reader, first); err != nil {
			t.Fatal(err)
		}
		close(done)
		synctest.Wait()
		// A lifecycle callback may hold the RPC reader beyond the inherited
		// pipe timeout. Only a blocked Read should be interrupted.
		time.Sleep(2 * processOutputDrainTimeout)
		rest, err := io.ReadAll(reader)
		if got := string(first) + string(rest); err != nil || got != "flushed" {
			t.Fatalf("drained output = %q, %v; want flushed", got, err)
		}
		if err := <-written; err != nil {
			t.Fatal("writing buffered output:", err)
		}
	})
}

// Start must start a new stdio runtime once the one it started has exited, also
// when a process that runtime started still holds its output, and keep a
// runtime that is still running.
func TestStartAfterRuntimeExit(t *testing.T) {
	for _, tc := range []struct {
		state string
		want  string
	}{
		{state: "running", want: "pong 1"},
		{state: "exited", want: "pong 2"},
		{state: stderrOnlyState, want: "pong 2"},
		{state: "exited, a process it started holds its stdout", want: "pong 2"},
		{state: "exited, a process it started holds its stdout and stderr", want: "pong 2"},
	} {
		t.Run(tc.state, func(t *testing.T) {
			dir := t.TempDir()
			// Runs before the directory is removed. Wait for the process the
			// stand-in runtime started to exit: it runs the test binary, which
			// Windows cannot delete while it is running.
			t.Cleanup(func() {
				if err := os.WriteFile(filepath.Join(dir, "release"), nil, 0o600); err != nil {
					t.Error(err)
					return
				}
				if strings.Contains(tc.state, "holds") && !waitForStartAfterExitFile(dir, "descendant-done") {
					t.Error("the process the stand-in runtime started did not exit within 30s")
				}
			})
			client := NewClient(&ClientOptions{
				Mode: ModeCodingAgent,
				Runtime: SpawnedStdioConnection{
					Path: os.Args[0],
					Args: []string{"-test.run=^TestStartAfterRuntimeExitHelper$", "--"},
					Env: append(os.Environ(),
						startAfterExitRoleEnv+"=runtime",
						startAfterExitDirEnv+"="+dir,
						startAfterExitStateEnv+"="+tc.state,
					),
				},
			})
			t.Cleanup(client.ForceStop)
			ctx := t.Context()

			if err := client.Start(ctx); err != nil {
				t.Fatal("first Start:", err)
			}
			first := client.processDone
			connectionClosed := client.client.ConnectionClosed()
			response, err := client.Ping(ctx, "first")
			if tc.state == stderrOnlyState {
				if err == nil || !strings.Contains(err.Error(), "stderr: "+exitDiagnostic) {
					t.Fatalf("first ping error = %v; want the process error with stderr: %s", err, exitDiagnostic)
				}
			} else {
				if err != nil || response.Message != "pong 1" {
					t.Fatalf("first ping = %v, %v; want pong 1", response, err)
				}
				// Exit only once the reply has arrived, so the first ping
				// cannot race the exit.
				requireNoError(t, os.WriteFile(filepath.Join(dir, "exit"), nil, 0o600))
			}
			if tc.state != "running" {
				select {
				case <-first:
				case <-time.After(5 * time.Second):
					t.Fatal("the client did not observe the runtime exit within 5s")
				}
				select {
				case <-connectionClosed:
				case <-time.After(5 * time.Second):
					t.Fatal("the client did not close the exited runtime's output")
				}
			}

			if err := client.Start(ctx); err != nil {
				t.Fatal("Start after the first runtime:", err)
			}
			response, err = client.Ping(ctx, "second")
			if err != nil || response.Message != tc.want {
				t.Fatalf("ping after Start = %v, %v; want %s", response, err, tc.want)
			}
		})
	}
}
