/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * How a history read presents binary data that persisted events store once on a private asset record and reference by assetId: tool.execution_complete and hook binaryResultsForLlm entries, and user.message blob attachments.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum EventsBinaryReferences {
    /** The {@code resolve} variant. */
    RESOLVE("resolve"),
    /** The {@code keep} variant. */
    KEEP("keep");

    private final String value;
    EventsBinaryReferences(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static EventsBinaryReferences fromValue(String value) {
        for (EventsBinaryReferences v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown EventsBinaryReferences value: " + value);
    }
}
