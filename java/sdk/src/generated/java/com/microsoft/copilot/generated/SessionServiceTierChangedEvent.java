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
 * Session event "session.service_tier_changed". The session service-tier preference changed. This durable event restores the preference on resume.
 *
 * @apiNote This event type is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionServiceTierChangedEvent extends SessionEvent {

    @Override
    public String getType() { return "session.service_tier_changed"; }

    @JsonProperty("data")
    private SessionServiceTierChangedEventData data;

    public SessionServiceTierChangedEventData getData() { return data; }
    public void setData(SessionServiceTierChangedEventData data) { this.data = data; }

    /** Data payload for {@link SessionServiceTierChangedEvent}. */
    @CopilotExperimental
    @JsonIgnoreProperties(ignoreUnknown = true)
    @JsonInclude(JsonInclude.Include.NON_NULL)
    public record SessionServiceTierChangedEventData(
        /** The new service-tier preference. */
        @JsonProperty("serviceTier") ServiceTierOptions serviceTier
    ) {

        /**
         * Creates a record positionally.
         * Use {@link #builder()} for named construction.
         */
        public SessionServiceTierChangedEventData {}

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
            private ServiceTierOptions serviceTier;

            /**
             * Sets the {@code serviceTier} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder serviceTier(ServiceTierOptions value) {
                this.serviceTier = value;
                return this;
            }

            /**
             * Builds a record after checking required property presence.
             * @return a new record
             * @throws IllegalStateException if a required property is missing
             * @since 2.0.0
             */
            public SessionServiceTierChangedEventData build() {
                if (serviceTier == null) throw new IllegalStateException("Missing required property: serviceTier");
                return new SessionServiceTierChangedEventData(serviceTier);
            }
        }
    }
}
