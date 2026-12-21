package e2e

import (
	"context"
	"encoding/json"
	"os"
	"path/filepath"
	"sync"
	"testing"

	"github.com/google/uuid"
	copilot "github.com/microsoft/copilot-sdk/go/v2"
	"github.com/microsoft/copilot-sdk/go/v2/internal/e2e/testharness"
	"github.com/microsoft/copilot-sdk/go/v2/rpc"
)

func TestCanvasE2E(t *testing.T) {
	t.Parallel()
	ctx := testharness.NewTestContext(t)
	client := ctx.NewClient()
	t.Cleanup(func() { client.ForceStop() })

	handler := &testCanvasHandler{}
	canvasDecl := copilot.CanvasDeclaration{
		ID:          "counter",
		DisplayName: "Counter",
		Description: "A simple counter canvas for e2e testing",
		InputSchema: map[string]any{
			"type": "object",
			"properties": map[string]any{
				"startValue": map[string]any{"type": "number"},
			},
		},
		Actions: []rpc.CanvasAction{{
			Name:        "increment",
			Description: copilot.String("Increment the counter"),
			InputSchema: map[string]any{
				"type": "object",
				"properties": map[string]any{
					"amount": map[string]any{"type": "number"},
				},
			},
		}},
	}

	session, err := client.CreateSession(t.Context(), &copilot.CreateSessionOptions{Permissions: copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll}, Canvases: copilot.SessionCanvasOptions{Definitions: []copilot.CanvasDeclaration{canvasDecl}, Handler: handler}})
	requireNoError(t, err, "Failed to create session")

	listResult, err := session.RPC.Canvas.List(t.Context())
	requireNoError(t, err, "Canvas.List failed")
	if len(listResult.Canvases) != 1 {
		t.Fatalf("expected 1 canvas, got %d", len(listResult.Canvases))
	}
	if listResult.Canvases[0].CanvasID != "counter" {
		t.Fatalf("expected canvasId=counter, got %q", listResult.Canvases[0].CanvasID)
	}

	openResult, err := session.RPC.Canvas.Open(t.Context(), &rpc.CanvasOpenRequest{
		CanvasID:   "counter",
		InstanceID: "counter-1",
		Input: map[string]any{
			"startValue": float64(3),
		},
	})
	requireNoError(t, err, "Canvas.Open failed")
	if openResult.CanvasID != "counter" || openResult.InstanceID != "counter-1" {
		t.Fatalf("unexpected open result: %+v", openResult)
	}
	if openResult.URL == nil || *openResult.URL != "https://example.test/counter/counter-1" {
		t.Fatalf("unexpected open URL: %+v", openResult.URL)
	}
	if calls := handler.OpenCalls(); len(calls) != 1 || calls[0].CanvasID != "counter" || calls[0].InstanceID != "counter-1" {
		t.Fatalf("unexpected open calls: %+v", calls)
	}

	actionResult, err := session.RPC.Canvas.Action().Invoke(t.Context(), &rpc.CanvasActionInvokeRequest{
		InstanceID: "counter-1",
		ActionName: "increment",
		Input: map[string]any{
			"amount": float64(2),
		},
	})
	requireNoError(t, err, "Canvas.Action.Invoke failed")
	actionPayload, ok := actionResult.Result.(map[string]any)
	if !ok || actionPayload["count"] != float64(5) {
		t.Fatalf("unexpected action result: %#v", actionResult.Result)
	}
	if calls := handler.ActionCalls(); len(calls) != 1 || calls[0].ActionName != "increment" {
		t.Fatalf("unexpected action calls: %+v", calls)
	}

	closeResult, err := session.RPC.Canvas.Close(t.Context(), &rpc.CanvasCloseRequest{
		InstanceID: "counter-1",
	})
	requireNoError(t, err, "Canvas.Close failed")
	if closeResult == nil {
		t.Fatal("expected non-nil close result")
	}
	if calls := handler.CloseCalls(); len(calls) != 1 || calls[0].CanvasID != "counter" || calls[0].InstanceID != "counter-1" {
		t.Fatalf("unexpected close calls: %+v", calls)
	}
}

type liveContextCanvasHandler struct {
	copilot.CanvasHandlerDefaults

	mu            sync.Mutex
	openedEventCh chan struct{}
	openedOnce    sync.Once
	openSessions  []*copilot.Session
	openCWDs      []string
	listedIDs     []string
	eventCount    int
	actionSession *copilot.Session
	closeSession  *copilot.Session
	unsubscribe   func()
}

func (h *liveContextCanvasHandler) OnOpen(ctx context.Context, c copilot.CanvasOpenContext) (rpc.CanvasProviderOpenResult, error) {
	unsub := c.Session.On(func(event copilot.SessionEvent) {
		h.mu.Lock()
		h.eventCount++
		h.mu.Unlock()
		if event.Type() == copilot.SessionEventTypeSessionCanvasOpened && h.openedEventCh != nil {
			h.openedOnce.Do(func() { close(h.openedEventCh) })
		}
	})
	listed, err := c.Session.RPC.Canvas.List(ctx)
	if err != nil {
		unsub()
		return rpc.CanvasProviderOpenResult{}, err
	}
	h.mu.Lock()
	h.unsubscribe = unsub
	h.openSessions = append(h.openSessions, c.Session)
	if c.WorkingDirectory != "" {
		h.openCWDs = append(h.openCWDs, c.WorkingDirectory)
	}
	for _, item := range listed.Canvases {
		h.listedIDs = append(h.listedIDs, item.CanvasID)
	}
	h.mu.Unlock()

	return rpc.CanvasProviderOpenResult{
		URL:    copilot.String("https://example.test/counter-resumed/" + c.InstanceID),
		Title:  copilot.String("Resumed Counter"),
		Status: copilot.String("ready"),
	}, nil
}

func (h *liveContextCanvasHandler) OnAction(ctx context.Context, c copilot.CanvasActionContext) (any, error) {
	h.mu.Lock()
	h.actionSession = c.Session
	h.mu.Unlock()
	return map[string]any{"sessionId": c.Session.SessionID, "cwd": c.WorkingDirectory}, nil
}

func (h *liveContextCanvasHandler) OnClose(ctx context.Context, c copilot.CanvasCloseContext) error {
	h.mu.Lock()
	h.closeSession = c.Session
	unsub := h.unsubscribe
	h.unsubscribe = nil
	h.mu.Unlock()
	if unsub != nil {
		unsub()
	}
	return nil
}

func TestCanvasSessionContextResumeE2E(t *testing.T) {
	t.Parallel()
	ctx := testharness.NewTestContext(t)
	client := ctx.NewClient()
	t.Cleanup(func() { client.ForceStop() })

	sessionID := uuid.NewString()
	startID := uuid.NewString()
	recordID := uuid.NewString()
	sessionDir := filepath.Join(ctx.HomeDir, "session-state", sessionID)
	requireNoError(t, os.MkdirAll(sessionDir, 0o755), "MkdirAll failed")
	events := []map[string]any{
		{
			"id":        startID,
			"parentId":  nil,
			"timestamp": "2024-01-01T00:00:00.000Z",
			"type":      "session.start",
			"data": map[string]any{
				"sessionId":      sessionID,
				"version":        1,
				"producer":       "copilot-agent",
				"copilotVersion": "0.0.0",
				"startTime":      "2024-01-01T00:00:00.000Z",
			},
		},
		{
			"id":        recordID,
			"parentId":  startID,
			"timestamp": "2024-01-01T00:00:01.000Z",
			"type":      "session.canvas.recorded",
			"data": map[string]any{
				"extensionId": "go-sdk:e2e-resume",
				"canvasId":    "counter",
				"instanceId":  "retained-go-1",
				"title":       "Retained",
				"input":       map[string]any{"start": 1},
			},
		},
	}
	var raw []byte
	for _, evt := range events {
		line, err := json.Marshal(evt)
		requireNoError(t, err, "json.Marshal failed")
		raw = append(raw, line...)
		raw = append(raw, '\n')
	}
	requireNoError(t, os.WriteFile(filepath.Join(sessionDir, "events.jsonl"), raw, 0o644), "WriteFile failed")

	provider := &copilot.CanvasProviderIdentity{
		ID:   "go-sdk:e2e-resume",
		Name: copilot.String("Go Resume E2E"),
	}
	canvasDecl := copilot.CanvasDeclaration{
		ID:          "counter",
		DisplayName: "Counter",
		Description: "Tracks a counter across resume",
		Actions:     []rpc.CanvasAction{{Name: "inspect", Description: copilot.String("Inspect session")}},
	}

	handler := &liveContextCanvasHandler{openedEventCh: make(chan struct{})}
	resumed, err := client.ResumeSession(t.Context(), sessionID, &copilot.ResumeSessionOptions{
		WorkingDirectory: ctx.WorkDir,
		Permissions:      copilot.SessionPermissionOptions{OnRequest: copilot.PermissionHandler.ApproveAll},
		Canvases: copilot.ResumeSessionCanvasOptions{
			Definitions: []copilot.CanvasDeclaration{canvasDecl},
			Handler:     handler,
			Provider:    provider,
		},
	})
	requireNoError(t, err, "ResumeSession failed")
	defer func() { _ = resumed.Disconnect() }()

	select {
	case <-handler.openedEventCh:
	case <-t.Context().Done():
		t.Fatal("timed out waiting for session.canvas.opened on subscription registered in OnOpenWithContext")
	}

	actionResp, err := resumed.RPC.Canvas.Action().Invoke(t.Context(), &rpc.CanvasActionInvokeRequest{
		InstanceID: "retained-go-1",
		ActionName: "inspect",
	})
	requireNoError(t, err, "Canvas.Action.Invoke failed")
	payload, ok := actionResp.Result.(map[string]any)
	if !ok || payload["sessionId"] != sessionID || payload["cwd"] != ctx.WorkDir {
		t.Fatalf("unexpected action result: %#v", actionResp.Result)
	}

	if _, err := resumed.RPC.Canvas.Close(t.Context(), &rpc.CanvasCloseRequest{
		InstanceID: "retained-go-1",
	}); err != nil {
		t.Fatalf("Canvas.Close failed: %v", err)
	}

	handler.mu.Lock()
	defer handler.mu.Unlock()
	if len(handler.openSessions) != 1 || handler.openSessions[0] != resumed {
		t.Fatalf("expected OnOpenWithContext to receive resumed session, got %v", handler.openSessions)
	}
	if len(handler.openCWDs) != 1 || handler.openCWDs[0] != ctx.WorkDir {
		t.Fatalf("expected open workingDirectory %q, got %v", ctx.WorkDir, handler.openCWDs)
	}
	if len(handler.listedIDs) == 0 || handler.listedIDs[0] != "counter" {
		t.Fatalf("expected Canvas.List inside OnOpenWithContext to return counter, got %v", handler.listedIDs)
	}
	if handler.eventCount == 0 {
		t.Fatalf("expected live session subscription registered in OnOpenWithContext to observe events")
	}
	if handler.actionSession != resumed {
		t.Fatalf("expected OnActionWithContext to receive resumed session")
	}
	if handler.closeSession != resumed {
		t.Fatalf("expected OnCloseWithContext to receive resumed session")
	}
}

type testCanvasHandler struct {
	copilot.CanvasHandlerDefaults

	mu          sync.Mutex
	openCalls   []canvasOpenCall
	closeCalls  []canvasCloseCall
	actionCalls []canvasActionCall
	counts      map[string]float64
}

type canvasOpenCall struct {
	CanvasID   string
	InstanceID string
	Input      any
}

type canvasCloseCall struct {
	CanvasID   string
	InstanceID string
}

type canvasActionCall struct {
	CanvasID   string
	InstanceID string
	ActionName string
	Input      any
}

func (h *testCanvasHandler) OnOpen(ctx context.Context, req copilot.CanvasOpenContext) (rpc.CanvasProviderOpenResult, error) {
	h.mu.Lock()
	defer h.mu.Unlock()

	if h.counts == nil {
		h.counts = make(map[string]float64)
	}
	h.openCalls = append(h.openCalls, canvasOpenCall{
		CanvasID:   req.CanvasID,
		InstanceID: req.InstanceID,
		Input:      req.Input,
	})
	h.counts[req.InstanceID] = numberField(req.Input, "startValue")

	return rpc.CanvasProviderOpenResult{
		URL:    copilot.String("https://example.test/counter/" + req.InstanceID),
		Title:  copilot.String("Counter"),
		Status: copilot.String("ready"),
	}, nil
}

func (h *testCanvasHandler) OnClose(ctx context.Context, req copilot.CanvasCloseContext) error {
	h.mu.Lock()
	defer h.mu.Unlock()

	h.closeCalls = append(h.closeCalls, canvasCloseCall{
		CanvasID:   req.CanvasID,
		InstanceID: req.InstanceID,
	})
	delete(h.counts, req.InstanceID)
	return nil
}

func (h *testCanvasHandler) OnAction(ctx context.Context, req copilot.CanvasActionContext) (any, error) {
	h.mu.Lock()
	defer h.mu.Unlock()

	if h.counts == nil {
		h.counts = make(map[string]float64)
	}
	h.actionCalls = append(h.actionCalls, canvasActionCall{
		CanvasID:   req.CanvasID,
		InstanceID: req.InstanceID,
		ActionName: req.ActionName,
		Input:      req.Input,
	})
	h.counts[req.InstanceID] += numberField(req.Input, "amount")
	return map[string]any{"count": h.counts[req.InstanceID]}, nil
}

func (h *testCanvasHandler) OpenCalls() []canvasOpenCall {
	h.mu.Lock()
	defer h.mu.Unlock()
	out := make([]canvasOpenCall, len(h.openCalls))
	copy(out, h.openCalls)
	return out
}

func (h *testCanvasHandler) CloseCalls() []canvasCloseCall {
	h.mu.Lock()
	defer h.mu.Unlock()
	out := make([]canvasCloseCall, len(h.closeCalls))
	copy(out, h.closeCalls)
	return out
}

func (h *testCanvasHandler) ActionCalls() []canvasActionCall {
	h.mu.Lock()
	defer h.mu.Unlock()
	out := make([]canvasActionCall, len(h.actionCalls))
	copy(out, h.actionCalls)
	return out
}

func numberField(value any, key string) float64 {
	m, ok := value.(map[string]any)
	if !ok {
		return 0
	}
	n, ok := m[key].(float64)
	if !ok {
		return 0
	}
	return n
}
