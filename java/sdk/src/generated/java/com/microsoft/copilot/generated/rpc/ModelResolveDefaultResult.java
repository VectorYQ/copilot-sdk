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
 * Default selection facts. Resolution does not change the session or persisted settings.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelResolveDefaultResult(
    /** Resolved model, omitted when no supported default exists. */
    @JsonProperty("modelId") String modelId,
    /** Provider identity attached to the resolved saved selection. */
    @JsonProperty("providerId") String providerId,
    /** Reasoning effort to restore. Null explicitly clears an agent override. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("reasoningEffort") String reasoningEffort,
    /** Resolver source annotation, distinct from a later model-switch source. */
    @JsonProperty("source") String source,
    /** Nonfatal selection warning. The runtime also logs resolver diagnostics. */
    @JsonProperty("warning") String warning
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelResolveDefaultResult {}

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
        private String modelId;
        private String providerId;
        private String reasoningEffort;
        private boolean $presence2;
        private String source;
        private String warning;

        /**
         * Sets the {@code modelId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder modelId(String value) {
            this.modelId = value;
            return this;
        }

        /**
         * Sets the {@code providerId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder providerId(String value) {
            this.providerId = value;
            return this;
        }

        /**
         * Sets the {@code reasoningEffort} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reasoningEffort(String value) {
            this.reasoningEffort = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code source} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder source(String value) {
            this.source = value;
            return this;
        }

        /**
         * Sets the {@code warning} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder warning(String value) {
            this.warning = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelResolveDefaultResult build() {
            if (!$presence2) throw new IllegalStateException("Missing required property: reasoningEffort");
            if (source == null) throw new IllegalStateException("Missing required property: source");
            return new ModelResolveDefaultResult(modelId, providerId, reasoningEffort, source, warning);
        }
    }
}
