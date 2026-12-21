// Copyright (c) GitHub. All rights reserved.

package rpc

import (
	"context"
	"encoding/json"
	"maps"
	"reflect"
	"slices"
	"testing"
	"time"
)

func TestShellBuildInteractiveEnvironmentCollectionsOnWire(t *testing.T) {
	for _, test := range []struct {
		name        string
		params      ShellBuildInteractiveEnvironmentRequest
		environment string
		blocked     string
	}{
		{name: "nil collections", environment: `{}`, blocked: `[]`},
		{
			name:        "populated collections",
			params:      ShellBuildInteractiveEnvironmentRequest{HostEnvironment: map[string]string{"PATH": "/bin", "EMPTY": ""}, AdditionalBlockedNames: []string{"SECRET", "TOKEN"}},
			environment: `{"EMPTY":"","PATH":"/bin"}`,
			blocked:     `["SECRET","TOKEN"]`,
		},
	} {
		t.Run(test.name, func(t *testing.T) {
			originalEnvironment := maps.Clone(test.params.HostEnvironment)
			originalBlocked := slices.Clone(test.params.AdditionalBlockedNames)
			assertCollections := func(raw []byte) {
				t.Helper()
				var fields map[string]json.RawMessage
				RequireNoError(t, json.Unmarshal(raw, &fields))
				for key, expected := range map[string]string{
					"hostEnvironment":        test.environment,
					"additionalBlockedNames": test.blocked,
				} {
					if got := string(fields[key]); got != expected {
						t.Errorf("%s = %s, want %s; wire params: %s", key, got, expected, raw)
					}
				}
				if !reflect.DeepEqual(test.params.HostEnvironment, originalEnvironment) {
					t.Errorf("caller environment changed: got %#v, want %#v", test.params.HostEnvironment, originalEnvironment)
				}
				if !reflect.DeepEqual(test.params.AdditionalBlockedNames, originalBlocked) {
					t.Errorf("caller blocked names changed: got %#v, want %#v", test.params.AdditionalBlockedNames, originalBlocked)
				}
			}
			for _, params := range []any{test.params, &test.params} {
				raw, err := json.Marshal(params)
				RequireNoError(t, err)
				assertCollections(raw)
			}

			client, requests, stop := startWireRecorder(1, json.RawMessage(`{"environment":{}}`), "shell.buildInteractiveEnvironment")
			defer stop()
			ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
			defer cancel()
			if _, err := NewServerRPC(client).Shell.BuildInteractiveEnvironment(ctx, &test.params); err != nil {
				t.Fatal(err)
			}
			assertCollections(receiveWireParams(t, ctx, requests))
		})
	}
}
