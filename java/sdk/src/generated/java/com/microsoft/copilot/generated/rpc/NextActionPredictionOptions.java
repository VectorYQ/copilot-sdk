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
 * Next Action Prediction session policy. Omitted or null fields keep their values on update; use false to disable a switch. The `suggest*` switches turn off only automatic suggestions, never a `suggest` request.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record NextActionPredictionOptions(
    /** Turns suggestions on where policy and the rollout allow them; defaults to false. */
    @JsonProperty("enabled") Boolean enabled,
    /** The user's consent to read their Work IQ mail, chats and meetings; defaults to false. */
    @JsonProperty("workIq") Boolean workIq,
    /** In autopilot mode, answer the agent's `ask_user` questions with the suggested reply; defaults to false. */
    @JsonProperty("answerQuestions") Boolean answerQuestions,
    /** In autopilot mode, apply suggested steers to the running turn; defaults to false. */
    @JsonProperty("applySteers") Boolean applySteers,
    /** Suggest a reply when the agent hands back; defaults to true. */
    @JsonProperty("suggestReplies") Boolean suggestReplies,
    /** Suggest steers while the agent works; defaults to true. */
    @JsonProperty("suggestSteers") Boolean suggestSteers,
    /** Redraft the suggested reply when the user pauses typing; defaults to true. */
    @JsonProperty("suggestRedrafts") Boolean suggestRedrafts,
    /** Suggest answers to the agent's `ask_user` questions; defaults to true. */
    @JsonProperty("suggestAnswers") Boolean suggestAnswers,
    /** Suggest a response to the agent's plan review; defaults to true. */
    @JsonProperty("suggestPlanReviews") Boolean suggestPlanReviews
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public NextActionPredictionOptions {}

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
        private Boolean enabled;
        private Boolean workIq;
        private Boolean answerQuestions;
        private Boolean applySteers;
        private Boolean suggestReplies;
        private Boolean suggestSteers;
        private Boolean suggestRedrafts;
        private Boolean suggestAnswers;
        private Boolean suggestPlanReviews;

        /**
         * Sets the {@code enabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder enabled(Boolean value) {
            this.enabled = value;
            return this;
        }

        /**
         * Sets the {@code workIq} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder workIq(Boolean value) {
            this.workIq = value;
            return this;
        }

        /**
         * Sets the {@code answerQuestions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder answerQuestions(Boolean value) {
            this.answerQuestions = value;
            return this;
        }

        /**
         * Sets the {@code applySteers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder applySteers(Boolean value) {
            this.applySteers = value;
            return this;
        }

        /**
         * Sets the {@code suggestReplies} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder suggestReplies(Boolean value) {
            this.suggestReplies = value;
            return this;
        }

        /**
         * Sets the {@code suggestSteers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder suggestSteers(Boolean value) {
            this.suggestSteers = value;
            return this;
        }

        /**
         * Sets the {@code suggestRedrafts} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder suggestRedrafts(Boolean value) {
            this.suggestRedrafts = value;
            return this;
        }

        /**
         * Sets the {@code suggestAnswers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder suggestAnswers(Boolean value) {
            this.suggestAnswers = value;
            return this;
        }

        /**
         * Sets the {@code suggestPlanReviews} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder suggestPlanReviews(Boolean value) {
            this.suggestPlanReviews = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public NextActionPredictionOptions build() {
            return new NextActionPredictionOptions(enabled, workIq, answerQuestions, applySteers, suggestReplies, suggestSteers, suggestRedrafts, suggestAnswers, suggestPlanReviews);
        }
    }
}
