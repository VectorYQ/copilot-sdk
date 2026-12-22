/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.List;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code gitHubAuth} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionGitHubAuthApi {

    private static final com.fasterxml.jackson.databind.ObjectMapper MAPPER = RpcMapper.INSTANCE;

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionGitHubAuthApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Gets authentication status and account metadata for the session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionGitHubAuthGetStatusResult> getStatus() {
        return caller.invoke("session.gitHubAuth.getStatus", java.util.Map.of("sessionId", this.sessionId), SessionGitHubAuthGetStatusResult.class);
    }

    /**
     * Updates the session's auth credentials used for outbound model and API requests.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionGitHubAuthSetCredentialsResult> setCredentials(SessionGitHubAuthSetCredentialsParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.gitHubAuth.setCredentials", _p, SessionGitHubAuthSetCredentialsResult.class);
    }

    /**
     * Gets the current authentication information for internal session hosts.
     *
     * @return a future that completes with the {@code AuthIdentity} value,
     *     or {@code null} when the result is absent. Callers must handle the
     *     {@code null} completion value.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AuthIdentity> getCurrentAuthInfo() {
        return caller.invoke("session.gitHubAuth.getCurrentAuthInfo", java.util.Map.of("sessionId", this.sessionId), AuthIdentity.class);
    }

    /**
     * Resolves authentication through the session's existing credential owner and applies it before returning a credential-free identity, or null when no account is available. Internal hosts use this before a model request when background sign-in has not finished. Preserves the session's provider and configuration; does not create another auth manager.
     *
     * @return a future that completes with the {@code AuthIdentity} value,
     *     or {@code null} when the result is absent. Callers must handle the
     *     {@code null} completion value.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AuthIdentity> resolveCurrentAuthInfo() {
        return caller.invoke("session.gitHubAuth.resolveCurrentAuthInfo", java.util.Map.of("sessionId", this.sessionId), AuthIdentity.class);
    }

    /**
     * Resolves the session's existing credential manager and frozen environment without applying credentials or changing the foreground binding. Returns its exact credential-source selection identity and credential-free metadata together, or null after sign-out. Joins existing account resolution on a cache miss. An optional timeout bounds this lookup, not shared account work.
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
    CompletableFuture<SessionAuthState> resolveCurrentState(SessionGitHubAuthResolveCurrentStateParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.gitHubAuth.resolveCurrentState", _p, SessionAuthState.class);
    }

    /**
     * Resolves the account of the session's credential manager and applies it to the session's credentials, without changing the manager's selection. Returns its credential-source selection identity and credential-free metadata, or null when no account is available. A credential that the session does not accept is not reported as an error.
     *
     * @return a future that completes with the {@code SessionAuthState} value,
     *     or {@code null} when the result is absent. Callers must handle the
     *     {@code null} completion value.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionAuthState> applyCurrentState() {
        return caller.invoke("session.gitHubAuth.applyCurrentState", java.util.Map.of("sessionId", this.sessionId), SessionAuthState.class);
    }

    /**
     * Applies one account, resolved by the source session's credential manager, to this session's credentials, without changing any manager's selection. Fails when the source session cannot resolve the selection. Returns whether the session accepted the credential.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionAuthApplySelectionResult> applySelection(SessionGitHubAuthApplySelectionParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.gitHubAuth.applySelection", _p, SessionAuthApplySelectionResult.class);
    }

    /**
     * Removes the credentials of a session that could not accept its selected account, so stale credentials cannot authorize later turns, and clears the credential manager's cache so a later lookup retries. Does not sign out the account.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> clearCredentials() {
        return caller.invoke("session.gitHubAuth.clearCredentials", java.util.Map.of("sessionId", this.sessionId), Void.class);
    }

    /**
     * Gets all authentication accounts available to the internal session host.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<List<SessionAuthStatus>> getAllAuthAvailable() {
        return caller.invoke("session.gitHubAuth.getAllAuthAvailable", java.util.Map.of("sessionId", this.sessionId), RpcMapper.INSTANCE.getTypeFactory().constructCollectionType(List.class, SessionAuthStatus.class));
    }

    /**
     * Refreshes Copilot account metadata for the session's current authentication. With `apply` true or omitted, the session's authentication manager fetches the Copilot user, installs it as the session's authentication and publishes an authentication change, as before; a failed or superseded refresh returns `unavailable`, or `authentication-required` when the session has no authentication. With `apply` false, each call resolves the session's current credential and makes one new lookup against the credential's GitHub host, bounded to 15 seconds, without reading or writing cached or host-supplied Copilot user metadata and without other side effects. A missing, unsupported, or rejected credential, or a credential for another `host`, returns `authentication-required`. A changed account selection, logout, disposal, offline mode, timeout, redirect, or invalid response returns `unavailable` or `authentication-required` instead of an error. `userAgent` and `host` require `apply` false.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionGitHubAuthRefreshCopilotUserResult> refreshCopilotUser(SessionGitHubAuthRefreshCopilotUserParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.gitHubAuth.refreshCopilotUser", _p, SessionGitHubAuthRefreshCopilotUserResult.class);
    }

    /**
     * Logs in a GitHub user through the internal session host.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AuthInfo> login(SessionGitHubAuthLoginParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.gitHubAuth.login", _p, AuthInfo.class);
    }

    /**
     * Switches the session to another available authentication.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> switchToAuth(SessionGitHubAuthSwitchToAuthParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.gitHubAuth.switchToAuth", _p, Void.class);
    }

    /**
     * Logs out a specific GitHub authentication.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Boolean> logoutUser(SessionGitHubAuthLogoutUserParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.gitHubAuth.logoutUser", _p, Boolean.class);
    }

    /**
     * Waits until staff-mode activation settles for the session's current account. Returns true only for the one call that claims this runtime's activation notice, and false when the account was already configured, the session closes, or the caller detaches. A pending or ineligible account keeps waiting for a later account.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Boolean> waitForStaffModeActivation() {
        return caller.invoke("session.gitHubAuth.waitForStaffModeActivation", java.util.Map.of("sessionId", this.sessionId), Boolean.class);
    }

}
