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
 * User settings that affect model selection.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelResolveSelectionSettings(
    /** Saved model ID. */
    @JsonProperty("model") String model,
    /** Saved provider ID. */
    @JsonProperty("modelProviderId") String modelProviderId,
    /** Saved reasoning effort. */
    @JsonProperty("effortLevel") String effortLevel
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelResolveSelectionSettings {}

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
        private String model;
        private String modelProviderId;
        private String effortLevel;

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
         * Sets the {@code modelProviderId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder modelProviderId(String value) {
            this.modelProviderId = value;
            return this;
        }

        /**
         * Sets the {@code effortLevel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder effortLevel(String value) {
            this.effortLevel = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelResolveSelectionSettings build() {
            return new ModelResolveSelectionSettings(model, modelProviderId, effortLevel);
        }
    }
}
