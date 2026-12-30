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
import java.util.List;

/**
 * A page of workflow runs in durable creation order.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionWorkflowListRunsResult.$NullableDeserializer.class)
public record SessionWorkflowListRunsResult(
    /** Workflow run summaries in durable creation order. */
    @JsonProperty("runs") List<WorkflowRunSummary> runs,
    /** Oldest terminal-run cursor in this page, or null when the terminal window is empty. */
    @JsonProperty("oldestSeq") Long oldestSeq,
    /** Newest terminal-run cursor in this page, or null when the terminal window is empty. */
    @JsonProperty("newestSeq") Long newestSeq,
    /** Whether terminal runs newer than this page exist. */
    @JsonProperty("hasMoreNewer") Boolean hasMoreNewer,
    /** Number of terminal runs older than this page. */
    @JsonProperty("omittedOlder") Long omittedOlder,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SessionWorkflowListRunsResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private List<WorkflowRunSummary> runs;
        private Long oldestSeq;
        private Long newestSeq;
        private Boolean hasMoreNewer;
        private Long omittedOlder;

        /**
         * Sets the {@code runs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder runs(List<WorkflowRunSummary> value) {
            this.runs = value;
            return this;
        }

        /**
         * Sets the {@code oldestSeq} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder oldestSeq(Long value) {
            this.oldestSeq = WireJson.trackNull(this.$explicitNulls, "oldestSeq", value);
            return this;
        }

        /**
         * Sets the {@code newestSeq} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder newestSeq(Long value) {
            this.newestSeq = WireJson.trackNull(this.$explicitNulls, "newestSeq", value);
            return this;
        }

        /**
         * Sets the {@code hasMoreNewer} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder hasMoreNewer(Boolean value) {
            this.hasMoreNewer = value;
            return this;
        }

        /**
         * Sets the {@code omittedOlder} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder omittedOlder(Long value) {
            this.omittedOlder = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionWorkflowListRunsResult build() {
            return new SessionWorkflowListRunsResult(WireJson.required(runs, "runs"), oldestSeq, newestSeq, hasMoreNewer, omittedOlder,
                    WireJson.explicitNulls($explicitNulls::contains, "oldestSeq", "newestSeq"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, oldestSeq == null ? "oldestSeq" : null, newestSeq == null ? "newestSeq" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionWorkflowListRunsResult> {
        @Override
        public SessionWorkflowListRunsResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionWorkflowListRunsResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "oldestSeq", "newestSeq");
            return new SessionWorkflowListRunsResult(WireJson.readProperty(context, tree, "runs", new com.fasterxml.jackson.core.type.TypeReference<List<WorkflowRunSummary>>() {}), WireJson.readProperty(context, tree, "oldestSeq", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "newestSeq", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "hasMoreNewer", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "omittedOlder", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), $explicitNulls);
        }
    }
}
