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
 * The model, Auto routing profile, reasoning effort, and context tier a host's first session starts with.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelsResolveStartupConfigurationResult(
    /** Whether the selected provider defines reasoning-effort semantics. */
    @JsonProperty("usesProviderDefinedReasoningEffort") Boolean usesProviderDefinedReasoningEffort,
    /** Model the session starts with, when one was named. */
    @JsonProperty("initialModel") String initialModel,
    /** Provider ID paired with a settings-selected model. */
    @JsonProperty("initialProviderId") String initialProviderId,
    /** Runnable Auto routing profile. Omitted when a configured profile was ignored. */
    @JsonProperty("initialAutoTier") String initialAutoTier,
    /** Whether the Auto routing profile came from the command line or the environment rather than settings. Resume applies only an explicit profile. */
    @JsonProperty("initialAutoTierIsExplicit") Boolean initialAutoTierIsExplicit,
    /** Notice to show when a configured profile the host cannot route on was ignored. */
    @JsonProperty("autoTierFallbackNotice") String autoTierFallbackNotice,
    /** Reasoning effort the session starts with. */
    @JsonProperty("initialReasoningEffort") String initialReasoningEffort,
    /** Context tier the session starts with. */
    @JsonProperty("initialContextTier") String initialContextTier
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelsResolveStartupConfigurationResult {}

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
        private Boolean usesProviderDefinedReasoningEffort;
        private String initialModel;
        private String initialProviderId;
        private String initialAutoTier;
        private Boolean initialAutoTierIsExplicit;
        private String autoTierFallbackNotice;
        private String initialReasoningEffort;
        private String initialContextTier;

        /**
         * Sets the {@code usesProviderDefinedReasoningEffort} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder usesProviderDefinedReasoningEffort(Boolean value) {
            this.usesProviderDefinedReasoningEffort = value;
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
         * Sets the {@code initialProviderId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder initialProviderId(String value) {
            this.initialProviderId = value;
            return this;
        }

        /**
         * Sets the {@code initialAutoTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder initialAutoTier(String value) {
            this.initialAutoTier = value;
            return this;
        }

        /**
         * Sets the {@code initialAutoTierIsExplicit} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder initialAutoTierIsExplicit(Boolean value) {
            this.initialAutoTierIsExplicit = value;
            return this;
        }

        /**
         * Sets the {@code autoTierFallbackNotice} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder autoTierFallbackNotice(String value) {
            this.autoTierFallbackNotice = value;
            return this;
        }

        /**
         * Sets the {@code initialReasoningEffort} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder initialReasoningEffort(String value) {
            this.initialReasoningEffort = value;
            return this;
        }

        /**
         * Sets the {@code initialContextTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder initialContextTier(String value) {
            this.initialContextTier = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelsResolveStartupConfigurationResult build() {
            if (usesProviderDefinedReasoningEffort == null) throw new IllegalStateException("Missing required property: usesProviderDefinedReasoningEffort");
            if (initialAutoTierIsExplicit == null) throw new IllegalStateException("Missing required property: initialAutoTierIsExplicit");
            return new ModelsResolveStartupConfigurationResult(usesProviderDefinedReasoningEffort, initialModel, initialProviderId, initialAutoTier, initialAutoTierIsExplicit, autoTierFallbackNotice, initialReasoningEffort, initialContextTier);
        }
    }
}
