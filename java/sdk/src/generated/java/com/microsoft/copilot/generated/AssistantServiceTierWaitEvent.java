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
import java.util.List;

/**
 * Session event "assistant.service_tier_wait". An ephemeral wait before retrying a model request after a service-tier capacity refusal. This event is experimental and is not persisted.
 *
 * @apiNote This event type is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class AssistantServiceTierWaitEvent extends SessionEvent {

    @Override
    public String getType() { return "assistant.service_tier_wait"; }

    @JsonProperty("data")
    private AssistantServiceTierWaitEventData data;

    public AssistantServiceTierWaitEventData getData() { return data; }
    public void setData(AssistantServiceTierWaitEventData data) { this.data = data; }

    /** Data payload for {@link AssistantServiceTierWaitEvent}. */
    @CopilotExperimental
    @JsonIgnoreProperties(ignoreUnknown = true)
    @JsonInclude(JsonInclude.Include.NON_NULL)
    public record AssistantServiceTierWaitEventData(
        /** Identifier of the turn whose model request is waiting */
        @JsonProperty("turnId") String turnId,
        /** Model identifier used for the refused request */
        @JsonProperty("model") String model,
        /** Service tier the runtime will retry */
        @JsonProperty("serviceTier") String serviceTier,
        /** Seconds the runtime waits before retrying */
        @JsonProperty("retryAfterSeconds") Double retryAfterSeconds,
        /** Seconds of the service-tier wait budget left after this wait */
        @JsonProperty("remainingBudgetSeconds") Double remainingBudgetSeconds,
        /** One-based number of this capacity wait within the model request */
        @JsonProperty("attempt") Long attempt,
        /** Message ids of output from the refused attempt that clients should discard */
        @JsonProperty("discardedMessageIds") List<String> discardedMessageIds,
        /** Reasoning ids from the refused attempt that clients should discard */
        @JsonProperty("discardedReasoningIds") List<String> discardedReasoningIds
    ) {

        /**
         * Creates a record positionally.
         * Use {@link #builder()} for named construction.
         */
        public AssistantServiceTierWaitEventData {}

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
            private String turnId;
            private String model;
            private String serviceTier;
            private Double retryAfterSeconds;
            private Double remainingBudgetSeconds;
            private Long attempt;
            private List<String> discardedMessageIds;
            private List<String> discardedReasoningIds;

            /**
             * Sets the {@code turnId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder turnId(String value) {
                this.turnId = value;
                return this;
            }

            /**
             * Sets the {@code model} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder model(String value) {
                this.model = value;
                return this;
            }

            /**
             * Sets the {@code serviceTier} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder serviceTier(String value) {
                this.serviceTier = value;
                return this;
            }

            /**
             * Sets the {@code retryAfterSeconds} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder retryAfterSeconds(Double value) {
                this.retryAfterSeconds = value;
                return this;
            }

            /**
             * Sets the {@code remainingBudgetSeconds} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder remainingBudgetSeconds(Double value) {
                this.remainingBudgetSeconds = value;
                return this;
            }

            /**
             * Sets the {@code attempt} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder attempt(Long value) {
                this.attempt = value;
                return this;
            }

            /**
             * Sets the {@code discardedMessageIds} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder discardedMessageIds(List<String> value) {
                this.discardedMessageIds = value;
                return this;
            }

            /**
             * Sets the {@code discardedReasoningIds} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder discardedReasoningIds(List<String> value) {
                this.discardedReasoningIds = value;
                return this;
            }

            /**
             * Builds a record after checking required property presence.
             * @return a new record
             * @throws IllegalStateException if a required property is missing
             * @since 2.0.0
             */
            public AssistantServiceTierWaitEventData build() {
                if (turnId == null) throw new IllegalStateException("Missing required property: turnId");
                if (serviceTier == null) throw new IllegalStateException("Missing required property: serviceTier");
                if (retryAfterSeconds == null) throw new IllegalStateException("Missing required property: retryAfterSeconds");
                if (remainingBudgetSeconds == null) throw new IllegalStateException("Missing required property: remainingBudgetSeconds");
                if (attempt == null) throw new IllegalStateException("Missing required property: attempt");
                return new AssistantServiceTierWaitEventData(turnId, model, serviceTier, retryAfterSeconds, remainingBudgetSeconds, attempt, discardedMessageIds, discardedReasoningIds);
            }
        }
    }
}
