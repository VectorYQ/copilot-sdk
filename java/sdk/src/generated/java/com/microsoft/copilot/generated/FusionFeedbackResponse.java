/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: session-events.schema.json

package com.microsoft.copilot.generated;

/**
 * User's rating of the Fusion experience.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum FusionFeedbackResponse {
    /** The {@code positive} variant. */
    POSITIVE("positive"),
    /** The {@code negative} variant. */
    NEGATIVE("negative");

    private final String value;
    FusionFeedbackResponse(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static FusionFeedbackResponse fromValue(String value) {
        for (FusionFeedbackResponse v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown FusionFeedbackResponse value: " + value);
    }
}
