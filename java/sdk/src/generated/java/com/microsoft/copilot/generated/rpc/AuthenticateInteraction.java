/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * When Microsoft authentication can interact with the user; defaults to silentThenInteractive.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum AuthenticateInteraction {
    /** The {@code silentOnly} variant. */
    SILENTONLY("silentOnly"),
    /** The {@code silentThenInteractive} variant. */
    SILENTTHENINTERACTIVE("silentThenInteractive"),
    /** The {@code forceInteractive} variant. */
    FORCEINTERACTIVE("forceInteractive");

    private final String value;
    AuthenticateInteraction(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static AuthenticateInteraction fromValue(String value) {
        for (AuthenticateInteraction v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown AuthenticateInteraction value: " + value);
    }
}
