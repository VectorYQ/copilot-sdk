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
 * Wire-only per-invocation workflow resource ceiling overrides.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = WorkflowRunLimits.$NullableDeserializer.class)
public record WorkflowRunLimits(
    /** Maximum number of workflow subagents that may run concurrently. */
    @JsonProperty("maxConcurrentSubagents") Long maxConcurrentSubagents,
    /** Maximum total number of workflow subagents that may be admitted. */
    @JsonProperty("maxTotalSubagents") Long maxTotalSubagents,
    /** Maximum accumulated active-execution time in seconds. Active execution includes the entire extension body, subprocess waits, queued-agent waits, and sleeps; time between resumed attempts is not counted. */
    @JsonProperty("timeoutSeconds") Double timeoutSeconds,
    /** Maximum AI credits consumed by workflow subagents and their descendants. The post-paid ceiling is soft: parallel turns can settle beyond it before the run stops. */
    @JsonProperty("maxAiCredits") Double maxAiCredits,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public WorkflowRunLimits { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Long maxConcurrentSubagents;
        private Long maxTotalSubagents;
        private Double timeoutSeconds;
        private Double maxAiCredits;

        /**
         * Sets the {@code maxConcurrentSubagents} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder maxConcurrentSubagents(Long value) {
            this.maxConcurrentSubagents = WireJson.trackNull(this.$explicitNulls, "maxConcurrentSubagents", value);
            return this;
        }

        /**
         * Sets the {@code maxTotalSubagents} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder maxTotalSubagents(Long value) {
            this.maxTotalSubagents = WireJson.trackNull(this.$explicitNulls, "maxTotalSubagents", value);
            return this;
        }

        /**
         * Sets the {@code timeoutSeconds} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder timeoutSeconds(Double value) {
            this.timeoutSeconds = WireJson.trackNull(this.$explicitNulls, "timeoutSeconds", value);
            return this;
        }

        /**
         * Sets the {@code maxAiCredits} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder maxAiCredits(Double value) {
            this.maxAiCredits = WireJson.trackNull(this.$explicitNulls, "maxAiCredits", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public WorkflowRunLimits build() {
            return new WorkflowRunLimits(maxConcurrentSubagents, maxTotalSubagents, timeoutSeconds, maxAiCredits,
                    WireJson.explicitNulls($explicitNulls::contains, "maxConcurrentSubagents", "maxTotalSubagents", "timeoutSeconds", "maxAiCredits"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, maxConcurrentSubagents == null ? "maxConcurrentSubagents" : null, maxTotalSubagents == null ? "maxTotalSubagents" : null,
                timeoutSeconds == null ? "timeoutSeconds" : null, maxAiCredits == null ? "maxAiCredits" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<WorkflowRunLimits> {
        @Override
        public WorkflowRunLimits deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, WorkflowRunLimits.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "maxConcurrentSubagents", "maxTotalSubagents", "timeoutSeconds", "maxAiCredits");
            return new WorkflowRunLimits(WireJson.readProperty(context, tree, "maxConcurrentSubagents", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "maxTotalSubagents", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "timeoutSeconds", new com.fasterxml.jackson.core.type.TypeReference<Double>() {}), WireJson.readProperty(context, tree, "maxAiCredits", new com.fasterxml.jackson.core.type.TypeReference<Double>() {}), $explicitNulls);
        }
    }
}
