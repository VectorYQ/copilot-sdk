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
 * The model selection sources a host gathered before it creates its first session.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelsResolveStartupConfigurationParams(
    /** Whether the host configured a custom model provider. */
    @JsonProperty("providerConfigured") Boolean providerConfigured,
    /** Whether alternative model providers are enabled. */
    @JsonProperty("altProvidersEnabled") Boolean altProvidersEnabled,
    /** Model the host pins for its agent, which owns reasoning-effort semantics when set. */
    @JsonProperty("agentModel") String agentModel,
    /** Model named on the command line. */
    @JsonProperty("cliModel") String cliModel,
    /** Model named in the merged settings. */
    @JsonProperty("configModel") String configModel,
    /** Model named in the environment. */
    @JsonProperty("environmentModel") String environmentModel,
    /** Provider ID the merged settings pair with their model. */
    @JsonProperty("configProviderId") String configProviderId,
    /** Auto routing profile named on the command line. */
    @JsonProperty("cliAutoTier") String cliAutoTier,
    /** Auto routing profile named in the merged settings. */
    @JsonProperty("configAutoTier") String configAutoTier,
    /** Fusion tier named in the merged settings, unwrapped from its overridable form. A Fusion tier outranks the settings Auto routing profile. */
    @JsonProperty("configFusionTier") String configFusionTier,
    /** Auto routing profile named in the environment. */
    @JsonProperty("environmentAutoTier") String environmentAutoTier,
    /** Reasoning effort named on the command line. */
    @JsonProperty("cliReasoningEffort") String cliReasoningEffort,
    /** Reasoning effort named in the merged settings. */
    @JsonProperty("configReasoningEffort") String configReasoningEffort,
    /** Context tier named on the command line. */
    @JsonProperty("cliContextTier") String cliContextTier,
    /** Context tier named in the merged settings. */
    @JsonProperty("configContextTier") String configContextTier,
    /** Model family the merged settings select. */
    @JsonProperty("modelFamily") String modelFamily,
    /** Whether dynamic Auto routing is available to the session the host will create. Omitted means unavailable. */
    @JsonProperty("dynamicAutoTiersEnabled") Boolean dynamicAutoTiersEnabled
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelsResolveStartupConfigurationParams {}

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
        private Boolean providerConfigured;
        private Boolean altProvidersEnabled;
        private String agentModel;
        private String cliModel;
        private String configModel;
        private String environmentModel;
        private String configProviderId;
        private String cliAutoTier;
        private String configAutoTier;
        private String configFusionTier;
        private String environmentAutoTier;
        private String cliReasoningEffort;
        private String configReasoningEffort;
        private String cliContextTier;
        private String configContextTier;
        private String modelFamily;
        private Boolean dynamicAutoTiersEnabled;

        /**
         * Sets the {@code providerConfigured} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder providerConfigured(Boolean value) {
            this.providerConfigured = value;
            return this;
        }

        /**
         * Sets the {@code altProvidersEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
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
        @com.microsoft.copilot.CopilotExperimental
        public Builder agentModel(String value) {
            this.agentModel = value;
            return this;
        }

        /**
         * Sets the {@code cliModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cliModel(String value) {
            this.cliModel = value;
            return this;
        }

        /**
         * Sets the {@code configModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configModel(String value) {
            this.configModel = value;
            return this;
        }

        /**
         * Sets the {@code environmentModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder environmentModel(String value) {
            this.environmentModel = value;
            return this;
        }

        /**
         * Sets the {@code configProviderId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configProviderId(String value) {
            this.configProviderId = value;
            return this;
        }

        /**
         * Sets the {@code cliAutoTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cliAutoTier(String value) {
            this.cliAutoTier = value;
            return this;
        }

        /**
         * Sets the {@code configAutoTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configAutoTier(String value) {
            this.configAutoTier = value;
            return this;
        }

        /**
         * Sets the {@code configFusionTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configFusionTier(String value) {
            this.configFusionTier = value;
            return this;
        }

        /**
         * Sets the {@code environmentAutoTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder environmentAutoTier(String value) {
            this.environmentAutoTier = value;
            return this;
        }

        /**
         * Sets the {@code cliReasoningEffort} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cliReasoningEffort(String value) {
            this.cliReasoningEffort = value;
            return this;
        }

        /**
         * Sets the {@code configReasoningEffort} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configReasoningEffort(String value) {
            this.configReasoningEffort = value;
            return this;
        }

        /**
         * Sets the {@code cliContextTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cliContextTier(String value) {
            this.cliContextTier = value;
            return this;
        }

        /**
         * Sets the {@code configContextTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configContextTier(String value) {
            this.configContextTier = value;
            return this;
        }

        /**
         * Sets the {@code modelFamily} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder modelFamily(String value) {
            this.modelFamily = value;
            return this;
        }

        /**
         * Sets the {@code dynamicAutoTiersEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder dynamicAutoTiersEnabled(Boolean value) {
            this.dynamicAutoTiersEnabled = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelsResolveStartupConfigurationParams build() {
            if (providerConfigured == null) throw new IllegalStateException("Missing required property: providerConfigured");
            if (altProvidersEnabled == null) throw new IllegalStateException("Missing required property: altProvidersEnabled");
            return new ModelsResolveStartupConfigurationParams(providerConfigured, altProvidersEnabled, agentModel, cliModel, configModel, environmentModel, configProviderId, cliAutoTier, configAutoTier, configFusionTier, environmentAutoTier, cliReasoningEffort, configReasoningEffort, cliContextTier, configContextTier, modelFamily, dynamicAutoTiersEnabled);
        }
    }
}
