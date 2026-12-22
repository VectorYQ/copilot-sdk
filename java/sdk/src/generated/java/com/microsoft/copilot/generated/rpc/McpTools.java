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
import java.util.Map;

/**
 * An MCP tool descriptor (spec `Tool`): name and optional title, description, input and output schemas, annotations, icons and metadata, plus normalized MCP Apps discovery metadata. Server-provided fields outside the standard descriptor shape are exposed under `additionalProperties`.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record McpTools(
    /** Tool name. */
    @JsonProperty("name") String name,
    /** Human-readable display title, when provided. For display, prefer `title`, then `annotations.title`, then `name`. */
    @JsonProperty("title") String title,
    /** Tool description, when provided. */
    @JsonProperty("description") String description,
    /** JSON Schema object describing the tool's input parameters. */
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("inputSchema") Map<String, Object> inputSchema,
    /** JSON Schema object describing the tool's structured output, when provided. */
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("outputSchema") Map<String, Object> outputSchema,
    /** Behavior hints advertised by the server, when provided. */
    @JsonProperty("annotations") McpToolAnnotations annotations,
    /** Icons associated with this tool, when provided. */
    @JsonProperty("icons") List<McpToolIcon> icons,
    /** Tool-level metadata (`_meta`), when provided. */
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("_meta") Map<String, Object> meta,
    /** Normalized MCP Apps discovery metadata. An empty object indicates that a valid `_meta.ui` block was present without recognized fields. */
    @JsonProperty("ui") McpToolUi ui,
    /** Server-provided non-standard descriptor fields preserved from the MCP response. */
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("additionalProperties") Map<String, Object> additionalProperties
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public McpTools {}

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
        private String name;
        private String title;
        private String description;
        private Map<String, Object> inputSchema;
        private Map<String, Object> outputSchema;
        private McpToolAnnotations annotations;
        private List<McpToolIcon> icons;
        private Map<String, Object> meta;
        private McpToolUi ui;
        private Map<String, Object> additionalProperties;

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder name(String value) {
            this.name = value;
            return this;
        }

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
         * Sets the {@code description} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder description(String value) {
            this.description = value;
            return this;
        }

        /**
         * Sets the {@code inputSchema} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder inputSchema(Map<String, Object> value) {
            this.inputSchema = value;
            return this;
        }

        /**
         * Sets the {@code outputSchema} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder outputSchema(Map<String, Object> value) {
            this.outputSchema = value;
            return this;
        }

        /**
         * Sets the {@code annotations} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder annotations(McpToolAnnotations value) {
            this.annotations = value;
            return this;
        }

        /**
         * Sets the {@code icons} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder icons(List<McpToolIcon> value) {
            this.icons = value;
            return this;
        }

        /**
         * Sets the {@code _meta} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder meta(Map<String, Object> value) {
            this.meta = value;
            return this;
        }

        /**
         * Sets the {@code ui} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ui(McpToolUi value) {
            this.ui = value;
            return this;
        }

        /**
         * Sets the {@code additionalProperties} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder additionalProperties(Map<String, Object> value) {
            this.additionalProperties = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpTools build() {
            if (name == null) throw new IllegalStateException("Missing required property: name");
            return new McpTools(name, title, description, inputSchema, outputSchema, annotations, icons, meta, ui, additionalProperties);
        }
    }
}
