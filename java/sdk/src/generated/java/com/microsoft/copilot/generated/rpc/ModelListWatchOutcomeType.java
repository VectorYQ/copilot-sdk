/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * The kind of a model-list outcome.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ModelListWatchOutcomeType {
    /** The {@code success} variant. */
    SUCCESS("success"),
    /** The {@code noauth} variant. */
    NOAUTH("noauth"),
    /** The {@code error} variant. */
    ERROR("error");

    private final String value;
    ModelListWatchOutcomeType(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ModelListWatchOutcomeType fromValue(String value) {
        for (ModelListWatchOutcomeType v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown ModelListWatchOutcomeType value: " + value);
    }
}
