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
 * Session event "session.fusion_feedback_detail_submitted". Live-only written detail for an accepted negative rating; never persisted or replayed.
 *
 * @apiNote This event type is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionFusionFeedbackDetailSubmittedEvent extends SessionEvent {

    @Override
    public String getType() { return "session.fusion_feedback_detail_submitted"; }

    @JsonProperty("data")
    private SessionFusionFeedbackDetailSubmittedEventData data;

    public SessionFusionFeedbackDetailSubmittedEventData getData() { return data; }
    public void setData(SessionFusionFeedbackDetailSubmittedEventData data) { this.data = data; }

    /** Data payload for {@link SessionFusionFeedbackDetailSubmittedEvent}. */
    @CopilotExperimental
    @JsonIgnoreProperties(ignoreUnknown = true)
    @JsonInclude(JsonInclude.Include.NON_NULL)
    public record SessionFusionFeedbackDetailSubmittedEventData(
        /** Runtime-owned request identity, scoped to this session activation. */
        @JsonProperty("requestId") String requestId,
        /** User-initiated change that prompted this request. */
        @JsonProperty("reason") FusionFeedbackReason reason,
        /** Model-change event that prompted the request; absent when a tier selection prompted it
before the next prompt applied that tier. */
        @JsonProperty("modelChangeEventId") String modelChangeEventId,
        /** Auto tier before the change, when known. */
        @JsonProperty("previousAutoTier") String previousAutoTier,
        /** Auto tier after the change, when known. */
        @JsonProperty("autoTier") String autoTier,
        /** Selected model after the change, when known. */
        @JsonProperty("newModel") String newModel,
        /** Concrete model resolved for the change, when known. */
        @JsonProperty("resolvedModel") String resolvedModel,
        /** User-authored detail, permitted only in restricted telemetry properties. */
        @JsonProperty("detail") String detail
    ) {

        /**
         * Creates a record positionally.
         * Use {@link #builder()} for named construction.
         */
        public SessionFusionFeedbackDetailSubmittedEventData {}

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
            private String requestId;
            private FusionFeedbackReason reason;
            private String modelChangeEventId;
            private String previousAutoTier;
            private String autoTier;
            private String newModel;
            private String resolvedModel;
            private String detail;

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
             * Sets the {@code reason} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder reason(FusionFeedbackReason value) {
                this.reason = value;
                return this;
            }

            /**
             * Sets the {@code modelChangeEventId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder modelChangeEventId(String value) {
                this.modelChangeEventId = value;
                return this;
            }

            /**
             * Sets the {@code previousAutoTier} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder previousAutoTier(String value) {
                this.previousAutoTier = value;
                return this;
            }

            /**
             * Sets the {@code autoTier} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder autoTier(String value) {
                this.autoTier = value;
                return this;
            }

            /**
             * Sets the {@code newModel} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder newModel(String value) {
                this.newModel = value;
                return this;
            }

            /**
             * Sets the {@code resolvedModel} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder resolvedModel(String value) {
                this.resolvedModel = value;
                return this;
            }

            /**
             * Sets the {@code detail} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder detail(String value) {
                this.detail = value;
                return this;
            }

            /**
             * Builds a record after checking required property presence.
             * @return a new record
             * @throws IllegalStateException if a required property is missing
             * @since 2.0.0
             */
            public SessionFusionFeedbackDetailSubmittedEventData build() {
                if (requestId == null) throw new IllegalStateException("Missing required property: requestId");
                if (reason == null) throw new IllegalStateException("Missing required property: reason");
                if (detail == null) throw new IllegalStateException("Missing required property: detail");
                return new SessionFusionFeedbackDetailSubmittedEventData(requestId, reason, modelChangeEventId, previousAutoTier, autoTier, newModel, resolvedModel, detail);
            }
        }
    }
}
