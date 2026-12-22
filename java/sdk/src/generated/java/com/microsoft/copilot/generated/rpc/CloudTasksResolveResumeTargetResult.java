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
 * One step of resume-target resolution. Read `kind` before any other field. A caller that rejects a `session` candidate calls again with the matching skip flag or ignored identifier.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record CloudTasksResolveResumeTargetResult(
    /** Outcome: `session` when a session to open matched, `handoff` when the remote session must be handed off, `repo-mismatch` when the remote session belongs to another repository, and `not-found` when nothing matched. */
    @JsonProperty("kind") String kind,
    /** Identifier of the session to open. Present only when `kind` is `session`. */
    @JsonProperty("sessionId") String sessionId,
    /** Where the session candidate came from: `exact-local`, `task-local`, `task-api-local`, or `hosted-remote`. */
    @JsonProperty("sessionSource") String sessionSource,
    /** True when the caller must create a local session that hosts the remote session, instead of resuming a persisted one. */
    @JsonProperty("createLocal") Boolean createLocal,
    /** True when the value resolved to an existing local session, remote session, or known but unresumable task. */
    @JsonProperty("resolvedToExisting") Boolean resolvedToExisting,
    /** Warning to show before the caller hosts the remote session. */
    @JsonProperty("warning") String warning,
    /** Mission Control task identifier for a hosted remote session. */
    @JsonProperty("mcTaskId") String mcTaskId,
    /** Existing Mission Control session identifier for a hosted remote session, when the task already has one. */
    @JsonProperty("existingMcSessionId") String existingMcSessionId,
    /** The remote session record, serialized. Present only when `kind` is `handoff`. It is carried as text because its shape is the service's own. */
    @JsonProperty("metadataJson") String metadataJson,
    /** Repository the remote session expects. Present only when `kind` is `repo-mismatch`. */
    @JsonProperty("expected") String expected,
    /** Repository of the current working directory. Present only when `kind` is `repo-mismatch`. */
    @JsonProperty("current") String current,
    /** Why the cloud lookup produced less than it could have, for logging. It can accompany a successful outcome, so it is not a failure signal. */
    @JsonProperty("diagnostic") String diagnostic,
    /** Human-readable explanation of a failed Mission Control call. Resolution still reports its outcome. */
    @JsonProperty("errorMessage") String errorMessage,
    /** HTTP status code of the failed call, when one was received. */
    @JsonProperty("errorStatusCode") Long errorStatusCode,
    /** Machine-readable classification of the failure, when the service supplied one. Treat an unrecognized value as a generic failure. */
    @JsonProperty("errorKind") String errorKind,
    /** The error body the service returned, preserved verbatim so a host can surface the service's own message. */
    @JsonProperty("errorPayloadJson") String errorPayloadJson
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    CloudTasksResolveResumeTargetResult {}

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
        private String kind;
        private String sessionId;
        private String sessionSource;
        private Boolean createLocal;
        private Boolean resolvedToExisting;
        private String warning;
        private String mcTaskId;
        private String existingMcSessionId;
        private String metadataJson;
        private String expected;
        private String current;
        private String diagnostic;
        private String errorMessage;
        private Long errorStatusCode;
        private String errorKind;
        private String errorPayloadJson;

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder kind(String value) {
            this.kind = value;
            return this;
        }

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code sessionSource} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionSource(String value) {
            this.sessionSource = value;
            return this;
        }

        /**
         * Sets the {@code createLocal} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder createLocal(Boolean value) {
            this.createLocal = value;
            return this;
        }

        /**
         * Sets the {@code resolvedToExisting} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder resolvedToExisting(Boolean value) {
            this.resolvedToExisting = value;
            return this;
        }

        /**
         * Sets the {@code warning} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder warning(String value) {
            this.warning = value;
            return this;
        }

        /**
         * Sets the {@code mcTaskId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder mcTaskId(String value) {
            this.mcTaskId = value;
            return this;
        }

        /**
         * Sets the {@code existingMcSessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder existingMcSessionId(String value) {
            this.existingMcSessionId = value;
            return this;
        }

        /**
         * Sets the {@code metadataJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder metadataJson(String value) {
            this.metadataJson = value;
            return this;
        }

        /**
         * Sets the {@code expected} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder expected(String value) {
            this.expected = value;
            return this;
        }

        /**
         * Sets the {@code current} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder current(String value) {
            this.current = value;
            return this;
        }

        /**
         * Sets the {@code diagnostic} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder diagnostic(String value) {
            this.diagnostic = value;
            return this;
        }

        /**
         * Sets the {@code errorMessage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder errorMessage(String value) {
            this.errorMessage = value;
            return this;
        }

        /**
         * Sets the {@code errorStatusCode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder errorStatusCode(Long value) {
            this.errorStatusCode = value;
            return this;
        }

        /**
         * Sets the {@code errorKind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder errorKind(String value) {
            this.errorKind = value;
            return this;
        }

        /**
         * Sets the {@code errorPayloadJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder errorPayloadJson(String value) {
            this.errorPayloadJson = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CloudTasksResolveResumeTargetResult build() {
            if (kind == null) throw new IllegalStateException("Missing required property: kind");
            if (createLocal == null) throw new IllegalStateException("Missing required property: createLocal");
            if (resolvedToExisting == null) throw new IllegalStateException("Missing required property: resolvedToExisting");
            return new CloudTasksResolveResumeTargetResult(kind, sessionId, sessionSource, createLocal, resolvedToExisting, warning, mcTaskId, existingMcSessionId, metadataJson, expected, current, diagnostic, errorMessage, errorStatusCode, errorKind, errorPayloadJson);
        }
    }
}
