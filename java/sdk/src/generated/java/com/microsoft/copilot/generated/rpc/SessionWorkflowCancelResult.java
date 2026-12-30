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
 * Complete current or terminal workflow run envelope.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionWorkflowCancelResult.$NullableDeserializer.class)
public record SessionWorkflowCancelResult(
    /** Workflow run identifier. */
    @JsonProperty("runId") String runId,
    /** One-based execution attempt represented by this envelope. Absent before the first attempt starts or when returned by an older runtime. */
    @JsonProperty("attempt") Long attempt,
    /** Current or terminal workflow run status. */
    @JsonProperty("status") WorkflowRunStatus status,
    /** Completed workflow result. */
    @JsonProperty("result") Object result,
    /** Error message for an errored run. */
    @JsonProperty("error") String error,
    /** Machine-readable failure details for a halted or errored run. */
    @JsonProperty("failure") Object failure,
    /** Reason for a halted or cancelled run. */
    @JsonProperty("reason") String reason,
    /** Partial journal and progress snapshot for a halted, cancelled, or errored run. */
    @JsonProperty("snapshot") Object snapshot,
    /** Structured pause initiator metadata for a paused attempt. */
    @JsonProperty("pauseInfo") Object pauseInfo,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SessionWorkflowCancelResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String runId;
        private Long attempt;
        private WorkflowRunStatus status;
        private Object result;
        private String error;
        private Object failure;
        private String reason;
        private Object snapshot;
        private Object pauseInfo;

        /**
         * Sets the {@code runId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder runId(String value) {
            this.runId = value;
            return this;
        }

        /**
         * Sets the {@code attempt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder attempt(Long value) {
            this.attempt = value;
            return this;
        }

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder status(WorkflowRunStatus value) {
            this.status = value;
            return this;
        }

        /**
         * Sets the {@code result} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder result(Object value) {
            this.result = WireJson.trackNull(this.$explicitNulls, "result", value);
            return this;
        }

        /**
         * Sets the {@code error} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder error(String value) {
            this.error = value;
            return this;
        }

        /**
         * Sets the {@code failure} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder failure(Object value) {
            this.failure = value;
            return this;
        }

        /**
         * Sets the {@code reason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reason(String value) {
            this.reason = value;
            return this;
        }

        /**
         * Sets the {@code snapshot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder snapshot(Object value) {
            this.snapshot = WireJson.trackNull(this.$explicitNulls, "snapshot", value);
            return this;
        }

        /**
         * Sets the {@code pauseInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder pauseInfo(Object value) {
            this.pauseInfo = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionWorkflowCancelResult build() {
            return new SessionWorkflowCancelResult(WireJson.required(runId, "runId"), attempt, WireJson.required(status, "status"), result, error, failure, reason, snapshot, pauseInfo,
                    WireJson.explicitNulls($explicitNulls::contains, "result", "snapshot"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, result == null ? "result" : null, snapshot == null ? "snapshot" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionWorkflowCancelResult> {
        @Override
        public SessionWorkflowCancelResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionWorkflowCancelResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "result", "snapshot");
            return new SessionWorkflowCancelResult(WireJson.readProperty(context, tree, "runId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "attempt", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "status", new com.fasterxml.jackson.core.type.TypeReference<WorkflowRunStatus>() {}), WireJson.readProperty(context, tree, "result", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "error", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "failure", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "reason", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "snapshot", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "pauseInfo", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}
