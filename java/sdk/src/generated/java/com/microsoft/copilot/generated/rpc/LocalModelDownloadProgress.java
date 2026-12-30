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
 * Current transfer progress.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = LocalModelDownloadProgress.$NullableDeserializer.class)
public record LocalModelDownloadProgress(
    /** Bytes received so far. */
    @JsonProperty("receivedBytes") Double receivedBytes,
    /** Total transfer bytes, when known. */
    @JsonProperty("totalBytes") Double totalBytes,
    /** Inference engine installation, when applicable. */
    @JsonProperty("stage") String stage,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public LocalModelDownloadProgress { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Double receivedBytes;
        private Double totalBytes;
        private String stage;

        /**
         * Sets the {@code receivedBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder receivedBytes(Double value) {
            this.receivedBytes = value;
            return this;
        }

        /**
         * Sets the {@code totalBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder totalBytes(Double value) {
            this.totalBytes = WireJson.trackNull(this.$explicitNulls, "totalBytes", value);
            return this;
        }

        /**
         * Sets the {@code stage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder stage(String value) {
            this.stage = WireJson.trackNull(this.$explicitNulls, "stage", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public LocalModelDownloadProgress build() {
            return new LocalModelDownloadProgress(WireJson.required(receivedBytes, "receivedBytes"), totalBytes, stage, WireJson.explicitNulls($explicitNulls::contains, "totalBytes", "stage"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, totalBytes == null ? "totalBytes" : null, stage == null ? "stage" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<LocalModelDownloadProgress> {
        @Override
        public LocalModelDownloadProgress deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, LocalModelDownloadProgress.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "totalBytes", "stage");
            return new LocalModelDownloadProgress(WireJson.readProperty(context, tree, "receivedBytes", new com.fasterxml.jackson.core.type.TypeReference<Double>() {}), WireJson.readProperty(context, tree, "totalBytes", new com.fasterxml.jackson.core.type.TypeReference<Double>() {}), WireJson.readProperty(context, tree, "stage", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}
