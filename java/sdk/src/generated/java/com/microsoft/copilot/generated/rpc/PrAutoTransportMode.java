/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * Current wake transport mode for the pull request automation controller.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum PrAutoTransportMode {
    /** The {@code sse} variant. */
    SSE("sse"),
    /** The {@code pollingFallback} variant. */
    POLLINGFALLBACK("pollingFallback"),
    /** The {@code inactive} variant. */
    INACTIVE("inactive");

    private final String value;
    PrAutoTransportMode(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static PrAutoTransportMode fromValue(String value) {
        for (PrAutoTransportMode v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown PrAutoTransportMode value: " + value);
    }
}
