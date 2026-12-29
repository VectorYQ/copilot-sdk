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
import java.util.Map;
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
     * Gets quota for the connection's default account, a saved account, or an explicit GitHub token.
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
     * Gets quota for the connection's default account, a saved account, or an explicit GitHub token.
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
     * Resolves the connection's current credential and returns its exact credential-source selection identity and credential-free metadata together, or null when no account is available. Only an in-process SDK embedder connection may call it; the embedder passes the selection identity to session creation and resume so the session uses the credential that it validated.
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

/**
 * The authentication identity whose shared wording should be rendered.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AccountDescribeAuthInfoParams(
    /** Identity to describe. */
    @JsonProperty("identity") AuthIdentity identity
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
        private AuthIdentity identity;

        /**
         * Sets the {@code identity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder identity(AuthIdentity value) {
            this.identity = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountDescribeAuthInfoParams build() {
            return new AccountDescribeAuthInfoParams(WireJson.required(identity, "identity"));
        }
    }
}

/**
 * The wording the runtime uses for an authentication identity.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AccountDescribeAuthInfoResult(
    /** Sign-in banner announcing the authenticated user. */
    @JsonProperty("message") String message,
    /** One-line description of the identity, suitable after a verb such as "Switched to". */
    @JsonProperty("description") String description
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
        private String message;
        private String description;

        /**
         * Sets the {@code message} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder message(String value) {
            this.message = value;
            return this;
        }

        /**
         * Sets the {@code description} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder description(String value) {
            this.description = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountDescribeAuthInfoResult build() {
            return new AccountDescribeAuthInfoResult(WireJson.required(message, "message"), WireJson.required(description, "description"));
        }
    }
}

/**
 * The authentication identity whose gist support should be reported.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AccountGetGistSupportParams(
    /** Identity to evaluate. */
    @JsonProperty("identity") AuthIdentity identity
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
        private AuthIdentity identity;

        /**
         * Sets the {@code identity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder identity(AuthIdentity value) {
            this.identity = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountGetGistSupportParams build() {
            return new AccountGetGistSupportParams(WireJson.required(identity, "identity"));
        }
    }
}

/**
 * Whether the identity can create gists, and why not when it cannot.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AccountGetGistSupportResult(
    /** True when the identity can create gists. */
    @JsonProperty("supported") Boolean supported,
    /** Machine-readable reason category when unsupported. */
    @JsonProperty("kind") String kind,
    /** Human-readable explanation to show where the gist action would have been. */
    @JsonProperty("reason") String reason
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
        private Boolean supported;
        private String kind;
        private String reason;

        /**
         * Sets the {@code supported} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder supported(Boolean value) {
            this.supported = value;
            return this;
        }

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder kind(String value) {
            this.kind = value;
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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountGetGistSupportResult build() {
            return new AccountGetGistSupportResult(WireJson.required(supported, "supported"), kind, reason);
        }
    }
}

/**
 * Selects the credential an account read uses.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = AccountGetGitHubApiUrlIfAuthenticatedParams.$NullableDeserializer.class)
record AccountGetGitHubApiUrlIfAuthenticatedParams(
    /** A session this connection owns. Its account supplies the credential. Omission selects the connection's account. */
    @JsonProperty("sessionId") String sessionId,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    AccountGetGitHubApiUrlIfAuthenticatedParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String sessionId;
        private boolean $presence0;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountGetGitHubApiUrlIfAuthenticatedParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && sessionId == null) $explicitNulls.add("sessionId");
            return new AccountGetGitHubApiUrlIfAuthenticatedParams(sessionId, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("sessionId") && sessionId == null) values.put("sessionId", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<AccountGetGitHubApiUrlIfAuthenticatedParams> {
        @Override
        public AccountGetGitHubApiUrlIfAuthenticatedParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, AccountGetGitHubApiUrlIfAuthenticatedParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "sessionId");
            return new AccountGetGitHubApiUrlIfAuthenticatedParams(WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Configured names of the GitHub host to resolve.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AccountGetHostUrlParams(
    /** Host from the Copilot-specific setting, which wins when both are set. A bare hostname is normalized to `https://`. */
    @JsonProperty("copilotGhHost") String copilotGhHost,
    /** Host from the general GitHub CLI setting, used when the Copilot-specific one is absent. */
    @JsonProperty("ghHost") String ghHost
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
        private String copilotGhHost;
        private String ghHost;

        /**
         * Sets the {@code copilotGhHost} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder copilotGhHost(String value) {
            this.copilotGhHost = value;
            return this;
        }

        /**
         * Sets the {@code ghHost} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ghHost(String value) {
            this.ghHost = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountGetHostUrlParams build() {
            return new AccountGetHostUrlParams(copilotGhHost, ghHost);
        }
    }
}

/**
 * Absolute base URL of the GitHub host.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AccountGetHostUrlResult(
    /** Absolute base URL, for example `https://github.com`. */
    @JsonProperty("url") String url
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
        private String url;

        /**
         * Sets the {@code url} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder url(String value) {
            this.url = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountGetHostUrlResult build() {
            return new AccountGetHostUrlResult(WireJson.required(url, "url"));
        }
    }
}

/**
 * Selects the credential an account read uses.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = AccountGetRelayBootstrapConfigParams.$NullableDeserializer.class)
record AccountGetRelayBootstrapConfigParams(
    /** A session this connection owns. Its account supplies the credential. Omission selects the connection's account. */
    @JsonProperty("sessionId") String sessionId,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    AccountGetRelayBootstrapConfigParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String sessionId;
        private boolean $presence0;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountGetRelayBootstrapConfigParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && sessionId == null) $explicitNulls.add("sessionId");
            return new AccountGetRelayBootstrapConfigParams(sessionId, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("sessionId") && sessionId == null) values.put("sessionId", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<AccountGetRelayBootstrapConfigParams> {
        @Override
        public AccountGetRelayBootstrapConfigParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, AccountGetRelayBootstrapConfigParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "sessionId");
            return new AccountGetRelayBootstrapConfigParams(WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * The environment variable supplying a classic personal access token, when one is set.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AccountGetTokenEnvVarResult(
    /** Variable name, for example `GH_TOKEN`. Absent when no classic token is present in the environment. */
    @JsonProperty("name") String name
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
        private String name;

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder name(String value) {
            this.name = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountGetTokenEnvVarResult build() {
            return new AccountGetTokenEnvVarResult(name);
        }
    }
}

/**
 * A path to resolve against the selected GitHub host.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AccountGetWebUrlParams(
    /** Host-relative path, without a leading slash, for example `settings/copilot/features`. */
    @JsonProperty("path") String path,
    /** Identity whose host the path resolves against. Omit identity to use the public github.com host. */
    @JsonProperty("identity") AuthIdentity identity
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
        private String path;
        private AuthIdentity identity;

        /**
         * Sets the {@code path} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder path(String value) {
            this.path = value;
            return this;
        }

        /**
         * Sets the {@code identity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder identity(AuthIdentity value) {
            this.identity = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountGetWebUrlParams build() {
            return new AccountGetWebUrlParams(WireJson.required(path, "path"), identity);
        }
    }
}

/**
 * An absolute URL on the selected GitHub host.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AccountGetWebUrlResult(
    /** Absolute URL for the requested path. */
    @JsonProperty("url") String url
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
        private String url;

        /**
         * Sets the {@code url} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder url(String value) {
            this.url = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountGetWebUrlResult build() {
            return new AccountGetWebUrlResult(WireJson.required(url, "url"));
        }
    }
}

/**
 * A pre-session login action. Every action after open retains the same credential and persistence owner.
 *
 * @since 1.0.0
 */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.EXISTING_PROPERTY, property = "operation", visible = true)
@JsonSubTypes({
    @JsonSubTypes.Type(value = AccountLoginProcessParamsOpen.class, name = "open"),
    @JsonSubTypes.Type(value = AccountLoginProcessParamsToken.class, name = "token"),
    @JsonSubTypes.Type(value = AccountLoginProcessParamsStartDevice.class, name = "startDevice"),
    @JsonSubTypes.Type(value = AccountLoginProcessParamsStartWeb.class, name = "startWeb"),
    @JsonSubTypes.Type(value = AccountLoginProcessParamsComplete.class, name = "complete"),
    @JsonSubTypes.Type(value = AccountLoginProcessParamsOpenBrowser.class, name = "openBrowser"),
    @JsonSubTypes.Type(value = AccountLoginProcessParamsCancelFlow.class, name = "cancelFlow"),
    @JsonSubTypes.Type(value = AccountLoginProcessParamsContinue.class, name = "continue"),
    @JsonSubTypes.Type(value = AccountLoginProcessParamsPolicy.class, name = "policy"),
    @JsonSubTypes.Type(value = AccountLoginProcessParamsDiscard.class, name = "discard"),
    @JsonSubTypes.Type(value = AccountLoginProcessParamsClose.class, name = "close")
})
@JsonIgnoreProperties(ignoreUnknown = true)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
abstract class AccountLoginProcessParams {

    /**
     * Returns the discriminator value for this variant.
     *
     * @return the operation discriminator
     */
    public abstract String getOperation();
}

/**
 * Cancels the owner's active login operation or authorization flow without closing its credential owner.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessParamsCancelFlow extends AccountLoginProcessParams {

    @JsonProperty("operation")
    private final String operation = "cancelFlow";

    @Override
    public String getOperation() { return operation; }

    /** The opaque handle returned by open. */
    @JsonProperty("ownerId")
    private String ownerId;

    public String getOwnerId() { return ownerId; }
    public void setOwnerId(String ownerId) { this.ownerId = ownerId; }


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
        private String ownerId;

        /**
         * Sets the {@code ownerId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownerId(String value) {
            this.ownerId = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessParamsCancelFlow build() {
            AccountLoginProcessParamsCancelFlow instance = new AccountLoginProcessParamsCancelFlow();
            instance.setOwnerId(WireJson.required(ownerId, "ownerId"));
            return instance;
        }
    }
}

/**
 * Cancels pending authorization and releases this owner.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessParamsClose extends AccountLoginProcessParams {

    @JsonProperty("operation")
    private final String operation = "close";

    @Override
    public String getOperation() { return operation; }

    /** The opaque handle returned by open. */
    @JsonProperty("ownerId")
    private String ownerId;

    public String getOwnerId() { return ownerId; }
    public void setOwnerId(String ownerId) { this.ownerId = ownerId; }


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
        private String ownerId;

        /**
         * Sets the {@code ownerId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownerId(String value) {
            this.ownerId = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessParamsClose build() {
            AccountLoginProcessParamsClose instance = new AccountLoginProcessParamsClose();
            instance.setOwnerId(WireJson.required(ownerId, "ownerId"));
            return instance;
        }
    }
}

/**
 * Completes the owner's current authorization flow.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessParamsComplete extends AccountLoginProcessParams {

    @JsonProperty("operation")
    private final String operation = "complete";

    @Override
    public String getOperation() { return operation; }

    /** The opaque handle returned by open. */
    @JsonProperty("ownerId")
    private String ownerId;

    public String getOwnerId() { return ownerId; }
    public void setOwnerId(String ownerId) { this.ownerId = ownerId; }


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
        private String ownerId;

        /**
         * Sets the {@code ownerId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownerId(String value) {
            this.ownerId = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessParamsComplete build() {
            AccountLoginProcessParamsComplete instance = new AccountLoginProcessParamsComplete();
            instance.setOwnerId(WireJson.required(ownerId, "ownerId"));
            return instance;
        }
    }
}

/**
 * Continues the same pending persistence operation after plaintext consent.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessParamsContinue extends AccountLoginProcessParams {

    @JsonProperty("operation")
    private final String operation = "continue";

    @Override
    public String getOperation() { return operation; }

    /** The opaque handle returned by open. */
    @JsonProperty("ownerId")
    private String ownerId;

    /** Whether the user consented to plaintext credential storage. */
    @JsonProperty("allowPlaintext")
    private Boolean allowPlaintext;

    public String getOwnerId() { return ownerId; }
    public void setOwnerId(String ownerId) { this.ownerId = ownerId; }

    public Boolean getAllowPlaintext() { return allowPlaintext; }
    public void setAllowPlaintext(Boolean allowPlaintext) { this.allowPlaintext = allowPlaintext; }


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
        private String ownerId;
        private Boolean allowPlaintext;

        /**
         * Sets the {@code ownerId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownerId(String value) {
            this.ownerId = value;
            return this;
        }

        /**
         * Sets the {@code allowPlaintext} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder allowPlaintext(Boolean value) {
            this.allowPlaintext = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessParamsContinue build() {
            AccountLoginProcessParamsContinue instance = new AccountLoginProcessParamsContinue();
            instance.setOwnerId(WireJson.required(ownerId, "ownerId"));
            instance.setAllowPlaintext(WireJson.required(allowPlaintext, "allowPlaintext"));
            return instance;
        }
    }
}

/**
 * Removes only the credential that this owner currently resolves.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessParamsDiscard extends AccountLoginProcessParams {

    @JsonProperty("operation")
    private final String operation = "discard";

    @Override
    public String getOperation() { return operation; }

    /** The opaque handle returned by open. */
    @JsonProperty("ownerId")
    private String ownerId;

    public String getOwnerId() { return ownerId; }
    public void setOwnerId(String ownerId) { this.ownerId = ownerId; }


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
        private String ownerId;

        /**
         * Sets the {@code ownerId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownerId(String value) {
            this.ownerId = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessParamsDiscard build() {
            AccountLoginProcessParamsDiscard instance = new AccountLoginProcessParamsDiscard();
            instance.setOwnerId(WireJson.required(ownerId, "ownerId"));
            return instance;
        }
    }
}

/**
 * Creates a connection-owned authentication handle without starting a login flow.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessParamsOpen extends AccountLoginProcessParams {

    @JsonProperty("operation")
    private final String operation = "open";

    @Override
    public String getOperation() { return operation; }

    /** The original immutable authentication configuration. */
    @JsonProperty("context")
    private ProcessLoginContext context;

    public ProcessLoginContext getContext() { return context; }
    public void setContext(ProcessLoginContext context) { this.context = context; }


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
        private ProcessLoginContext context;

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(ProcessLoginContext value) {
            this.context = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessParamsOpen build() {
            AccountLoginProcessParamsOpen instance = new AccountLoginProcessParamsOpen();
            instance.setContext(WireJson.required(context, "context"));
            return instance;
        }
    }
}

/**
 * Opens the authorization page for the owner's current flow.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessParamsOpenBrowser extends AccountLoginProcessParams {

    @JsonProperty("operation")
    private final String operation = "openBrowser";

    @Override
    public String getOperation() { return operation; }

    /** The opaque handle returned by open. */
    @JsonProperty("ownerId")
    private String ownerId;

    public String getOwnerId() { return ownerId; }
    public void setOwnerId(String ownerId) { this.ownerId = ownerId; }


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
        private String ownerId;

        /**
         * Sets the {@code ownerId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownerId(String value) {
            this.ownerId = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessParamsOpenBrowser build() {
            AccountLoginProcessParamsOpenBrowser instance = new AccountLoginProcessParamsOpenBrowser();
            instance.setOwnerId(WireJson.required(ownerId, "ownerId"));
            return instance;
        }
    }
}

/**
 * Evaluates both organization policy channels against the owner's current credential.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessParamsPolicy extends AccountLoginProcessParams {

    @JsonProperty("operation")
    private final String operation = "policy";

    @Override
    public String getOperation() { return operation; }

    /** The opaque handle returned by open. */
    @JsonProperty("ownerId")
    private String ownerId;

    /** The original host's current policy inputs. */
    @JsonProperty("context")
    private ProcessLoginPolicyContext context;

    public String getOwnerId() { return ownerId; }
    public void setOwnerId(String ownerId) { this.ownerId = ownerId; }

    public ProcessLoginPolicyContext getContext() { return context; }
    public void setContext(ProcessLoginPolicyContext context) { this.context = context; }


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
        private String ownerId;
        private ProcessLoginPolicyContext context;

        /**
         * Sets the {@code ownerId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownerId(String value) {
            this.ownerId = value;
            return this;
        }

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(ProcessLoginPolicyContext value) {
            this.context = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessParamsPolicy build() {
            AccountLoginProcessParamsPolicy instance = new AccountLoginProcessParamsPolicy();
            instance.setOwnerId(WireJson.required(ownerId, "ownerId"));
            instance.setContext(WireJson.required(context, "context"));
            return instance;
        }
    }
}

/**
 * Starts the original device-code flow.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessParamsStartDevice extends AccountLoginProcessParams {

    @JsonProperty("operation")
    private final String operation = "startDevice";

    @Override
    public String getOperation() { return operation; }

    /** The opaque handle returned by open. */
    @JsonProperty("ownerId")
    private String ownerId;

    /** The normalized GitHub host. */
    @JsonProperty("host")
    private String host;

    public String getOwnerId() { return ownerId; }
    public void setOwnerId(String ownerId) { this.ownerId = ownerId; }

    public String getHost() { return host; }
    public void setHost(String host) { this.host = host; }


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
        private String ownerId;
        private String host;

        /**
         * Sets the {@code ownerId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownerId(String value) {
            this.ownerId = value;
            return this;
        }

        /**
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder host(String value) {
            this.host = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessParamsStartDevice build() {
            AccountLoginProcessParamsStartDevice instance = new AccountLoginProcessParamsStartDevice();
            instance.setOwnerId(WireJson.required(ownerId, "ownerId"));
            instance.setHost(WireJson.required(host, "host"));
            return instance;
        }
    }
}

/**
 * Starts the original loopback browser flow with its existing deadline and PKCE behavior.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessParamsStartWeb extends AccountLoginProcessParams {

    @JsonProperty("operation")
    private final String operation = "startWeb";

    @Override
    public String getOperation() { return operation; }

    /** The opaque handle returned by open. */
    @JsonProperty("ownerId")
    private String ownerId;

    /** The normalized GitHub host. */
    @JsonProperty("host")
    private String host;

    public String getOwnerId() { return ownerId; }
    public void setOwnerId(String ownerId) { this.ownerId = ownerId; }

    public String getHost() { return host; }
    public void setHost(String host) { this.host = host; }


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
        private String ownerId;
        private String host;

        /**
         * Sets the {@code ownerId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownerId(String value) {
            this.ownerId = value;
            return this;
        }

        /**
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder host(String value) {
            this.host = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessParamsStartWeb build() {
            AccountLoginProcessParamsStartWeb instance = new AccountLoginProcessParamsStartWeb();
            instance.setOwnerId(WireJson.required(ownerId, "ownerId"));
            instance.setHost(WireJson.required(host, "host"));
            return instance;
        }
    }
}

/**
 * Validates and persists a token through the original authentication handle.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessParamsToken extends AccountLoginProcessParams {

    @JsonProperty("operation")
    private final String operation = "token";

    @Override
    public String getOperation() { return operation; }

    /** The opaque handle returned by open. */
    @JsonProperty("ownerId")
    private String ownerId;

    /** The normalized GitHub host. */
    @JsonProperty("host")
    private String host;

    /** The user-supplied token. It is never returned. */
    @JsonProperty("token")
    private String token;

    public String getOwnerId() { return ownerId; }
    public void setOwnerId(String ownerId) { this.ownerId = ownerId; }

    public String getHost() { return host; }
    public void setHost(String host) { this.host = host; }

    public String getToken() { return token; }
    public void setToken(String token) { this.token = token; }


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
        private String ownerId;
        private String host;
        private String token;

        /**
         * Sets the {@code ownerId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownerId(String value) {
            this.ownerId = value;
            return this;
        }

        /**
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder host(String value) {
            this.host = value;
            return this;
        }

        /**
         * Sets the {@code token} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder token(String value) {
            this.token = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessParamsToken build() {
            AccountLoginProcessParamsToken instance = new AccountLoginProcessParamsToken();
            instance.setOwnerId(WireJson.required(ownerId, "ownerId"));
            instance.setHost(WireJson.required(host, "host"));
            instance.setToken(WireJson.required(token, "token"));
            return instance;
        }
    }
}

/**
 * The result of one connection-owned pre-session login action.
 *
 * @since 1.0.0
 */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.EXISTING_PROPERTY, property = "kind", visible = true)
@JsonSubTypes({
    @JsonSubTypes.Type(value = AccountLoginProcessResultOpened.class, name = "opened"),
    @JsonSubTypes.Type(value = AccountLoginProcessResultDeviceCode.class, name = "deviceCode"),
    @JsonSubTypes.Type(value = AccountLoginProcessResultWeb.class, name = "web"),
    @JsonSubTypes.Type(value = AccountLoginProcessResultPersistence.class, name = "persistence"),
    @JsonSubTypes.Type(value = AccountLoginProcessResultPolicy.class, name = "policy"),
    @JsonSubTypes.Type(value = AccountLoginProcessResultDiscarded.class, name = "discarded"),
    @JsonSubTypes.Type(value = AccountLoginProcessResultDone.class, name = "done")
})
@JsonIgnoreProperties(ignoreUnknown = true)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
abstract class AccountLoginProcessResult {

    /**
     * Returns the discriminator value for this variant.
     *
     * @return the kind discriminator
     */
    public abstract String getKind();
}

/**
 * The device-code instructions to present to the user.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessResultDeviceCode extends AccountLoginProcessResult {

    @JsonProperty("kind")
    private final String kind = "deviceCode";

    @Override
    public String getKind() { return kind; }

    /** The code the user enters. */
    @JsonProperty("userCode")
    private String userCode;

    /** The authorization page. */
    @JsonProperty("verificationUri")
    private String verificationUri;

    public String getUserCode() { return userCode; }
    public void setUserCode(String userCode) { this.userCode = userCode; }

    public String getVerificationUri() { return verificationUri; }
    public void setVerificationUri(String verificationUri) { this.verificationUri = verificationUri; }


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
        private String userCode;
        private String verificationUri;

        /**
         * Sets the {@code userCode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder userCode(String value) {
            this.userCode = value;
            return this;
        }

        /**
         * Sets the {@code verificationUri} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder verificationUri(String value) {
            this.verificationUri = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessResultDeviceCode build() {
            AccountLoginProcessResultDeviceCode instance = new AccountLoginProcessResultDeviceCode();
            instance.setUserCode(WireJson.required(userCode, "userCode"));
            instance.setVerificationUri(WireJson.required(verificationUri, "verificationUri"));
            return instance;
        }
    }
}

/**
 * The current credential removal result.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessResultDiscarded extends AccountLoginProcessResult {

    @JsonProperty("kind")
    private final String kind = "discarded";

    @Override
    public String getKind() { return kind; }

    /** Whether a credential was removed. */
    @JsonProperty("removed")
    private Boolean removed;

    public Boolean getRemoved() { return removed; }
    public void setRemoved(Boolean removed) { this.removed = removed; }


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
        private Boolean removed;

        /**
         * Sets the {@code removed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder removed(Boolean value) {
            this.removed = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessResultDiscarded build() {
            AccountLoginProcessResultDiscarded instance = new AccountLoginProcessResultDiscarded();
            instance.setRemoved(WireJson.required(removed, "removed"));
            return instance;
        }
    }
}

/**
 * The requested browser or cleanup action completed.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessResultDone extends AccountLoginProcessResult {

    @JsonProperty("kind")
    private final String kind = "done";

    @Override
    public String getKind() { return kind; }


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
        public AccountLoginProcessResultDone build() {
            AccountLoginProcessResultDone instance = new AccountLoginProcessResultDone();
            return instance;
        }
    }
}

/**
 * The original authentication owner is ready.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessResultOpened extends AccountLoginProcessResult {

    @JsonProperty("kind")
    private final String kind = "opened";

    @Override
    public String getKind() { return kind; }

    /** The opaque owner identifier, usable only by this connection. */
    @JsonProperty("ownerId")
    private String ownerId;

    public String getOwnerId() { return ownerId; }
    public void setOwnerId(String ownerId) { this.ownerId = ownerId; }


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
        private String ownerId;

        /**
         * Sets the {@code ownerId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ownerId(String value) {
            this.ownerId = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessResultOpened build() {
            AccountLoginProcessResultOpened instance = new AccountLoginProcessResultOpened();
            instance.setOwnerId(WireJson.required(ownerId, "ownerId"));
            return instance;
        }
    }
}

/**
 * A persistence operation completed or requires user input.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessResultPersistence extends AccountLoginProcessResult {

    @JsonProperty("kind")
    private final String kind = "persistence";

    @Override
    public String getKind() { return kind; }

    /** The original persistence result. */
    @JsonProperty("result")
    private ProcessLoginPersistence result;

    public ProcessLoginPersistence getResult() { return result; }
    public void setResult(ProcessLoginPersistence result) { this.result = result; }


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
        private ProcessLoginPersistence result;

        /**
         * Sets the {@code result} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder result(ProcessLoginPersistence value) {
            this.result = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessResultPersistence build() {
            AccountLoginProcessResultPersistence instance = new AccountLoginProcessResultPersistence();
            instance.setResult(WireJson.required(result, "result"));
            return instance;
        }
    }
}

/**
 * The organization policy verdict.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessResultPolicy extends AccountLoginProcessResult {

    @JsonProperty("kind")
    private final String kind = "policy";

    @Override
    public String getKind() { return kind; }

    /** The verdict from both original policy channels. */
    @JsonProperty("decision")
    private ForceLoginOrgsDecision decision;

    /** Original policy warnings for the host's configured logger. */
    @JsonProperty("warnings")
    private List<String> warnings;

    public ForceLoginOrgsDecision getDecision() { return decision; }
    public void setDecision(ForceLoginOrgsDecision decision) { this.decision = decision; }

    public List<String> getWarnings() { return warnings; }
    public void setWarnings(List<String> warnings) { this.warnings = warnings; }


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
        private ForceLoginOrgsDecision decision;
        private List<String> warnings;

        /**
         * Sets the {@code decision} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder decision(ForceLoginOrgsDecision value) {
            this.decision = value;
            return this;
        }

        /**
         * Sets the {@code warnings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder warnings(List<String> value) {
            this.warnings = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessResultPolicy build() {
            AccountLoginProcessResultPolicy instance = new AccountLoginProcessResultPolicy();
            instance.setDecision(WireJson.required(decision, "decision"));
            instance.setWarnings(WireJson.required(warnings, "warnings"));
            return instance;
        }
    }
}

/**
 * The authorization page for the original loopback flow.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AccountLoginProcessResultWeb extends AccountLoginProcessResult {

    @JsonProperty("kind")
    private final String kind = "web";

    @Override
    public String getKind() { return kind; }

    /** The authorization URL. */
    @JsonProperty("url")
    private String url;

    public String getUrl() { return url; }
    public void setUrl(String url) { this.url = url; }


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
        private String url;

        /**
         * Sets the {@code url} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder url(String value) {
            this.url = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountLoginProcessResultWeb build() {
            AccountLoginProcessResultWeb instance = new AccountLoginProcessResultWeb();
            instance.setUrl(WireJson.required(url, "url"));
            return instance;
        }
    }
}

/**
 * Relay endpoints from the original account owner and its captured credential environment.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AccountRelayBootstrapConfig(
    /** GitHub host of the active account. */
    @JsonProperty("relayHost") String relayHost,
    /** Mission Control endpoint, including a configured endpoint override. */
    @JsonProperty("missionControlUrl") String missionControlUrl,
    /** Whether an interactive flow can upgrade the active credential. */
    @JsonProperty("tokenUpgradeable") Boolean tokenUpgradeable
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
        private String relayHost;
        private String missionControlUrl;
        private Boolean tokenUpgradeable;

        /**
         * Sets the {@code relayHost} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder relayHost(String value) {
            this.relayHost = value;
            return this;
        }

        /**
         * Sets the {@code missionControlUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder missionControlUrl(String value) {
            this.missionControlUrl = value;
            return this;
        }

        /**
         * Sets the {@code tokenUpgradeable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder tokenUpgradeable(Boolean value) {
            this.tokenUpgradeable = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountRelayBootstrapConfig build() {
            return new AccountRelayBootstrapConfig(WireJson.required(relayHost, "relayHost"), WireJson.required(missionControlUrl, "missionControlUrl"),
                    WireJson.required(tokenUpgradeable, "tokenUpgradeable"));
        }
    }
}

/**
 * The authentication identity to enroll in Copilot Free.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AccountSubscribeCopilotFreeParams(
    /** Identity to enroll, in the shape `session.gitHubAuth.getCurrentAuthInfo` returns. The runtime resolves the credential for it, so no credential is sent. */
    @JsonProperty("identity") AuthIdentity identity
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
        private AuthIdentity identity;

        /**
         * Sets the {@code identity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder identity(AuthIdentity value) {
            this.identity = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountSubscribeCopilotFreeParams build() {
            return new AccountSubscribeCopilotFreeParams(WireJson.required(identity, "identity"));
        }
    }
}

/**
 * What came of a Copilot Free enrollment attempt.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AccountSubscribeCopilotFreeResult(
    /** `subscribed` when GitHub answered, and `status` then carries its answer. `no-token` when no credential could be resolved for the identity, which is the caller's cue to ask the user to sign in again rather than to report a failure. `failed` when the attempt itself errored, and `message` then explains it. */
    @JsonProperty("kind") String kind,
    /** GitHub's enrollment status when `kind` is `subscribed`, for example `subscribed` or `already_subscribed`. Absent otherwise. */
    @JsonProperty("status") String status,
    /** Explanation to show the user. Present on `failed`, and optionally alongside a `subscribed` status. */
    @JsonProperty("message") String message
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
        private String kind;
        private String status;
        private String message;

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder kind(String value) {
            this.kind = value;
            return this;
        }

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder status(String value) {
            this.status = value;
            return this;
        }

        /**
         * Sets the {@code message} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder message(String value) {
            this.message = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountSubscribeCopilotFreeResult build() {
            return new AccountSubscribeCopilotFreeResult(WireJson.required(kind, "kind"), status, message);
        }
    }
}

/**
 * An account offered by the original login persistence operation.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ProcessLoginAccount(
    /** The opaque account selector. */
    @JsonProperty("selectionId") String selectionId,
    /** The account host. */
    @JsonProperty("host") String host,
    /** The account login. */
    @JsonProperty("login") String login,
    /** The account provider kind. */
    @JsonProperty("kind") String kind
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
        private String selectionId;
        private String host;
        private String login;
        private String kind;

        /**
         * Sets the {@code selectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder selectionId(String value) {
            this.selectionId = value;
            return this;
        }

        /**
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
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
        public Builder login(String value) {
            this.login = value;
            return this;
        }

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder kind(String value) {
            this.kind = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ProcessLoginAccount build() {
            return new ProcessLoginAccount(WireJson.required(selectionId, "selectionId"), WireJson.required(host, "host"), WireJson.required(login, "login"), WireJson.required(kind, "kind"));
        }
    }
}

/**
 * The immutable configuration for one pre-session authentication owner.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ProcessLoginContext(
    /** The original configuration directory. Omission preserves the default root. */
    @JsonProperty("configDir") String configDir,
    /** The host environment snapshot used throughout credential resolution. */
    @JsonProperty("environment") Map<String, String> environment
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
        private String configDir;
        private Map<String, String> environment;

        /**
         * Sets the {@code configDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder configDir(String value) {
            this.configDir = value;
            return this;
        }

        /**
         * Sets the {@code environment} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder environment(Map<String, String> value) {
            this.environment = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ProcessLoginContext build() {
            return new ProcessLoginContext(configDir, WireJson.required(environment, "environment"));
        }
    }
}

/**
 * The original login persistence result, without credentials.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ProcessLoginPersistence(
    /** The original completed, needs-plaintext-consent, needs-account-selection, or declined status. */
    @JsonProperty("status") String status,
    /** The authenticated host, when available. */
    @JsonProperty("host") String host,
    /** The authenticated login, when available. */
    @JsonProperty("login") String login,
    /** The offered accounts, when account selection is required. */
    @JsonProperty("accounts") List<ProcessLoginAccount> accounts,
    /** The runtime's original user description, when host and login are available. */
    @JsonProperty("description") String description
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
        private String status;
        private String host;
        private String login;
        private List<ProcessLoginAccount> accounts;
        private String description;

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder status(String value) {
            this.status = value;
            return this;
        }

        /**
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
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
        public Builder login(String value) {
            this.login = value;
            return this;
        }

        /**
         * Sets the {@code accounts} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder accounts(List<ProcessLoginAccount> value) {
            this.accounts = value;
            return this;
        }

        /**
         * Sets the {@code description} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder description(String value) {
            this.description = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ProcessLoginPersistence build() {
            return new ProcessLoginPersistence(WireJson.required(status, "status"), host, login, accounts, description);
        }
    }
}

/**
 * The host facts used for the post-login organization policy evaluation.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ProcessLoginPolicyContext(
    /** The current host environment, including policy provenance restrictions. */
    @JsonProperty("environment") Map<String, String> environment,
    /** The original host platform, such as win32, darwin, or linux. */
    @JsonProperty("platform") String platform,
    /** The original user's home directory. */
    @JsonProperty("homeDirectory") String homeDirectory,
    /** The original host's Node.js version for the existing policy user agent. */
    @JsonProperty("processVersion") String processVersion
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
        private Map<String, String> environment;
        private String platform;
        private String homeDirectory;
        private String processVersion;

        /**
         * Sets the {@code environment} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder environment(Map<String, String> value) {
            this.environment = value;
            return this;
        }

        /**
         * Sets the {@code platform} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder platform(String value) {
            this.platform = value;
            return this;
        }

        /**
         * Sets the {@code homeDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder homeDirectory(String value) {
            this.homeDirectory = value;
            return this;
        }

        /**
         * Sets the {@code processVersion} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder processVersion(String value) {
            this.processVersion = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ProcessLoginPolicyContext build() {
            return new ProcessLoginPolicyContext(WireJson.required(environment, "environment"), WireJson.required(platform, "platform"), WireJson.required(homeDirectory, "homeDirectory"),
                    WireJson.required(processVersion, "processVersion"));
        }
    }
}
