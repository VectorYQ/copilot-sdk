/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * How the host's emergency compaction attempt ended.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum MemoryPressureCompactionOutcome {
    /** The {@code success} variant. */
    SUCCESS("success"),
    /** The {@code cancelled} variant. */
    CANCELLED("cancelled"),
    /** The {@code failure} variant. */
    FAILURE("failure");

    private final String value;
    MemoryPressureCompactionOutcome(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static MemoryPressureCompactionOutcome fromValue(String value) {
        for (MemoryPressureCompactionOutcome v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown MemoryPressureCompactionOutcome value: " + value);
    }
}
