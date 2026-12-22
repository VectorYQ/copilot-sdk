/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * A kind of host-bound session target a tool can act on.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum ProtocolExternalToolBoundTarget {
    /** The {@code pullRequest} variant. */
    PULLREQUEST("pullRequest");

    private final String value;
    ProtocolExternalToolBoundTarget(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ProtocolExternalToolBoundTarget fromValue(String value) {
        for (ProtocolExternalToolBoundTarget v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown ProtocolExternalToolBoundTarget value: " + value);
    }
}
