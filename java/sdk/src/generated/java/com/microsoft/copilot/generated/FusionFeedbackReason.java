/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: session-events.schema.json

package com.microsoft.copilot.generated;

/**
 * User-initiated change that prompted Fusion feedback.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum FusionFeedbackReason {
    /** The {@code left_fusion} variant. */
    LEFT_FUSION("left_fusion"),
    /** The {@code switched_tier} variant. */
    SWITCHED_TIER("switched_tier");

    private final String value;
    FusionFeedbackReason(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static FusionFeedbackReason fromValue(String value) {
        for (FusionFeedbackReason v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown FusionFeedbackReason value: " + value);
    }
}
