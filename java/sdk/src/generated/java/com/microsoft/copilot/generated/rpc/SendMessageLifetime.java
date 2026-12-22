/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

/**
 * How long a message in a `session.sendMessages` batch stays in the conversation.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum SendMessageLifetime {
    /** The {@code session} variant. */
    SESSION("session"),
    /** The {@code turn} variant. */
    TURN("turn");

    private final String value;
    SendMessageLifetime(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static SendMessageLifetime fromValue(String value) {
        for (SendMessageLifetime v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown SendMessageLifetime value: " + value);
    }
}
