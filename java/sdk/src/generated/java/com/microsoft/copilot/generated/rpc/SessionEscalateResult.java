/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.microsoft.copilot.CopilotExperimental;

/**
 * Result of escalating a session turn to a stronger model or Fusion plan (Escalate & Fix).
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SessionEscalateResult(
    /** Model ID that was active before escalation. */
    @JsonProperty("fromModel") String fromModel,
    /** Validated model or Fusion workflow plan that escalation switched to. */
    @JsonProperty("target") EscalationTarget target,
    /** Message ID of the newly dispatched escalated turn. */
    @JsonProperty("messageId") String messageId
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SessionEscalateResult {}

    /**
     * Returns a named builder.
     * @return a new builder
     * @since 2.0.0
     */
    @com.microsoft.copilot.CopilotExperimental
    public static Builder builder() { return new Builder(); }

    /**
     * Named construction for this record.
     * @since 2.0.0
     */
    @com.microsoft.copilot.CopilotExperimental
    public static final class Builder {
        private Builder() {}
        private String fromModel;
        private EscalationTarget target;
        private String messageId;

        /**
         * Sets the {@code fromModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder fromModel(String value) {
            this.fromModel = value;
            return this;
        }

        /**
         * Sets the {@code target} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder target(EscalationTarget value) {
            this.target = value;
            return this;
        }

        /**
         * Sets the {@code messageId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder messageId(String value) {
            this.messageId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionEscalateResult build() {
            if (fromModel == null) throw new IllegalStateException("Missing required property: fromModel");
            if (target == null) throw new IllegalStateException("Missing required property: target");
            return new SessionEscalateResult(fromModel, target, messageId);
        }
    }
}
