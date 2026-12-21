// Copyright (c) Microsoft Corporation. All rights reserved.

package rpc

import (
	"encoding/json"
	"os"
	"path/filepath"
	"reflect"
	"testing"
)

// Generated serialization supplements the real MCP boundary tests in Node and .NET.
func TestMCPPromptResultsPreserveOpaqueJSON(t *testing.T) {
	raw, err := os.ReadFile(filepath.Join("..", "..", "test", "harness", "mcp-prompt-fixtures.json"))
	RequireNoError(t, err)
	var fixtures map[string]json.RawMessage
	RequireNoError(t, json.Unmarshal(raw, &fixtures))
	for _, name := range []string{"firstPage", "secondPage", "richPrompt"} {
		t.Run(name, func(t *testing.T) {
			var result any = &MCPPromptsListResult{}
			if name == "richPrompt" {
				result = &MCPPromptsGetResult{}
			}
			RequireNoError(t, json.Unmarshal(fixtures[name], result))
			assertPromptJSON(t, result, fixtures[name])
		})
	}
}

func TestMCPPromptRequestsPreserveOptionalArguments(t *testing.T) {
	for _, wire := range []string{
		`{"serverName":"fixture","promptName":"rich"}`,
		`{"serverName":"fixture","promptName":"rich","arguments":{}}`,
	} {
		t.Run(wire, func(t *testing.T) {
			var request MCPPromptsGetRequest
			RequireNoError(t, json.Unmarshal([]byte(wire), &request))
			assertPromptJSON(t, request, []byte(wire))
		})
	}
	for _, wire := range []string{
		`{"serverName":"fixture"}`,
	} {
		var request MCPPromptsListRequest
		RequireNoError(t, json.Unmarshal([]byte(wire), &request))
		assertPromptJSON(t, request, []byte(wire))
	}
}

func assertPromptJSON(t *testing.T, value any, expected []byte) {
	t.Helper()
	actual, err := json.Marshal(value)
	RequireNoError(t, err)
	var got, want any
	RequireNoError(t, json.Unmarshal(actual, &got))
	RequireNoError(t, json.Unmarshal(expected, &want))
	if !reflect.DeepEqual(got, want) {
		t.Fatalf("JSON mismatch\n got: %s\nwant: %s", actual, expected)
	}
}
