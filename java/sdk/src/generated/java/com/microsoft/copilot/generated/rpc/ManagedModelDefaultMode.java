/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

/**
 * How the managed model is prioritized when choosing a new session's model.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum ManagedModelDefaultMode {
    /** The {@code enforced} variant. */
    ENFORCED("enforced"),
    /** The {@code soft} variant. */
    SOFT("soft"),
    /** The {@code last-used} variant. */
    LAST_USED("last-used");

    private final String value;
    ManagedModelDefaultMode(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ManagedModelDefaultMode fromValue(String value) {
        for (ManagedModelDefaultMode v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown ManagedModelDefaultMode value: " + value);
    }
}
