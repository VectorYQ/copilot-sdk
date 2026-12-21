/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: session-events.schema.json

package com.microsoft.copilot.generated;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import javax.annotation.processing.Generated;

/**
 * Session event "abort". Turn abort information including the reason for termination
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class AbortEvent extends SessionEvent {

    @Override
    public String getType() { return "abort"; }

    @JsonProperty("data")
    private AbortEventData data;

    public AbortEventData getData() { return data; }
    public void setData(AbortEventData data) { this.data = data; }

    /** Data payload for {@link AbortEvent}. */
    @JsonIgnoreProperties(ignoreUnknown = true)
    @JsonInclude(JsonInclude.Include.NON_NULL)
    public record AbortEventData(
        /** Finite reason code describing why the current turn was aborted */
        @JsonProperty("reason") AbortReason reason,
        /** The originating message ID when the runtime can identify the submission being cancelled. Session-wide aborts and older runtimes may omit it. */
        @JsonProperty("originatingMessageId") String originatingMessageId
    ) {

        /**
         * Creates a record positionally.
         * Use {@link #builder()} for named construction.
         */
        public AbortEventData {}

        /**
         * Returns a named builder.
         * @return a new builder
         * @since 2.0.0
         */
        public static Builder builder() { return new Builder(); }

        /**
         * Named construction for this record.
         * @since 2.0.0
         */
        public static final class Builder {
            private Builder() {}
            private AbortReason reason;
            private String originatingMessageId;

            /**
             * Sets the {@code reason} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder reason(AbortReason value) {
                this.reason = value;
                return this;
            }

            /**
             * Sets the {@code originatingMessageId} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder originatingMessageId(String value) {
                this.originatingMessageId = value;
                return this;
            }

            /**
             * Builds a record after checking required property presence.
             * @return a new record
             * @throws IllegalStateException if a required property is missing
             * @since 2.0.0
             */
            public AbortEventData build() {
                if (reason == null) throw new IllegalStateException("Missing required property: reason");
                return new AbortEventData(reason, originatingMessageId);
            }
        }
    }
}
