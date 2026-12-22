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
 * An MCP tool icon descriptor (spec `Icon`).
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record McpToolIcon(
    /** Icon URI: an HTTP(S) URL or a `data:` URI. */
    @JsonProperty("src") String src,
    /** Icon MIME type, when provided. */
    @JsonProperty("mimeType") String mimeType,
    /** Sizes the icon is available at, such as `48x48` or `any`. */
    @JsonProperty("sizes") List<String> sizes,
    /** Theme the icon is designed for, when provided. */
    @JsonProperty("theme") McpToolIconTheme theme
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public McpToolIcon {}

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
        private String src;
        private String mimeType;
        private List<String> sizes;
        private McpToolIconTheme theme;

        /**
         * Sets the {@code src} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder src(String value) {
            this.src = value;
            return this;
        }

        /**
         * Sets the {@code mimeType} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder mimeType(String value) {
            this.mimeType = value;
            return this;
        }

        /**
         * Sets the {@code sizes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sizes(List<String> value) {
            this.sizes = value;
            return this;
        }

        /**
         * Sets the {@code theme} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder theme(McpToolIconTheme value) {
            this.theme = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpToolIcon build() {
            if (src == null) throw new IllegalStateException("Missing required property: src");
            return new McpToolIcon(src, mimeType, sizes, theme);
        }
    }
}
