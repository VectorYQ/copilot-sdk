package rpc

import (
	"bytes"
	"encoding/json"
	"testing"
)

func TestSandboxProxyCaTrustCertificateHostLists(t *testing.T) {
	for _, hosts := range [][]string{nil, {"example.test"}} {
		request := SandboxProxyCaTrustCertificateRequest{AllowHosts: hosts}
		data, err := json.Marshal(request)
		RequireNoError(t, err, "marshal certificate trust request")
		var wire struct {
			AllowHosts json.RawMessage `json:"allowHosts"`
		}
		RequireNoError(t, json.Unmarshal(data, &wire), "decode certificate trust request")
		expected := []byte(`[]`)
		if len(hosts) > 0 {
			expected = []byte(`["example.test"]`)
		}
		if !bytes.Equal(wire.AllowHosts, expected) {
			t.Fatalf("allowHosts = %s, want %s", wire.AllowHosts, expected)
		}
		if hosts == nil && request.AllowHosts != nil {
			t.Fatal("serialization changed the caller's nil host list")
		}
	}
}

func TestSandboxConfigAllowBypassJSON(t *testing.T) {
	allowBypass := true
	configured := SandboxConfig{Enabled: true, AllowBypass: &allowBypass}

	data, err := json.Marshal(configured)
	RequireNoError(t, err, "marshal configured sandbox")
	var wire map[string]any
	RequireNoError(t, json.Unmarshal(data, &wire), "unmarshal configured sandbox")
	if got := wire["allowBypass"]; got != true {
		t.Fatalf("allowBypass = %v, want true", got)
	}

	var roundTripped SandboxConfig
	RequireNoError(t, json.Unmarshal(data, &roundTripped), "round-trip configured sandbox")
	if roundTripped.AllowBypass == nil || !*roundTripped.AllowBypass {
		t.Fatal("round-tripped allowBypass = nil or false, want true")
	}

	data, err = json.Marshal(SandboxConfig{Enabled: true})
	RequireNoError(t, err, "marshal sandbox without bypass")
	wire = make(map[string]any)
	RequireNoError(t, json.Unmarshal(data, &wire), "unmarshal sandbox without bypass")
	if _, ok := wire["allowBypass"]; ok {
		t.Fatal("allowBypass was serialized when absent")
	}
}
