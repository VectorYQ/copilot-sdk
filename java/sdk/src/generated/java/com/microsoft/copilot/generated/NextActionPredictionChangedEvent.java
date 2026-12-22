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
 * Session event "next_action_prediction.changed". Current memory-only suggestions; keep the snapshot with the highest (epoch, revision).
 *
 * @apiNote This event type is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class NextActionPredictionChangedEvent extends SessionEvent {

    @Override
    public String getType() { return "next_action_prediction.changed"; }

    @JsonProperty("data")
    private NextActionPredictionChangedEventData data;

    public NextActionPredictionChangedEventData getData() { return data; }
    public void setData(NextActionPredictionChangedEventData data) { this.data = data; }

    /** Data payload for {@link NextActionPredictionChangedEvent}. */
    @CopilotExperimental
    @JsonIgnoreProperties(ignoreUnknown = true)
    @JsonInclude(JsonInclude.Include.NON_NULL)
    public record NextActionPredictionChangedEventData(
        /** Session incarnation; changes when the runtime owner is replaced. */
        @JsonProperty("epoch") Long epoch,
        /** Monotonic revision within this incarnation. */
        @JsonProperty("revision") Long revision,
        /** At most one reply and one steer; empty when disabled or after a cold resume. */
        @JsonProperty("suggestions") List<NextActionSuggestion> suggestions
    ) {

        /**
         * Creates a record positionally.
         * Use {@link #builder()} for named construction.
         */
        public NextActionPredictionChangedEventData {}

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
            private Long epoch;
            private Long revision;
            private List<NextActionSuggestion> suggestions;

            /**
             * Sets the {@code epoch} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder epoch(Long value) {
                this.epoch = value;
                return this;
            }

            /**
             * Sets the {@code revision} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder revision(Long value) {
                this.revision = value;
                return this;
            }

            /**
             * Sets the {@code suggestions} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            @com.microsoft.copilot.CopilotExperimental
            public Builder suggestions(List<NextActionSuggestion> value) {
                this.suggestions = value;
                return this;
            }

            /**
             * Builds a record after checking required property presence.
             * @return a new record
             * @throws IllegalStateException if a required property is missing
             * @since 2.0.0
             */
            public NextActionPredictionChangedEventData build() {
                if (epoch == null) throw new IllegalStateException("Missing required property: epoch");
                if (revision == null) throw new IllegalStateException("Missing required property: revision");
                if (suggestions == null) throw new IllegalStateException("Missing required property: suggestions");
                return new NextActionPredictionChangedEventData(epoch, revision, suggestions);
            }
        }
    }
}
