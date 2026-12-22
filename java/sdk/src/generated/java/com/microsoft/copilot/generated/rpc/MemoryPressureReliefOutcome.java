/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * How the host ended a memory-pressure response before it asked for a runtime decision.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum MemoryPressureReliefOutcome {
    /** The {@code gc_throttled} variant. */
    GC_THROTTLED("gc_throttled"),
    /** The {@code relieved_by_gc} variant. */
    RELIEVED_BY_GC("relieved_by_gc"),
    /** The {@code relieved_by_host} variant. */
    RELIEVED_BY_HOST("relieved_by_host");

    private final String value;
    MemoryPressureReliefOutcome(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static MemoryPressureReliefOutcome fromValue(String value) {
        for (MemoryPressureReliefOutcome v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown MemoryPressureReliefOutcome value: " + value);
    }
}
