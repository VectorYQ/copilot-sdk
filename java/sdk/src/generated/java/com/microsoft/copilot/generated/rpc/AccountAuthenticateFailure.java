/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;

/**
 * The terminal authentication failure reason.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum AccountAuthenticateFailure {
    /** The {@code interaction-required} variant. */
    INTERACTION_REQUIRED("interaction-required"),
    /** The {@code cancelled} variant. */
    CANCELLED("cancelled"),
    /** The {@code storage-declined} variant. */
    STORAGE_DECLINED("storage-declined"),
    /** The {@code tenant-denied} variant. */
    TENANT_DENIED("tenant-denied"),
    /** The {@code github-verification-unavailable} variant. */
    GITHUB_VERIFICATION_UNAVAILABLE("github-verification-unavailable"),
    /** The {@code unavailable} variant. */
    UNAVAILABLE("unavailable"),
    /** The {@code other} variant. */
    OTHER("other");

    private final String value;
    AccountAuthenticateFailure(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static AccountAuthenticateFailure fromValue(String value) {
        for (AccountAuthenticateFailure v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown AccountAuthenticateFailure value: " + value);
    }
}
