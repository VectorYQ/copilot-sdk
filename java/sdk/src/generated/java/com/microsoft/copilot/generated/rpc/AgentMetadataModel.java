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
 * Model facts used to select an agent metadata model and preserve inherited reasoning effort.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentMetadataModel(
    /** The model identifier from the caller's displayed model list. */
    @JsonProperty("id") String id,
    /** The model display name. */
    @JsonProperty("name") String name,
    /** The billing multiplier, when the catalog supplies one. */
    @JsonProperty("billingMultiplier") Double billingMultiplier,
    /** The model family reported by the catalog. */
    @JsonProperty("family") String family,
    /** The catalog vendor used to interpret local reasoning capabilities. */
    @JsonProperty("vendor") String vendor,
    /** The supported provider endpoints used to interpret reasoning capabilities. */
    @JsonProperty("supportedEndpoints") List<String> supportedEndpoints,
    /** The reasoning effort levels reported by the catalog. */
    @JsonProperty("reasoningEfforts") List<String> reasoningEfforts,
    /** The catalog's resolved adaptive thinking capability. */
    @JsonProperty("adaptiveThinking") AdaptiveThinkingSupport adaptiveThinking
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    AgentMetadataModel {}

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
        private String id;
        private String name;
        private Double billingMultiplier;
        private String family;
        private String vendor;
        private List<String> supportedEndpoints;
        private List<String> reasoningEfforts;
        private AdaptiveThinkingSupport adaptiveThinking;

        /**
         * Sets the {@code id} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder id(String value) {
            this.id = value;
            return this;
        }

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder name(String value) {
            this.name = value;
            return this;
        }

        /**
         * Sets the {@code billingMultiplier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder billingMultiplier(Double value) {
            this.billingMultiplier = value;
            return this;
        }

        /**
         * Sets the {@code family} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder family(String value) {
            this.family = value;
            return this;
        }

        /**
         * Sets the {@code vendor} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder vendor(String value) {
            this.vendor = value;
            return this;
        }

        /**
         * Sets the {@code supportedEndpoints} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder supportedEndpoints(List<String> value) {
            this.supportedEndpoints = value;
            return this;
        }

        /**
         * Sets the {@code reasoningEfforts} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder reasoningEfforts(List<String> value) {
            this.reasoningEfforts = value;
            return this;
        }

        /**
         * Sets the {@code adaptiveThinking} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder adaptiveThinking(AdaptiveThinkingSupport value) {
            this.adaptiveThinking = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentMetadataModel build() {
            if (id == null) throw new IllegalStateException("Missing required property: id");
            if (name == null) throw new IllegalStateException("Missing required property: name");
            return new AgentMetadataModel(id, name, billingMultiplier, family, vendor, supportedEndpoints, reasoningEfforts, adaptiveThinking);
        }
    }
}
