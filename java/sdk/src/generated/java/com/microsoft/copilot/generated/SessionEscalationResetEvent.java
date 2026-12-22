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
 * Session event "session.escalation_reset". Durable record emitted when sticky user-triggered model escalation is cleared (for example by an explicit reset or a manual model/tier switch).
 *
 * @apiNote This event type is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionEscalationResetEvent extends SessionEvent {

    @Override
    public String getType() { return "session.escalation_reset"; }

    @JsonProperty("data")
    private SessionEscalationResetEventData data;

    public SessionEscalationResetEventData getData() { return data; }
    public void setData(SessionEscalationResetEventData data) { this.data = data; }

    /** Data payload for {@link SessionEscalationResetEvent}. */
    @CopilotExperimental
    @JsonIgnoreProperties(ignoreUnknown = true)
    @JsonInclude(JsonInclude.Include.NON_NULL)
    public record SessionEscalationResetEventData(
        /** Reason why sticky escalation was cleared (e.g. `model_switch`, `tier_switch`, `user_reset`). */
        @JsonProperty("reason") String reason
    ) {

        /**
         * Creates a record positionally.
         * Use {@link #builder()} for named construction.
         */
        public SessionEscalationResetEventData {}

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
            private String reason;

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
             * Builds a record after checking required property presence.
             * @return a new record
             * @throws IllegalStateException if a required property is missing
             * @since 2.0.0
             */
            public SessionEscalationResetEventData build() {
                return new SessionEscalationResetEventData(reason);
            }
        }
    }
}
