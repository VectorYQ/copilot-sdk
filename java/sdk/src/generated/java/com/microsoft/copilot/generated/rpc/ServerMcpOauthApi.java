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
 * API methods for the {@code mcp.oauth} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerMcpOauthApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerMcpOauthApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Reads the static OAuth client a remote MCP server configuration pins, so a host can decide whether to register a client dynamically or reuse the configured one. Omits `clientConfig` when no non-empty `oauthClientId` is configured. The client secret is deliberately never carried here: the runtime loads it from the OAuth secret store at flow time.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpOauthStaticClientConfigResult> staticClientConfig(McpOauthStaticClientConfigParams params) {
        return caller.invoke("mcp.oauth.staticClientConfig", params, McpOauthStaticClientConfigResult.class);
    }

    /**
     * Reads raw protected-resource metadata after a 401 establishes that OAuth is required. Uses the metadata URL from the server's `WWW-Authenticate` challenge when provided; otherwise, tries conventional metadata endpoints derived from the request URL. A host configuring a remote server interactively needs the unparsed document to classify the challenge before it starts OAuth. The request URL and each metadata URL pass through the named session's egress policy and sandbox proxy. The runtime refuses URLs that the session may not reach.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpOauthFetchProtectedResourceMetadataResult> fetchProtectedResourceMetadata(McpOauthFetchProtectedResourceMetadataParams params) {
        return caller.invoke("mcp.oauth.fetchProtectedResourceMetadata", params, McpOauthFetchProtectedResourceMetadataResult.class);
    }

    /**
     * Asks a remote MCP server's authorization server whether it supports Dynamic Client Registration, after a 401 has already established that OAuth is required. A host configuring a remote server interactively needs this to choose between registering a client automatically and asking the user for client credentials. The request travels through the named session's egress policy and sandbox proxy, so a server that session may not reach is refused rather than contacted.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpOauthCheckDcrSupportResult> checkDcrSupport(McpOauthCheckDcrSupportParams params) {
        return caller.invoke("mcp.oauth.checkDcrSupport", params, McpOauthCheckDcrSupportResult.class);
    }

    /**
     * Reports whether an authorization server URL belongs to Microsoft Entra ID. Entra does not support Dynamic Client Registration, so a host that finds no DCR support can still authorize against it with a pre-registered client instead of asking the user for client credentials.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<McpOauthIsMicrosoftAuthorizationServerResult> isMicrosoftAuthorizationServer(McpOauthIsMicrosoftAuthorizationServerParams params) {
        return caller.invoke("mcp.oauth.isMicrosoftAuthorizationServer", params, McpOauthIsMicrosoftAuthorizationServerResult.class);
    }

}

/**
 * A remote MCP server whose authorization server should be asked about Dynamic Client Registration.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpOauthCheckDcrSupportParams(
    /** URL of the remote MCP server that answered 401. */
    @JsonProperty("serverUrl") String serverUrl,
    /** Raw protected-resource metadata text from the server's `WWW-Authenticate` challenge. Omit to discover the authorization server from the server URL instead. */
    @JsonProperty("resourceMetadataText") String resourceMetadataText,
    /** Proxy the request must travel through. Omit to use the session's own egress settings. */
    @JsonProperty("sandboxProxy") String sandboxProxy,
    /** Locally owned session whose egress policy and sandbox proxy constrain the request. Omitted or nonlocal session IDs provide no local session egress state. */
    @JsonProperty("sessionId") String sessionId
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
        private String serverUrl;
        private String resourceMetadataText;
        private String sandboxProxy;
        private String sessionId;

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
         * Sets the {@code resourceMetadataText} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder resourceMetadataText(String value) {
            this.resourceMetadataText = value;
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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpOauthCheckDcrSupportParams build() {
            return new McpOauthCheckDcrSupportParams(WireJson.required(serverUrl, "serverUrl"), resourceMetadataText, sandboxProxy, sessionId);
        }
    }
}

/**
 * Whether the server's authorization server registers clients dynamically.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpOauthCheckDcrSupportResult(
    /** Whether the authorization server advertises a client registration endpoint. */
    @JsonProperty("supportsDcr") Boolean supportsDcr,
    /** Authorization server the metadata pointed at. Absent when none could be discovered. */
    @JsonProperty("authorizationServerUrl") String authorizationServerUrl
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
        private Boolean supportsDcr;
        private String authorizationServerUrl;

        /**
         * Sets the {@code supportsDcr} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder supportsDcr(Boolean value) {
            this.supportsDcr = value;
            return this;
        }

        /**
         * Sets the {@code authorizationServerUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder authorizationServerUrl(String value) {
            this.authorizationServerUrl = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpOauthCheckDcrSupportResult build() {
            return new McpOauthCheckDcrSupportResult(WireJson.required(supportsDcr, "supportsDcr"), authorizationServerUrl);
        }
    }
}

/**
 * An OAuth challenge from a remote MCP server whose protected-resource metadata should be read.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpOauthFetchProtectedResourceMetadataParams(
    /** URL of the remote MCP server that answered 401. */
    @JsonProperty("requestUrl") String requestUrl,
    /** Request headers the configured server sends, as a serialized JSON object. Omit to send none. */
    @JsonProperty("headersJson") String headersJson,
    /** Metadata URL named in the server's `WWW-Authenticate` challenge. Omit to try conventional metadata endpoints derived from the request URL. It is server-controlled, so it passes the same egress policy check as the request URL. */
    @JsonProperty("resourceMetadataUrl") String resourceMetadataUrl,
    /** User agent to send. Omit to use the runtime's own. */
    @JsonProperty("userAgent") String userAgent,
    /** Proxy the request must travel through. Omit to use the session's own egress settings. */
    @JsonProperty("sandboxProxy") String sandboxProxy,
    /** Locally owned session whose egress policy and sandbox proxy constrain the request. Omitted or nonlocal session IDs provide no local session egress state. */
    @JsonProperty("sessionId") String sessionId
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
        private String requestUrl;
        private String headersJson;
        private String resourceMetadataUrl;
        private String userAgent;
        private String sandboxProxy;
        private String sessionId;

        /**
         * Sets the {@code requestUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requestUrl(String value) {
            this.requestUrl = value;
            return this;
        }

        /**
         * Sets the {@code headersJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder headersJson(String value) {
            this.headersJson = value;
            return this;
        }

        /**
         * Sets the {@code resourceMetadataUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder resourceMetadataUrl(String value) {
            this.resourceMetadataUrl = value;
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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpOauthFetchProtectedResourceMetadataParams build() {
            return new McpOauthFetchProtectedResourceMetadataParams(WireJson.required(requestUrl, "requestUrl"), headersJson, resourceMetadataUrl, userAgent, sandboxProxy, sessionId);
        }
    }
}

/**
 * Raw protected-resource metadata from the explicit metadata URL or conventional discovery.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpOauthFetchProtectedResourceMetadataResult(
    /** Metadata document exactly as the server returned it, unparsed. Absent when no document could be read from the explicit metadata URL or, when omitted, the conventional metadata endpoints. */
    @JsonProperty("metadataText") String metadataText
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
        private String metadataText;

        /**
         * Sets the {@code metadataText} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder metadataText(String value) {
            this.metadataText = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpOauthFetchProtectedResourceMetadataResult build() {
            return new McpOauthFetchProtectedResourceMetadataResult(metadataText);
        }
    }
}

/**
 * An authorization server URL to classify.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpOauthIsMicrosoftAuthorizationServerParams(
    /** Authorization server URL, typically the one `mcp.oauth.checkDcrSupport` discovered. */
    @JsonProperty("authorizationServerUrl") String authorizationServerUrl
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
        private String authorizationServerUrl;

        /**
         * Sets the {@code authorizationServerUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder authorizationServerUrl(String value) {
            this.authorizationServerUrl = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpOauthIsMicrosoftAuthorizationServerParams build() {
            return new McpOauthIsMicrosoftAuthorizationServerParams(WireJson.required(authorizationServerUrl, "authorizationServerUrl"));
        }
    }
}

/**
 * Whether the URL is a Microsoft Entra ID authorization server.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpOauthIsMicrosoftAuthorizationServerResult(
    /** Whether the host is one Microsoft Entra ID serves authorization from. */
    @JsonProperty("isMicrosoftAuthorizationServer") Boolean isMicrosoftAuthorizationServer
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
        private Boolean isMicrosoftAuthorizationServer;

        /**
         * Sets the {@code isMicrosoftAuthorizationServer} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder isMicrosoftAuthorizationServer(Boolean value) {
            this.isMicrosoftAuthorizationServer = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpOauthIsMicrosoftAuthorizationServerResult build() {
            return new McpOauthIsMicrosoftAuthorizationServerResult(WireJson.required(isMicrosoftAuthorizationServer, "isMicrosoftAuthorizationServer"));
        }
    }
}

/**
 * An OAuth client a server configuration pins, without its secret.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpOauthStaticClientConfig(
    /** Configured OAuth client identifier. */
    @JsonProperty("clientId") String clientId,
    /** Whether the configuration declares a public client. Absent when the configuration does not say, which the flow reads as a public client. */
    @JsonProperty("publicClient") Boolean publicClient,
    /** Grant type, carried only when the configuration pins the headless `client_credentials` flow. Absent for the default interactive authorization-code flow. */
    @JsonProperty("grantType") McpServerConfigHttpOauthGrantType grantType,
    /** Configured OAuth scopes joined into one space-delimited scope value. Absent when the configuration specifies no scopes. */
    @JsonProperty("scope") String scope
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
        private String clientId;
        private Boolean publicClient;
        private McpServerConfigHttpOauthGrantType grantType;
        private String scope;

        /**
         * Sets the {@code clientId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder clientId(String value) {
            this.clientId = value;
            return this;
        }

        /**
         * Sets the {@code publicClient} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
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
        @com.microsoft.copilot.CopilotExperimental
        public Builder grantType(McpServerConfigHttpOauthGrantType value) {
            this.grantType = value;
            return this;
        }

        /**
         * Sets the {@code scope} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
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
        public McpOauthStaticClientConfig build() {
            return new McpOauthStaticClientConfig(WireJson.required(clientId, "clientId"), publicClient, grantType, scope);
        }
    }
}

/**
 * A remote MCP server configuration whose pinned OAuth client should be read.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpOauthStaticClientConfigParams(
    /** The server configuration to read. A configuration that pins no client answers nothing. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("config") Object config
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
        private Object config;
        private boolean $presence0;

        /**
         * Sets the {@code config} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder config(Object value) {
            this.config = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpOauthStaticClientConfigParams build() {
            return new McpOauthStaticClientConfigParams(WireJson.required(config, "config", $presence0));
        }
    }
}

/**
 * The OAuth client the configuration pins, when it pins one.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpOauthStaticClientConfigResult(
    /** The pinned client. Absent when the configuration pins no non-empty client id, so the flow should register one dynamically. */
    @JsonProperty("clientConfig") McpOauthStaticClientConfig clientConfig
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
        private McpOauthStaticClientConfig clientConfig;

        /**
         * Sets the {@code clientConfig} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder clientConfig(McpOauthStaticClientConfig value) {
            this.clientConfig = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpOauthStaticClientConfigResult build() {
            return new McpOauthStaticClientConfigResult(clientConfig);
        }
    }
}
