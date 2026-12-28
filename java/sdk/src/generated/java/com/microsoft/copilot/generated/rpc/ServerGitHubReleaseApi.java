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
 * API methods for the {@code gitHubRelease} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerGitHubReleaseApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerGitHubReleaseApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Allocates a connection-owned request id before a release lookup, snapshot, or asset download starts. Use the id to cancel that operation. A snapshot retains its allocation until disposal or connection close.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitHubReleaseRequestIdResult> allocateRequestId() {
        return caller.invoke("gitHubRelease.allocateRequestId", java.util.Map.of(), GitHubReleaseRequestIdResult.class);
    }

    /**
     * Retires an unused allocation that this caller will never dispatch. Only an unclaimed id on this connection with no active guard is eligible. Active, foreign, unknown and previously retired ids return abandoned: false. Ordinary cancellation still preserves the first canceled claim. This cleanup remains available during shutdown and is refused for extensions.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitHubReleaseAbandonRequestResult> abandonRequest(GitHubReleaseAbandonRequestParams params) {
        return caller.invoke("gitHubRelease.abandonRequest", params, GitHubReleaseAbandonRequestResult.class);
    }

    /**
     * Looks up a published release or release list. A bound host connection uses its original auth source. connectionAccount selects the connection's selected account. Other SDK callers keep the existing authInfo path. The runtime resolves credentials for each request and redirect. Public releases also permit anonymous access. The kind field distinguishes a result, a missing tag, no release, a rate limit, and failure. This raw lookup does not return a shared snapshot.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitHubReleaseLookupResult> lookup(GitHubReleaseLookupParams params) {
        return caller.invoke("gitHubRelease.lookup", params, GitHubReleaseLookupResult.class);
    }

    /**
     * Loads one immutable release snapshot for an update client or SDK host. The runtime retains the original credential source and resolves it for each request. Calls with the same allocated request id and options share one lookup and result. A dropped waiter does not cancel that lookup. Use gitHubRelease.cancel to dispose the operation. The runtime admits one failure report before it publishes a failed result. Extensions cannot use this method.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitHubReleaseSnapshotResult> getSnapshot(GitHubReleaseGetSnapshotParams params) {
        return caller.invoke("gitHubRelease.getSnapshot", params, GitHubReleaseSnapshotResult.class);
    }

    /**
     * Cancels an allocated operation on this connection. For a snapshot, disposal also waits for its owned lookup and retires its credential authority. It does not delete completed caller-owned downloads. An unknown or foreign id returns canceled: false. A completed download still returns its owned file, which the caller must dispose.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitHubReleaseCancelResult> cancel(GitHubReleaseCancelParams params) {
        return caller.invoke("gitHubRelease.cancel", params, GitHubReleaseCancelResult.class);
    }

    /**
     * Streams a published Copilot release asset to a private file and computes its SHA-256. The URL must name an HTTPS release download in a supported repository. A snapshotRequestId retains that snapshot's original credential source, and connectionAccount selects the connection's selected account. Otherwise, a bound host uses its original owner, and other SDK callers keep the authInfo path. Each request and redirect resolves credentials again. Revocation after the credential is captured fails without an auth fallback. Ordinary credential rejection and transport fallback keep their existing behavior. A digest mismatch removes the file. The result contains file metadata, not archive bytes. The caller must dispose the completed file after use. The download's own requestId controls progress and cancellation. Extensions cannot use this method.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitHubReleaseDownloadAssetResult> downloadAsset(GitHubReleaseDownloadAssetParams params) {
        return caller.invoke("gitHubRelease.downloadAsset", params, GitHubReleaseDownloadAssetResult.class);
    }

    /**
     * Reports how many bytes a running `gitHubRelease.downloadAsset` has written, for a progress display. The runtime sends no progress notification for a download, so a host polls this while the download runs. An id with no running download reports zero bytes and no total, which is the normal answer before the body starts and after the download ends.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GitHubReleaseDownloadProgressResult> getDownloadProgress(GitHubReleaseGetDownloadProgressParams params) {
        return caller.invoke("gitHubRelease.getDownloadProgress", params, GitHubReleaseDownloadProgressResult.class);
    }

}

/**
 * An unused release allocation that this caller will never dispatch. This is separate from cancellation before a request arrives.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubReleaseAbandonRequestParams(
    /** The unused request id owned by this connection. */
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
        public GitHubReleaseAbandonRequestParams build() {
            return new GitHubReleaseAbandonRequestParams(WireJson.required(requestId, "requestId"));
        }
    }
}

/**
 * Whether the runtime retired an unused allocation without affecting active work.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubReleaseAbandonRequestResult(
    /** True only when this connection owned an unclaimed allocation with no active guard. False for active, foreign, unknown or previously retired ids. A successful abandonment prevents any later use of that id. */
    @JsonProperty("abandoned") Boolean abandoned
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
        private Boolean abandoned;

        /**
         * Sets the {@code abandoned} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder abandoned(Boolean value) {
            this.abandoned = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubReleaseAbandonRequestResult build() {
            return new GitHubReleaseAbandonRequestResult(WireJson.required(abandoned, "abandoned"));
        }
    }
}

/**
 * The release lookup or asset download to abandon.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubReleaseCancelParams(
    /** Request id the lookup or download was started with. */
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
        public GitHubReleaseCancelParams build() {
            return new GitHubReleaseCancelParams(WireJson.required(requestId, "requestId"));
        }
    }
}

/**
 * Whether the cancel reached live work.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubReleaseCancelResult(
    /** True when the cancel reached a registered lookup or download; that call's own result still says how it ended. False when the id names none, which is the normal answer for work that already finished. */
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
        public GitHubReleaseCancelResult build() {
            return new GitHubReleaseCancelResult(WireJson.required(canceled, "canceled"));
        }
    }
}

/**
 * Which release asset to download, the credential to download it under, and the request id that makes the download cancellable.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitHubReleaseDownloadAssetParams.$NullableDeserializer.class)
record GitHubReleaseDownloadAssetParams(
    /** Request id from `gitHubRelease.allocateRequestId`. An id that was never registered, or one already used, is refused rather than silently running uncancellable. */
    @JsonProperty("requestId") Long requestId,
    /** The asset's `browser_download_url` from the release JSON: an HTTPS release download URL of a repository that `gitHubRelease.lookup` serves. */
    @JsonProperty("assetUrl") String assetUrl,
    /** The credential the download runs under, carried opaquely because its shape is the host's own and the runtime only resolves a token from it. No credential travels: this selects one the runtime already holds. Omitted when the caller has no credential, which still succeeds against the public release repository at a lower rate limit. */
    @JsonProperty("authInfo") Object authInfo,
    /** Expected SHA-256 of the asset: 64 hex digits in either case, or the release asset's `digest` value as is (`sha256:` and the hex digits). When given and the downloaded bytes differ, the file is removed and the result is `digest-mismatch`. */
    @JsonProperty("expectedSha256") String expectedSha256,
    /** Snapshot request id from this connection. The download retains that snapshot's original credential source instead of authInfo. Missing, foreign, canceled, or revoked references fail without fallback. Omission preserves ordinary downloads. The download still uses its own requestId for progress and cancellation. */
    @JsonProperty("snapshotRequestId") Long snapshotRequestId,
    /** True runs the download under this connection's selected account, as `gitHubRelease.getSnapshot` does, instead of authInfo. It excludes authInfo and snapshotRequestId. If the account cannot be captured, for example after a rejected login or revocation, the download continues anonymously. Omission preserves ordinary downloads. */
    @JsonProperty("connectionAccount") Boolean connectionAccount,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitHubReleaseDownloadAssetParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Long requestId;
        private String assetUrl;
        private Object authInfo;
        private boolean $presence2;
        private String expectedSha256;
        private Long snapshotRequestId;
        private Boolean connectionAccount;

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
         * Sets the {@code assetUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder assetUrl(String value) {
            this.assetUrl = value;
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
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code expectedSha256} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder expectedSha256(String value) {
            this.expectedSha256 = value;
            return this;
        }

        /**
         * Sets the {@code snapshotRequestId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder snapshotRequestId(Long value) {
            this.snapshotRequestId = value;
            return this;
        }

        /**
         * Sets the {@code connectionAccount} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder connectionAccount(Boolean value) {
            this.connectionAccount = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubReleaseDownloadAssetParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && authInfo == null) $explicitNulls.add("authInfo");
            return new GitHubReleaseDownloadAssetParams(WireJson.required(requestId, "requestId"), WireJson.required(assetUrl, "assetUrl"), authInfo, expectedSha256, snapshotRequestId,
                    connectionAccount, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("authInfo") && authInfo == null) values.put("authInfo", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitHubReleaseDownloadAssetParams> {
        @Override
        public GitHubReleaseDownloadAssetParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitHubReleaseDownloadAssetParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "authInfo");
            return new GitHubReleaseDownloadAssetParams(WireJson.readProperty(context, tree, "requestId", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "assetUrl", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "authInfo", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "expectedSha256", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "snapshotRequestId", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "connectionAccount", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

/**
 * Outcome of an asset download. Each field is present only for the kinds its description names.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubReleaseDownloadAssetResult(
    /** How the download ended. */
    @JsonProperty("kind") GitHubReleaseDownloadKind kind,
    /** Absolute path of the downloaded file, for `downloaded`. The file is alone in a fresh directory that the caller deletes once it has used the file. */
    @JsonProperty("path") String path,
    /** Size of the downloaded file in bytes, for `downloaded`. */
    @JsonProperty("sizeBytes") Long sizeBytes,
    /** SHA-256 of the downloaded bytes as lowercase hex, for `downloaded` and `digest-mismatch`. */
    @JsonProperty("sha256") String sha256,
    /** HTTP status of the final response, for `http-error`. */
    @JsonProperty("status") Long status,
    /** HTTP status text of the final response, for `http-error`. */
    @JsonProperty("statusText") String statusText,
    /** Why the download produced no file, phrased for a user, for `digest-mismatch` and `failed`. */
    @JsonProperty("message") String message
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
        private GitHubReleaseDownloadKind kind;
        private String path;
        private Long sizeBytes;
        private String sha256;
        private Long status;
        private String statusText;
        private String message;

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder kind(GitHubReleaseDownloadKind value) {
            this.kind = value;
            return this;
        }

        /**
         * Sets the {@code path} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder path(String value) {
            this.path = value;
            return this;
        }

        /**
         * Sets the {@code sizeBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sizeBytes(Long value) {
            this.sizeBytes = value;
            return this;
        }

        /**
         * Sets the {@code sha256} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sha256(String value) {
            this.sha256 = value;
            return this;
        }

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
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
        @com.microsoft.copilot.CopilotExperimental
        public Builder statusText(String value) {
            this.statusText = value;
            return this;
        }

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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubReleaseDownloadAssetResult build() {
            return new GitHubReleaseDownloadAssetResult(WireJson.required(kind, "kind"), path, sizeBytes, sha256, status, statusText, message);
        }
    }
}

/**
 * How an asset download ended. A caller tells a refused response from a transport failure or a cancellation by this alone, without parsing `message`.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum GitHubReleaseDownloadKind {
    /** The {@code downloaded} variant. */
    DOWNLOADED("downloaded"),
    /** The {@code http-error} variant. */
    HTTP_ERROR("http-error"),
    /** The {@code digest-mismatch} variant. */
    DIGEST_MISMATCH("digest-mismatch"),
    /** The {@code cancelled} variant. */
    CANCELLED("cancelled"),
    /** The {@code failed} variant. */
    FAILED("failed");

    private final String value;
    GitHubReleaseDownloadKind(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static GitHubReleaseDownloadKind fromValue(String value) {
        return WireJson.enumValue(values(), GitHubReleaseDownloadKind::getValue, value, "GitHubReleaseDownloadKind");
    }
}

/**
 * Byte progress of a running download.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubReleaseDownloadProgressResult(
    /** Bytes written so far. */
    @JsonProperty("receivedBytes") Long receivedBytes,
    /** Size the server announced for the body. Omitted when it announced none. */
    @JsonProperty("totalBytes") Long totalBytes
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
        private Long receivedBytes;
        private Long totalBytes;

        /**
         * Sets the {@code receivedBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder receivedBytes(Long value) {
            this.receivedBytes = value;
            return this;
        }

        /**
         * Sets the {@code totalBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder totalBytes(Long value) {
            this.totalBytes = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubReleaseDownloadProgressResult build() {
            return new GitHubReleaseDownloadProgressResult(WireJson.required(receivedBytes, "receivedBytes"), totalBytes);
        }
    }
}

/**
 * The download whose progress to report.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubReleaseGetDownloadProgressParams(
    /** Request id the download was started with. */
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
        public GitHubReleaseGetDownloadProgressParams build() {
            return new GitHubReleaseGetDownloadProgressParams(WireJson.required(requestId, "requestId"));
        }
    }
}

/**
 * Immutable options for one connection-owned release snapshot.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubReleaseGetSnapshotParams(
    /** An unused id from gitHubRelease.allocateRequestId. Reuse the same id and options to read the same snapshot. */
    @JsonProperty("requestId") Long requestId,
    /** The release channel used for update selection. */
    @JsonProperty("updateChannel") GitHubReleaseUpdateChannel updateChannel,
    /** The version embedded in the caller's build. */
    @JsonProperty("buildVersion") String buildVersion,
    /** Optional runtime version override. Invalid or noncanonical values do not replace buildVersion. */
    @JsonProperty("cliVersionOverride") String cliVersionOverride,
    /** The embedded package identity. Omission uses the existing development-version fallback rule. */
    @JsonProperty("packageIdentity") GitHubReleasePackageIdentity packageIdentity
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
        private GitHubReleaseUpdateChannel updateChannel;
        private String buildVersion;
        private String cliVersionOverride;
        private GitHubReleasePackageIdentity packageIdentity;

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
         * Sets the {@code updateChannel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder updateChannel(GitHubReleaseUpdateChannel value) {
            this.updateChannel = value;
            return this;
        }

        /**
         * Sets the {@code buildVersion} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder buildVersion(String value) {
            this.buildVersion = value;
            return this;
        }

        /**
         * Sets the {@code cliVersionOverride} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cliVersionOverride(String value) {
            this.cliVersionOverride = value;
            return this;
        }

        /**
         * Sets the {@code packageIdentity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder packageIdentity(GitHubReleasePackageIdentity value) {
            this.packageIdentity = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubReleaseGetSnapshotParams build() {
            return new GitHubReleaseGetSnapshotParams(WireJson.required(requestId, "requestId"), WireJson.required(updateChannel, "updateChannel"), WireJson.required(buildVersion, "buildVersion"),
                    cliVersionOverride, packageIdentity);
        }
    }
}

/**
 * How a release lookup ended. A caller tells a conclusive absence from a transport error by this alone, without parsing `message`.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum GitHubReleaseLookupKind {
    /** The {@code found} variant. */
    FOUND("found"),
    /** The {@code not-found} variant. */
    NOT_FOUND("not-found"),
    /** The {@code no-release} variant. */
    NO_RELEASE("no-release"),
    /** The {@code rate-limited} variant. */
    RATE_LIMITED("rate-limited"),
    /** The {@code failed} variant. */
    FAILED("failed");

    private final String value;
    GitHubReleaseLookupKind(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static GitHubReleaseLookupKind fromValue(String value) {
        return WireJson.enumValue(values(), GitHubReleaseLookupKind::getValue, value, "GitHubReleaseLookupKind");
    }
}

/**
 * Which release to look up, the credential to look it up under, and the request id that makes the lookup cancellable.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GitHubReleaseLookupParams.$NullableDeserializer.class)
record GitHubReleaseLookupParams(
    /** Request id from `gitHubRelease.allocateRequestId`. An id that was never registered, or one already used, is refused rather than silently running uncancellable. */
    @JsonProperty("requestId") Long requestId,
    /** Which release to look up. */
    @JsonProperty("query") GitHubReleaseQuery query,
    /** The credential the lookup runs under, carried opaquely because its shape is the host's own and the runtime only resolves a token and a GitHub host from it. No credential travels: this selects one the runtime already holds. Omitted when the caller has no credential, which still succeeds against the public release repository at a lower rate limit. */
    @JsonProperty("authInfo") Object authInfo,
    /** The tag to look up. Required by the `tag` query and ignored by the others. */
    @JsonProperty("value") String value,
    /** True runs the lookup under this connection's selected account, as `gitHubRelease.getSnapshot` does, instead of authInfo. It excludes authInfo. If the account cannot be captured, for example after a rejected login or revocation, the lookup uses the standard environment token, else no credential. Omission preserves ordinary lookups. */
    @JsonProperty("connectionAccount") Boolean connectionAccount,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GitHubReleaseLookupParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Long requestId;
        private GitHubReleaseQuery query;
        private Object authInfo;
        private boolean $presence2;
        private String value;
        private Boolean connectionAccount;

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
         * Sets the {@code query} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder query(GitHubReleaseQuery value) {
            this.query = value;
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
            this.$presence2 = true;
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
         * Sets the {@code connectionAccount} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder connectionAccount(Boolean value) {
            this.connectionAccount = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubReleaseLookupParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && authInfo == null) $explicitNulls.add("authInfo");
            return new GitHubReleaseLookupParams(WireJson.required(requestId, "requestId"), WireJson.required(query, "query"), authInfo, value, connectionAccount, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("authInfo") && authInfo == null) values.put("authInfo", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GitHubReleaseLookupParams> {
        @Override
        public GitHubReleaseLookupParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GitHubReleaseLookupParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "authInfo");
            return new GitHubReleaseLookupParams(WireJson.readProperty(context, tree, "requestId", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "query", new com.fasterxml.jackson.core.type.TypeReference<GitHubReleaseQuery>() {}), WireJson.readProperty(context, tree, "authInfo", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "value", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "connectionAccount", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

/**
 * Outcome of a release lookup. `releaseJson` is present only for `found`, and `message` only for the kinds that carry an explanation.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubReleaseLookupResult(
    /** How the lookup ended. */
    @JsonProperty("kind") GitHubReleaseLookupKind kind,
    /** The release as GitHub's own JSON, verbatim. Carried as text rather than a modelled type so the contract does not have to track every field of GitHub's release payload, and so a caller reads the same shape the REST API documents. */
    @JsonProperty("releaseJson") String releaseJson,
    /** Why the lookup produced no release, phrased for a user. */
    @JsonProperty("message") String message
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
        private GitHubReleaseLookupKind kind;
        private String releaseJson;
        private String message;

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder kind(GitHubReleaseLookupKind value) {
            this.kind = value;
            return this;
        }

        /**
         * Sets the {@code releaseJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder releaseJson(String value) {
            this.releaseJson = value;
            return this;
        }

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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubReleaseLookupResult build() {
            return new GitHubReleaseLookupResult(WireJson.required(kind, "kind"), releaseJson, message);
        }
    }
}

/**
 * Whether the caller runs a development build or a release package.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum GitHubReleasePackageIdentity {
    /** The {@code dev} variant. */
    DEV("dev"),
    /** The {@code release} variant. */
    RELEASE("release");

    private final String value;
    GitHubReleasePackageIdentity(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static GitHubReleasePackageIdentity fromValue(String value) {
        return WireJson.enumValue(values(), GitHubReleasePackageIdentity::getValue, value, "GitHubReleasePackageIdentity");
    }
}

/**
 * Which release to look up. Enumerated rather than free text because the runtime accepts exactly these and rejects anything else.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum GitHubReleaseQuery {
    /** The {@code latest-stable} variant. */
    LATEST_STABLE("latest-stable"),
    /** The {@code latest-prerelease} variant. */
    LATEST_PRERELEASE("latest-prerelease"),
    /** The {@code latest-app} variant. */
    LATEST_APP("latest-app"),
    /** The {@code tag} variant. */
    TAG("tag"),
    /** The {@code release-list} variant. */
    RELEASE_LIST("release-list");

    private final String value;
    GitHubReleaseQuery(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static GitHubReleaseQuery fromValue(String value) {
        return WireJson.enumValue(values(), GitHubReleaseQuery::getValue, value, "GitHubReleaseQuery");
    }
}

/**
 * A freshly registered request id. Registering it before the work starts is what lets a cancel that races the request still find something to cancel.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubReleaseRequestIdResult(
    /** Request id to pass to `gitHubRelease.lookup` or `gitHubRelease.downloadAsset` and, to abandon the work, `gitHubRelease.cancel`. */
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
        public GitHubReleaseRequestIdResult build() {
            return new GitHubReleaseRequestIdResult(WireJson.required(requestId, "requestId"));
        }
    }
}

/**
 * An asset in the release snapshot. GitHub field names remain unchanged.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubReleaseSnapshotAsset(
    /** The published asset filename. */
    @JsonProperty("name") String name,
    /** The published download URL. */
    @JsonProperty("browser_download_url") String browserDownloadUrl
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
        private String browserDownloadUrl;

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
         * Sets the {@code browser_download_url} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder browserDownloadUrl(String value) {
            this.browserDownloadUrl = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubReleaseSnapshotAsset build() {
            return new GitHubReleaseSnapshotAsset(WireJson.required(name, "name"), WireJson.required(browserDownloadUrl, "browser_download_url"));
        }
    }
}

/**
 * Release facts needed for update selection and admission. GitHub field names remain unchanged.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GitHubReleaseSnapshotEntry(
    /** The release tag. */
    @JsonProperty("tag_name") String tagName,
    /** Whether GitHub marks this release as a prerelease. */
    @JsonProperty("prerelease") Boolean prerelease,
    /** Whether GitHub marks this release as a draft. */
    @JsonProperty("draft") Boolean draft,
    /** The published release assets. */
    @JsonProperty("assets") List<GitHubReleaseSnapshotAsset> assets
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
        private String tagName;
        private Boolean prerelease;
        private Boolean draft;
        private List<GitHubReleaseSnapshotAsset> assets;

        /**
         * Sets the {@code tag_name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder tagName(String value) {
            this.tagName = value;
            return this;
        }

        /**
         * Sets the {@code prerelease} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder prerelease(Boolean value) {
            this.prerelease = value;
            return this;
        }

        /**
         * Sets the {@code draft} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder draft(Boolean value) {
            this.draft = value;
            return this;
        }

        /**
         * Sets the {@code assets} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder assets(List<GitHubReleaseSnapshotAsset> value) {
            this.assets = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubReleaseSnapshotEntry build() {
            return new GitHubReleaseSnapshotEntry(WireJson.required(tagName, "tag_name"), WireJson.required(prerelease, "prerelease"), WireJson.required(draft, "draft"),
                    WireJson.required(assets, "assets"));
        }
    }
}

/**
 * The shared release result with its original lookup duration. Runtime worker faults remain RPC errors.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.EXISTING_PROPERTY, property = "outcome", visible = true)
@JsonSubTypes({
    @JsonSubTypes.Type(value = GitHubReleaseSnapshotResultSuccess.class, name = "success"),
    @JsonSubTypes.Type(value = GitHubReleaseSnapshotResultFailed.class, name = "failed")
})
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
abstract class GitHubReleaseSnapshotResult {

    /**
     * Returns the discriminator value for this variant.
     *
     * @return the outcome discriminator
     */
    public abstract String getOutcome();
}

/**
 * The release lookup failed.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class GitHubReleaseSnapshotResultFailed extends GitHubReleaseSnapshotResult {

    @JsonProperty("outcome")
    private final String outcome = "failed";

    @Override
    public String getOutcome() { return outcome; }

    /** The original update channel. */
    @JsonProperty("updateChannel")
    private GitHubReleaseUpdateChannel updateChannel;

    /** The original lookup duration in milliseconds. */
    @JsonProperty("lookupDurationMs")
    private Double lookupDurationMs;

    /** The original user-facing lookup failure. */
    @JsonProperty("error")
    private String error;

    public GitHubReleaseUpdateChannel getUpdateChannel() { return updateChannel; }
    public void setUpdateChannel(GitHubReleaseUpdateChannel updateChannel) { this.updateChannel = updateChannel; }

    public Double getLookupDurationMs() { return lookupDurationMs; }
    public void setLookupDurationMs(Double lookupDurationMs) { this.lookupDurationMs = lookupDurationMs; }

    public String getError() { return error; }
    public void setError(String error) { this.error = error; }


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
        private GitHubReleaseUpdateChannel updateChannel;
        private Double lookupDurationMs;
        private String error;

        /**
         * Sets the {@code updateChannel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder updateChannel(GitHubReleaseUpdateChannel value) {
            this.updateChannel = value;
            return this;
        }

        /**
         * Sets the {@code lookupDurationMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder lookupDurationMs(Double value) {
            this.lookupDurationMs = value;
            return this;
        }

        /**
         * Sets the {@code error} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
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
        public GitHubReleaseSnapshotResultFailed build() {
            GitHubReleaseSnapshotResultFailed instance = new GitHubReleaseSnapshotResultFailed();
            instance.setUpdateChannel(WireJson.required(updateChannel, "updateChannel"));
            instance.setLookupDurationMs(WireJson.required(lookupDurationMs, "lookupDurationMs"));
            instance.setError(WireJson.required(error, "error"));
            return instance;
        }
    }
}

/**
 * The release lookup succeeded.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class GitHubReleaseSnapshotResultSuccess extends GitHubReleaseSnapshotResult {

    @JsonProperty("outcome")
    private final String outcome = "success";

    @Override
    public String getOutcome() { return outcome; }

    /** The original update channel. */
    @JsonProperty("updateChannel")
    private GitHubReleaseUpdateChannel updateChannel;

    /** The original lookup duration in milliseconds. */
    @JsonProperty("lookupDurationMs")
    private Double lookupDurationMs;

    /** Up to three stable releases, newest first. */
    @JsonProperty("latestStableReleases")
    private List<GitHubReleaseSnapshotEntry> latestStableReleases;

    /** Prereleases newer than the newest stable release, newest first. */
    @JsonProperty("prereleasesNewerThanLatestStable")
    private List<GitHubReleaseSnapshotEntry> prereleasesNewerThanLatestStable;

    /** The effective running version after the existing override rules. */
    @JsonProperty("runningVersion")
    private String runningVersion;

    /** Whether the running release is eligible for release admission. */
    @JsonProperty("eligible")
    private Boolean eligible;

    /** The newest release in the selected update channel, when one exists. */
    @JsonProperty("automaticUpdateCandidate")
    private GitHubReleaseSnapshotEntry automaticUpdateCandidate;

    public GitHubReleaseUpdateChannel getUpdateChannel() { return updateChannel; }
    public void setUpdateChannel(GitHubReleaseUpdateChannel updateChannel) { this.updateChannel = updateChannel; }

    public Double getLookupDurationMs() { return lookupDurationMs; }
    public void setLookupDurationMs(Double lookupDurationMs) { this.lookupDurationMs = lookupDurationMs; }

    public List<GitHubReleaseSnapshotEntry> getLatestStableReleases() { return latestStableReleases; }
    public void setLatestStableReleases(List<GitHubReleaseSnapshotEntry> latestStableReleases) { this.latestStableReleases = latestStableReleases; }

    public List<GitHubReleaseSnapshotEntry> getPrereleasesNewerThanLatestStable() { return prereleasesNewerThanLatestStable; }
    public void setPrereleasesNewerThanLatestStable(List<GitHubReleaseSnapshotEntry> prereleasesNewerThanLatestStable) { this.prereleasesNewerThanLatestStable = prereleasesNewerThanLatestStable; }

    public String getRunningVersion() { return runningVersion; }
    public void setRunningVersion(String runningVersion) { this.runningVersion = runningVersion; }

    public Boolean getEligible() { return eligible; }
    public void setEligible(Boolean eligible) { this.eligible = eligible; }

    public GitHubReleaseSnapshotEntry getAutomaticUpdateCandidate() { return automaticUpdateCandidate; }
    public void setAutomaticUpdateCandidate(GitHubReleaseSnapshotEntry automaticUpdateCandidate) { this.automaticUpdateCandidate = automaticUpdateCandidate; }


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
        private GitHubReleaseUpdateChannel updateChannel;
        private Double lookupDurationMs;
        private List<GitHubReleaseSnapshotEntry> latestStableReleases;
        private List<GitHubReleaseSnapshotEntry> prereleasesNewerThanLatestStable;
        private String runningVersion;
        private Boolean eligible;
        private GitHubReleaseSnapshotEntry automaticUpdateCandidate;

        /**
         * Sets the {@code updateChannel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder updateChannel(GitHubReleaseUpdateChannel value) {
            this.updateChannel = value;
            return this;
        }

        /**
         * Sets the {@code lookupDurationMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder lookupDurationMs(Double value) {
            this.lookupDurationMs = value;
            return this;
        }

        /**
         * Sets the {@code latestStableReleases} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder latestStableReleases(List<GitHubReleaseSnapshotEntry> value) {
            this.latestStableReleases = value;
            return this;
        }

        /**
         * Sets the {@code prereleasesNewerThanLatestStable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder prereleasesNewerThanLatestStable(List<GitHubReleaseSnapshotEntry> value) {
            this.prereleasesNewerThanLatestStable = value;
            return this;
        }

        /**
         * Sets the {@code runningVersion} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder runningVersion(String value) {
            this.runningVersion = value;
            return this;
        }

        /**
         * Sets the {@code eligible} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder eligible(Boolean value) {
            this.eligible = value;
            return this;
        }

        /**
         * Sets the {@code automaticUpdateCandidate} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder automaticUpdateCandidate(GitHubReleaseSnapshotEntry value) {
            this.automaticUpdateCandidate = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GitHubReleaseSnapshotResultSuccess build() {
            GitHubReleaseSnapshotResultSuccess instance = new GitHubReleaseSnapshotResultSuccess();
            instance.setUpdateChannel(WireJson.required(updateChannel, "updateChannel"));
            instance.setLookupDurationMs(WireJson.required(lookupDurationMs, "lookupDurationMs"));
            instance.setLatestStableReleases(WireJson.required(latestStableReleases, "latestStableReleases"));
            instance.setPrereleasesNewerThanLatestStable(WireJson.required(prereleasesNewerThanLatestStable, "prereleasesNewerThanLatestStable"));
            instance.setRunningVersion(WireJson.required(runningVersion, "runningVersion"));
            instance.setEligible(WireJson.required(eligible, "eligible"));
            instance.setAutomaticUpdateCandidate(automaticUpdateCandidate);
            return instance;
        }
    }
}

/**
 * The release channel used for update selection.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum GitHubReleaseUpdateChannel {
    /** The {@code stable} variant. */
    STABLE("stable"),
    /** The {@code prerelease} variant. */
    PRERELEASE("prerelease");

    private final String value;
    GitHubReleaseUpdateChannel(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static GitHubReleaseUpdateChannel fromValue(String value) {
        return WireJson.enumValue(values(), GitHubReleaseUpdateChannel::getValue, value, "GitHubReleaseUpdateChannel");
    }
}
