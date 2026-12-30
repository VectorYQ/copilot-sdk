/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: session-events.schema.json

package com.microsoft.copilot.generated;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * Original request-level and effective output format for a provider history boundary, in the session.send responseFormat shape; an absent format is plain text
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ResponsesTextFormat.$NullableDeserializer.class)
public record ResponsesTextFormat(
    /** Original request-level output format, retained while replaying this conversation prefix */
    @JsonProperty("initialFormat") Object initialFormat,
    /** Effective output format selected before this message, independent of the request-level format */
    @JsonProperty("format") Object format,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public ResponsesTextFormat { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private final java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
        private Object initialFormat;
        private Object format;

        /**
         * Sets the {@code initialFormat} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder initialFormat(Object value) {
            this.initialFormat = WireJson.trackNull(this.$explicitNulls, "initialFormat", value);
            return this;
        }

        /**
         * Sets the {@code format} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder format(Object value) {
            this.format = WireJson.trackNull(this.$explicitNulls, "format", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ResponsesTextFormat build() {
            return new ResponsesTextFormat(initialFormat, format, WireJson.explicitNulls($explicitNulls::contains, "initialFormat", "format"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, initialFormat == null ? "initialFormat" : null, format == null ? "format" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ResponsesTextFormat> {
        @Override
        public ResponsesTextFormat deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ResponsesTextFormat.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "initialFormat", "format");
            return new ResponsesTextFormat(WireJson.readProperty(context, tree, "initialFormat", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "format", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}
