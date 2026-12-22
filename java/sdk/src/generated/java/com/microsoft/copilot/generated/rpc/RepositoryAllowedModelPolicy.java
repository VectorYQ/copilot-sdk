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
import java.util.List;

/**
 * Repository restrictions without the session's separate host allowlist.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RepositoryAllowedModelPolicy(
    /** Allowed model identifier patterns. */
    @JsonProperty("globs") List<String> globs,
    /** Replacement for a restricted model, when the policy specifies one. */
    @JsonProperty("fallbackModel") String fallbackModel,
    /** Policy origin: default, local, or empty. */
    @JsonProperty("source") String source,
    /** Runtime display label for the policy origin. */
    @JsonProperty("sourceLabel") String sourceLabel
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    RepositoryAllowedModelPolicy {}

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
        private List<String> globs;
        private String fallbackModel;
        private String source;
        private String sourceLabel;

        /**
         * Sets the {@code globs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder globs(List<String> value) {
            this.globs = value;
            return this;
        }

        /**
         * Sets the {@code fallbackModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder fallbackModel(String value) {
            this.fallbackModel = value;
            return this;
        }

        /**
         * Sets the {@code source} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder source(String value) {
            this.source = value;
            return this;
        }

        /**
         * Sets the {@code sourceLabel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sourceLabel(String value) {
            this.sourceLabel = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RepositoryAllowedModelPolicy build() {
            if (globs == null) throw new IllegalStateException("Missing required property: globs");
            if (source == null) throw new IllegalStateException("Missing required property: source");
            if (sourceLabel == null) throw new IllegalStateException("Missing required property: sourceLabel");
            return new RepositoryAllowedModelPolicy(globs, fallbackModel, source, sourceLabel);
        }
    }
}
