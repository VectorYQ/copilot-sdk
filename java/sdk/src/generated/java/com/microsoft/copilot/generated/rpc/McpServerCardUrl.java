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
 * An MCP server card to be retrieved from a URL through the runtime's hardened fetch boundary.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonTypeInfo(use = JsonTypeInfo.Id.NONE)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public record McpServerCardUrl(
    /** Discriminator: the card is URL-backed, and carries no embedded data */
    @JsonProperty("kind") String kind,
    /** Media type the card is expected to conform to. */
    @JsonProperty("mediaType") McpServerCardMediaType mediaType,
    /** Card URL. Retrieved only through the runtime's hardened boundary, with scheme, credential, address-range, redirect, timeout, and response-size controls applied. Never logged. */
    @JsonProperty("url") String url
) implements McpServerCardReference {
    /**
     * Creates this variant positionally and normalizes its discriminator.
     * Use {@link #builder()} for named construction.
     */
    public McpServerCardUrl {
        kind = "url";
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
        private String url;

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
         * Sets the {@code url} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder url(String value) {
            this.url = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpServerCardUrl build() {
            if (mediaType == null) throw new IllegalStateException("Missing required property: mediaType");
            if (url == null) throw new IllegalStateException("Missing required property: url");
            return new McpServerCardUrl("url", mediaType, url);
        }
    }
}
