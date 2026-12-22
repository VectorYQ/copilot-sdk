/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import java.util.List;

/**
 * Parsing or MCP configuration materialization failed.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AgentsParseMarkdownResultError extends AgentsParseMarkdownResult {

    @JsonProperty("kind")
    private final String kind = "error";

    @Override
    public String getKind() { return kind; }

    /** Empty on failure, matching the parser's legacy result. */
    @JsonProperty("warnings")
    private List<String> warnings;

    /** The complete error message, including all validation issues. */
    @JsonProperty("message")
    private String message;

    public List<String> getWarnings() { return warnings; }
    public void setWarnings(List<String> warnings) { this.warnings = warnings; }

    public String getMessage() { return message; }
    public void setMessage(String message) { this.message = message; }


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
        private List<String> warnings;
        private String message;

        /**
         * Sets the {@code warnings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder warnings(List<String> value) {
            this.warnings = value;
            return this;
        }

        /**
         * Sets the {@code message} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder message(String value) {
            this.message = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentsParseMarkdownResultError build() {
            if (warnings == null) throw new IllegalStateException("Missing required property: warnings");
            if (message == null) throw new IllegalStateException("Missing required property: message");
            AgentsParseMarkdownResultError instance = new AgentsParseMarkdownResultError();
            instance.setWarnings(warnings);
            instance.setMessage(message);
            return instance;
        }
    }
}
