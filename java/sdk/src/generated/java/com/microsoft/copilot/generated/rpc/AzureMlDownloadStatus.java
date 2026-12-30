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
 * Progress and retry facts for one active download.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = AzureMlDownloadStatus.$NullableDeserializer.class)
public record AzureMlDownloadStatus(
    /** Current transfer phase. */
    @JsonProperty("phase") String phase,
    /** Bytes completed across all files. */
    @JsonProperty("completedBytes") Long completedBytes,
    /** Exact bytes expected across all files. */
    @JsonProperty("totalBytes") Long totalBytes,
    /** Next retry attempt, if the transfer is retrying. */
    @JsonProperty("retryAttempt") Long retryAttempt,
    /** Configured retry limit, if the transfer is retrying. */
    @JsonProperty("maxAttempts") Long maxAttempts,
    /** Redacted failure reason, if the transfer is retrying. */
    @JsonProperty("retryReason") String retryReason,
    /** Planned delay before retry, if the transfer is retrying. */
    @JsonProperty("retryDelayMs") Long retryDelayMs,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public AzureMlDownloadStatus { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private final java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
        private String phase;
        private Long completedBytes;
        private Long totalBytes;
        private Long retryAttempt;
        private Long maxAttempts;
        private String retryReason;
        private Long retryDelayMs;

        /**
         * Sets the {@code phase} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder phase(String value) {
            this.phase = value;
            return this;
        }

        /**
         * Sets the {@code completedBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder completedBytes(Long value) {
            this.completedBytes = value;
            return this;
        }

        /**
         * Sets the {@code totalBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder totalBytes(Long value) {
            this.totalBytes = value;
            return this;
        }

        /**
         * Sets the {@code retryAttempt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder retryAttempt(Long value) {
            this.retryAttempt = WireJson.trackNull(this.$explicitNulls, "retryAttempt", value);
            return this;
        }

        /**
         * Sets the {@code maxAttempts} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder maxAttempts(Long value) {
            this.maxAttempts = WireJson.trackNull(this.$explicitNulls, "maxAttempts", value);
            return this;
        }

        /**
         * Sets the {@code retryReason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder retryReason(String value) {
            this.retryReason = WireJson.trackNull(this.$explicitNulls, "retryReason", value);
            return this;
        }

        /**
         * Sets the {@code retryDelayMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder retryDelayMs(Long value) {
            this.retryDelayMs = WireJson.trackNull(this.$explicitNulls, "retryDelayMs", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AzureMlDownloadStatus build() {
            return new AzureMlDownloadStatus(WireJson.required(phase, "phase"), WireJson.required(completedBytes, "completedBytes"), WireJson.required(totalBytes, "totalBytes"), retryAttempt,
                    maxAttempts, retryReason, retryDelayMs, WireJson.explicitNulls($explicitNulls::contains, "retryAttempt", "maxAttempts", "retryReason", "retryDelayMs"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, retryAttempt == null ? "retryAttempt" : null, maxAttempts == null ? "maxAttempts" : null, retryReason == null ? "retryReason" : null,
                retryDelayMs == null ? "retryDelayMs" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<AzureMlDownloadStatus> {
        @Override
        public AzureMlDownloadStatus deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, AzureMlDownloadStatus.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "retryAttempt", "maxAttempts", "retryReason", "retryDelayMs");
            return new AzureMlDownloadStatus(WireJson.readProperty(context, tree, "phase", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "completedBytes", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "totalBytes", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "retryAttempt", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "maxAttempts", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "retryReason", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "retryDelayMs", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), $explicitNulls);
        }
    }
}
