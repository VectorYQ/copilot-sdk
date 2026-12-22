/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

/**
 * Theme an MCP icon is designed for.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum McpToolIconTheme {
    /** The {@code light} variant. */
    LIGHT("light"),
    /** The {@code dark} variant. */
    DARK("dark");

    private final String value;
    McpToolIconTheme(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static McpToolIconTheme fromValue(String value) {
        for (McpToolIconTheme v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown McpToolIconTheme value: " + value);
    }
}
