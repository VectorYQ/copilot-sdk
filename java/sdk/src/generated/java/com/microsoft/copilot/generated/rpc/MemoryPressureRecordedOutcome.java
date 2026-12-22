/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * Outcome the session's memory-pressure governor recorded for an attempt.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum MemoryPressureRecordedOutcome {
    /** The {@code success} variant. */
    SUCCESS("success"),
    /** The {@code cancelled} variant. */
    CANCELLED("cancelled"),
    /** The {@code failure} variant. */
    FAILURE("failure"),
    /** The {@code superseded} variant. */
    SUPERSEDED("superseded");

    private final String value;
    MemoryPressureRecordedOutcome(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static MemoryPressureRecordedOutcome fromValue(String value) {
        for (MemoryPressureRecordedOutcome v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown MemoryPressureRecordedOutcome value: " + value);
    }
}
