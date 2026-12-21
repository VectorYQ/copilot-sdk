// Copyright (c) Microsoft Corporation. All rights reserved.

package rpc

import (
	"context"
	"encoding/json"
	"testing"
	"time"
)

func TestManagedSettingsResolveRequestEncoding(t *testing.T) {
	selectionID := "selected-account"
	for _, test := range []struct {
		name   string
		params *ManagedSettingsResolveRequest
		want   string
	}{
		{"nil", nil, `{}`},
		{"selected", &ManagedSettingsResolveRequest{SelectionID: &selectionID}, `{"selectionId":"selected-account"}`},
	} {
		t.Run(test.name, func(t *testing.T) {
			client, requests, stop := startWireRecorder(1, json.RawMessage(`{}`), "managedSettings.resolve")
			defer stop()
			ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
			defer cancel()
			if _, err := NewServerRPC(client).ManagedSettings.Resolve(ctx, test.params); err != nil {
				t.Fatal(err)
			}
			if got := receiveWireParams(t, ctx, requests); string(got) != test.want {
				t.Fatalf("params = %s, want %s", got, test.want)
			}
		})
	}
}

func TestSessionManagedPermissionsUnmarshalPreservesOmittedFields(t *testing.T) {
	policy := SessionManagedPermissions{
		Allow: []string{"Read(**)"},
		Ask:   []string{"Write(**)"},
		Deny:  []string{"Shell(rm *)"},
	}
	RequireNoError(t, json.Unmarshal([]byte(`{"disableBypassPermissionsMode":false}`), &policy), "unmarshal")
	if len(policy.Deny) != 1 || policy.Deny[0] != "Shell(rm *)" {
		t.Fatalf("Deny = %v, want [Shell(rm *)]", policy.Deny)
	}
	if len(policy.Allow) != 1 || policy.Allow[0] != "Read(**)" {
		t.Fatalf("Allow = %v, want [Read(**)]", policy.Allow)
	}
	if len(policy.Ask) != 1 || policy.Ask[0] != "Write(**)" {
		t.Fatalf("Ask = %v, want [Write(**)]", policy.Ask)
	}
	mode, ok := policy.DisableBypassPermissionsMode.(SessionManagedBypassPermissionsModeBoolean)
	if !ok || bool(mode) != false {
		t.Fatalf("DisableBypassPermissionsMode = %#v, want false", policy.DisableBypassPermissionsMode)
	}
}
