/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

/**
 * Bounded refusal categories for planning from a materialisation reference.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public enum CatalogReferenceInstallationFailureReason {
    /** The {@code feature-disabled} variant. */
    FEATURE_DISABLED("feature-disabled"),
    /** The {@code invalid-request} variant. */
    INVALID_REQUEST("invalid-request"),
    /** The {@code operation-limit} variant. */
    OPERATION_LIMIT("operation-limit"),
    /** The {@code busy} variant. */
    BUSY("busy"),
    /** The {@code confirmation-unavailable} variant. */
    CONFIRMATION_UNAVAILABLE("confirmation-unavailable"),
    /** The {@code policy-context-unavailable} variant. */
    POLICY_CONTEXT_UNAVAILABLE("policy-context-unavailable"),
    /** The {@code policy-blocked} variant. */
    POLICY_BLOCKED("policy-blocked"),
    /** The {@code invalid-reference} variant. */
    INVALID_REFERENCE("invalid-reference"),
    /** The {@code descriptor-unavailable} variant. */
    DESCRIPTOR_UNAVAILABLE("descriptor-unavailable"),
    /** The {@code descriptor-not-found} variant. */
    DESCRIPTOR_NOT_FOUND("descriptor-not-found"),
    /** The {@code descriptor-withdrawn} variant. */
    DESCRIPTOR_WITHDRAWN("descriptor-withdrawn"),
    /** The {@code descriptor-invalid} variant. */
    DESCRIPTOR_INVALID("descriptor-invalid"),
    /** The {@code digest-mismatch} variant. */
    DIGEST_MISMATCH("digest-mismatch"),
    /** The {@code unsupported-resource} variant. */
    UNSUPPORTED_RESOURCE("unsupported-resource"),
    /** The {@code entrypoint-unavailable} variant. */
    ENTRYPOINT_UNAVAILABLE("entrypoint-unavailable"),
    /** The {@code source-rate-limited} variant. */
    SOURCE_RATE_LIMITED("source-rate-limited"),
    /** The {@code no-credential} variant. */
    NO_CREDENTIAL("no-credential"),
    /** The {@code credential-rejected} variant. */
    CREDENTIAL_REJECTED("credential-rejected"),
    /** The {@code invalid-skill} variant. */
    INVALID_SKILL("invalid-skill"),
    /** The {@code invalid-plugin} variant. */
    INVALID_PLUGIN("invalid-plugin"),
    /** The {@code invalid-mcp-server} variant. */
    INVALID_MCP_SERVER("invalid-mcp-server"),
    /** The {@code unsupported-choice} variant. */
    UNSUPPORTED_CHOICE("unsupported-choice"),
    /** The {@code planning-unavailable} variant. */
    PLANNING_UNAVAILABLE("planning-unavailable"),
    /** The {@code review-too-large} variant. */
    REVIEW_TOO_LARGE("review-too-large"),
    /** The {@code already-installed} variant. */
    ALREADY_INSTALLED("already-installed"),
    /** The {@code write-failed} variant. */
    WRITE_FAILED("write-failed");

    private final String value;
    CatalogReferenceInstallationFailureReason(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static CatalogReferenceInstallationFailureReason fromValue(String value) {
        for (CatalogReferenceInstallationFailureReason v : values()) {
            if (v.value.equals(value)) return v;
        }
        throw new IllegalArgumentException("Unknown CatalogReferenceInstallationFailureReason value: " + value);
    }
}
