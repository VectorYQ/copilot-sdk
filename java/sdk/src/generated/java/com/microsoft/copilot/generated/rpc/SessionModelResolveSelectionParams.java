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
 * Captured host inputs for resolving a session's selected model.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionModelResolveSelectionParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Explicit command-line selection. */
    @JsonProperty("cliModel") String cliModel,
    /** The captured catalog, or absent when no catalog was loaded. */
    @JsonProperty("models") List<ModelResolveSelectionCatalogEntry> models,
    /** The calling host's provider context identity. */
    @JsonProperty("providerContextId") String providerContextId,
    /** The calling host's staff status. */
    @JsonProperty("isStaff") Boolean isStaff,
    /** Whether Auto is available. */
    @JsonProperty("autoAvailable") Boolean autoAvailable,
    /** The model selection captured before resolution. */
    @JsonProperty("current") ModelResolveSelectionCurrent current,
    /** The effective user settings snapshot. */
    @JsonProperty("settings") ModelResolveSelectionSettings settings,
    /** Whether the GPT default experiment is enabled. */
    @JsonProperty("gptDefaultEnabled") Boolean gptDefaultEnabled,
    /** The session model experiment assignment. */
    @JsonProperty("sessionModelOverride") String sessionModelOverride,
    /** Provider model IDs in discovery order. */
    @JsonProperty("providerDiscoveredModelIds") List<String> providerDiscoveredModelIds,
    /** Composed startup mode for a fresh session with a managed model. */
    @JsonProperty("managedModelDefaultMode") String managedModelDefaultMode,
    /** The calling host's model environment snapshot. */
    @JsonProperty("environment") ModelResolveSelectionEnvironment environment
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionModelResolveSelectionParams {}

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
        private String cliModel;
        private List<ModelResolveSelectionCatalogEntry> models;
        private String providerContextId;
        private Boolean isStaff;
        private Boolean autoAvailable;
        private ModelResolveSelectionCurrent current;
        private ModelResolveSelectionSettings settings;
        private Boolean gptDefaultEnabled;
        private String sessionModelOverride;
        private List<String> providerDiscoveredModelIds;
        private String managedModelDefaultMode;
        private ModelResolveSelectionEnvironment environment;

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
         * Sets the {@code models} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder models(List<ModelResolveSelectionCatalogEntry> value) {
            this.models = value;
            return this;
        }

        /**
         * Sets the {@code providerContextId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder providerContextId(String value) {
            this.providerContextId = value;
            return this;
        }

        /**
         * Sets the {@code isStaff} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder isStaff(Boolean value) {
            this.isStaff = value;
            return this;
        }

        /**
         * Sets the {@code autoAvailable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder autoAvailable(Boolean value) {
            this.autoAvailable = value;
            return this;
        }

        /**
         * Sets the {@code current} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder current(ModelResolveSelectionCurrent value) {
            this.current = value;
            return this;
        }

        /**
         * Sets the {@code settings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder settings(ModelResolveSelectionSettings value) {
            this.settings = value;
            return this;
        }

        /**
         * Sets the {@code gptDefaultEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder gptDefaultEnabled(Boolean value) {
            this.gptDefaultEnabled = value;
            return this;
        }

        /**
         * Sets the {@code sessionModelOverride} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionModelOverride(String value) {
            this.sessionModelOverride = value;
            return this;
        }

        /**
         * Sets the {@code providerDiscoveredModelIds} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder providerDiscoveredModelIds(List<String> value) {
            this.providerDiscoveredModelIds = value;
            return this;
        }

        /**
         * Sets the {@code managedModelDefaultMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder managedModelDefaultMode(String value) {
            this.managedModelDefaultMode = value;
            return this;
        }

        /**
         * Sets the {@code environment} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder environment(ModelResolveSelectionEnvironment value) {
            this.environment = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionModelResolveSelectionParams build() {
            if (autoAvailable == null) throw new IllegalStateException("Missing required property: autoAvailable");
            if (current == null) throw new IllegalStateException("Missing required property: current");
            if (settings == null) throw new IllegalStateException("Missing required property: settings");
            if (gptDefaultEnabled == null) throw new IllegalStateException("Missing required property: gptDefaultEnabled");
            if (environment == null) throw new IllegalStateException("Missing required property: environment");
            return new SessionModelResolveSelectionParams(sessionId, cliModel, models, providerContextId, isStaff, autoAvailable, current, settings, gptDefaultEnabled, sessionModelOverride, providerDiscoveredModelIds, managedModelDefaultMode, environment);
        }
    }
}
