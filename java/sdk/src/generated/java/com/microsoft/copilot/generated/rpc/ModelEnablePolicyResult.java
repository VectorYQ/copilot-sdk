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
 * The result of a model policy enablement.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelEnablePolicyResult(
    /** Result kind. */
    @JsonProperty("type") ModelEnablePolicyResultType type,
    /** Failure message. Present on error. */
    @JsonProperty("error") String error,
    /** Whether the user can enable the policy, when the service reported it. */
    @JsonProperty("canBeEnabled") Boolean canBeEnabled
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelEnablePolicyResult {}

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
        private ModelEnablePolicyResultType type;
        private String error;
        private Boolean canBeEnabled;

        /**
         * Sets the {@code type} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder type(ModelEnablePolicyResultType value) {
            this.type = value;
            return this;
        }

        /**
         * Sets the {@code error} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder error(String value) {
            this.error = value;
            return this;
        }

        /**
         * Sets the {@code canBeEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder canBeEnabled(Boolean value) {
            this.canBeEnabled = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelEnablePolicyResult build() {
            if (type == null) throw new IllegalStateException("Missing required property: type");
            return new ModelEnablePolicyResult(type, error, canBeEnabled);
        }
    }
}
