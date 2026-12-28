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
 * API methods for the {@code permissions} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionPermissionsApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** API methods for the {@code permissions.additionalDirectories} sub-namespace. */
    public final SessionPermissionsAdditionalDirectoriesApi additionalDirectories;
    /** API methods for the {@code permissions.paths} sub-namespace. */
    public final SessionPermissionsPathsApi paths;
    /** API methods for the {@code permissions.locations} sub-namespace. */
    public final SessionPermissionsLocationsApi locations;
    /** API methods for the {@code permissions.folderTrust} sub-namespace. */
    public final SessionPermissionsFolderTrustApi folderTrust;
    /** API methods for the {@code permissions.urls} sub-namespace. */
    public final SessionPermissionsUrlsApi urls;

    /** @param caller the RPC transport function */
    SessionPermissionsApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
        this.additionalDirectories = new SessionPermissionsAdditionalDirectoriesApi(caller, sessionId);
        this.paths = new SessionPermissionsPathsApi(caller, sessionId);
        this.locations = new SessionPermissionsLocationsApi(caller, sessionId);
        this.folderTrust = new SessionPermissionsFolderTrustApi(caller, sessionId);
        this.urls = new SessionPermissionsUrlsApi(caller, sessionId);
    }

    /**
     * Replaces selected session permission fields, including rules, paths, URLs, exclusions, allow-all flags, user-authored judge instructions, bounded host-supplied advisory judge context, owner-authenticated session authority, host-bound targets, delegated user messages, typed ephemeral authority grants, and the owner's host-policy declaration for its own tools.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsConfigureResult> configure(SessionPermissionsConfigureParams params) {
        return caller.invoke("session.permissions.configure", RpcMapper.sessionParams(params, this.sessionId), SessionPermissionsConfigureResult.class);
    }

    /**
     * Provides a decision for a pending tool permission request.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsHandlePendingPermissionRequestResult> handlePendingPermissionRequest(SessionPermissionsHandlePendingPermissionRequestParams params) {
        return caller.invoke("session.permissions.handlePendingPermissionRequest", RpcMapper.sessionParams(params, this.sessionId), SessionPermissionsHandlePendingPermissionRequestResult.class);
    }

    /**
     * Reconstructs the set of pending tool permission requests from the session's event history.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsPendingRequestsResult> pendingRequests() {
        return caller.invoke("session.permissions.pendingRequests", java.util.Map.of("sessionId", this.sessionId), SessionPermissionsPendingRequestsResult.class);
    }

    /**
     * Enables or disables automatic approval of tool permission requests for the session.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsSetApproveAllResult> setApproveAll(SessionPermissionsSetApproveAllParams params) {
        return caller.invoke("session.permissions.setApproveAll", RpcMapper.sessionParams(params, this.sessionId), SessionPermissionsSetApproveAllResult.class);
    }

    /**
     * Sets the permission mode for the session. `manual` follows the normal approval flow, `assisted` attaches LLM safety recommendations, and `allow-all` automatically approves permission requests. The result returns the authoritative post-mutation mode so callers can update local state without racing the `session.permissions_changed` notification.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsSetModeResult> setMode(SessionPermissionsSetModeParams params) {
        return caller.invoke("session.permissions.setMode", RpcMapper.sessionParams(params, this.sessionId), SessionPermissionsSetModeResult.class);
    }

    /**
     * Returns the current permission mode for the session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsGetModeResult> getMode() {
        return caller.invoke("session.permissions.getMode", java.util.Map.of("sessionId", this.sessionId), SessionPermissionsGetModeResult.class);
    }

    /**
     * Returns the approval modes currently available under the session's feature and managed permission policy. This read does not change permissions; mutations must still check their authoritative result because policy may change.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsGetCapabilitiesResult> getCapabilities() {
        return caller.invoke("session.permissions.getCapabilities", java.util.Map.of("sessionId", this.sessionId), SessionPermissionsGetCapabilitiesResult.class);
    }

    /**
     * Adds or removes session-scoped or location-scoped permission rules.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsModifyRulesResult> modifyRules(SessionPermissionsModifyRulesParams params) {
        return caller.invoke("session.permissions.modifyRules", RpcMapper.sessionParams(params, this.sessionId), SessionPermissionsModifyRulesResult.class);
    }

    /**
     * Reads effective escalation and the original launch baseline from the session permission owner.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsGetAllowAllResult> getAllowAll() {
        return caller.invoke("session.permissions.getAllowAll", java.util.Map.of("sessionId", this.sessionId), SessionPermissionsGetAllowAllResult.class);
    }

    /**
     * Checks standing MCP sampling approval against the session's live permission policy. Conditional sandbox-only blanket approval does not preapprove sampling; explicit server and wildcard sampling grants remain effective.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsCheckSamplingApprovalResult> checkSamplingApproval(SessionPermissionsCheckSamplingApprovalParams params) {
        return caller.invoke("session.permissions.checkSamplingApproval", RpcMapper.sessionParams(params, this.sessionId), SessionPermissionsCheckSamplingApprovalResult.class);
    }

    /**
     * Checks whether the session's current managed policy requires review of a permission request.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Boolean> managedReviewRequired(SessionPermissionsManagedReviewRequiredParams params) {
        return caller.invoke("session.permissions.managedReviewRequired", RpcMapper.sessionParams(params, this.sessionId), Boolean.class);
    }

    /**
     * Re-checks a permission request against the session's current managed rules after an approval, so an approval can clear a managed ask gate but never a managed deny.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<PermissionsEvaluateManagedDenialResult> evaluateManagedDenial(SessionPermissionsEvaluateManagedDenialParams params) {
        return caller.invoke("session.permissions.evaluateManagedDenial", RpcMapper.sessionParams(params, this.sessionId), PermissionsEvaluateManagedDenialResult.class);
    }

    /**
     * Records `permission_prompt` telemetry for a decision that a host-side handler settled outside the session's permission service, so the request still counts in the decision rates.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> recordPreServiceDecision(SessionPermissionsRecordPreServiceDecisionParams params) {
        return caller.invoke("session.permissions.recordPreServiceDecision", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Declares whether the runtime settles the session's custom-tool permission requests in unattended Assisted Autopilot instead of the terminal host's permission handler. A headless terminal host whose handler does not answer custom-tool requests sets it. Only the session's non-extension connections may set it.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> setRuntimeOwnedCustomTools(SessionPermissionsSetRuntimeOwnedCustomToolsParams params) {
        return caller.invoke("session.permissions.setRuntimeOwnedCustomTools", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Reads whether permission prompts must produce session events after pending original-host permission updates settle. Hosts use this authoritative state before a temporary permission provider takes ownership.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Boolean> getRequired() {
        return caller.invoke("session.permissions.getRequired", java.util.Map.of("sessionId", this.sessionId), Boolean.class);
    }

    /**
     * Sets a direct host requirement for permission events, or registers and releases a connection-scoped provider without overriding later host controls.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsSetRequiredResult> setRequired(SessionPermissionsSetRequiredParams params) {
        return caller.invoke("session.permissions.setRequired", RpcMapper.sessionParams(params, this.sessionId), SessionPermissionsSetRequiredResult.class);
    }

    /**
     * Clears session-scoped tool approvals and, for full resets, exact session-approved paths.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsResetSessionApprovalsResult> resetSessionApprovals(SessionPermissionsResetSessionApprovalsParams params) {
        return caller.invoke("session.permissions.resetSessionApprovals", RpcMapper.sessionParams(params, this.sessionId), SessionPermissionsResetSessionApprovalsResult.class);
    }

    /**
     * Clears, in memory only, the allow-all and assisted-approval posture that resuming the session restored from its history. No permission event is recorded, so a later resume restores the user's choice again. A headless caller, which has no one to approve requests, calls it before configuring permissions from its own flags.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsClearResumeEscalationResult> clearResumeEscalation() {
        return caller.invoke("session.permissions.clearResumeEscalation", java.util.Map.of("sessionId", this.sessionId), SessionPermissionsClearResumeEscalationResult.class);
    }

    /**
     * Notifies the runtime that a permission prompt UI has been shown to the user.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsNotifyPromptShownResult> notifyPromptShown(SessionPermissionsNotifyPromptShownParams params) {
        return caller.invoke("session.permissions.notifyPromptShown", RpcMapper.sessionParams(params, this.sessionId), SessionPermissionsNotifyPromptShownResult.class);
    }

    /**
     * Reports that a client rendered a pending permission prompt. Fires the notification hook with the runtime-captured message and original owner. Returns false if the request no longer exists.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsNotifyPromptShownResult> notifyPendingPromptShown(SessionPermissionsNotifyPendingPromptShownParams params) {
        return caller.invoke("session.permissions.notifyPendingPromptShown", RpcMapper.sessionParams(params, this.sessionId), SessionPermissionsNotifyPromptShownResult.class);
    }

    /**
     * Reads advisory repository-owned resource disables using the bound session's configuration and matching workspace trust.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<RepositoryDisabledNamesResult> repositoryDisabledNames(SessionPermissionsRepositoryDisabledNamesParams params) {
        return caller.invoke("session.permissions.repositoryDisabledNames", RpcMapper.sessionParams(params, this.sessionId), RepositoryDisabledNamesResult.class);
    }

}

/**
 * Managed-rule verdict for an approved permission request.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record PermissionsEvaluateManagedDenialResult(
    /** Denial that replaces the approval; absent when managed rules allow the request. */
    @JsonProperty("denial") Object denial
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
        private Object denial;

        /**
         * Sets the {@code denial} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder denial(Object value) {
            this.denial = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public PermissionsEvaluateManagedDenialResult build() {
            return new PermissionsEvaluateManagedDenialResult(denial);
        }
    }
}

/**
 * Approved permission request to re-check against the session's current managed rules.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionPermissionsEvaluateManagedDenialParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Original permission request, including all request-specific fields. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("request") Object request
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
        private Object request;
        private boolean $presence1;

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
         * Sets the {@code request} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder request(Object value) {
            this.request = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionPermissionsEvaluateManagedDenialParams build() {
            return new SessionPermissionsEvaluateManagedDenialParams(sessionId, WireJson.required(request, "request", $presence1));
        }
    }
}

/**
 * Permission decision that a host-side handler settled before the session's permission service ran.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionPermissionsRecordPreServiceDecisionParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Permission request that the handler decided, including all request-specific fields. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("request") Object request,
    /** Permission result that the handler settled. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("result") Object result,
    /** Source of the decision, such as `delegated_handler` or `managed_policy`. */
    @JsonProperty("decidedBy") String decidedBy,
    /** Permission mode in effect when the request was delegated. */
    @JsonProperty("permissionMode") String permissionMode,
    /** Agent mode in effect when the request was delegated. */
    @JsonProperty("agentMode") String agentMode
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
        private Object request;
        private boolean $presence1;
        private Object result;
        private boolean $presence2;
        private String decidedBy;
        private String permissionMode;
        private String agentMode;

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
         * Sets the {@code request} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder request(Object value) {
            this.request = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code result} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder result(Object value) {
            this.result = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code decidedBy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder decidedBy(String value) {
            this.decidedBy = value;
            return this;
        }

        /**
         * Sets the {@code permissionMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder permissionMode(String value) {
            this.permissionMode = value;
            return this;
        }

        /**
         * Sets the {@code agentMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder agentMode(String value) {
            this.agentMode = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionPermissionsRecordPreServiceDecisionParams build() {
            return new SessionPermissionsRecordPreServiceDecisionParams(sessionId, WireJson.required(request, "request", $presence1), WireJson.required(result, "result", $presence2),
                    WireJson.required(decidedBy, "decidedBy"), permissionMode, agentMode);
        }
    }
}

/**
 * Reads repository resource disables using the bound session's configuration and trust authority.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionPermissionsRepositoryDisabledNamesParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Directory whose repository settings to inspect. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** Resource disable list to inspect. */
    @JsonProperty("key") RepositoryDisabledKey key
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String sessionId;
        private String workingDirectory;
        private RepositoryDisabledKey key;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code workingDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder workingDirectory(String value) {
            this.workingDirectory = value;
            return this;
        }

        /**
         * Sets the {@code key} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder key(RepositoryDisabledKey value) {
            this.key = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionPermissionsRepositoryDisabledNamesParams build() {
            return new SessionPermissionsRepositoryDisabledNamesParams(sessionId, WireJson.required(workingDirectory, "workingDirectory"), WireJson.required(key, "key"));
        }
    }
}

/**
 * Whether the runtime, not the terminal host's permission handler, settles the session's custom-tool permission requests in unattended Assisted Autopilot.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionPermissionsSetRuntimeOwnedCustomToolsParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** True when the host's permission handler leaves custom-tool requests to the runtime. */
    @JsonProperty("enabled") Boolean enabled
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
        private Boolean enabled;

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
         * Sets the {@code enabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder enabled(Boolean value) {
            this.enabled = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionPermissionsSetRuntimeOwnedCustomToolsParams build() {
            return new SessionPermissionsSetRuntimeOwnedCustomToolsParams(sessionId, WireJson.required(enabled, "enabled"));
        }
    }
}
