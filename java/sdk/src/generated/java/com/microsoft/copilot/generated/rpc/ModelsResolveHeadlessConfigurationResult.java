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
 * The validated model, reasoning effort, and plan-mode selection for a non-interactive first turn.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelsResolveHeadlessConfigurationResult(
    /** Model the turn runs on. */
    @JsonProperty("effectiveModel") String effectiveModel,
    /** Model the host must switch the session to, when it differs from the selection. */
    @JsonProperty("switchModel") String switchModel,
    /** Reasoning effort the turn runs with. */
    @JsonProperty("reasoningEffort") String reasoningEffort,
    /** Error that stops the run, when the selection is not valid. */
    @JsonProperty("fatalError") String fatalError,
    /** Messages to show before the turn. */
    @JsonProperty("messages") List<ModelsHeadlessConfigurationMessage> messages,
    /** Validated plan-mode model. */
    @JsonProperty("planModel") String planModel,
    /** Validated plan-mode reasoning effort. */
    @JsonProperty("planReasoningEffort") String planReasoningEffort,
    /** Plan-mode context tier. */
    @JsonProperty("planContextTier") String planContextTier
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelsResolveHeadlessConfigurationResult {}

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
        private String effectiveModel;
        private String switchModel;
        private String reasoningEffort;
        private String fatalError;
        private List<ModelsHeadlessConfigurationMessage> messages;
        private String planModel;
        private String planReasoningEffort;
        private String planContextTier;

        /**
         * Sets the {@code effectiveModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder effectiveModel(String value) {
            this.effectiveModel = value;
            return this;
        }

        /**
         * Sets the {@code switchModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder switchModel(String value) {
            this.switchModel = value;
            return this;
        }

        /**
         * Sets the {@code reasoningEffort} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder reasoningEffort(String value) {
            this.reasoningEffort = value;
            return this;
        }

        /**
         * Sets the {@code fatalError} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder fatalError(String value) {
            this.fatalError = value;
            return this;
        }

        /**
         * Sets the {@code messages} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder messages(List<ModelsHeadlessConfigurationMessage> value) {
            this.messages = value;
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
        public ModelsResolveHeadlessConfigurationResult build() {
            if (effectiveModel == null) throw new IllegalStateException("Missing required property: effectiveModel");
            if (messages == null) throw new IllegalStateException("Missing required property: messages");
            return new ModelsResolveHeadlessConfigurationResult(effectiveModel, switchModel, reasoningEffort, fatalError, messages, planModel, planReasoningEffort, planContextTier);
        }
    }
}
