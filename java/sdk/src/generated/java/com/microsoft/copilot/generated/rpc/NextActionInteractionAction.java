/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * What the user did with a Next Action Prediction suggestion.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum NextActionInteractionAction {
    /** The {@code shown} variant. */
    SHOWN("shown"),
    /** The {@code accepted} variant. */
    ACCEPTED("accepted"),
    /** The {@code dismissed} variant. */
    DISMISSED("dismissed"),
    /** The {@code applied} variant. */
    APPLIED("applied");

    private final String value;
    NextActionInteractionAction(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static NextActionInteractionAction fromValue(String value) {
        for (NextActionInteractionAction v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown NextActionInteractionAction value: " + value);
    }
}
