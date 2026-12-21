// Copyright (c) Microsoft Corporation. All rights reserved.

package rpc

import (
	"encoding/json"
	"reflect"
	"testing"
)

func TestAgentMetadataModelFromCatalog(t *testing.T) {
	for _, tc := range []struct {
		name    string
		catalog string
		want    string
	}{
		{
			"catalog facts",
			`{"id":"model","name":"Model","vendor":"anthropic","billing":{"multiplier":0},"supportedReasoningEfforts":["high"],"capabilities":{"supports":{"adaptive_thinking":"required"}}}`,
			`{"id":"model","name":"Model","vendor":"anthropic","billingMultiplier":0,"reasoningEfforts":["high"],"adaptiveThinking":"required"}`,
		},
		{
			"omitted facts",
			`{"id":"model","name":"Model","capabilities":{}}`,
			`{"id":"model","name":"Model"}`,
		},
	} {
		t.Run(tc.name, func(t *testing.T) {
			var model Model
			RequireNoError(t, json.Unmarshal([]byte(tc.catalog), &model))
			params := agentStartMetadataGenerationRequest{
				Description:     "Review a change",
				AvailableModels: []agentMetadataModel{toAgentMetadataModel(model)},
			}
			body, err := json.Marshal(params)
			RequireNoError(t, err)
			var got struct {
				AvailableModels []map[string]any
			}
			var want map[string]any
			RequireNoError(t, json.Unmarshal(body, &got))
			RequireNoError(t, json.Unmarshal([]byte(tc.want), &want))
			if !reflect.DeepEqual(got.AvailableModels, []map[string]any{want}) {
				t.Fatalf("availableModels = %s; want [%s]", body, tc.want)
			}
		})
	}
}
