/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * Lifecycle state of the session's runtime-owned pull request automation controller.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum PrAutoState {
    /** The {@code idle} variant. */
    IDLE("idle"),
    /** The {@code observing} variant. */
    OBSERVING("observing"),
    /** The {@code actionPending} variant. */
    ACTIONPENDING("actionPending"),
    /** The {@code blocked} variant. */
    BLOCKED("blocked"),
    /** The {@code complete} variant. */
    COMPLETE("complete"),
    /** The {@code stopped} variant. */
    STOPPED("stopped");

    private final String value;
    PrAutoState(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static PrAutoState fromValue(String value) {
        for (PrAutoState v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown PrAutoState value: " + value);
    }
}
