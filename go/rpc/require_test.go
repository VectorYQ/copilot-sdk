// Copyright (c) Microsoft Corporation. All rights reserved.

package rpc

import "testing"

// RequireNoError is shared by the rpc and rpc_test packages.
func RequireNoError(t *testing.T, err error, context ...string) {
	if err == nil {
		return
	}
	t.Helper()
	if len(context) == 0 {
		t.Fatal(err)
	}
	t.Fatalf("%s: %v", context[0], err)
}
