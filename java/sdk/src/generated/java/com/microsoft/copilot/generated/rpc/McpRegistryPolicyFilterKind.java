/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * How a resolved MCP registry policy filters servers.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum McpRegistryPolicyFilterKind {
    /** The {@code noop} variant. */
    NOOP("noop"),
    /** The {@code block_all} variant. */
    BLOCK_ALL("block_all"),
    /** The {@code registry} variant. */
    REGISTRY("registry");

    private final String value;
    McpRegistryPolicyFilterKind(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static McpRegistryPolicyFilterKind fromValue(String value) {
        for (McpRegistryPolicyFilterKind v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown McpRegistryPolicyFilterKind value: " + value);
    }
}
