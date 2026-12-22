/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

/**
 * Model-facing role of a message in a `session.sendMessages` batch.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum SendMessageRole {
    /** The {@code user} variant. */
    USER("user"),
    /** The {@code system} variant. */
    SYSTEM("system"),
    /** The {@code developer} variant. */
    DEVELOPER("developer");

    private final String value;
    SendMessageRole(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static SendMessageRole fromValue(String value) {
        for (SendMessageRole v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown SendMessageRole value: " + value);
    }
}
