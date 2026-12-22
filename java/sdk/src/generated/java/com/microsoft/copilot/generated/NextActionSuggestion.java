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
 * One open Next Action Prediction suggestion: the user's next message (`reply`) or a correction for the running agent (`steer`).
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record NextActionSuggestion(
    /** Pass this ID to `nextActionPrediction.reportInteraction`; ordinary send and answer APIs need no prediction fields. */
    @JsonProperty("id") String id,
    /** Whether it is a reply or a steer. */
    @JsonProperty("kind") NextActionSuggestionKind kind,
    /** The message exactly as it would be sent. */
    @JsonProperty("text") String text,
    /** For a reply to a pending question, a suggested answer to each of its questions. */
    @JsonProperty("answers") NextActionSuggestionAnswers answers,
    /** For a suggestion made while the user typed, the input text it continues. */
    @JsonProperty("continues") NextActionSuggestionContinues continues,
    /** True when the runtime already applied it in autopilot mode, so there is nothing to take. */
    @JsonProperty("applied") Boolean applied,
    /** For a steer, true when it relays someone else's instructions; show it with a warning. */
    @JsonProperty("externalInstruction") Boolean externalInstruction
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public NextActionSuggestion {}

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
        private String id;
        private NextActionSuggestionKind kind;
        private String text;
        private NextActionSuggestionAnswers answers;
        private NextActionSuggestionContinues continues;
        private Boolean applied;
        private Boolean externalInstruction;

        /**
         * Sets the {@code id} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder id(String value) {
            this.id = value;
            return this;
        }

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder kind(NextActionSuggestionKind value) {
            this.kind = value;
            return this;
        }

        /**
         * Sets the {@code text} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder text(String value) {
            this.text = value;
            return this;
        }

        /**
         * Sets the {@code answers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder answers(NextActionSuggestionAnswers value) {
            this.answers = value;
            return this;
        }

        /**
         * Sets the {@code continues} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder continues(NextActionSuggestionContinues value) {
            this.continues = value;
            return this;
        }

        /**
         * Sets the {@code applied} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder applied(Boolean value) {
            this.applied = value;
            return this;
        }

        /**
         * Sets the {@code externalInstruction} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder externalInstruction(Boolean value) {
            this.externalInstruction = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public NextActionSuggestion build() {
            if (id == null) throw new IllegalStateException("Missing required property: id");
            if (kind == null) throw new IllegalStateException("Missing required property: kind");
            if (text == null) throw new IllegalStateException("Missing required property: text");
            return new NextActionSuggestion(id, kind, text, answers, continues, applied, externalInstruction);
        }
    }
}
