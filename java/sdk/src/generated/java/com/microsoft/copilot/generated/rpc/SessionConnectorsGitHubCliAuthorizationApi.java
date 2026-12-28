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
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code connectors.gitHubCliAuthorization} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class SessionConnectorsGitHubCliAuthorizationApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionConnectorsGitHubCliAuthorizationApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Starts `gh auth refresh` to add the Connector scopes to the session's current GitHub CLI account. The selection ID must match the session's current credential. The flow belongs to this connection, and closing the connection abandons it.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ConnectorGitHubCliAuthorizationBegun> begin(SessionConnectorsGitHubCliAuthorizationBeginParams params) {
        return caller.invoke("session.connectors.gitHubCliAuthorization.begin", RpcMapper.sessionParams(params, this.sessionId), ConnectorGitHubCliAuthorizationBegun.class);
    }

    /**
     * Reads the GitHub CLI instructions written so far. The output can contain a one-time code.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ConnectorGitHubCliAuthorizationOutput> readOutput(SessionConnectorsGitHubCliAuthorizationReadOutputParams params) {
        return caller.invoke("session.connectors.gitHubCliAuthorization.readOutput", RpcMapper.sessionParams(params, this.sessionId), ConnectorGitHubCliAuthorizationOutput.class);
    }

    /**
     * Waits for GitHub CLI authorization to finish and verifies that gh still uses the original account. Returns the refreshed credential-source selection and credential-free identity. It does not change the session credential.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionAuthState> complete(SessionConnectorsGitHubCliAuthorizationCompleteParams params) {
        return caller.invoke("session.connectors.gitHubCliAuthorization.complete", RpcMapper.sessionParams(params, this.sessionId), SessionAuthState.class);
    }

    /**
     * Applies the verified GitHub CLI credential to the session. The flow ends when this succeeds.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> apply(SessionConnectorsGitHubCliAuthorizationApplyParams params) {
        return caller.invoke("session.connectors.gitHubCliAuthorization.apply", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Requests cancellation of a running GitHub CLI authorization. Call abandon to end the flow.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> cancel(SessionConnectorsGitHubCliAuthorizationCancelParams params) {
        return caller.invoke("session.connectors.gitHubCliAuthorization.cancel", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Ends the flow without applying it. When gh already rotated the credential, restores the session's previous credential if possible. Returns the credential the session was left on after an abandoned or failed apply, or null.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @return a future that completes with the {@code SessionAuthState} value,
     *     or {@code null} when the result is absent. Callers must handle the
     *     {@code null} completion value.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionAuthState> abandon(SessionConnectorsGitHubCliAuthorizationAbandonParams params) {
        return caller.invoke("session.connectors.gitHubCliAuthorization.abandon", RpcMapper.sessionParams(params, this.sessionId), SessionAuthState.class);
    }

}

/**
 * A started GitHub CLI scope expansion.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ConnectorGitHubCliAuthorizationBegun(
    /** Opaque flow ID, owned by the session and the connection that started it. */
    @JsonProperty("flowId") String flowId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String flowId;

        /**
         * Sets the {@code flowId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder flowId(String value) {
            this.flowId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ConnectorGitHubCliAuthorizationBegun build() {
            return new ConnectorGitHubCliAuthorizationBegun(WireJson.required(flowId, "flowId"));
        }
    }
}

/**
 * Transient GitHub CLI instructions.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ConnectorGitHubCliAuthorizationOutput(
    /** Output gh has written so far. It can contain a one-time code; do not persist or log it. */
    @JsonProperty("output") String output
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String output;

        /**
         * Sets the {@code output} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder output(String value) {
            this.output = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ConnectorGitHubCliAuthorizationOutput build() {
            return new ConnectorGitHubCliAuthorizationOutput(WireJson.required(output, "output"));
        }
    }
}

/**
 * Identifies one GitHub CLI scope expansion.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionConnectorsGitHubCliAuthorizationAbandonParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Flow ID returned by begin. */
    @JsonProperty("flowId") String flowId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String sessionId;
        private String flowId;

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
         * Sets the {@code flowId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder flowId(String value) {
            this.flowId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionConnectorsGitHubCliAuthorizationAbandonParams build() {
            return new SessionConnectorsGitHubCliAuthorizationAbandonParams(sessionId, WireJson.required(flowId, "flowId"));
        }
    }
}

/**
 * Identifies one GitHub CLI scope expansion.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionConnectorsGitHubCliAuthorizationApplyParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Flow ID returned by begin. */
    @JsonProperty("flowId") String flowId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String sessionId;
        private String flowId;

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
         * Sets the {@code flowId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder flowId(String value) {
            this.flowId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionConnectorsGitHubCliAuthorizationApplyParams build() {
            return new SessionConnectorsGitHubCliAuthorizationApplyParams(sessionId, WireJson.required(flowId, "flowId"));
        }
    }
}

/**
 * Starts GitHub CLI scope expansion for the session's current GitHub CLI account.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionConnectorsGitHubCliAuthorizationBeginParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Opaque selection ID of the session's current credential. The flow fails when the session uses another credential. */
    @JsonProperty("selectionId") String selectionId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String sessionId;
        private String selectionId;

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
         * Sets the {@code selectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder selectionId(String value) {
            this.selectionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionConnectorsGitHubCliAuthorizationBeginParams build() {
            return new SessionConnectorsGitHubCliAuthorizationBeginParams(sessionId, WireJson.required(selectionId, "selectionId"));
        }
    }
}

/**
 * Identifies one GitHub CLI scope expansion.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionConnectorsGitHubCliAuthorizationCancelParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Flow ID returned by begin. */
    @JsonProperty("flowId") String flowId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String sessionId;
        private String flowId;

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
         * Sets the {@code flowId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder flowId(String value) {
            this.flowId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionConnectorsGitHubCliAuthorizationCancelParams build() {
            return new SessionConnectorsGitHubCliAuthorizationCancelParams(sessionId, WireJson.required(flowId, "flowId"));
        }
    }
}

/**
 * Identifies one GitHub CLI scope expansion.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionConnectorsGitHubCliAuthorizationCompleteParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Flow ID returned by begin. */
    @JsonProperty("flowId") String flowId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String sessionId;
        private String flowId;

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
         * Sets the {@code flowId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder flowId(String value) {
            this.flowId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionConnectorsGitHubCliAuthorizationCompleteParams build() {
            return new SessionConnectorsGitHubCliAuthorizationCompleteParams(sessionId, WireJson.required(flowId, "flowId"));
        }
    }
}

/**
 * Identifies one GitHub CLI scope expansion.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionConnectorsGitHubCliAuthorizationReadOutputParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Flow ID returned by begin. */
    @JsonProperty("flowId") String flowId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String sessionId;
        private String flowId;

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
         * Sets the {@code flowId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder flowId(String value) {
            this.flowId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionConnectorsGitHubCliAuthorizationReadOutputParams build() {
            return new SessionConnectorsGitHubCliAuthorizationReadOutputParams(sessionId, WireJson.required(flowId, "flowId"));
        }
    }
}
