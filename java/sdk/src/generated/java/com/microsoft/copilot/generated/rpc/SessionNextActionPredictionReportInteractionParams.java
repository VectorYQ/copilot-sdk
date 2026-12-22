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
 * What the user did with a Next Action Prediction suggestion.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SessionNextActionPredictionReportInteractionParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** The suggestion's `id`. */
    @JsonProperty("suggestionId") String suggestionId,
    /** What the user did. */
    @JsonProperty("action") NextActionInteractionAction action,
    /** For `applied` to a question or plan, its completed request ID. Mutually exclusive with `messageId`. */
    @JsonProperty("requestId") String requestId,
    /** For `applied` to a message, the ordinary send's message ID. Report after its `user.message` event. */
    @JsonProperty("messageId") String messageId,
    /** Optional explanation for a dismissal, retained only in private learning. */
    @JsonProperty("reason") String reason,
    /** For `applied`, the suggestion's `text`, so the edits are measured even once the runtime no longer has the suggestion. */
    @JsonProperty("suggestedText") String suggestedText
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SessionNextActionPredictionReportInteractionParams {}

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
        private String suggestionId;
        private NextActionInteractionAction action;
        private String requestId;
        private String messageId;
        private String reason;
        private String suggestedText;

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
         * Sets the {@code suggestionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder suggestionId(String value) {
            this.suggestionId = value;
            return this;
        }

        /**
         * Sets the {@code action} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder action(NextActionInteractionAction value) {
            this.action = value;
            return this;
        }

        /**
         * Sets the {@code requestId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requestId(String value) {
            this.requestId = value;
            return this;
        }

        /**
         * Sets the {@code messageId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder messageId(String value) {
            this.messageId = value;
            return this;
        }

        /**
         * Sets the {@code reason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder reason(String value) {
            this.reason = value;
            return this;
        }

        /**
         * Sets the {@code suggestedText} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder suggestedText(String value) {
            this.suggestedText = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionNextActionPredictionReportInteractionParams build() {
            if (suggestionId == null) throw new IllegalStateException("Missing required property: suggestionId");
            if (action == null) throw new IllegalStateException("Missing required property: action");
            return new SessionNextActionPredictionReportInteractionParams(sessionId, suggestionId, action, requestId, messageId, reason, suggestedText);
        }
    }
}
