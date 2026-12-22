/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

/**
 * Where a host instruction is placed relative to the conversation before its batch.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum SendMessagePosition {
    /** The {@code start} variant. */
    START("start"),
    /** The {@code end} variant. */
    END("end");

    private final String value;
    SendMessagePosition(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static SendMessagePosition fromValue(String value) {
        for (SendMessagePosition v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown SendMessagePosition value: " + value);
    }
}
