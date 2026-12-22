/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

/**
 * Account identity against which catalog costs apply.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ModelSelectionBillingIdentity {
    /** The {@code unknown} variant. */
    UNKNOWN("unknown"),
    /** The {@code token-based} variant. */
    TOKEN_BASED("token-based"),
    /** The {@code premium-requests} variant. */
    PREMIUM_REQUESTS("premium-requests");

    private final String value;
    ModelSelectionBillingIdentity(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ModelSelectionBillingIdentity fromValue(String value) {
        for (ModelSelectionBillingIdentity v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown ModelSelectionBillingIdentity value: " + value);
    }
}
