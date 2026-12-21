// Copyright (c) Microsoft Corporation. All rights reserved.

package rpc

import (
	"context"
	"encoding/json"
	"reflect"
	"strings"
	"testing"
	"time"
)

var _ interface {
	HandlePendingElicitation(context.Context, *UIHandlePendingElicitationRequest) (*UIElicitationResult, error)
	HandlePendingUserInput(context.Context, *UIHandlePendingUserInputRequest) (*UIHandlePendingResult, error)
	HandlePendingExitPlanMode(context.Context, *UIHandlePendingExitPlanModeRequest) (*UIHandlePendingResult, error)
} = (*UIAPI)(nil)

// Unspecified decision attribution must remain absent from prompt-answer requests.
func TestUIHandlePendingRequestsOmitUnspecifiedDecisionContext(t *testing.T) {
	for _, request := range []any{
		UIHandlePendingElicitationRequest{RequestID: "elicitation", Result: UIElicitationResponse{Action: UIElicitationResponseActionAccept}},
		UIHandlePendingUserInputRequest{RequestID: "input", Response: UIUserInputResponse{"yes", true}},
		UIHandlePendingExitPlanModeRequest{RequestID: "plan", Response: UIExitPlanModeResponse{Approved: true}},
	} {
		data, err := json.Marshal(request)
		RequireNoError(t, err)

		if strings.Contains(string(data), "decisionContext") {
			t.Fatalf("legacy request %T carried a label: %s", request, data)
		}
	}

}

func TestUIHandlePendingUserInputWithImagesPreservesWireEnvelope(t *testing.T) {
	client, requests, stop := startWireRecorder(1, json.RawMessage(`{"success":true}`), "session.ui.handlePendingUserInput")
	defer stop()
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	var response UIUserInputResponseWithImages
	const imageResponse = `{"answer":"","wasFreeform":true,"attachments":[{"type":"image","data":"aW1hZ2U=","mimeType":"image/png"}]}`
	RequireNoError(t, json.Unmarshal([]byte(imageResponse), &response))
	const decisionJSON = `{"outcome":"prompted_user","source":"human_response","surface":"copilot_app","responseCapability":"interactive"}`
	var decision PermissionDecisionContext
	RequireNoError(t, json.Unmarshal([]byte(decisionJSON), &decision))
	result, err := NewSessionRPC(client, "session").UI.HandlePendingUserInputWithImages(ctx, &UIHandlePendingUserInputWithImagesRequest{
		RequestID:       "input",
		Response:        response,
		DecisionContext: &decision,
	})
	RequireNoError(t, err)
	if !result.Success {
		t.Fatalf("pending image answer not accepted: %+v", result)
	}
	raw := receiveWireParams(t, ctx, requests)
	var actual, expected any
	RequireNoError(t, json.Unmarshal(raw, &actual))
	RequireNoError(t, json.Unmarshal([]byte(`{"sessionId":"session","requestId":"input","response":`+imageResponse+`,"decisionContext":`+decisionJSON+`}`), &expected))
	if !reflect.DeepEqual(actual, expected) {
		t.Fatalf("wire request = %s; want %+v", raw, expected)
	}
}
