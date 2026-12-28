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
import com.microsoft.copilot.generated.McpOauthHttpResponse;
import com.microsoft.copilot.generated.McpOauthWWWAuthenticateParams;
import java.util.Map;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code mcp.oauth} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionMcpOauthApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionMcpOauthApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Resolves a pending MCP OAuth request with a host-provided token, cancellation, or a noninteractive runtime refresh handoff when the request advertises runtimeRefreshSupported. Acceptance resolves the host response, not credential installation, reconnect, or the original tool invocation.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMcpOauthHandlePendingRequestResult> handlePendingRequest(SessionMcpOauthHandlePendingRequestParams params) {
        return caller.invoke("session.mcp.oauth.handlePendingRequest", RpcMapper.sessionParams(params, this.sessionId), SessionMcpOauthHandlePendingRequestResult.class);
    }

    /**
     * Notifies the session that MCP OAuth authentication succeeded and updated credentials were persisted, so cached tool definitions can be refreshed.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> authenticationStateChanged(SessionMcpOauthAuthenticationStateChangedParams params) {
        return caller.invoke("session.mcp.oauth.authenticationStateChanged", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Prepares an inert, expiring owned OAuth login bound to the original session requester and exact installation. Does not activate, connect, read credentials or open a browser.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMcpOauthPrepareLoginResult> prepareLogin(SessionMcpOauthPrepareLoginParams params) {
        return caller.invoke("session.mcp.oauth.prepareLogin", RpcMapper.sessionParams(params, this.sessionId), SessionMcpOauthPrepareLoginResult.class);
    }

    /**
     * Reserves a host-driven OAuth flow identity before authentication or cancellation.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> prepareFlow(SessionMcpOauthPrepareFlowParams params) {
        return caller.invoke("session.mcp.oauth.prepareFlow", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Cancels an exact host-driven OAuth flow on its original session requester.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> cancelFlow(SessionMcpOauthCancelFlowParams params) {
        return caller.invoke("session.mcp.oauth.cancelFlow", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Authenticates an arbitrary MCP URL through the original session credential owner, with correlated host progress and authorization callbacks.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpOauthAuthenticateResult> authenticate(SessionMcpOauthAuthenticateParams params) {
        return caller.invoke("session.mcp.oauth.authenticate", RpcMapper.sessionParams(params, this.sessionId), McpOauthAuthenticateResult.class);
    }

    /**
     * Checks whether the selected MCP credential owner has a valid access token.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Boolean> hasValidTokens(SessionMcpOauthHasValidTokensParams params) {
        return caller.invoke("session.mcp.oauth.hasValidTokens", RpcMapper.sessionParams(params, this.sessionId), Boolean.class);
    }

    /**
     * Attempts silent MCP token refresh without opening a browser.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Boolean> tryRefreshTokens(SessionMcpOauthTryRefreshTokensParams params) {
        return caller.invoke("session.mcp.oauth.tryRefreshTokens", RpcMapper.sessionParams(params, this.sessionId), Boolean.class);
    }

    /**
     * Stores a confidential MCP client's static secret in its selected credential owner.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> saveStaticClientSecret(SessionMcpOauthSaveStaticClientSecretParams params) {
        return caller.invoke("session.mcp.oauth.saveStaticClientSecret", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Releases an explicit host-owned MCP OAuth store on its original session requester.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> disposeStore(SessionMcpOauthDisposeStoreParams params) {
        return caller.invoke("session.mcp.oauth.disposeStore", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Completes a tokenless initialize handshake for an unsaved remote MCP URL, preserving session egress and the refusing authentication challenge.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpOauthTestConnectionResult> testConnection(SessionMcpOauthTestConnectionParams params) {
        return caller.invoke("session.mcp.oauth.testConnection", RpcMapper.sessionParams(params, this.sessionId), McpOauthTestConnectionResult.class);
    }

    /**
     * Derives an MCP credential key through the selected session account and store owner.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<String> storeKey(SessionMcpOauthStoreKeyParams params) {
        return caller.invoke("session.mcp.oauth.storeKey", RpcMapper.sessionParams(params, this.sessionId), String.class);
    }

    /**
     * Starts OAuth authentication for a remote MCP server. Owned servers require the original one-use prepareLogin handle and exact installation ID; manual servers retain the existing direct login behaviour.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMcpOauthLoginResult> login(SessionMcpOauthLoginParams params) {
        return caller.invoke("session.mcp.oauth.login", RpcMapper.sessionParams(params, this.sessionId), SessionMcpOauthLoginResult.class);
    }

    /**
     * Completes a runtime-managed MCP OAuth login after the authorization server redirects to a host-managed callback URL.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> complete(SessionMcpOauthCompleteParams params) {
        return caller.invoke("session.mcp.oauth.complete", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Passively probes a configured remote MCP server to classify whether OAuth is required or a cached/override token is accepted. Does not start OAuth, emit pending OAuth requests, or mutate MCP connection state.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<McpOauthProbeResult> probe(SessionMcpOauthProbeParams params) {
        return caller.invoke("session.mcp.oauth.probe", RpcMapper.sessionParams(params, this.sessionId), McpOauthProbeResult.class);
    }

    /**
     * Cancels the exact owned OAuth login issued to this original session requester, without clearing shared credentials.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMcpOauthCancelLoginResult> cancelLogin(SessionMcpOauthCancelLoginParams params) {
        return caller.invoke("session.mcp.oauth.cancelLogin", RpcMapper.sessionParams(params, this.sessionId), SessionMcpOauthCancelLoginResult.class);
    }

    /**
     * Responds to a pending MCP OAuth authorization request by its request id.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionMcpOauthRespondResult> respond(SessionMcpOauthRespondParams params) {
        return caller.invoke("session.mcp.oauth.respond", RpcMapper.sessionParams(params, this.sessionId), SessionMcpOauthRespondResult.class);
    }

}

/**
 * Token projection for the existing host-delegated provider.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpOauthAuthenticateResult(
    /** Access token from the runtime-owned store. */
    @JsonProperty("accessToken") String accessToken,
    /** Token scheme. Defaults to Bearer. */
    @JsonProperty("tokenType") String tokenType,
    /** Remaining lifetime in seconds when the issuer supplied an expiry. */
    @JsonProperty("expiresIn") Long expiresIn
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
        private String accessToken;
        private String tokenType;
        private Long expiresIn;

        /**
         * Sets the {@code accessToken} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder accessToken(String value) {
            this.accessToken = value;
            return this;
        }

        /**
         * Sets the {@code tokenType} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder tokenType(String value) {
            this.tokenType = value;
            return this;
        }

        /**
         * Sets the {@code expiresIn} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder expiresIn(Long value) {
            this.expiresIn = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpOauthAuthenticateResult build() {
            return new McpOauthAuthenticateResult(WireJson.required(accessToken, "accessToken"), WireJson.required(tokenType, "tokenType"), expiresIn);
        }
    }
}

/**
 * A pre-registered OAuth client for this attempt.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpOauthFlowStaticClientConfig(
    /** Pre-registered client identifier. */
    @JsonProperty("clientId") String clientId,
    /** Ephemeral secret that the runtime never persists. */
    @JsonProperty("clientSecret") String clientSecret,
    /** Whether this client has no secret. Defaults to true. */
    @JsonProperty("publicClient") Boolean publicClient,
    /** OAuth grant override. */
    @JsonProperty("grantType") McpOauthLoginGrantType grantType,
    /** Scope used when the server omits its challenge scope. */
    @JsonProperty("scope") String scope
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
        private String clientId;
        private String clientSecret;
        private Boolean publicClient;
        private McpOauthLoginGrantType grantType;
        private String scope;

        /**
         * Sets the {@code clientId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientId(String value) {
            this.clientId = value;
            return this;
        }

        /**
         * Sets the {@code clientSecret} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientSecret(String value) {
            this.clientSecret = value;
            return this;
        }

        /**
         * Sets the {@code publicClient} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder publicClient(Boolean value) {
            this.publicClient = value;
            return this;
        }

        /**
         * Sets the {@code grantType} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder grantType(McpOauthLoginGrantType value) {
            this.grantType = value;
            return this;
        }

        /**
         * Sets the {@code scope} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder scope(String value) {
            this.scope = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpOauthFlowStaticClientConfig build() {
            return new McpOauthFlowStaticClientConfig(WireJson.required(clientId, "clientId"), clientSecret, publicClient, grantType, scope);
        }
    }
}

/**
 * Outcome of the tokenless handshake, with the original challenge when available.
 *
 * @since 1.0.0
 */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.EXISTING_PROPERTY, property = "status", visible = true)
@JsonSubTypes({
    @JsonSubTypes.Type(value = McpOauthTestConnectionResultConnected.class, name = "connected"),
    @JsonSubTypes.Type(value = McpOauthTestConnectionResultNeedsAuth.class, name = "needs-auth"),
    @JsonSubTypes.Type(value = McpOauthTestConnectionResultFailed.class, name = "failed")
})
@JsonIgnoreProperties(ignoreUnknown = true)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
abstract class McpOauthTestConnectionResult {

    /**
     * Returns the discriminator value for this variant.
     *
     * @return the status discriminator
     */
    public abstract String getStatus();
}

/**
 * The server accepted an unauthenticated initialize request.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class McpOauthTestConnectionResultConnected extends McpOauthTestConnectionResult {

    @JsonProperty("status")
    private final String status = "connected";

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
        public McpOauthTestConnectionResultConnected build() {
            McpOauthTestConnectionResultConnected instance = new McpOauthTestConnectionResultConnected();
            return instance;
        }
    }
}

/**
 * The handshake failed for a reason other than authentication.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class McpOauthTestConnectionResultFailed extends McpOauthTestConnectionResult {

    @JsonProperty("status")
    private final String status = "failed";

    @Override
    public String getStatus() { return status; }

    /** Transport or session policy failure detail. */
    @JsonProperty("error")
    private String error;

    public String getError() { return error; }
    public void setError(String error) { this.error = error; }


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
        private String error;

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
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpOauthTestConnectionResultFailed build() {
            McpOauthTestConnectionResultFailed instance = new McpOauthTestConnectionResultFailed();
            instance.setError(WireJson.required(error, "error"));
            return instance;
        }
    }
}

/**
 * The server refused the initialize request with an authentication challenge.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class McpOauthTestConnectionResultNeedsAuth extends McpOauthTestConnectionResult {

    @JsonProperty("status")
    private final String status = "needs-auth";

    @Override
    public String getStatus() { return status; }

    /** The transport's authentication error message. */
    @JsonProperty("error")
    private String error;

    /** Raw WWW-Authenticate header, when the refusing response supplies one. */
    @JsonProperty("wwwAuthenticateHeader")
    private String wwwAuthenticateHeader;

    /** Parsed challenge parameters from the refusing HTTP response. */
    @JsonProperty("wwwAuthenticateParams")
    private McpOauthWWWAuthenticateParams wwwAuthenticateParams;

    /** Exact refusing HTTP response, when the transport captured it. */
    @JsonProperty("httpResponse")
    private McpOauthHttpResponse httpResponse;

    public String getError() { return error; }
    public void setError(String error) { this.error = error; }

    public String getWwwAuthenticateHeader() { return wwwAuthenticateHeader; }
    public void setWwwAuthenticateHeader(String wwwAuthenticateHeader) { this.wwwAuthenticateHeader = wwwAuthenticateHeader; }

    public McpOauthWWWAuthenticateParams getWwwAuthenticateParams() { return wwwAuthenticateParams; }
    public void setWwwAuthenticateParams(McpOauthWWWAuthenticateParams wwwAuthenticateParams) { this.wwwAuthenticateParams = wwwAuthenticateParams; }

    public McpOauthHttpResponse getHttpResponse() { return httpResponse; }
    public void setHttpResponse(McpOauthHttpResponse httpResponse) { this.httpResponse = httpResponse; }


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
        private String error;
        private String wwwAuthenticateHeader;
        private McpOauthWWWAuthenticateParams wwwAuthenticateParams;
        private McpOauthHttpResponse httpResponse;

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
         * Sets the {@code wwwAuthenticateHeader} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder wwwAuthenticateHeader(String value) {
            this.wwwAuthenticateHeader = value;
            return this;
        }

        /**
         * Sets the {@code wwwAuthenticateParams} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder wwwAuthenticateParams(McpOauthWWWAuthenticateParams value) {
            this.wwwAuthenticateParams = value;
            return this;
        }

        /**
         * Sets the {@code httpResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder httpResponse(McpOauthHttpResponse value) {
            this.httpResponse = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpOauthTestConnectionResultNeedsAuth build() {
            McpOauthTestConnectionResultNeedsAuth instance = new McpOauthTestConnectionResultNeedsAuth();
            instance.setError(WireJson.required(error, "error"));
            instance.setWwwAuthenticateHeader(wwwAuthenticateHeader);
            instance.setWwwAuthenticateParams(wwwAuthenticateParams);
            instance.setHttpResponse(httpResponse);
            return instance;
        }
    }
}

/**
 * Remote protocol selected for the tokenless handshake.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum McpOauthTestConnectionTransport {
    /** The {@code http} variant. */
    HTTP("http"),
    /** The {@code sse} variant. */
    SSE("sse");

    private final String value;
    McpOauthTestConnectionTransport(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static McpOauthTestConnectionTransport fromValue(String value) {
        return WireJson.enumValue(values(), McpOauthTestConnectionTransport::getValue, value, "McpOauthTestConnectionTransport");
    }
}

/**
 * Full host-driven authentication for an arbitrary, possibly unsaved, MCP URL.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMcpOauthAuthenticateParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Correlation identity reserved through prepareFlow. */
    @JsonProperty("flowId") String flowId,
    /** MCP endpoint, without a requirement for saved configuration. */
    @JsonProperty("serverUrl") String serverUrl,
    /** Use environment session claims for a hostless compatibility call, while retaining this requester's egress authority. */
    @JsonProperty("sessionless") Boolean sessionless,
    /** Credential owner. Omission uses the authoritative session store. */
    @JsonProperty("store") Object store,
    /** Proxy fallback when the session has not published an egress entry. */
    @JsonProperty("sandboxProxy") String sandboxProxy,
    /** Static OAuth client settings for this attempt. */
    @JsonProperty("staticClientConfig") McpOauthFlowStaticClientConfig staticClientConfig,
    /** Space-delimited OAuth scopes configured for the server, used when the server challenge omits scope. */
    @JsonProperty("configuredScope") String configuredScope,
    /** Bypass cached grants for explicit account selection. */
    @JsonProperty("forceReauth") Boolean forceReauth,
    /** Fail with browser_required when silent authentication cannot complete. */
    @JsonProperty("browserless") Boolean browserless,
    /** Start device authorization instead of a browser flow. */
    @JsonProperty("forceDeviceCode") Boolean forceDeviceCode,
    /** Let the host present the authorization URL without a runtime browser launch. */
    @JsonProperty("skipBrowserOpen") Boolean skipBrowserOpen,
    /** Authorization timeout in milliseconds. Defaults to five minutes. */
    @JsonProperty("authorizationTimeoutMs") Long authorizationTimeoutMs,
    /** Override the device authorization poll interval in milliseconds. */
    @JsonProperty("deviceCodePollIntervalMs") Long deviceCodePollIntervalMs,
    /** Delay before the runtime offers device authorization. */
    @JsonProperty("deviceCodeOfferTimeoutMs") Long deviceCodeOfferTimeoutMs,
    /** Display name for new dynamic client registrations. */
    @JsonProperty("clientName") String clientName,
    /** Client metadata document URL. Omission uses the session identity. */
    @JsonProperty("clientIdMetadataUrl") String clientIdMetadataUrl,
    /** Text displayed after a successful loopback callback. */
    @JsonProperty("callbackSuccessMessage") String callbackSuccessMessage,
    /** Fixed callback port. A busy port fails without fallback. */
    @JsonProperty("redirectPort") Long redirectPort,
    /** Custom callback path for the OAuth loopback redirect URI. */
    @JsonProperty("redirectPath") String redirectPath,
    /** Reject the cached access token but permit a refresh grant. */
    @JsonProperty("skipCachedAccessToken") Boolean skipCachedAccessToken,
    /** Preserve previously granted scopes during additional consent. */
    @JsonProperty("includeExistingTokenScopes") Boolean includeExistingTokenScopes,
    /** Preserve replacement policy when another pending flow owns consent. */
    @JsonProperty("preservePendingFlowReplacementFlags") Boolean preservePendingFlowReplacementFlags,
    /** Challenge captured by the host, including an empty challenge. */
    @JsonProperty("wwwAuthenticateParams") McpOauthWWWAuthenticateParams wwwAuthenticateParams,
    /** Raw protected-resource metadata already fetched by the host. */
    @JsonProperty("resourceMetadata") String resourceMetadata,
    /** Configured MCP server name, shown in the account broker's sign-in window title. */
    @JsonProperty("serverName") String serverName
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
        private String serverUrl;
        private Boolean sessionless;
        private Object store;
        private String sandboxProxy;
        private McpOauthFlowStaticClientConfig staticClientConfig;
        private String configuredScope;
        private Boolean forceReauth;
        private Boolean browserless;
        private Boolean forceDeviceCode;
        private Boolean skipBrowserOpen;
        private Long authorizationTimeoutMs;
        private Long deviceCodePollIntervalMs;
        private Long deviceCodeOfferTimeoutMs;
        private String clientName;
        private String clientIdMetadataUrl;
        private String callbackSuccessMessage;
        private Long redirectPort;
        private String redirectPath;
        private Boolean skipCachedAccessToken;
        private Boolean includeExistingTokenScopes;
        private Boolean preservePendingFlowReplacementFlags;
        private McpOauthWWWAuthenticateParams wwwAuthenticateParams;
        private String resourceMetadata;
        private String serverName;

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
         * Sets the {@code serverUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder serverUrl(String value) {
            this.serverUrl = value;
            return this;
        }

        /**
         * Sets the {@code sessionless} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionless(Boolean value) {
            this.sessionless = value;
            return this;
        }

        /**
         * Sets the {@code store} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder store(Object value) {
            this.store = value;
            return this;
        }

        /**
         * Sets the {@code sandboxProxy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sandboxProxy(String value) {
            this.sandboxProxy = value;
            return this;
        }

        /**
         * Sets the {@code staticClientConfig} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder staticClientConfig(McpOauthFlowStaticClientConfig value) {
            this.staticClientConfig = value;
            return this;
        }

        /**
         * Sets the {@code configuredScope} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configuredScope(String value) {
            this.configuredScope = value;
            return this;
        }

        /**
         * Sets the {@code forceReauth} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder forceReauth(Boolean value) {
            this.forceReauth = value;
            return this;
        }

        /**
         * Sets the {@code browserless} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder browserless(Boolean value) {
            this.browserless = value;
            return this;
        }

        /**
         * Sets the {@code forceDeviceCode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder forceDeviceCode(Boolean value) {
            this.forceDeviceCode = value;
            return this;
        }

        /**
         * Sets the {@code skipBrowserOpen} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder skipBrowserOpen(Boolean value) {
            this.skipBrowserOpen = value;
            return this;
        }

        /**
         * Sets the {@code authorizationTimeoutMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder authorizationTimeoutMs(Long value) {
            this.authorizationTimeoutMs = value;
            return this;
        }

        /**
         * Sets the {@code deviceCodePollIntervalMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder deviceCodePollIntervalMs(Long value) {
            this.deviceCodePollIntervalMs = value;
            return this;
        }

        /**
         * Sets the {@code deviceCodeOfferTimeoutMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder deviceCodeOfferTimeoutMs(Long value) {
            this.deviceCodeOfferTimeoutMs = value;
            return this;
        }

        /**
         * Sets the {@code clientName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder clientName(String value) {
            this.clientName = value;
            return this;
        }

        /**
         * Sets the {@code clientIdMetadataUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder clientIdMetadataUrl(String value) {
            this.clientIdMetadataUrl = value;
            return this;
        }

        /**
         * Sets the {@code callbackSuccessMessage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder callbackSuccessMessage(String value) {
            this.callbackSuccessMessage = value;
            return this;
        }

        /**
         * Sets the {@code redirectPort} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder redirectPort(Long value) {
            this.redirectPort = value;
            return this;
        }

        /**
         * Sets the {@code redirectPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder redirectPath(String value) {
            this.redirectPath = value;
            return this;
        }

        /**
         * Sets the {@code skipCachedAccessToken} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder skipCachedAccessToken(Boolean value) {
            this.skipCachedAccessToken = value;
            return this;
        }

        /**
         * Sets the {@code includeExistingTokenScopes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder includeExistingTokenScopes(Boolean value) {
            this.includeExistingTokenScopes = value;
            return this;
        }

        /**
         * Sets the {@code preservePendingFlowReplacementFlags} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder preservePendingFlowReplacementFlags(Boolean value) {
            this.preservePendingFlowReplacementFlags = value;
            return this;
        }

        /**
         * Sets the {@code wwwAuthenticateParams} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder wwwAuthenticateParams(McpOauthWWWAuthenticateParams value) {
            this.wwwAuthenticateParams = value;
            return this;
        }

        /**
         * Sets the {@code resourceMetadata} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder resourceMetadata(String value) {
            this.resourceMetadata = value;
            return this;
        }

        /**
         * Sets the {@code serverName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder serverName(String value) {
            this.serverName = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMcpOauthAuthenticateParams build() {
            return new SessionMcpOauthAuthenticateParams(sessionId, WireJson.required(flowId, "flowId"), WireJson.required(serverUrl, "serverUrl"), sessionless, store, sandboxProxy,
                    staticClientConfig, configuredScope, forceReauth, browserless, forceDeviceCode, skipBrowserOpen, authorizationTimeoutMs, deviceCodePollIntervalMs, deviceCodeOfferTimeoutMs,
                    clientName, clientIdMetadataUrl, callbackSuccessMessage, redirectPort, redirectPath, skipCachedAccessToken, includeExistingTokenScopes, preservePendingFlowReplacementFlags,
                    wwwAuthenticateParams, resourceMetadata, serverName);
        }
    }
}

/**
 * Correlation identity reserved before an effectful authentication request.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMcpOauthCancelFlowParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Host-chosen identity, unique within this session requester. */
    @JsonProperty("flowId") String flowId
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
        private String flowId;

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
         * Sets the {@code flowId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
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
        public SessionMcpOauthCancelFlowParams build() {
            return new SessionMcpOauthCancelFlowParams(sessionId, WireJson.required(flowId, "flowId"));
        }
    }
}

/**
 * Dispose an explicit host store without altering the session authorizer's owner.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMcpOauthDisposeStoreParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Host-selected identity of the explicit store. */
    @JsonProperty("storeId") String storeId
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
        private String storeId;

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
         * Sets the {@code storeId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder storeId(String value) {
            this.storeId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMcpOauthDisposeStoreParams build() {
            return new SessionMcpOauthDisposeStoreParams(sessionId, WireJson.required(storeId, "storeId"));
        }
    }
}

/**
 * A narrow token-validity query against the chosen credential owner.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMcpOauthHasValidTokensParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Runtime OAuth credential key. */
    @JsonProperty("storeKey") String storeKey,
    /** Preserve hostless credential and account selection. */
    @JsonProperty("sessionless") Boolean sessionless,
    /** Credential owner. Omission uses the authoritative session store. */
    @JsonProperty("store") Object store,
    /** Static client identity required for refresh, when configured. */
    @JsonProperty("staticClientConfig") McpOauthFlowStaticClientConfig staticClientConfig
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
        private String storeKey;
        private Boolean sessionless;
        private Object store;
        private McpOauthFlowStaticClientConfig staticClientConfig;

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
         * Sets the {@code storeKey} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder storeKey(String value) {
            this.storeKey = value;
            return this;
        }

        /**
         * Sets the {@code sessionless} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionless(Boolean value) {
            this.sessionless = value;
            return this;
        }

        /**
         * Sets the {@code store} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder store(Object value) {
            this.store = value;
            return this;
        }

        /**
         * Sets the {@code staticClientConfig} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder staticClientConfig(McpOauthFlowStaticClientConfig value) {
            this.staticClientConfig = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMcpOauthHasValidTokensParams build() {
            return new SessionMcpOauthHasValidTokensParams(sessionId, WireJson.required(storeKey, "storeKey"), sessionless, store, staticClientConfig);
        }
    }
}

/**
 * Correlation identity reserved before an effectful authentication request.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMcpOauthPrepareFlowParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Host-chosen identity, unique within this session requester. */
    @JsonProperty("flowId") String flowId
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
        private String flowId;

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
         * Sets the {@code flowId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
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
        public SessionMcpOauthPrepareFlowParams build() {
            return new SessionMcpOauthPrepareFlowParams(sessionId, WireJson.required(flowId, "flowId"));
        }
    }
}

/**
 * Persist a confidential client's static secret without exposing token-store CRUD.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMcpOauthSaveStaticClientSecretParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Runtime OAuth credential key. */
    @JsonProperty("storeKey") String storeKey,
    /** Preserve hostless credential and account selection. */
    @JsonProperty("sessionless") Boolean sessionless,
    /** Secret to persist in the selected credential owner. */
    @JsonProperty("secret") String secret,
    /** Credential owner. Omission uses the authoritative session store. */
    @JsonProperty("store") Object store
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
        private String storeKey;
        private Boolean sessionless;
        private String secret;
        private Object store;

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
         * Sets the {@code storeKey} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder storeKey(String value) {
            this.storeKey = value;
            return this;
        }

        /**
         * Sets the {@code sessionless} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionless(Boolean value) {
            this.sessionless = value;
            return this;
        }

        /**
         * Sets the {@code secret} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder secret(String value) {
            this.secret = value;
            return this;
        }

        /**
         * Sets the {@code store} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder store(Object value) {
            this.store = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMcpOauthSaveStaticClientSecretParams build() {
            return new SessionMcpOauthSaveStaticClientSecretParams(sessionId, WireJson.required(storeKey, "storeKey"), sessionless, WireJson.required(secret, "secret"), store);
        }
    }
}

/**
 * Derive a credential key through the selected account and store owner.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMcpOauthStoreKeyParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** MCP endpoint whose credentials the key identifies. */
    @JsonProperty("serverUrl") String serverUrl,
    /** Static OAuth client identity, when configured. */
    @JsonProperty("clientId") String clientId,
    /** Metadata document identity when no static client is configured. */
    @JsonProperty("clientIdMetadataUrl") String clientIdMetadataUrl,
    /** Credential owner. Omission uses the authoritative session store. */
    @JsonProperty("store") Object store,
    /** Preserve hostless credential and account selection. */
    @JsonProperty("sessionless") Boolean sessionless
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
        private String serverUrl;
        private String clientId;
        private String clientIdMetadataUrl;
        private Object store;
        private Boolean sessionless;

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
         * Sets the {@code serverUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverUrl(String value) {
            this.serverUrl = value;
            return this;
        }

        /**
         * Sets the {@code clientId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientId(String value) {
            this.clientId = value;
            return this;
        }

        /**
         * Sets the {@code clientIdMetadataUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientIdMetadataUrl(String value) {
            this.clientIdMetadataUrl = value;
            return this;
        }

        /**
         * Sets the {@code store} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder store(Object value) {
            this.store = value;
            return this;
        }

        /**
         * Sets the {@code sessionless} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionless(Boolean value) {
            this.sessionless = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMcpOauthStoreKeyParams build() {
            return new SessionMcpOauthStoreKeyParams(sessionId, WireJson.required(serverUrl, "serverUrl"), clientId, clientIdMetadataUrl, store, sessionless);
        }
    }
}

/**
 * Tokenless initialize handshake for a possibly unsaved remote MCP server.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMcpOauthTestConnectionParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Remote endpoint to initialize without an OAuth token. */
    @JsonProperty("url") String url,
    /** Transport. Omission selects Streamable HTTP. */
    @JsonProperty("type") McpOauthTestConnectionTransport type,
    /** Headers sent during the handshake. */
    @JsonProperty("headers") Map<String, String> headers,
    /** Proxy fallback when no session egress entry exists. */
    @JsonProperty("sandboxProxy") String sandboxProxy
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
        private String url;
        private McpOauthTestConnectionTransport type;
        private Map<String, String> headers;
        private String sandboxProxy;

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
         * Sets the {@code url} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder url(String value) {
            this.url = value;
            return this;
        }

        /**
         * Sets the {@code type} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder type(McpOauthTestConnectionTransport value) {
            this.type = value;
            return this;
        }

        /**
         * Sets the {@code headers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder headers(Map<String, String> value) {
            this.headers = value;
            return this;
        }

        /**
         * Sets the {@code sandboxProxy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sandboxProxy(String value) {
            this.sandboxProxy = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMcpOauthTestConnectionParams build() {
            return new SessionMcpOauthTestConnectionParams(sessionId, WireJson.required(url, "url"), type, headers, sandboxProxy);
        }
    }
}

/**
 * A narrow token-validity query against the chosen credential owner.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionMcpOauthTryRefreshTokensParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Runtime OAuth credential key. */
    @JsonProperty("storeKey") String storeKey,
    /** Preserve hostless credential and account selection. */
    @JsonProperty("sessionless") Boolean sessionless,
    /** Credential owner. Omission uses the authoritative session store. */
    @JsonProperty("store") Object store,
    /** Static client identity required for refresh, when configured. */
    @JsonProperty("staticClientConfig") McpOauthFlowStaticClientConfig staticClientConfig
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
        private String storeKey;
        private Boolean sessionless;
        private Object store;
        private McpOauthFlowStaticClientConfig staticClientConfig;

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
         * Sets the {@code storeKey} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder storeKey(String value) {
            this.storeKey = value;
            return this;
        }

        /**
         * Sets the {@code sessionless} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionless(Boolean value) {
            this.sessionless = value;
            return this;
        }

        /**
         * Sets the {@code store} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder store(Object value) {
            this.store = value;
            return this;
        }

        /**
         * Sets the {@code staticClientConfig} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder staticClientConfig(McpOauthFlowStaticClientConfig value) {
            this.staticClientConfig = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionMcpOauthTryRefreshTokensParams build() {
            return new SessionMcpOauthTryRefreshTokensParams(sessionId, WireJson.required(storeKey, "storeKey"), sessionless, store, staticClientConfig);
        }
    }
}
