// Copyright (c) Microsoft Corporation. All rights reserved.

package rpc_test

import (
	"bytes"
	"encoding/json"
	"reflect"
	"testing"

	"github.com/microsoft/copilot-sdk/go/v2/rpc"
)

func TestValidatedPoliciesPreserveJSONExtensions(t *testing.T) {
	for _, input := range []string{
		`{"policies":[{"rules":[{"paths":["src/**"],"source":{"name":"Security","type":"Organization"},"futureRuleField":9007199254740993}],"last_updated_at":1720000000,"scope":"all","futurePolicyField":9007199254740993}]}`,
	} {
		t.Run(input, func(t *testing.T) {
			var decoded rpc.ContentExclusionValidatePoliciesResult
			rpc.RequireNoError(t, json.Unmarshal([]byte(input), &decoded))
			output, err := json.Marshal(decoded)
			rpc.RequireNoError(t, err)
			var expected, actual any
			expectedDecoder := json.NewDecoder(bytes.NewBufferString(input))
			expectedDecoder.UseNumber()
			rpc.RequireNoError(t, expectedDecoder.Decode(&expected))
			actualDecoder := json.NewDecoder(bytes.NewReader(output))
			actualDecoder.UseNumber()
			rpc.RequireNoError(t, actualDecoder.Decode(&actual))
			if !reflect.DeepEqual(actual, expected) {
				t.Fatalf("policy fields changed:\nactual: %s\nexpected: %s", output, input)
			}
		})
	}
}
