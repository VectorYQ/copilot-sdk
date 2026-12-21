/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

package com.microsoft.copilot.rpc;

import com.fasterxml.jackson.annotation.JsonCreator;
import com.fasterxml.jackson.annotation.JsonValue;

/** Trust scopes currently supported for explicit trusted roots. */
public enum TrustedRootScope {
    /** Trust the root for this live session only. */
    SESSION("session");

    private final String value;

    TrustedRootScope(String value) {
        this.value = value;
    }

    /** Returns the protocol value. @return {@code "session"} */
    @JsonValue
    public String getValue() {
        return value;
    }

    /**
     * Parses a protocol trust scope.
     *
     * @param value
     *            the protocol value
     * @return the corresponding trust scope
     */
    @JsonCreator
    public static TrustedRootScope fromValue(String value) {
        for (var scope : values()) {
            if (scope.value.equals(value)) {
                return scope;
            }
        }
        throw new IllegalArgumentException("Unsupported trusted-root scope: " + value);
    }
}
