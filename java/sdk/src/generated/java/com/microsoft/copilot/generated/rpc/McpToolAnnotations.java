/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * Standard MCP tool annotations (spec `ToolAnnotations`). These are untrusted hints from the server.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record McpToolAnnotations(
    /** Human-readable title for the tool. */
    @JsonProperty("title") String title,
    /** If true, the tool does not modify its environment. Defaults to false when absent. */
    @JsonProperty("readOnlyHint") Boolean readOnlyHint,
    /** If true, the tool may perform destructive updates; if false, only additive updates. Meaningful only when `readOnlyHint` is false. Defaults to true when absent. */
    @JsonProperty("destructiveHint") Boolean destructiveHint,
    /** If true, repeated calls with the same arguments have no additional effect. Meaningful only when `readOnlyHint` is false. Defaults to false when absent. */
    @JsonProperty("idempotentHint") Boolean idempotentHint,
    /** If true, the tool may interact with an open world of external entities; if false, its domain is closed. Defaults to true when absent. */
    @JsonProperty("openWorldHint") Boolean openWorldHint
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public McpToolAnnotations {}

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
        private String title;
        private Boolean readOnlyHint;
        private Boolean destructiveHint;
        private Boolean idempotentHint;
        private Boolean openWorldHint;

        /**
         * Sets the {@code title} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder title(String value) {
            this.title = value;
            return this;
        }

        /**
         * Sets the {@code readOnlyHint} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder readOnlyHint(Boolean value) {
            this.readOnlyHint = value;
            return this;
        }

        /**
         * Sets the {@code destructiveHint} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder destructiveHint(Boolean value) {
            this.destructiveHint = value;
            return this;
        }

        /**
         * Sets the {@code idempotentHint} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder idempotentHint(Boolean value) {
            this.idempotentHint = value;
            return this;
        }

        /**
         * Sets the {@code openWorldHint} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder openWorldHint(Boolean value) {
            this.openWorldHint = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpToolAnnotations build() {
            return new McpToolAnnotations(title, readOnlyHint, destructiveHint, idempotentHint, openWorldHint);
        }
    }
}
