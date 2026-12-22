/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * Host environment fields that affect model selection.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelResolveSelectionEnvironment(
    /** Whether alternate providers are enabled. */
    @JsonProperty("altProvidersEnabled") Boolean altProvidersEnabled,
    /** Agent model from the environment. */
    @JsonProperty("agentModel") String agentModel,
    /** Model from the environment. */
    @JsonProperty("model") String model
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelResolveSelectionEnvironment {}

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
        private Boolean altProvidersEnabled;
        private String agentModel;
        private String model;

        /**
         * Sets the {@code altProvidersEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder altProvidersEnabled(Boolean value) {
            this.altProvidersEnabled = value;
            return this;
        }

        /**
         * Sets the {@code agentModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder agentModel(String value) {
            this.agentModel = value;
            return this;
        }

        /**
         * Sets the {@code model} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder model(String value) {
            this.model = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelResolveSelectionEnvironment build() {
            if (altProvidersEnabled == null) throw new IllegalStateException("Missing required property: altProvidersEnabled");
            return new ModelResolveSelectionEnvironment(altProvidersEnabled, agentModel, model);
        }
    }
}
