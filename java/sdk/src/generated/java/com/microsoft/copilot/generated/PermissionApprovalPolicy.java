/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: session-events.schema.json

package com.microsoft.copilot.generated;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * Runtime-computed approval policy for a permission request, stating which non-human approval paths policy permits. When both fields are false, a human decision is required.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record PermissionApprovalPolicy(
    /** Whether the host may approve this request using its own non-human host policy without asking a human. False when enterprise managed policy or sandbox-bypass escalation forbids host auto-approval. */
    @JsonProperty("hostAutoApprovalAllowed") Boolean hostAutoApprovalAllowed,
    /** Whether the host may approve this request by accepting the Assisted Permissions recommendation (one-shot, attributed to `assisted_approval`) without asking a human. True only when Assisted Permissions recommended `approve` and policy permits Assisted settlement. */
    @JsonProperty("canAcceptAssistedApproval") Boolean canAcceptAssistedApproval
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public PermissionApprovalPolicy {}

    /**
     * Returns a named builder.
     * @return a new builder
     * @since 2.0.0
     */
    public static Builder builder() { return new Builder(); }

    /**
     * Named construction for this record.
     * @since 2.0.0
     */
    public static final class Builder {
        private Builder() {}
        private Boolean hostAutoApprovalAllowed;
        private Boolean canAcceptAssistedApproval;

        /**
         * Sets the {@code hostAutoApprovalAllowed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostAutoApprovalAllowed(Boolean value) {
            this.hostAutoApprovalAllowed = value;
            return this;
        }

        /**
         * Sets the {@code canAcceptAssistedApproval} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder canAcceptAssistedApproval(Boolean value) {
            this.canAcceptAssistedApproval = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public PermissionApprovalPolicy build() {
            if (hostAutoApprovalAllowed == null) throw new IllegalStateException("Missing required property: hostAutoApprovalAllowed");
            if (canAcceptAssistedApproval == null) throw new IllegalStateException("Missing required property: canAcceptAssistedApproval");
            return new PermissionApprovalPolicy(hostAutoApprovalAllowed, canAcceptAssistedApproval);
        }
    }
}
