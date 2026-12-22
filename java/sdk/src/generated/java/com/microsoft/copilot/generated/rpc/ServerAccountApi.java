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
 * API methods for the {@code account} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerAccountApi {

    private final RpcCaller caller;

    /** API methods for the {@code account.authProvider} sub-namespace. */
    public final ServerAccountAuthProviderApi authProvider;
    /** API methods for the {@code account.authenticate} sub-namespace. */
    public final ServerAccountAuthenticateApi authenticate;
    /** API methods for the {@code account.webReauthorize} sub-namespace. */
    final ServerAccountWebReauthorizeApi webReauthorize;

    /** @param caller the RPC transport function */
    ServerAccountApi(RpcCaller caller) {
        this.caller = caller;
        this.authProvider = new ServerAccountAuthProviderApi(caller);
        this.authenticate = new ServerAccountAuthenticateApi(caller);
        this.webReauthorize = new ServerAccountWebReauthorizeApi(caller);
    }

    /**
     * Runs a connection-owned interactive account login through the original process authentication handle, preserving device and browser flows, policy, persistence, and cancellation.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AccountLoginProcessResult> loginProcess(AccountLoginProcessParams params) {
        return caller.invoke("account.loginProcess", params, AccountLoginProcessResult.class);
    }

    /**
     * Gets Copilot quota usage for the current or opaquely selected authenticated user.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<AccountGetQuotaResult> getQuota() {
        return getQuota(null);
    }

    /**
     * Gets Copilot quota usage for the current or opaquely selected authenticated user.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<AccountGetQuotaResult> getQuota(AccountGetQuotaParams params) {
        return caller.invoke("account.getQuota", params == null ? java.util.Map.of() : params, AccountGetQuotaResult.class);
    }

    /**
     * Gets the currently active authentication credentials from the global auth manager.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<AccountGetCurrentAuthResult> getCurrentAuth() {
        return caller.invoke("account.getCurrentAuth", java.util.Map.of(), AccountGetCurrentAuthResult.class);
    }

    /**
     * Resolves the connection's current credential and returns its exact credential-source selection identity and credential-free metadata together, or null when no account is available. Only the CLI host connection may call it; it passes the selection identity to session creation and resume so the session uses the credential that it validated.
     *
     * @return a future that completes with the {@code SessionAuthState} value,
     *     or {@code null} when the result is absent. Callers must handle the
     *     {@code null} completion value.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionAuthState> resolveCurrentState() {
        return caller.invoke("account.resolveCurrentState", java.util.Map.of(), SessionAuthState.class);
    }

    /**
     * Gets all authenticated users available for account switching.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<List<AccountAllUsers>> getAllUsers() {
        return caller.invoke("account.getAllUsers", java.util.Map.of(), RpcMapper.INSTANCE.getTypeFactory().constructCollectionType(List.class, AccountAllUsers.class));
    }

    /**
     * Lists the calling connection's saved accounts, including identities with unavailable credentials. Does not include external credentials or session-specific state.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<List<Account>> list() {
        return caller.invoke("account.list", java.util.Map.of(), RpcMapper.INSTANCE.getTypeFactory().constructCollectionType(List.class, Account.class));
    }

    /**
     * Validates and stores authentication credentials. When login is omitted, resolves the authenticated user from the token before persistence.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<AccountLoginResult> login(AccountLoginParams params) {
        return caller.invoke("account.login", params, AccountLoginResult.class);
    }

    /**
     * Removes user authentication from keychain and persisted state.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> logout(AccountLogoutParams params) {
        return caller.invoke("account.logout", params, Void.class);
    }

    /**
     * Signs out the original connection's active Copilot-managed GitHub identity and clears its active authentication publication. Returns false when no identity exists. Refuses credentials owned by an environment variable, GitHub CLI, or an external host before changing authentication. Unlike account.logout, this does not immediately select a different saved account.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Boolean> logoutCurrent() {
        return caller.invoke("account.logoutCurrent", java.util.Map.of(), Boolean.class);
    }

    /**
     * Resolves relay endpoints through the original account owner, or through the account of an owned session given by sessionId. Requires a usable GitHub credential and preserves the owner's captured environment.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AccountRelayBootstrapConfig> getRelayBootstrapConfig(AccountGetRelayBootstrapConfigParams params) {
        return caller.invoke("account.getRelayBootstrapConfig", params, AccountRelayBootstrapConfig.class);
    }

    /**
     * Returns the active account's GitHub API URL when its current credential is usable, or null when no authenticated credential exists. Resolves credentials through the original account owner, or through the account of an owned session given by sessionId.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<String> getGitHubApiUrlIfAuthenticated(AccountGetGitHubApiUrlIfAuthenticatedParams params) {
        return caller.invoke("account.getGitHubApiUrlIfAuthenticated", params, String.class);
    }

    /**
     * Renders the sign-in banner and the one-line account description the runtime uses for an authentication identity. The runtime words these in several places for its own callers, so a host that announces a sign-in or an account switch should render them from here rather than composing its own, which would let the two spellings drift apart.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AccountDescribeAuthInfoResult> describeAuthInfo(AccountDescribeAuthInfoParams params) {
        return caller.invoke("account.describeAuthInfo", params, AccountDescribeAuthInfoResult.class);
    }

    /**
     * Reports whether the supplied identity can create gists. Gists are unavailable on GitHub Enterprise Cloud with data residency, and to Enterprise Managed Users on github.com, so a host that offers gist actions should hide or disable them when this reports no support.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AccountGetGistSupportResult> getGistSupport(AccountGetGistSupportParams params) {
        return caller.invoke("account.getGistSupport", params, AccountGetGistSupportResult.class);
    }

    /**
     * Resolves a path on the identity's GitHub host into an absolute URL. Falls back to the public host when identity is omitted.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AccountGetWebUrlResult> getWebUrl(AccountGetWebUrlParams params) {
        return caller.invoke("account.getWebUrl", params, AccountGetWebUrlResult.class);
    }

    /**
     * Names the environment variable supplying a classic personal access token, if one is set. A classic token cannot be upgraded in place, so a host that finds one should tell the user which variable to unset rather than starting an interactive sign-in that the variable would override.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AccountGetTokenEnvVarResult> getTokenEnvVar() {
        return caller.invoke("account.getTokenEnvVar", java.util.Map.of(), AccountGetTokenEnvVarResult.class);
    }

    /**
     * Enrolls the supplied identity in Copilot Free. A host offers this when a signed-in user has no Copilot subscription, so that signing up does not mean leaving for a browser. The runtime resolves the identity's credential itself, so the caller sends none. Read `kind` before `status`: an identity whose credential cannot be resolved answers `no-token` rather than failing the call, because that asks the user to sign in again rather than reporting that enrollment broke. Enrolling an already-enrolled account succeeds and reports `already_subscribed`. This does not refresh the caller's cached account state; a host that shows subscription status should re-read it afterwards.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AccountSubscribeCopilotFreeResult> subscribeCopilotFree(AccountSubscribeCopilotFreeParams params) {
        return caller.invoke("account.subscribeCopilotFree", params, AccountSubscribeCopilotFreeResult.class);
    }

    /**
     * Resolves the base URL of the GitHub host from its configured names, normalizing a bare hostname into an `https://` URL and falling back to the public github.com host when neither name is set. Unlike `account.getWebUrl` this needs no identity, so a host can reach it before anyone has signed in -- which is when an enterprise instance must already be known.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AccountGetHostUrlResult> getHostUrl(AccountGetHostUrlParams params) {
        return caller.invoke("account.getHostUrl", params, AccountGetHostUrlResult.class);
    }

}
