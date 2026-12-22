/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.fasterxml.jackson.annotation.JsonTypeInfo;

/**
 * An MCP server card supplied inline as an inert document.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonTypeInfo(use = JsonTypeInfo.Id.NONE)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public record McpServerCardEmbedded(
    /** Discriminator: the card is embedded, and carries no URL */
    @JsonProperty("kind") String kind,
    /** Media type the card is expected to conform to. */
    @JsonProperty("mediaType") McpServerCardMediaType mediaType,
    /** The card document verbatim, treated as inert untrusted bytes. The runtime parses and validates it; the host is not expected to interpret it. Never logged. */
    @JsonProperty("data") String data
) implements McpServerCardReference {
    /**
     * Creates this variant positionally and normalizes its discriminator.
     * Use {@link #builder()} for named construction.
     */
    public McpServerCardEmbedded {
        kind = "embedded";
    }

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
        private McpServerCardMediaType mediaType;
        private String data;

        /**
         * Sets the {@code mediaType} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder mediaType(McpServerCardMediaType value) {
            this.mediaType = value;
            return this;
        }

        /**
         * Sets the {@code data} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder data(String value) {
            this.data = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpServerCardEmbedded build() {
            if (mediaType == null) throw new IllegalStateException("Missing required property: mediaType");
            if (data == null) throw new IllegalStateException("Missing required property: data");
            return new McpServerCardEmbedded("embedded", mediaType, data);
        }
    }
}
