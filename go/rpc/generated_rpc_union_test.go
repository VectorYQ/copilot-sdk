package rpc

import (
	"encoding/json"
	"errors"
	"io"
	"reflect"
	"testing"

	"github.com/microsoft/copilot-sdk/go/v2/internal/jsonrpc2"
)

func TestProtocolSectionOverrideEdits(t *testing.T) {
	t.Run("static content stays editable after decoding", func(t *testing.T) {
		var section ProtocolSectionOverride
		RequireNoError(t, json.Unmarshal([]byte(`{"action":"replace","content":"before"}`), &section), "decode section")
		if section.ProtocolStaticSectionOverride == nil || section.ProtocolMarkerSectionOverride != nil {
			t.Fatalf("decoded section = %#v, want only a static override", section)
		}
		content := "after"
		section.ProtocolStaticSectionOverride.Content = &content
		wire, err := json.Marshal(section)
		RequireNoError(t, err, "encode edited section")
		if string(wire) != `{"action":"replace","content":"after"}` {
			t.Fatalf("edited section = %s, want replacement content", wire)
		}
	})

	t.Run("marker action keeps its typed representation", func(t *testing.T) {
		var section ProtocolSectionOverride
		RequireNoError(t, json.Unmarshal([]byte(`{"action":"transform"}`), &section), "decode marker")
		if _, ok := section.ProtocolMarkerSectionOverride.(*ProtocolMarkerSectionOverrideTransform); !ok {
			t.Fatalf("decoded marker = %T, want *ProtocolMarkerSectionOverrideTransform", section.ProtocolMarkerSectionOverride)
		}
		if section.ProtocolStaticSectionOverride != nil {
			t.Fatalf("marker also decoded as static: %#v", section)
		}
	})

	t.Run("unknown action retains its payload", func(t *testing.T) {
		const payload = `{"action":"future","option":"retained"}`
		var section ProtocolSectionOverride
		RequireNoError(t, json.Unmarshal([]byte(payload), &section), "decode future action")
		wire, err := json.Marshal(section)
		RequireNoError(t, err, "encode future action")
		if string(wire) != payload {
			t.Fatalf("future action = %s, want %s", wire, payload)
		}
	})
}

func TestExternalToolResultJSONUnion(t *testing.T) {
	var stringResult ExternalToolResult = ExternalToolStringResult("tool result")
	raw, err := json.Marshal(stringResult)
	RequireNoError(t, err, "marshal string result")

	if string(raw) != `"tool result"` {
		t.Fatalf("marshal string result = %s", raw)
	}

	decodedString, err := unmarshalExternalToolResult([]byte(`"tool result"`))
	RequireNoError(t, err, "unmarshal string result")
	decodedStringValue, ok := decodedString.(ExternalToolStringResult)
	if !ok || string(decodedStringValue) != "tool result" {
		t.Fatalf("unmarshal string result = %#v", decodedString)
	}

	var objectResult ExternalToolResult = &ExternalToolTextResultForLlm{TextResultForLlm: "expanded"}
	raw, err = json.Marshal(objectResult)
	RequireNoError(t, err, "marshal object result")
	if string(raw) != `{"textResultForLlm":"expanded"}` {
		t.Fatalf("marshal object result = %s", raw)
	}

	decodedObject, err := unmarshalExternalToolResult([]byte(`{"textResultForLlm":"expanded"}`))
	RequireNoError(t, err, "unmarshal object result")
	decodedObjectValue, ok := decodedObject.(*ExternalToolTextResultForLlm)
	if !ok || decodedObjectValue.TextResultForLlm != "expanded" {
		t.Fatalf("unmarshal object result = %#v", decodedObject)
	}
}

func TestOptionalNullableFieldsPreserveOmittedAndNull(t *testing.T) {
	unset, err := json.Marshal(TaskClientUpdateProgress{})
	RequireNoError(t, err, "marshal unset progress")
	if string(unset) != `{"kind":"progress"}` {
		t.Fatalf("marshal unset progress = %s", unset)
	}

	var clearedPercentage *float64
	var clearedPhase *string
	cleared, err := json.Marshal(TaskClientUpdateProgress{
		Percentage: &clearedPercentage,
		Phase:      &clearedPhase,
	})
	RequireNoError(t, err, "marshal cleared progress")
	if string(cleared) != `{"kind":"progress","percentage":null,"phase":null}` {
		t.Fatalf("marshal cleared progress = %s", cleared)
	}
}

func TestFilterMappingJSONUnion(t *testing.T) {
	var mapping FilterMapping = FilterMappingEnumMap{"secret": ContentFilterModeHiddenCharacters}
	raw, err := json.Marshal(mapping)
	RequireNoError(t, err, "marshal filter mapping map")
	if string(raw) != `{"secret":"hidden_characters"}` {
		t.Fatalf("marshal filter mapping map = %s", raw)
	}

	decodedMap, err := unmarshalFilterMapping([]byte(`{"secret":"hidden_characters"}`))
	RequireNoError(t, err, "unmarshal filter mapping map")
	decodedMapValue, ok := decodedMap.(FilterMappingEnumMap)
	if !ok || decodedMapValue["secret"] != ContentFilterModeHiddenCharacters {
		t.Fatalf("unmarshal filter mapping map = %#v", decodedMap)
	}

	var enumValue FilterMapping = ContentFilterModeMarkdown
	raw, err = json.Marshal(enumValue)
	RequireNoError(t, err, "marshal filter mapping enum")
	if string(raw) != `"markdown"` {
		t.Fatalf("marshal filter mapping enum = %s", raw)
	}

	decodedEnum, err := unmarshalFilterMapping([]byte(`"markdown"`))
	RequireNoError(t, err, "unmarshal filter mapping enum")
	decodedEnumValue, ok := decodedEnum.(ContentFilterMode)
	if !ok || decodedEnumValue != ContentFilterModeMarkdown {
		t.Fatalf("unmarshal filter mapping enum = %#v", decodedEnum)
	}
}

func TestMCPServerConfigJSONUnion(t *testing.T) {
	var localConfig MCPServerConfig = &MCPServerConfigStdio{
		Args:    []string{"-v"},
		Command: "node",
	}
	raw, err := json.Marshal(localConfig)
	RequireNoError(t, err, "marshal local config")
	if string(raw) != `{"args":["-v"],"command":"node"}` {
		t.Fatalf("marshal local config = %s", raw)
	}

	decodedLocal, err := unmarshalMCPServerConfig([]byte(`{"args":["-v"],"command":"node"}`))
	RequireNoError(t, err, "unmarshal local config")
	decodedLocalValue, ok := decodedLocal.(*MCPServerConfigStdio)
	if !ok || decodedLocalValue.Command != "node" || len(decodedLocalValue.Args) != 1 || decodedLocalValue.Args[0] != "-v" {
		t.Fatalf("unmarshal local config = %#v", decodedLocal)
	}

	var httpConfig MCPServerConfig = &MCPServerConfigHTTP{URL: "https://example.com/mcp"}
	raw, err = json.Marshal(httpConfig)
	RequireNoError(t, err, "marshal HTTP config")
	if string(raw) != `{"url":"https://example.com/mcp"}` {
		t.Fatalf("marshal HTTP config = %s", raw)
	}

	decodedHTTP, err := unmarshalMCPServerConfig([]byte(`{"url":"https://example.com/mcp"}`))
	RequireNoError(t, err, "unmarshal HTTP config")
	decodedHTTPValue, ok := decodedHTTP.(*MCPServerConfigHTTP)
	if !ok || decodedHTTPValue.URL != "https://example.com/mcp" {
		t.Fatalf("unmarshal HTTP config = %#v", decodedHTTP)
	}

	decodedRaw, err := unmarshalMCPServerConfig([]byte(`{"name":"future"}`))
	RequireNoError(t, err, "unmarshal raw config")
	if _, ok := decodedRaw.(*RawMCPServerConfigData); !ok {
		t.Fatalf("unmarshal raw config = %T, want *RawMCPServerConfigData", decodedRaw)
	}
}

func TestMCPStartServerConfigRoundTrip(t *testing.T) {
	httpType := MCPServerConfigHTTPTypeHTTP
	sseType := MCPServerConfigHTTPTypeSSE
	for _, config := range []MCPStartServerConfig{
		&MCPServerConfigStdio{Command: "node", Args: []string{"server.js"}},
		&MCPServerConfigHTTP{URL: "https://example.com/mcp"},
		&MCPServerConfigHTTP{URL: "https://example.com/mcp", Type: &httpType},
		&MCPServerConfigHTTP{URL: "https://example.com/sse", Type: &sseType},
		&MCPServerConfigLocal{
			Type:       MCPServerConfigLocalTypeLocalHTTP,
			SocketPath: "/tmp/editor.sock",
			Ide:        MCPIdeConfig{IdeName: "editor", WorkspaceFolder: "/workspace"},
		},
		&RawMCPStartServerConfigData{Raw: json.RawMessage(`{"type":"future"}`)},
	} {
		t.Run(reflect.TypeOf(config).String(), func(t *testing.T) {
			request := MCPStartServerRequest{ServerName: "ide", Config: config}
			data, err := json.Marshal(request)
			RequireNoError(t, err)
			var decoded MCPStartServerRequest
			RequireNoError(t, json.Unmarshal(data, &decoded))
			if !reflect.DeepEqual(decoded.Config, config) {
				t.Fatalf("decoded config = %#v (%T), want %#v (%T)", decoded.Config, decoded.Config, config, config)
			}
		})
	}
}

func TestMCPStartServerAcceptsListedConfig(t *testing.T) {
	for _, config := range []string{
		`{"command":"node","args":["server.js"]}`,
		`{"url":"https://example.com/mcp"}`,
		`{"type":"future","custom":"preserved"}`,
		`{"type":"websocket","url":"wss://example.com/mcp","extra":"preserved"}`,
		`{"type":"process","command":"future","extra":"preserved"}`,
	} {
		t.Run(config, func(t *testing.T) {
			var listed MCPConfigList
			RequireNoError(t, json.Unmarshal([]byte(`{"servers":{"configured":`+config+`}}`), &listed))
			request := MCPStartServerRequest{
				ServerName: "configured",
				Config:     listed.Servers["configured"],
			}
			data, err := json.Marshal(request)
			RequireNoError(t, err)
			var payload struct {
				Config json.RawMessage `json:"config"`
			}
			RequireNoError(t, json.Unmarshal(data, &payload))
			var got, want any
			RequireNoError(t, json.Unmarshal(payload.Config, &got))
			RequireNoError(t, json.Unmarshal([]byte(config), &want))
			if !reflect.DeepEqual(got, want) {
				t.Fatalf("start config = %s, want %s", payload.Config, config)
			}
		})
	}
}

func TestMCPConfigListUpdatePreservesAuthRedirectPath(t *testing.T) {
	var listed MCPConfigList
	rawList := `{"servers":{"remote":{"type":"http","url":"https://example.test/mcp","tools":["*"],"auth":{"redirectPort":3118,"redirectPath":"/callback"}}}}`
	RequireNoError(t, json.Unmarshal([]byte(rawList), &listed), "unmarshal listed config")
	httpConfig, ok := listed.Servers["remote"].(*MCPServerConfigHTTP)
	if !ok {
		t.Fatalf("expected *MCPServerConfigHTTP, got %T", listed.Servers["remote"])
	}
	authConfig, ok := httpConfig.Auth.(*MCPServerAuthConfigRedirectPort)
	if !ok {
		t.Fatalf("expected *MCPServerAuthConfigRedirectPort, got %T", httpConfig.Auth)
	}
	if authConfig.RedirectPort == nil || *authConfig.RedirectPort != 3118 {
		t.Fatalf("redirectPort = %v, want 3118", authConfig.RedirectPort)
	}
	if authConfig.RedirectPath == nil || *authConfig.RedirectPath != "/callback" {
		t.Fatalf("redirectPath = %v, want /callback", authConfig.RedirectPath)
	}

	// Saving an unrelated edit via mcp.config.update must preserve auth.redirectPath.
	updatedDisplayName := "Updated Remote"
	httpConfig.DisplayName = &updatedDisplayName
	updateReq := MCPConfigUpdateRequest{Name: "remote", Config: httpConfig}
	data, err := json.Marshal(updateReq)
	RequireNoError(t, err, "marshal update request")
	var wire map[string]any
	RequireNoError(t, json.Unmarshal(data, &wire), "unmarshal update request")
	cfg := wire["config"].(map[string]any)
	wantAuth := map[string]any{"redirectPort": float64(3118), "redirectPath": "/callback"}
	if !reflect.DeepEqual(cfg["auth"], wantAuth) {
		t.Fatalf("auth = %#v, want %#v", cfg["auth"], wantAuth)
	}
	if cfg["displayName"] != updatedDisplayName {
		t.Fatalf("displayName = %#v, want %q", cfg["displayName"], updatedDisplayName)
	}
}

func TestMCPToolResultPreservesNestedNumbers(t *testing.T) {
	var result MCPToolResult
	if err := json.Unmarshal([]byte(`{
		"structuredContent": {
			"id": 9007199254740993,
			"items": [{"id": -9007199254740993}, 1.234567890123456789]
		}
	}`), &result); err != nil {
		t.Fatalf("unmarshal MCP tool result: %v", err)
	}
	want := map[string]any{
		"id": json.Number("9007199254740993"),
		"items": []any{
			map[string]any{"id": json.Number("-9007199254740993")},
			json.Number("1.234567890123456789"),
		},
	}
	if got := result["structuredContent"]; !reflect.DeepEqual(got, want) {
		t.Fatalf("structured content = %#v, want %#v", got, want)
	}
}

func TestMCPToolsPreservesNestedNumbers(t *testing.T) {
	var tool MCPTools
	if err := json.Unmarshal([]byte(`{
		"name": "lookup",
		"inputSchema": {"type": "object", "properties": {"id": {"type": "integer", "maximum": 9007199254740993}}},
		"outputSchema": {"type": "object", "properties": {"count": {"type": "integer", "minimum": -9007199254740993}}},
		"_meta": {"revision": 9007199254740993},
		"additionalProperties": {"vendor": {"items": [9007199254740993, 1.234567890123456789]}}
	}`), &tool); err != nil {
		t.Fatalf("unmarshal MCP tool: %v", err)
	}
	checks := []struct {
		name string
		got  any
		want any
	}{
		{"inputSchema maximum", tool.InputSchema["properties"].(map[string]any)["id"].(map[string]any)["maximum"], json.Number("9007199254740993")},
		{"outputSchema minimum", tool.OutputSchema["properties"].(map[string]any)["count"].(map[string]any)["minimum"], json.Number("-9007199254740993")},
		{"_meta revision", tool.Meta["revision"], json.Number("9007199254740993")},
		{"additionalProperties items", tool.AdditionalProperties["vendor"].(map[string]any)["items"], []any{json.Number("9007199254740993"), json.Number("1.234567890123456789")}},
	}
	for _, check := range checks {
		if !reflect.DeepEqual(check.got, check.want) {
			t.Errorf("%s = %#v, want %#v", check.name, check.got, check.want)
		}
	}
}

func TestCommandsInvokeUnmarshalsSlashCommandInvocationResult(t *testing.T) {
	clientToServerReader, clientToServerWriter := io.Pipe()
	serverToClientReader, serverToClientWriter := io.Pipe()

	client := jsonrpc2.NewClient(clientToServerWriter, serverToClientReader)
	server := jsonrpc2.NewClient(serverToClientWriter, clientToServerReader)
	server.SetRequestHandler("session.commands.invoke", func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
		var request struct {
			Input     string `json:"input"`
			Name      string `json:"name"`
			SessionID string `json:"sessionId"`
		}
		if err := json.Unmarshal(params, &request); err != nil {
			return nil, &jsonrpc2.Error{Code: -32602, Message: err.Error()}
		}
		if request.SessionID != "session-1" || request.Input != "details" {
			return nil, &jsonrpc2.Error{Code: -32602, Message: "unexpected invoke request"}
		}
		if request.Name == "malformed" {
			return json.RawMessage(`{"kind":"text","text":false}`), nil
		}
		if request.Name != "help" {
			return nil, &jsonrpc2.Error{Code: -32602, Message: "unexpected command"}
		}
		return json.RawMessage(`{"kind":"text","text":"hello","markdown":true}`), nil
	})

	client.Start()
	server.Start()
	t.Cleanup(func() {
		client.Stop()
		server.Stop()
		_ = clientToServerWriter.Close()
		_ = clientToServerReader.Close()
		_ = serverToClientWriter.Close()
		_ = serverToClientReader.Close()
	})

	input := "details"
	result, err := NewSessionRPC(client, "session-1").Commands.Invoke(t.Context(), &CommandsInvokeRequest{
		Input: &input,
		Name:  "help",
	})
	RequireNoError(t, err, "invoke command")
	textResult, ok := result.(*SlashCommandTextResult)
	if !ok {
		t.Fatalf("invoke result = %T, want *SlashCommandTextResult", result)
	}
	if textResult.Text != "hello" {
		t.Fatalf("invoke result text = %q, want hello", textResult.Text)
	}
	if textResult.Markdown == nil || !*textResult.Markdown {
		t.Fatalf("invoke result markdown = %v, want true", textResult.Markdown)
	}

	result, err = NewSessionRPC(client, "session-1").Commands.Invoke(t.Context(), &CommandsInvokeRequest{
		Input: &input,
		Name:  "malformed",
	})
	var decodeError *json.UnmarshalTypeError
	if result != nil || !errors.As(err, &decodeError) || decodeError.Field != "text" {
		t.Fatalf("malformed invoke result = %#v, error = %v, want nil and a text field type error", result, err)
	}
}

func TestUnionDecodeFailuresReturnNil(t *testing.T) {
	tests := []struct {
		name   string
		decode func() (any, error)
		field  string
	}{
		{
			name: "boolean discriminator",
			decode: func() (any, error) {
				return unmarshalQueuedCommandResult([]byte(`{"handled":true,"stopProcessingQueue":"yes"}`))
			},
			field: "stopProcessingQueue",
		},
		{
			name: "required field selection",
			decode: func() (any, error) {
				return unmarshalMCPServerConfig([]byte(`{"command":"node","args":false}`))
			},
			field: "args",
		},
	}
	for _, test := range tests {
		t.Run(test.name, func(t *testing.T) {
			result, err := test.decode()
			var decodeError *json.UnmarshalTypeError
			if result != nil || !errors.As(err, &decodeError) || decodeError.Field != test.field {
				t.Fatalf("decoded = %#v, error = %v, want nil and a %s field type error", result, err, test.field)
			}
		})
	}
}

func TestQueuedCommandResultBoolDiscriminatorJSONUnion(t *testing.T) {
	stopProcessingQueue := true
	var handled QueuedCommandResult = &QueuedCommandHandled{StopProcessingQueue: &stopProcessingQueue}
	raw, err := json.Marshal(handled)
	RequireNoError(t, err, "marshal handled result")
	if string(raw) != `{"handled":true,"stopProcessingQueue":true}` {
		t.Fatalf("marshal handled result = %s", raw)
	}

	decodedHandled, err := unmarshalQueuedCommandResult([]byte(`{"handled":true,"stopProcessingQueue":true}`))
	RequireNoError(t, err, "unmarshal handled result")
	decodedHandledValue, ok := decodedHandled.(*QueuedCommandHandled)
	if !ok {
		t.Fatalf("unmarshal handled result = %T, want *QueuedCommandHandled", decodedHandled)
	}
	if decodedHandledValue.StopProcessingQueue == nil || !*decodedHandledValue.StopProcessingQueue {
		t.Fatalf("unmarshal handled stopProcessingQueue = %v, want true", decodedHandledValue.StopProcessingQueue)
	}

	var notHandled QueuedCommandResult = &QueuedCommandNotHandled{}
	raw, err = json.Marshal(notHandled)
	RequireNoError(t, err, "marshal not handled result")
	if string(raw) != `{"handled":false}` {
		t.Fatalf("marshal not handled result = %s", raw)
	}

	decodedNotHandled, err := unmarshalQueuedCommandResult([]byte(`{"handled":false}`))
	RequireNoError(t, err, "unmarshal not handled result")
	if _, ok := decodedNotHandled.(*QueuedCommandNotHandled); !ok {
		t.Fatalf("unmarshal not handled result = %T, want *QueuedCommandNotHandled", decodedNotHandled)
	}
}

func TestUIElicitationFieldValueJSONUnion(t *testing.T) {
	raw, err := json.Marshal(UIElicitationBooleanValue(true))
	RequireNoError(t, err, "marshal bool value")
	if string(raw) != `true` {
		t.Fatalf("marshal bool value = %s", raw)
	}

	var response UIElicitationResponse
	RequireNoError(t, json.Unmarshal([]byte(`{"action":"accept","content":{"choices":["a","b"]}}`), &response), "unmarshal response with string array value")
	decodedArray, ok := response.Content["choices"].(UIElicitationStringArrayValue)
	if !ok {
		t.Fatalf("unmarshal string array value = %T, want UIElicitationStringArrayValue", response.Content["choices"])
	}
	if len(decodedArray) != 2 || decodedArray[0] != "a" || decodedArray[1] != "b" {
		t.Fatalf("unmarshal string array value = %#v", decodedArray)
	}
}

func TestUIElicitationSchemaPropertyJSONUnion(t *testing.T) {
	var schema UIElicitationSchema
	if err := json.Unmarshal([]byte(`{
		"type":"object",
		"properties":{
			"confirmed":{"type":"boolean","default":true},
			"choice":{"type":"string","enum":["a","b"]},
			"freeform":{"type":"string","minLength":1},
			"count":{"type":"integer","minimum":0},
			"arrayChoice":{"type":"array","items":{"type":"string","enum":["a","b"]}},
			"arrayAnyOf":{"type":"array","items":{"anyOf":[{"const":"a","title":"A"}]}}
		},
		"required":["confirmed"]
	}`), &schema); err != nil {
		t.Fatalf("unmarshal elicitation schema: %v", err)
	}

	confirmed, ok := schema.Properties["confirmed"].(*UIElicitationSchemaPropertyBoolean)
	if !ok {
		t.Fatalf("confirmed property = %T, want *UIElicitationSchemaPropertyBoolean", schema.Properties["confirmed"])
	}
	if confirmed.Default == nil || !*confirmed.Default {
		t.Fatalf("confirmed default = %v, want true", confirmed.Default)
	}

	choice, ok := schema.Properties["choice"].(*UIElicitationStringEnumField)
	if !ok {
		t.Fatalf("choice property = %T, want *UIElicitationStringEnumField", schema.Properties["choice"])
	}
	if len(choice.Enum) != 2 || choice.Enum[0] != "a" || choice.Enum[1] != "b" {
		t.Fatalf("choice enum = %#v", choice.Enum)
	}

	freeform, ok := schema.Properties["freeform"].(*UIElicitationSchemaPropertyString)
	if !ok {
		t.Fatalf("freeform property = %T, want *UIElicitationSchemaPropertyString", schema.Properties["freeform"])
	}
	if freeform.MinLength == nil || *freeform.MinLength != 1 {
		t.Fatalf("freeform minLength = %v, want 1", freeform.MinLength)
	}

	count, ok := schema.Properties["count"].(*UIElicitationSchemaPropertyNumber)
	if !ok {
		t.Fatalf("count property = %T, want *UIElicitationSchemaPropertyNumber", schema.Properties["count"])
	}
	if count.Discriminator != UIElicitationSchemaPropertyNumberTypeInteger {
		t.Fatalf("count type = %q, want %q", count.Discriminator, UIElicitationSchemaPropertyNumberTypeInteger)
	}

	arrayChoice, ok := schema.Properties["arrayChoice"].(*UIElicitationArrayEnumField)
	if !ok {
		t.Fatalf("arrayChoice property = %T, want *UIElicitationArrayEnumField", schema.Properties["arrayChoice"])
	}
	if len(arrayChoice.Items.Enum) != 2 || arrayChoice.Items.Enum[0] != "a" || arrayChoice.Items.Enum[1] != "b" {
		t.Fatalf("arrayChoice items enum = %#v", arrayChoice.Items.Enum)
	}

	arrayAnyOf, ok := schema.Properties["arrayAnyOf"].(*UIElicitationArrayAnyOfField)
	if !ok {
		t.Fatalf("arrayAnyOf property = %T, want *UIElicitationArrayAnyOfField", schema.Properties["arrayAnyOf"])
	}
	if len(arrayAnyOf.Items.AnyOf) != 1 || arrayAnyOf.Items.AnyOf[0].Const != "a" || arrayAnyOf.Items.AnyOf[0].Title != "A" {
		t.Fatalf("arrayAnyOf items anyOf = %#v", arrayAnyOf.Items.AnyOf)
	}

	defaultValue := true
	encoded, err := json.Marshal(UIElicitationSchema{
		Type: UIElicitationSchemaTypeObject,
		Properties: map[string]UIElicitationSchemaProperty{
			"confirmed": &UIElicitationSchemaPropertyBoolean{Default: &defaultValue},
		},
	})
	RequireNoError(t, err, "marshal elicitation schema")
	var roundTrip UIElicitationSchema
	RequireNoError(t, json.Unmarshal(encoded, &roundTrip), "unmarshal marshaled elicitation schema")
	if _, ok := roundTrip.Properties["confirmed"].(*UIElicitationSchemaPropertyBoolean); !ok {
		t.Fatalf("round-trip confirmed property = %T, want *UIElicitationSchemaPropertyBoolean", roundTrip.Properties["confirmed"])
	}
}
