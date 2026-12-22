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
 * Provider context and diagnostics for the host.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ProviderContextResolveResult(
    /** Opaque identifier of the configured provider context. */
    @JsonProperty("contextId") String contextId,
    /** Whether a provider context was configured. */
    @JsonProperty("configured") Boolean configured,
    /** Selected model identifier, when present. */
    @JsonProperty("modelId") String modelId,
    /** Nonfatal diagnostics. */
    @JsonProperty("warnings") List<String> warnings,
    /** Provider configuration errors. */
    @JsonProperty("errors") List<String> errors,
    /** Whether the provider is a GHES provider. */
    @JsonProperty("isGhes") Boolean isGhes,
    /** Whether GHES credentials were ignored because offline mode is disabled. */
    @JsonProperty("ghesCredentialsIgnoredOfflineOff") Boolean ghesCredentialsIgnoredOfflineOff
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ProviderContextResolveResult {}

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
        private String contextId;
        private Boolean configured;
        private String modelId;
        private List<String> warnings;
        private List<String> errors;
        private Boolean isGhes;
        private Boolean ghesCredentialsIgnoredOfflineOff;

        /**
         * Sets the {@code contextId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder contextId(String value) {
            this.contextId = value;
            return this;
        }

        /**
         * Sets the {@code configured} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configured(Boolean value) {
            this.configured = value;
            return this;
        }

        /**
         * Sets the {@code modelId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder modelId(String value) {
            this.modelId = value;
            return this;
        }

        /**
         * Sets the {@code warnings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder warnings(List<String> value) {
            this.warnings = value;
            return this;
        }

        /**
         * Sets the {@code errors} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder errors(List<String> value) {
            this.errors = value;
            return this;
        }

        /**
         * Sets the {@code isGhes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder isGhes(Boolean value) {
            this.isGhes = value;
            return this;
        }

        /**
         * Sets the {@code ghesCredentialsIgnoredOfflineOff} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder ghesCredentialsIgnoredOfflineOff(Boolean value) {
            this.ghesCredentialsIgnoredOfflineOff = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ProviderContextResolveResult build() {
            if (configured == null) throw new IllegalStateException("Missing required property: configured");
            if (warnings == null) throw new IllegalStateException("Missing required property: warnings");
            if (errors == null) throw new IllegalStateException("Missing required property: errors");
            if (isGhes == null) throw new IllegalStateException("Missing required property: isGhes");
            if (ghesCredentialsIgnoredOfflineOff == null) throw new IllegalStateException("Missing required property: ghesCredentialsIgnoredOfflineOff");
            return new ProviderContextResolveResult(contextId, configured, modelId, warnings, errors, isGhes, ghesCredentialsIgnoredOfflineOff);
        }
    }
}
