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
import java.util.Map;

/**
 * Session event "session.escalated". Durable record emitted when the user escalates a turn to a stronger model or Fusion plan (Escalate & Fix). Replayed on resume to preserve multi-turn stickiness until `session.escalation_reset` or a model switch.
 *
 * @apiNote This event type is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionEscalatedEvent extends SessionEvent {

    @Override
    public String getType() { return "session.escalated"; }

    @JsonProperty("data")
    private SessionEscalatedEventData data;

    public SessionEscalatedEventData getData() { return data; }
    public void setData(SessionEscalatedEventData data) { this.data = data; }

    /** Data payload for {@link SessionEscalatedEvent}. */
    @CopilotExperimental
    @JsonIgnoreProperties(ignoreUnknown = true)
    @JsonInclude(JsonInclude.Include.NON_NULL)
    public record SessionEscalatedEventData(
        /** Concrete model ID that was running before escalation. */
        @JsonProperty("fromModel") String fromModel,
        /** Validated model or Fusion workflow plan that escalation switched to. */
        @JsonProperty("target") EscalationTarget target,
        /** Server-supplied HYDRA capability vector for the escalated target, persisted so Auto multi-turn drift re-anchoring survives session resume. */
        @JsonProperty("hydraScores") Map<String, Double> hydraScores
    ) {

        /**
         * Creates a record positionally.
         * Use {@link #builder()} for named construction.
         */
        public SessionEscalatedEventData {}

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
            private String fromModel;
            private EscalationTarget target;
            private Map<String, Double> hydraScores;

            /**
             * Sets the {@code fromModel} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder fromModel(String value) {
                this.fromModel = value;
                return this;
            }

            /**
             * Sets the {@code target} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder target(EscalationTarget value) {
                this.target = value;
                return this;
            }

            /**
             * Sets the {@code hydraScores} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder hydraScores(Map<String, Double> value) {
                this.hydraScores = value;
                return this;
            }

            /**
             * Builds a record after checking required property presence.
             * @return a new record
             * @throws IllegalStateException if a required property is missing
             * @since 2.0.0
             */
            public SessionEscalatedEventData build() {
                if (fromModel == null) throw new IllegalStateException("Missing required property: fromModel");
                if (target == null) throw new IllegalStateException("Missing required property: target");
                return new SessionEscalatedEventData(fromModel, target, hydraScores);
            }
        }
    }
}
