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
 * API methods for the {@code sandbox} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionSandboxApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionSandboxApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Returns whether managed policy requires sandbox enforcement and whether an enforcement failure has permanently blocked the session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionSandboxGetEnforcementStatusResult> getEnforcementStatus() {
        return caller.invoke("session.sandbox.getEnforcementStatus", java.util.Map.of("sessionId", this.sessionId), SessionSandboxGetEnforcementStatusResult.class);
    }

    /**
     * Reads this runtime's cached enforcement latch without contacting a remote owner or probing a sandbox backend. Hosts use this to answer owner-status callbacks without re-entering the remote status request.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SandboxEnforcementStatus> getCachedEnforcementStatus() {
        return caller.invoke("session.sandbox.getCachedEnforcementStatus", java.util.Map.of("sessionId", this.sessionId), SandboxEnforcementStatus.class);
    }

    /**
     * Reads authoritative effective sandbox policy, source attribution and temporary choices for one live session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionSandboxGetStateResult> getState() {
        return caller.invoke("session.sandbox.getState", java.util.Map.of("sessionId", this.sessionId), SessionSandboxGetStateResult.class);
    }

    /**
     * Registers the live session's configured sandbox credentials with the runtime's process secret filter. Resolves credentials inside the runtime and returns no secret values. Local hosts call this after sandbox option updates so later logs redact the current proxy credentials.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> registerProxySecrets() {
        return caller.invoke("session.sandbox.registerProxySecrets", java.util.Map.of("sessionId", this.sessionId), Void.class);
    }

    /**
     * Clears temporary sandbox choices for one session and adopts the supplied preference under the current managed policy.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionSandboxResetSessionChoicesResult> resetSessionChoices(SessionSandboxResetSessionChoicesParams params) {
        return caller.invoke("session.sandbox.resetSessionChoices", RpcMapper.sessionParams(params, this.sessionId), SessionSandboxResetSessionChoicesResult.class);
    }

    /**
     * Invokes a closed sandbox operation through the session's original authenticated attachment or AHP owner. Requires a trusted in-process host and a matching runtime-owned session binding. Never falls back to the local presentation session.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SandboxInvokeOwnedResult> invokeOwned(SessionSandboxInvokeOwnedParams params) {
        return caller.invoke("session.sandbox.invokeOwned", RpcMapper.sessionParams(params, this.sessionId), SandboxInvokeOwnedResult.class);
    }

    /**
     * Lists possible secret-bearing environment variables available to new sandboxed shells that are not already covered by credential masking. Uses local name rules and known-provider host suggestions, never returns secret values, and changes no settings or network permissions. Returns no suggestions while the session is not sandboxed.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionSandboxGetCredentialSuggestionsResult> getCredentialSuggestions() {
        return caller.invoke("session.sandbox.getCredentialSuggestions", java.util.Map.of("sessionId", this.sessionId), SessionSandboxGetCredentialSuggestionsResult.class);
    }

    /**
     * Disables sandboxing for the remainder of the current session and approves the referenced pending sandbox-bypass permission request. The request is rejected unless the exact request is still pending and the effective sandbox policy permits bypass.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionSandboxDisableForSessionResult> disableForSession(SessionSandboxDisableForSessionParams params) {
        return caller.invoke("session.sandbox.disableForSession", RpcMapper.sessionParams(params, this.sessionId), SessionSandboxDisableForSessionResult.class);
    }

    /**
     * Adds the path offered by a pending sandbox escalation permission request's sandboxPathGrant to the session's sandbox policy and approves the request, so the blocked operation re-runs inside the sandbox rather than outside it. The request is rejected unless the exact request is still pending, carries a sandboxPathGrant, and the grant still takes effect under the current managed policy. Does not persist the path; hosts that store sandbox settings save it themselves. To accept the grant without re-running a blocked shell command, use session.sandbox.grantPathWithoutRerunForRequest.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionSandboxGrantPathForRequestResult> grantPathForRequest(SessionSandboxGrantPathForRequestParams params) {
        return caller.invoke("session.sandbox.grantPathForRequest", RpcMapper.sessionParams(params, this.sessionId), SessionSandboxGrantPathForRequestResult.class);
    }

    /**
     * Like session.sandbox.grantPathForRequest, adds the path offered by a pending sandbox escalation permission request's sandboxPathGrant to the session's sandbox policy and approves the request, but does not re-run the blocked shell command: the tool returns the blocked run's result to the agent with a note saying what was granted, so steps that run already completed are not repeated. Offer it when the request's sandboxPathGrant has rerunMayRepeatSideEffects. Only shell command requests are accepted. Runtimes that predate this method reject it as method-not-found and leave the request pending, so a host never gets a re-run it did not ask for. The request is rejected unless the exact request is still pending, carries a sandboxPathGrant, and the grant still takes effect under the current managed policy. Does not persist the path; hosts that store sandbox settings save it themselves.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionSandboxGrantPathWithoutRerunForRequestResult> grantPathWithoutRerunForRequest(SessionSandboxGrantPathWithoutRerunForRequestParams params) {
        return caller.invoke("session.sandbox.grantPathWithoutRerunForRequest", RpcMapper.sessionParams(params, this.sessionId), SessionSandboxGrantPathWithoutRerunForRequestResult.class);
    }

    /**
     * Checks fresh sandbox admission against the session's existing enforcement owner.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> ensureEnforcementAvailable() {
        return caller.invoke("session.sandbox.ensureEnforcementAvailable", java.util.Map.of("sessionId", this.sessionId), Void.class);
    }

    /**
     * Resolves endpoint-specific egress under the session sandbox and retains the original proxy lease.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionSandboxGetRemoteMcpEgressResult> getRemoteMcpEgress(SessionSandboxGetRemoteMcpEgressParams params) {
        return caller.invoke("session.sandbox.getRemoteMcpEgress", RpcMapper.sessionParams(params, this.sessionId), SessionSandboxGetRemoteMcpEgressResult.class);
    }

}

/**
 * Existing result of the sandbox operation on its original transport owner.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxInvokeOwnedResult(
    /** Operation-specific result, including null for operations without a value. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("value") Object value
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
        private Object value;
        private boolean $presence0;

        /**
         * Sets the {@code value} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder value(Object value) {
            this.value = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxInvokeOwnedResult build() {
            return new SandboxInvokeOwnedResult(WireJson.required(value, "value", $presence0));
        }
    }
}

/**
 * Request for an admitted host to use its original remote sandbox owner.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionSandboxInvokeOwnedParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Transport selector; runtime authority and bindings still govern access. */
    @JsonProperty("owner") Object owner,
    /** Typed operation and its existing request parameters. */
    @JsonProperty("operation") Object operation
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
        private Object owner;
        private Object operation;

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
         * Sets the {@code owner} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder owner(Object value) {
            this.owner = value;
            return this;
        }

        /**
         * Sets the {@code operation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder operation(Object value) {
            this.operation = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionSandboxInvokeOwnedParams build() {
            return new SessionSandboxInvokeOwnedParams(sessionId, WireJson.required(owner, "owner"), WireJson.required(operation, "operation"));
        }
    }
}
