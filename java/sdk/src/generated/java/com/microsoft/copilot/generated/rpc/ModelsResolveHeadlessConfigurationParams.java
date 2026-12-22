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
 * The model selection a non-interactive host validates before its first turn.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelsResolveHeadlessConfigurationParams(
    /** Session the host runs the turn in. */
    @JsonProperty("sessionId") String sessionId,
    /** Whether the host configured a custom model provider. */
    @JsonProperty("providerConfigured") Boolean providerConfigured,
    /** Whether alternative model providers are enabled. */
    @JsonProperty("altProvidersEnabled") Boolean altProvidersEnabled,
    /** Model the host pins for its agent, which owns reasoning-effort semantics when set. */
    @JsonProperty("agentModel") String agentModel,
    /** Model named on the command line. */
    @JsonProperty("cliModel") String cliModel,
    /** Model the session had before the host selected one. */
    @JsonProperty("initialModel") String initialModel,
    /** Model the host selected for the session. */
    @JsonProperty("selectedModel") String selectedModel,
    /** Reasoning effort the session currently holds. */
    @JsonProperty("sessionReasoningEffort") String sessionReasoningEffort,
    /** Reasoning effort named on the command line. */
    @JsonProperty("cliReasoningEffort") String cliReasoningEffort,
    /** Reasoning effort named in the merged settings. */
    @JsonProperty("configReasoningEffort") String configReasoningEffort,
    /** Model family the merged settings select. */
    @JsonProperty("modelFamily") String modelFamily,
    /** Model entries from a successful `session.model.list`. Omitted when the host has no catalog. */
    @JsonProperty("models") List<?> models,
    /** Whether the user has token-based billing. */
    @JsonProperty("tokenBasedBilling") Boolean tokenBasedBilling,
    /** Agent mode the session starts in. */
    @JsonProperty("initialAgentMode") String initialAgentMode,
    /** Model named in the merged settings for plan mode. */
    @JsonProperty("planModel") String planModel,
    /** Reasoning effort named in the merged settings for plan mode. */
    @JsonProperty("planReasoningEffort") String planReasoningEffort,
    /** Context tier named in the merged settings for plan mode. */
    @JsonProperty("planContextTier") String planContextTier
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelsResolveHeadlessConfigurationParams {}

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
        private String sessionId;
        private Boolean providerConfigured;
        private Boolean altProvidersEnabled;
        private String agentModel;
        private String cliModel;
        private String initialModel;
        private String selectedModel;
        private String sessionReasoningEffort;
        private String cliReasoningEffort;
        private String configReasoningEffort;
        private String modelFamily;
        private List<?> models;
        private Boolean tokenBasedBilling;
        private String initialAgentMode;
        private String planModel;
        private String planReasoningEffort;
        private String planContextTier;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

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
         * Sets the {@code initialModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder initialModel(String value) {
            this.initialModel = value;
            return this;
        }

        /**
         * Sets the {@code selectedModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder selectedModel(String value) {
            this.selectedModel = value;
            return this;
        }

        /**
         * Sets the {@code sessionReasoningEffort} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionReasoningEffort(String value) {
            this.sessionReasoningEffort = value;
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
         * Sets the {@code models} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder models(List<?> value) {
            this.models = value;
            return this;
        }

        /**
         * Sets the {@code tokenBasedBilling} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder tokenBasedBilling(Boolean value) {
            this.tokenBasedBilling = value;
            return this;
        }

        /**
         * Sets the {@code initialAgentMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder initialAgentMode(String value) {
            this.initialAgentMode = value;
            return this;
        }

        /**
         * Sets the {@code planModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder planModel(String value) {
            this.planModel = value;
            return this;
        }

        /**
         * Sets the {@code planReasoningEffort} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder planReasoningEffort(String value) {
            this.planReasoningEffort = value;
            return this;
        }

        /**
         * Sets the {@code planContextTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder planContextTier(String value) {
            this.planContextTier = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelsResolveHeadlessConfigurationParams build() {
            if (sessionId == null) throw new IllegalStateException("Missing required property: sessionId");
            if (providerConfigured == null) throw new IllegalStateException("Missing required property: providerConfigured");
            if (altProvidersEnabled == null) throw new IllegalStateException("Missing required property: altProvidersEnabled");
            if (selectedModel == null) throw new IllegalStateException("Missing required property: selectedModel");
            if (tokenBasedBilling == null) throw new IllegalStateException("Missing required property: tokenBasedBilling");
            return new ModelsResolveHeadlessConfigurationParams(sessionId, providerConfigured, altProvidersEnabled, agentModel, cliModel, initialModel, selectedModel, sessionReasoningEffort, cliReasoningEffort, configReasoningEffort, modelFamily, models, tokenBasedBilling, initialAgentMode, planModel, planReasoningEffort, planContextTier);
        }
    }
}
