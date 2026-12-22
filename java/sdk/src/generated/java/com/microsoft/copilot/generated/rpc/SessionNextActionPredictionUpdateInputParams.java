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
 * The state of one of the client's inputs, keyed by connection and `inputId`; debounce updates to about 0.4 s.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SessionNextActionPredictionUpdateInputParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** The client's name for the input box. */
    @JsonProperty("inputId") String inputId,
    /** Bumped on every change; an older version never overwrites a newer one. */
    @JsonProperty("version") Long version,
    /** For a question's answer box, the pending request's ID; absent for the chat composer. */
    @JsonProperty("requestId") String requestId,
    /** For a question's answer box, its form field or the request's only question. */
    @JsonProperty("questionId") String questionId,
    /** The input's text; omit it only for a secret field. */
    @JsonProperty("text") String text,
    /** In characters; zero reports the input empty. */
    @JsonProperty("length") Long length,
    /** Whether the input has focus. */
    @JsonProperty("focused") Boolean focused
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SessionNextActionPredictionUpdateInputParams {}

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
        private String inputId;
        private Long version;
        private String requestId;
        private String questionId;
        private String text;
        private Long length;
        private Boolean focused;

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
         * Sets the {@code inputId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder inputId(String value) {
            this.inputId = value;
            return this;
        }

        /**
         * Sets the {@code version} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder version(Long value) {
            this.version = value;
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
         * Sets the {@code questionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder questionId(String value) {
            this.questionId = value;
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
         * Sets the {@code length} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder length(Long value) {
            this.length = value;
            return this;
        }

        /**
         * Sets the {@code focused} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder focused(Boolean value) {
            this.focused = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionNextActionPredictionUpdateInputParams build() {
            if (inputId == null) throw new IllegalStateException("Missing required property: inputId");
            if (version == null) throw new IllegalStateException("Missing required property: version");
            if (length == null) throw new IllegalStateException("Missing required property: length");
            if (focused == null) throw new IllegalStateException("Missing required property: focused");
            return new SessionNextActionPredictionUpdateInputParams(sessionId, inputId, version, requestId, questionId, text, length, focused);
        }
    }
}
