package rpc

import (
	"encoding/json"
	"strings"
	"testing"
)

func TestUserMessageDataPreservesResponseSchemaPropertyOrder(t *testing.T) {
	const schema = `{"type":"json_schema","jsonSchema":{"schema":{"properties":{"b":{},"a":{}}}}}`
	var message UserMessageData
	RequireNoError(t, json.Unmarshal([]byte(`{"content":"hello","responsesTextFormat":{"initialFormat":`+schema+`,"format":`+schema+`}}`), &message))
	encoded, err := json.Marshal(message)
	RequireNoError(t, err)
	for _, field := range []string{"initialFormat", "format"} {
		if !strings.Contains(string(encoded), `"`+field+`":`+schema) {
			t.Errorf("%s lost schema property order: %s", field, encoded)
		}
	}
}

func TestUserMessageDataUnmarshalClearsOmittedFieldsOnReuse(t *testing.T) {
	var message UserMessageData
	RequireNoError(t, json.Unmarshal([]byte(`{"content":"first","source":"cron"}`), &message), "first unmarshal")
	if message.Source == nil || *message.Source != "cron" {
		t.Fatalf("first Source = %v, want %q", message.Source, "cron")
	}
	RequireNoError(t, json.Unmarshal([]byte(`{"content":"second"}`), &message), "second unmarshal")
	if message.Content != "second" {
		t.Fatalf("second Content = %q, want %q", message.Content, "second")
	}
	if message.Source != nil {
		t.Fatalf("second Source = %q, want nil", *message.Source)
	}
}
