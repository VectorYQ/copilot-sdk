/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * Severity of an MCP registry policy log message.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum McpRegistryPolicyLogLevel {
    /** The {@code debug} variant. */
    DEBUG("debug"),
    /** The {@code warning} variant. */
    WARNING("warning");

    private final String value;
    McpRegistryPolicyLogLevel(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static McpRegistryPolicyLogLevel fromValue(String value) {
        for (McpRegistryPolicyLogLevel v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown McpRegistryPolicyLogLevel value: " + value);
    }
}
