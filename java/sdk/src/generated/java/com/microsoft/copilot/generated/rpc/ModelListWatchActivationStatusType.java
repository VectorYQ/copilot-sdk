/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * The kind of a Copilot Free activation status.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ModelListWatchActivationStatusType {
    /** The {@code success} variant. */
    SUCCESS("success"),
    /** The {@code timeout_warning} variant. */
    TIMEOUT_WARNING("timeout_warning");

    private final String value;
    ModelListWatchActivationStatusType(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ModelListWatchActivationStatusType fromValue(String value) {
        for (ModelListWatchActivationStatusType v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown ModelListWatchActivationStatusType value: " + value);
    }
}
