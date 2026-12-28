/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.fasterxml.jackson.annotation.JsonSubTypes;
import com.fasterxml.jackson.annotation.JsonTypeInfo;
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
        return caller.invoke("session.gitHubAuth.setCredentials", RpcMapper.sessionParams(params, this.sessionId), SessionGitHubAuthSetCredentialsResult.class);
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
        return caller.invoke("session.gitHubAuth.resolveCurrentState", RpcMapper.sessionParams(params, this.sessionId), SessionAuthState.class);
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
        return caller.invoke("session.gitHubAuth.applySelection", RpcMapper.sessionParams(params, this.sessionId), SessionAuthApplySelectionResult.class);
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
        return caller.invoke("session.gitHubAuth.refreshCopilotUser", RpcMapper.sessionParams(params, this.sessionId), SessionGitHubAuthRefreshCopilotUserResult.class);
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
        return caller.invoke("session.gitHubAuth.login", RpcMapper.sessionParams(params, this.sessionId), AuthInfo.class);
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
        return caller.invoke("session.gitHubAuth.switchToAuth", RpcMapper.sessionParams(params, this.sessionId), Void.class);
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
        return caller.invoke("session.gitHubAuth.logoutUser", RpcMapper.sessionParams(params, this.sessionId), Boolean.class);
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

/**
 * Whether the session accepted the selected account.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionAuthApplySelectionResult(
    /** False when the session did not accept the credential, for example because it is no longer registered. */
    @JsonProperty("applied") Boolean applied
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
        private Boolean applied;

        /**
         * Sets the {@code applied} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder applied(Boolean value) {
            this.applied = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionAuthApplySelectionResult build() {
            return new SessionAuthApplySelectionResult(WireJson.required(applied, "applied"));
        }
    }
}

/**
 * An account selection to apply to the session's credentials.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionGitHubAuthApplySelectionParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Opaque credential-source identity from `account.getAllUsers` or a resolved auth state. */
    @JsonProperty("selectionId") String selectionId,
    /** Session whose credential manager resolves the selection, usually the session that reported it. */
    @JsonProperty("sourceSessionId") String sourceSessionId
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
        private String sourceSessionId;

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
         * Sets the {@code sourceSessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sourceSessionId(String value) {
            this.sourceSessionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionGitHubAuthApplySelectionParams build() {
            return new SessionGitHubAuthApplySelectionParams(sessionId, WireJson.required(selectionId, "selectionId"), WireJson.required(sourceSessionId, "sourceSessionId"));
        }
    }
}

/**
 * Internal GitHub login parameters.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionGitHubAuthLoginParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** GitHub host URL */
    @JsonProperty("host") String host,
    /** GitHub login */
    @JsonProperty("login") String login,
    /** GitHub authentication token */
    @JsonProperty("token") String token,
    /** Whether to persist the token after login */
    @JsonProperty("persist") Boolean persist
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
        private String host;
        private String login;
        private String token;
        private Boolean persist;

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
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder host(String value) {
            this.host = value;
            return this;
        }

        /**
         * Sets the {@code login} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder login(String value) {
            this.login = value;
            return this;
        }

        /**
         * Sets the {@code token} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder token(String value) {
            this.token = value;
            return this;
        }

        /**
         * Sets the {@code persist} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder persist(Boolean value) {
            this.persist = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionGitHubAuthLoginParams build() {
            return new SessionGitHubAuthLoginParams(sessionId, WireJson.required(host, "host"), WireJson.required(login, "login"), WireJson.required(token, "token"), persist);
        }
    }
}

/**
 * Parameters identifying a GitHub authentication to log out.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionGitHubAuthLogoutUserParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Authentication information to log out */
    @JsonProperty("authInfo") Object authInfo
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
        private Object authInfo;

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
         * Sets the {@code authInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder authInfo(Object value) {
            this.authInfo = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionGitHubAuthLogoutUserParams build() {
            return new SessionGitHubAuthLogoutUserParams(sessionId, WireJson.required(authInfo, "authInfo"));
        }
    }
}

/**
 * Options for refreshing the Copilot user of the session's current authentication.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionGitHubAuthRefreshCopilotUserParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Whether to install the refreshed Copilot user as the session's authentication. When true or omitted, the session's authentication manager refreshes, installs and publishes the Copilot user. When false, one fresh lookup runs without side effects. */
    @JsonProperty("apply") Boolean apply,
    /** User agent to send with a lookup that does not apply. Defaults to the session's authentication user agent. Requires `apply` false. */
    @JsonProperty("userAgent") String userAgent,
    /** GitHub host the session's credential must belong to, such as `https://github.com`. A credential for another host returns `authentication-required` without a network request. A scheme-less host matches its `https://` form. Requires `apply` false. */
    @JsonProperty("host") String host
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
        private Boolean apply;
        private String userAgent;
        private String host;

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
         * Sets the {@code apply} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder apply(Boolean value) {
            this.apply = value;
            return this;
        }

        /**
         * Sets the {@code userAgent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder userAgent(String value) {
            this.userAgent = value;
            return this;
        }

        /**
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder host(String value) {
            this.host = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionGitHubAuthRefreshCopilotUserParams build() {
            return new SessionGitHubAuthRefreshCopilotUserParams(sessionId, apply, userAgent, host);
        }
    }
}

/**
 * Outcome of refreshing the Copilot user of the session's current authentication.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.EXISTING_PROPERTY, property = "status", visible = true)
@JsonSubTypes({
    @JsonSubTypes.Type(value = SessionGitHubAuthRefreshCopilotUserResultRefreshed.class, name = "refreshed"),
    @JsonSubTypes.Type(value = SessionGitHubAuthRefreshCopilotUserResultAuthenticationRequired.class, name = "authentication-required"),
    @JsonSubTypes.Type(value = SessionGitHubAuthRefreshCopilotUserResultUnavailable.class, name = "unavailable")
})
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
abstract class SessionGitHubAuthRefreshCopilotUserResult {

    /**
     * Returns the discriminator value for this variant.
     *
     * @return the status discriminator
     */
    public abstract String getStatus();
}

/**
 * The session has no usable GitHub credential for the requested host, or GitHub rejected the credential.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class SessionGitHubAuthRefreshCopilotUserResultAuthenticationRequired extends SessionGitHubAuthRefreshCopilotUserResult {

    @JsonProperty("status")
    private final String status = "authentication-required";

    @Override
    public String getStatus() { return status; }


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

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionGitHubAuthRefreshCopilotUserResultAuthenticationRequired build() {
            SessionGitHubAuthRefreshCopilotUserResultAuthenticationRequired instance = new SessionGitHubAuthRefreshCopilotUserResultAuthenticationRequired();
            return instance;
        }
    }
}

/**
 * The refresh succeeded for the session's current authentication.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class SessionGitHubAuthRefreshCopilotUserResultRefreshed extends SessionGitHubAuthRefreshCopilotUserResult {

    @JsonProperty("status")
    private final String status = "refreshed";

    @Override
    public String getStatus() { return status; }

    /** Credential-free identity with the fetched Copilot user metadata. */
    @JsonProperty("authInfo")
    private AuthIdentity authInfo;

    public AuthIdentity getAuthInfo() { return authInfo; }
    public void setAuthInfo(AuthIdentity authInfo) { this.authInfo = authInfo; }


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
        private AuthIdentity authInfo;

        /**
         * Sets the {@code authInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder authInfo(AuthIdentity value) {
            this.authInfo = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionGitHubAuthRefreshCopilotUserResultRefreshed build() {
            SessionGitHubAuthRefreshCopilotUserResultRefreshed instance = new SessionGitHubAuthRefreshCopilotUserResultRefreshed();
            instance.setAuthInfo(WireJson.required(authInfo, "authInfo"));
            return instance;
        }
    }
}

/**
 * The refresh failed, timed out, ran offline, or the session's account selection changed during it.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class SessionGitHubAuthRefreshCopilotUserResultUnavailable extends SessionGitHubAuthRefreshCopilotUserResult {

    @JsonProperty("status")
    private final String status = "unavailable";

    @Override
    public String getStatus() { return status; }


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

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionGitHubAuthRefreshCopilotUserResultUnavailable build() {
            SessionGitHubAuthRefreshCopilotUserResultUnavailable instance = new SessionGitHubAuthRefreshCopilotUserResultUnavailable();
            return instance;
        }
    }
}

/**
 * Options for resolving the session credential owner's current identity without applying credentials.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionGitHubAuthResolveCurrentStateParams.$NullableDeserializer.class)
record SessionGitHubAuthResolveCurrentStateParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Bounds the lookup in milliseconds. Omission or null means no deadline. */
    @JsonProperty("timeoutMs") Long timeoutMs,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionGitHubAuthResolveCurrentStateParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String sessionId;
        private Long timeoutMs;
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
         * Sets the {@code timeoutMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder timeoutMs(Long value) {
            this.timeoutMs = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionGitHubAuthResolveCurrentStateParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && timeoutMs == null) $explicitNulls.add("timeoutMs");
            return new SessionGitHubAuthResolveCurrentStateParams(sessionId, timeoutMs, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("timeoutMs") && timeoutMs == null) values.put("timeoutMs", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionGitHubAuthResolveCurrentStateParams> {
        @Override
        public SessionGitHubAuthResolveCurrentStateParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionGitHubAuthResolveCurrentStateParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "timeoutMs");
            return new SessionGitHubAuthResolveCurrentStateParams(WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "timeoutMs", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), $explicitNulls);
        }
    }
}

/**
 * Parameters for switching the session's active authentication.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionGitHubAuthSwitchToAuthParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Authentication information to activate */
    @JsonProperty("authInfo") Object authInfo,
    /** Optional token paired with the authentication information */
    @JsonProperty("token") String token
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
        private Object authInfo;
        private String token;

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
         * Sets the {@code authInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder authInfo(Object value) {
            this.authInfo = value;
            return this;
        }

        /**
         * Sets the {@code token} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder token(String value) {
            this.token = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionGitHubAuthSwitchToAuthParams build() {
            return new SessionGitHubAuthSwitchToAuthParams(sessionId, WireJson.required(authInfo, "authInfo"), token);
        }
    }
}
