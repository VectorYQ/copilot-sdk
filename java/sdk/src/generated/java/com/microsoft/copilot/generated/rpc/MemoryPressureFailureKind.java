/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * Why the host reports an emergency compaction attempt as failed.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum MemoryPressureFailureKind {
    /** The {@code heap_still_under_pressure} variant. */
    HEAP_STILL_UNDER_PRESSURE("heap_still_under_pressure"),
    /** The {@code compaction_error} variant. */
    COMPACTION_ERROR("compaction_error");

    private final String value;
    MemoryPressureFailureKind(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static MemoryPressureFailureKind fromValue(String value) {
        for (MemoryPressureFailureKind v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown MemoryPressureFailureKind value: " + value);
    }
}
