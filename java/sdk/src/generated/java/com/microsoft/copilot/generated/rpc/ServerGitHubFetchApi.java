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
 * API methods for the {@code gitHubFetch} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerGitHubFetchApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerGitHubFetchApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Registers one authenticated GitHub API request before it starts, so cancellation can name the operation. Each request claims its id once. Refused for extensions.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitHubFetchRequestId> allocateRequestId() {
        return caller.invoke("gitHubFetch.allocateRequestId", java.util.Map.of(), GitHubFetchRequestId.class);
    }

    /**
     * Calls the GitHub API with session credentials, or process credentials when sessionId is absent. The URL must match that identity's API origin or the runtime's explicit debug API origin. Retries and eligible redirects resolve the current credential again. Explicit caller Authorization remains unchanged; cross-origin redirects discard credentials without restoring them on later hops. Release asset bodies require gitHubRelease.downloadAsset. JSON asset metadata and other response bodies remain supported. The runtime supplies a default User-Agent and records request diagnostics. Extensions cannot use this method.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitHubFetchResult> request(GitHubFetchRequestParams params) {
        return caller.invoke("gitHubFetch.request", params, GitHubFetchResult.class);
    }

    /**
     * Executes a named GitHub or Copilot job operation. The runtime derives its URL, headers, retry policy, and credential. sessionId selects session auth; omission selects process auth. Retries and eligible redirects resolve the current credential again. Cross-origin redirects discard credentials without restoring them on later hops. Non-success HTTP responses include the formatted error for the host. Extensions cannot use this method.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitHubFetchResult> executeOperation(GitHubFetchExecuteOperationParams params) {
        return caller.invoke("gitHubFetch.executeOperation", params, GitHubFetchResult.class);
    }

    /**
     * Cancels a registered GitHub request. False means the id is no longer registered. Uses the same runtime request registry as request and executeOperation. Refused for extensions.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitHubFetchCancelResult> cancel(GitHubFetchCancelParams params) {
        return caller.invoke("gitHubFetch.cancel", params, GitHubFetchCancelResult.class);
    }

}

/**
 * One registered GitHub request, shared by execution and cancellation.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubFetchCancelParams(
    /** One fresh id from `gitHubFetch.allocateRequestId`. */
    @JsonProperty("requestId") Long requestId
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
        private Long requestId;

        /**
         * Sets the {@code requestId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requestId(Long value) {
            this.requestId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubFetchCancelParams build() {
            return new GitHubFetchCancelParams(WireJson.required(requestId, "requestId"));
        }
    }
}

/**
 * Whether cancellation reached a registered GitHub request.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubFetchCancelResult(
    /** True when cancellation reached a registered request. */
    @JsonProperty("canceled") Boolean canceled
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
        private Boolean canceled;

        /**
         * Sets the {@code canceled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder canceled(Boolean value) {
            this.canceled = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubFetchCancelResult build() {
            return new GitHubFetchCancelResult(WireJson.required(canceled, "canceled"));
        }
    }
}

/**
 * Arguments for a named authenticated operation.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubFetchExecuteOperationParams(
    /** A fresh request id. */
    @JsonProperty("requestId") Long requestId,
    /** Session whose auth manager to use. Omission selects the process manager. */
    @JsonProperty("sessionId") String sessionId,
    /** The operation to execute. */
    @JsonProperty("operation") GitHubFetchOperation operation,
    /** Named operation arguments, such as owner, repo, or jobId. */
    @JsonProperty("params") Map<String, String> params,
    /** JSON request body, preserved as supplied. */
    @JsonProperty("bodyJson") String bodyJson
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
        private Long requestId;
        private String sessionId;
        private GitHubFetchOperation operation;
        private Map<String, String> params;
        private String bodyJson;

        /**
         * Sets the {@code requestId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requestId(Long value) {
            this.requestId = value;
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
         * Sets the {@code operation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder operation(GitHubFetchOperation value) {
            this.operation = value;
            return this;
        }

        /**
         * Sets the {@code params} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder params(Map<String, String> value) {
            this.params = value;
            return this;
        }

        /**
         * Sets the {@code bodyJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder bodyJson(String value) {
            this.bodyJson = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubFetchExecuteOperationParams build() {
            return new GitHubFetchExecuteOperationParams(WireJson.required(requestId, "requestId"), sessionId, WireJson.required(operation, "operation"), WireJson.required(params, "params"),
                    bodyJson);
        }
    }
}

/**
 * One HTTP header in an ordered list.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubFetchHeader(
    /** HTTP header name. The list preserves order and repeated names. */
    @JsonProperty("name") String name,
    /** HTTP header value. */
    @JsonProperty("value") String value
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
        private String name;
        private String value;

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder name(String value) {
            this.name = value;
            return this;
        }

        /**
         * Sets the {@code value} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder value(String value) {
            this.value = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubFetchHeader build() {
            return new GitHubFetchHeader(WireJson.required(name, "name"), WireJson.required(value, "value"));
        }
    }
}

/**
 * A user-facing HTTP failure formatted in the runtime.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubFetchHttpError(
    /** Complete user-facing error text. */
    @JsonProperty("message") String message,
    /** Parsed response body serialized as JSON, when available. */
    @JsonProperty("responseBodyJson") String responseBodyJson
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
        private String message;
        private String responseBodyJson;

        /**
         * Sets the {@code message} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder message(String value) {
            this.message = value;
            return this;
        }

        /**
         * Sets the {@code responseBodyJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder responseBodyJson(String value) {
            this.responseBodyJson = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubFetchHttpError build() {
            return new GitHubFetchHttpError(WireJson.required(message, "message"), responseBodyJson);
        }
    }
}

/**
 * A runtime-owned GitHub or Copilot operation.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum GitHubFetchOperation {
    /** The {@code repository-access} variant. */
    REPOSITORY_ACCESS("repository-access"),
    /** The {@code branch-exists} variant. */
    BRANCH_EXISTS("branch-exists"),
    /** The {@code job-create} variant. */
    JOB_CREATE("job-create"),
    /** The {@code job-status} variant. */
    JOB_STATUS("job-status"),
    /** The {@code sessions-list} variant. */
    SESSIONS_LIST("sessions-list"),
    /** The {@code session-status} variant. */
    SESSION_STATUS("session-status"),
    /** The {@code pull-requests-graphql} variant. */
    PULL_REQUESTS_GRAPHQL("pull-requests-graphql"),
    /** The {@code pull-request} variant. */
    PULL_REQUEST("pull-request"),
    /** The {@code pull-request-files} variant. */
    PULL_REQUEST_FILES("pull-request-files");

    private final String value;
    GitHubFetchOperation(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static GitHubFetchOperation fromValue(String value) {
        return WireJson.enumValue(values(), GitHubFetchOperation::getValue, value, "GitHubFetchOperation");
    }
}

/**
 * A pre-resolved address for a GitHub request.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubFetchPinnedAddress(
    /** Address the network transport must use. */
    @JsonProperty("address") String address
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
        private String address;

        /**
         * Sets the {@code address} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder address(String value) {
            this.address = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubFetchPinnedAddress build() {
            return new GitHubFetchPinnedAddress(WireJson.required(address, "address"));
        }
    }
}

/**
 * Proxy environment for one authenticated GitHub request.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubFetchProxyEnvironment(
    /** Proxy for HTTP requests. */
    @JsonProperty("httpProxy") String httpProxy,
    /** Proxy for HTTPS requests. */
    @JsonProperty("httpsProxy") String httpsProxy,
    /** Hosts that bypass the proxy. */
    @JsonProperty("noProxy") String noProxy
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
        private String httpProxy;
        private String httpsProxy;
        private String noProxy;

        /**
         * Sets the {@code httpProxy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder httpProxy(String value) {
            this.httpProxy = value;
            return this;
        }

        /**
         * Sets the {@code httpsProxy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder httpsProxy(String value) {
            this.httpsProxy = value;
            return this;
        }

        /**
         * Sets the {@code noProxy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder noProxy(String value) {
            this.noProxy = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubFetchProxyEnvironment build() {
            return new GitHubFetchProxyEnvironment(httpProxy, httpsProxy, noProxy);
        }
    }
}

/**
 * One registered GitHub request, shared by execution and cancellation.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubFetchRequestId(
    /** One fresh id from `gitHubFetch.allocateRequestId`. */
    @JsonProperty("requestId") Long requestId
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
        private Long requestId;

        /**
         * Sets the {@code requestId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requestId(Long value) {
            this.requestId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubFetchRequestId build() {
            return new GitHubFetchRequestId(WireJson.required(requestId, "requestId"));
        }
    }
}

/**
 * A GitHub API request without caller-supplied auth identity or credential fields.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubFetchRequestParams(
    /** A fresh request id. */
    @JsonProperty("requestId") Long requestId,
    /** Session whose auth manager to use. Omission selects the process manager. */
    @JsonProperty("sessionId") String sessionId,
    /** HTTP method. */
    @JsonProperty("method") String method,
    /** Absolute URL on the resolved GitHub API origin. */
    @JsonProperty("url") String url,
    /** Caller-supplied HTTP headers. */
    @JsonProperty("headers") List<GitHubFetchHeader> headers,
    /** Request bytes encoded as base64. Absent for a request without a body. */
    @JsonProperty("bodyBase64") String bodyBase64,
    /** API label used in runtime diagnostics. */
    @JsonProperty("apiName") String apiName,
    /** Optional retry overrides. */
    @JsonProperty("retryOptions") GitHubFetchRetryConfig retryOptions,
    /** Redirect behavior. Defaults to following redirects. */
    @JsonProperty("redirect") String redirect,
    /** Total request timeout in milliseconds. */
    @JsonProperty("timeoutMs") Long timeoutMs,
    /** Response read timeout in milliseconds. Defaults to 700000. */
    @JsonProperty("readTimeoutMs") Long readTimeoutMs,
    /** Maximum response body size in bytes. */
    @JsonProperty("bodyLimitBytes") Long bodyLimitBytes,
    /** Whether the request bypasses idle connections. */
    @JsonProperty("disableConnectionReuse") Boolean disableConnectionReuse,
    /** Explicit proxy environment. Omission uses the process environment. */
    @JsonProperty("proxyEnv") GitHubFetchProxyEnvironment proxyEnv,
    /** Addresses to pin for this request, without another DNS lookup. */
    @JsonProperty("pinnedAddresses") List<GitHubFetchPinnedAddress> pinnedAddresses,
    /** Whether the request permits loopback addresses. Defaults to true. */
    @JsonProperty("allowLocalhost") Boolean allowLocalhost,
    /** Whether the proxy uses Negotiate authentication. */
    @JsonProperty("proxyNegotiateAuth") Boolean proxyNegotiateAuth,
    /** Optional service principal for proxy Negotiate authentication. */
    @JsonProperty("proxyNegotiateSpn") String proxyNegotiateSpn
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
        private Long requestId;
        private String sessionId;
        private String method;
        private String url;
        private List<GitHubFetchHeader> headers;
        private String bodyBase64;
        private String apiName;
        private GitHubFetchRetryConfig retryOptions;
        private String redirect;
        private Long timeoutMs;
        private Long readTimeoutMs;
        private Long bodyLimitBytes;
        private Boolean disableConnectionReuse;
        private GitHubFetchProxyEnvironment proxyEnv;
        private List<GitHubFetchPinnedAddress> pinnedAddresses;
        private Boolean allowLocalhost;
        private Boolean proxyNegotiateAuth;
        private String proxyNegotiateSpn;

        /**
         * Sets the {@code requestId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requestId(Long value) {
            this.requestId = value;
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
         * Sets the {@code method} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder method(String value) {
            this.method = value;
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
         * Sets the {@code headers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder headers(List<GitHubFetchHeader> value) {
            this.headers = value;
            return this;
        }

        /**
         * Sets the {@code bodyBase64} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder bodyBase64(String value) {
            this.bodyBase64 = value;
            return this;
        }

        /**
         * Sets the {@code apiName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder apiName(String value) {
            this.apiName = value;
            return this;
        }

        /**
         * Sets the {@code retryOptions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder retryOptions(GitHubFetchRetryConfig value) {
            this.retryOptions = value;
            return this;
        }

        /**
         * Sets the {@code redirect} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder redirect(String value) {
            this.redirect = value;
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
            return this;
        }

        /**
         * Sets the {@code readTimeoutMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder readTimeoutMs(Long value) {
            this.readTimeoutMs = value;
            return this;
        }

        /**
         * Sets the {@code bodyLimitBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder bodyLimitBytes(Long value) {
            this.bodyLimitBytes = value;
            return this;
        }

        /**
         * Sets the {@code disableConnectionReuse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder disableConnectionReuse(Boolean value) {
            this.disableConnectionReuse = value;
            return this;
        }

        /**
         * Sets the {@code proxyEnv} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder proxyEnv(GitHubFetchProxyEnvironment value) {
            this.proxyEnv = value;
            return this;
        }

        /**
         * Sets the {@code pinnedAddresses} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder pinnedAddresses(List<GitHubFetchPinnedAddress> value) {
            this.pinnedAddresses = value;
            return this;
        }

        /**
         * Sets the {@code allowLocalhost} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder allowLocalhost(Boolean value) {
            this.allowLocalhost = value;
            return this;
        }

        /**
         * Sets the {@code proxyNegotiateAuth} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder proxyNegotiateAuth(Boolean value) {
            this.proxyNegotiateAuth = value;
            return this;
        }

        /**
         * Sets the {@code proxyNegotiateSpn} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder proxyNegotiateSpn(String value) {
            this.proxyNegotiateSpn = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubFetchRequestParams build() {
            return new GitHubFetchRequestParams(WireJson.required(requestId, "requestId"), sessionId, WireJson.required(method, "method"), WireJson.required(url, "url"),
                    WireJson.required(headers, "headers"), bodyBase64, WireJson.required(apiName, "apiName"), retryOptions, redirect, timeoutMs, readTimeoutMs, bodyLimitBytes, disableConnectionReuse,
                    proxyEnv, pinnedAddresses, allowLocalhost, proxyNegotiateAuth, proxyNegotiateSpn);
        }
    }
}

/**
 * The HTTP response or a classified request failure.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.EXISTING_PROPERTY, property = "kind", visible = true)
@JsonSubTypes({
    @JsonSubTypes.Type(value = GitHubFetchResultResponse.class, name = "response"),
    @JsonSubTypes.Type(value = GitHubFetchResultCircuitBreaker.class, name = "circuit-breaker"),
    @JsonSubTypes.Type(value = GitHubFetchResultProxyResponse.class, name = "proxy-response"),
    @JsonSubTypes.Type(value = GitHubFetchResultFailed.class, name = "failed")
})
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
abstract class GitHubFetchResult {

    /**
     * Returns the discriminator value for this variant.
     *
     * @return the kind discriminator
     */
    public abstract String getKind();
}

/**
 * Variant {@code circuit-breaker} of {@link GitHubFetchResult}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class GitHubFetchResultCircuitBreaker extends GitHubFetchResult {

    @JsonProperty("kind")
    private final String kind = "circuit-breaker";

    @Override
    public String getKind() { return kind; }

    /** Complete circuit-breaker message. */
    @JsonProperty("message")
    private String message;

    /** Host whose breaker is open. */
    @JsonProperty("host")
    private String host;

    /** Remaining backoff in milliseconds. */
    @JsonProperty("timeUntilRetryMs")
    private Long timeUntilRetryMs;

    public String getMessage() { return message; }
    public void setMessage(String message) { this.message = message; }

    public String getHost() { return host; }
    public void setHost(String host) { this.host = host; }

    public Long getTimeUntilRetryMs() { return timeUntilRetryMs; }
    public void setTimeUntilRetryMs(Long timeUntilRetryMs) { this.timeUntilRetryMs = timeUntilRetryMs; }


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
        private String message;
        private String host;
        private Long timeUntilRetryMs;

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
         * Sets the {@code timeUntilRetryMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder timeUntilRetryMs(Long value) {
            this.timeUntilRetryMs = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubFetchResultCircuitBreaker build() {
            GitHubFetchResultCircuitBreaker instance = new GitHubFetchResultCircuitBreaker();
            instance.setMessage(WireJson.required(message, "message"));
            instance.setHost(WireJson.required(host, "host"));
            instance.setTimeUntilRetryMs(WireJson.required(timeUntilRetryMs, "timeUntilRetryMs"));
            return instance;
        }
    }
}

/**
 * Variant {@code failed} of {@link GitHubFetchResult}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class GitHubFetchResultFailed extends GitHubFetchResult {

    @JsonProperty("kind")
    private final String kind = "failed";

    @Override
    public String getKind() { return kind; }

    /** Authentication, transport, or cancellation error. */
    @JsonProperty("message")
    private String message;

    public String getMessage() { return message; }
    public void setMessage(String message) { this.message = message; }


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
        private String message;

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
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubFetchResultFailed build() {
            GitHubFetchResultFailed instance = new GitHubFetchResultFailed();
            instance.setMessage(WireJson.required(message, "message"));
            return instance;
        }
    }
}

/**
 * Variant {@code proxy-response} of {@link GitHubFetchResult}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class GitHubFetchResultProxyResponse extends GitHubFetchResult {

    @JsonProperty("kind")
    private final String kind = "proxy-response";

    @Override
    public String getKind() { return kind; }

    /** Complete proxy failure message. */
    @JsonProperty("message")
    private String message;

    /** HTTP proxy status. */
    @JsonProperty("status")
    private Long status;

    public String getMessage() { return message; }
    public void setMessage(String message) { this.message = message; }

    public Long getStatus() { return status; }
    public void setStatus(Long status) { this.status = status; }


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
        private String message;
        private Long status;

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
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder status(Long value) {
            this.status = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubFetchResultProxyResponse build() {
            GitHubFetchResultProxyResponse instance = new GitHubFetchResultProxyResponse();
            instance.setMessage(WireJson.required(message, "message"));
            instance.setStatus(WireJson.required(status, "status"));
            return instance;
        }
    }
}

/**
 * Variant {@code response} of {@link GitHubFetchResult}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class GitHubFetchResultResponse extends GitHubFetchResult {

    @JsonProperty("kind")
    private final String kind = "response";

    @Override
    public String getKind() { return kind; }

    /** HTTP status, including non-success responses. */
    @JsonProperty("status")
    private Long status;

    /** HTTP status text. */
    @JsonProperty("statusText")
    private String statusText;

    /** Final response URL. */
    @JsonProperty("url")
    private String url;

    /** Response headers. */
    @JsonProperty("headers")
    private List<GitHubFetchHeader> headers;

    /** Complete response bytes encoded as base64. */
    @JsonProperty("bodyBase64")
    private String bodyBase64;

    /** Formatted non-success response for a named operation. */
    @JsonProperty("httpError")
    private GitHubFetchHttpError httpError;

    public Long getStatus() { return status; }
    public void setStatus(Long status) { this.status = status; }

    public String getStatusText() { return statusText; }
    public void setStatusText(String statusText) { this.statusText = statusText; }

    public String getUrl() { return url; }
    public void setUrl(String url) { this.url = url; }

    public List<GitHubFetchHeader> getHeaders() { return headers; }
    public void setHeaders(List<GitHubFetchHeader> headers) { this.headers = headers; }

    public String getBodyBase64() { return bodyBase64; }
    public void setBodyBase64(String bodyBase64) { this.bodyBase64 = bodyBase64; }

    public GitHubFetchHttpError getHttpError() { return httpError; }
    public void setHttpError(GitHubFetchHttpError httpError) { this.httpError = httpError; }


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
        private Long status;
        private String statusText;
        private String url;
        private List<GitHubFetchHeader> headers;
        private String bodyBase64;
        private GitHubFetchHttpError httpError;

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder status(Long value) {
            this.status = value;
            return this;
        }

        /**
         * Sets the {@code statusText} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder statusText(String value) {
            this.statusText = value;
            return this;
        }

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
         * Sets the {@code headers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder headers(List<GitHubFetchHeader> value) {
            this.headers = value;
            return this;
        }

        /**
         * Sets the {@code bodyBase64} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder bodyBase64(String value) {
            this.bodyBase64 = value;
            return this;
        }

        /**
         * Sets the {@code httpError} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder httpError(GitHubFetchHttpError value) {
            this.httpError = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubFetchResultResponse build() {
            GitHubFetchResultResponse instance = new GitHubFetchResultResponse();
            instance.setStatus(WireJson.required(status, "status"));
            instance.setStatusText(WireJson.required(statusText, "statusText"));
            instance.setUrl(WireJson.required(url, "url"));
            instance.setHeaders(WireJson.required(headers, "headers"));
            instance.setBodyBase64(WireJson.required(bodyBase64, "bodyBase64"));
            instance.setHttpError(httpError);
            return instance;
        }
    }
}

/**
 * Optional overrides for the runtime retry policy.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubFetchRetryConfig(
    /** Maximum retries; the runtime default is five. */
    @JsonProperty("maxRetries") Long maxRetries,
    /** Initial retry delay; the runtime default is five seconds. */
    @JsonProperty("defaultRetryDelaySeconds") Double defaultRetryDelaySeconds,
    /** Delay multiplier; the runtime default is two. */
    @JsonProperty("backoffFactor") Double backoffFactor,
    /** Whether repeated failures open the runtime circuit breaker. Defaults to true. */
    @JsonProperty("enableCircuitBreaker") Boolean enableCircuitBreaker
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
        private Long maxRetries;
        private Double defaultRetryDelaySeconds;
        private Double backoffFactor;
        private Boolean enableCircuitBreaker;

        /**
         * Sets the {@code maxRetries} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder maxRetries(Long value) {
            this.maxRetries = value;
            return this;
        }

        /**
         * Sets the {@code defaultRetryDelaySeconds} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder defaultRetryDelaySeconds(Double value) {
            this.defaultRetryDelaySeconds = value;
            return this;
        }

        /**
         * Sets the {@code backoffFactor} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder backoffFactor(Double value) {
            this.backoffFactor = value;
            return this;
        }

        /**
         * Sets the {@code enableCircuitBreaker} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder enableCircuitBreaker(Boolean value) {
            this.enableCircuitBreaker = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubFetchRetryConfig build() {
            return new GitHubFetchRetryConfig(maxRetries, defaultRetryDelaySeconds, backoffFactor, enableCircuitBreaker);
        }
    }
}
