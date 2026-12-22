/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: session-events.schema.json

package com.microsoft.copilot.generated;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.microsoft.copilot.CopilotExperimental;

/**
 * Session event "session.feedback_nudge". Live-only suggestion that the host invite the user to share the session as feedback, emitted at most once per session when online-eval signals show the user is clearly frustrated. The runtime also caps it per user across sessions and hosts (once every 30 days, 7 for staff), so hosts can show it as received.
 *
 * @apiNote This event type is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionFeedbackNudgeEvent extends SessionEvent {

    @Override
    public String getType() { return "session.feedback_nudge"; }

    @JsonProperty("data")
    private SessionFeedbackNudgeEventData data;

    public SessionFeedbackNudgeEventData getData() { return data; }
    public void setData(SessionFeedbackNudgeEventData data) { this.data = data; }

    /** Data payload for {@link SessionFeedbackNudgeEvent}. */
    @CopilotExperimental
    @JsonIgnoreProperties(ignoreUnknown = true)
    @JsonInclude(JsonInclude.Include.NON_NULL)
    public record SessionFeedbackNudgeEventData(
        /** User messages the sentiment judge classified as frustrated with high confidence. */
        @JsonProperty("frustratedMessageCount") Long frustratedMessageCount,
        /** User-initiated model switches after the first frustrated message. */
        @JsonProperty("modelSwitchCount") Long modelSwitchCount,
        /** User aborts after the first frustrated message. */
        @JsonProperty("abortCount") Long abortCount,
        /** Failed or abandoned task outcomes after the first frustrated message. */
        @JsonProperty("failedTaskCount") Long failedTaskCount
    ) {

        /**
         * Creates a record positionally.
         * Use {@link #builder()} for named construction.
         */
        public SessionFeedbackNudgeEventData {}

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
            private Long frustratedMessageCount;
            private Long modelSwitchCount;
            private Long abortCount;
            private Long failedTaskCount;

            /**
             * Sets the {@code frustratedMessageCount} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder frustratedMessageCount(Long value) {
                this.frustratedMessageCount = value;
                return this;
            }

            /**
             * Sets the {@code modelSwitchCount} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder modelSwitchCount(Long value) {
                this.modelSwitchCount = value;
                return this;
            }

            /**
             * Sets the {@code abortCount} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder abortCount(Long value) {
                this.abortCount = value;
                return this;
            }

            /**
             * Sets the {@code failedTaskCount} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder failedTaskCount(Long value) {
                this.failedTaskCount = value;
                return this;
            }

            /**
             * Builds a record after checking required property presence.
             * @return a new record
             * @throws IllegalStateException if a required property is missing
             * @since 2.0.0
             */
            public SessionFeedbackNudgeEventData build() {
                if (frustratedMessageCount == null) throw new IllegalStateException("Missing required property: frustratedMessageCount");
                if (modelSwitchCount == null) throw new IllegalStateException("Missing required property: modelSwitchCount");
                if (abortCount == null) throw new IllegalStateException("Missing required property: abortCount");
                if (failedTaskCount == null) throw new IllegalStateException("Missing required property: failedTaskCount");
                return new SessionFeedbackNudgeEventData(frustratedMessageCount, modelSwitchCount, abortCount, failedTaskCount);
            }
        }
    }
}
