// Copyright (c) Microsoft Corporation. All rights reserved.

package rpc_test

import (
	"encoding/json"
	"errors"
	"net"
	"reflect"
	"testing"
	"time"

	"github.com/microsoft/copilot-sdk/go/v2/internal/jsonrpc2"
	"github.com/microsoft/copilot-sdk/go/v2/rpc"
)

func TestRPCRequestResult(t *testing.T) {
	stamp := time.Date(2026, 12, 18, 14, 0, 0, 0, time.UTC)
	remoteError := &jsonrpc2.Error{Code: -32042, Message: "request rejected", Data: json.RawMessage(`{"reason":"blocked"}`)}
	for _, test := range []struct {
		name        string
		response    json.RawMessage
		remoteError *jsonrpc2.Error
		want        *rpc.PingResult
		decodeError bool
	}{
		{
			name:     "typed result",
			response: json.RawMessage(`{"message":"server reply","protocolVersion":3,"timestamp":"2026-12-18T14:00:00Z"}`),
			want:     &rpc.PingResult{Message: "server reply", ProtocolVersion: 3, Timestamp: stamp},
		},
		{
			name:     "null keeps nonnullable result allocated",
			response: json.RawMessage(`null`),
			want:     &rpc.PingResult{},
		},
		{
			name:        "decode failure discards partial result",
			response:    json.RawMessage(`{"message":"partial reply","protocolVersion":"invalid"}`),
			decodeError: true,
		},
		{name: "remote error", remoteError: remoteError},
	} {
		t.Run(test.name, func(t *testing.T) {
			clientConn, serverConn := net.Pipe()
			defer clientConn.Close()
			defer serverConn.Close()
			client := jsonrpc2.NewClient(clientConn, clientConn)
			server := jsonrpc2.NewClient(serverConn, serverConn)
			requests := make(chan json.RawMessage, 1)
			server.SetRequestHandler("ping", func(params json.RawMessage) (json.RawMessage, *jsonrpc2.Error) {
				requests <- params
				return test.response, test.remoteError
			})
			client.Start()
			server.Start()
			defer client.Stop()
			defer server.Stop()

			result, err := rpc.NewServerRPC(client).Ping(t.Context(), nil)
			switch {
			case test.remoteError != nil:
				var actual *jsonrpc2.Error
				if !errors.As(err, &actual) || !reflect.DeepEqual(actual, test.remoteError) {
					t.Fatalf("remote error = %#v, want %#v", err, test.remoteError)
				}
			case test.decodeError:
				var actual *json.UnmarshalTypeError
				if !errors.As(err, &actual) || actual.Field != "protocolVersion" {
					t.Fatalf("decode error = %#v, want protocolVersion type error", err)
				}
			default:
				if err != nil {
					t.Fatal(err)
				}
			}
			if !reflect.DeepEqual(result, test.want) {
				t.Fatalf("result = %#v, want %#v", result, test.want)
			}
			if params := <-requests; string(params) != `{}` {
				t.Fatalf("ping params = %s, want {}", params)
			}
		})
	}
}
