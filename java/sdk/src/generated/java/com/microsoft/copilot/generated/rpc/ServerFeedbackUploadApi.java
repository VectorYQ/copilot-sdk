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
 * API methods for the {@code feedback.upload} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerFeedbackUploadApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerFeedbackUploadApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Starts the single saved desktop archive upload authorized at native host launch after fresh affirmative consent. Only its launch-bound owner may call this method; no file path, token, or destination is accepted over RPC.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<FeedbackUploadSnapshot> start(FeedbackUploadStartParams params) {
        return caller.invoke("feedback.upload.start", params, FeedbackUploadSnapshot.class);
    }

    /**
     * Resolves the feedback upload destination from this connection's credential environment without a network request. Returns the validated service origin, or fixed safe text when the configured destination is invalid.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<FeedbackUploadConfigurationResult> getConfiguration() {
        return caller.invoke("feedback.upload.getConfiguration", java.util.Map.of(), FeedbackUploadConfigurationResult.class);
    }

    /**
     * Starts uploading one saved CLI feedback archive after fresh affirmative consent. Resolves the selected GitHub.com account through this connection's original account owner once, before the first request; the token never crosses the wire. The calling connection owns the upload; connection teardown cancels it. Read and cancel it with feedback.upload.read and feedback.upload.cancel.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<FeedbackUploadSnapshot> startForAccount(FeedbackUploadStartForAccountParams params) {
        return caller.invoke("feedback.upload.startForAccount", params, FeedbackUploadSnapshot.class);
    }

    /**
     * Reads local progress of a launch-bound or account upload owned by this connection, optionally waiting for a changed revision. Terminal outcomes return immediately. Canceling a read does not cancel the upload.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<FeedbackUploadSnapshot> read(FeedbackUploadReadParams params) {
        return caller.invoke("feedback.upload.read", params, FeedbackUploadSnapshot.class);
    }

    /**
     * Requests cancellation of a launch-bound or account upload owned by this connection. Local archive remains available; remote cancellation is best effort, not erasure.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<FeedbackUploadCancelResult> cancel(FeedbackUploadCancelParams params) {
        return caller.invoke("feedback.upload.cancel", params, FeedbackUploadCancelResult.class);
    }

}

/**
 * Identifies the upload owned by this connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record FeedbackUploadCancelParams(
    /** Opaque operation identifier returned by start; never grants ownership itself. */
    @JsonProperty("operationId") String operationId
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
        private String operationId;

        /**
         * Sets the {@code operationId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder operationId(String value) {
            this.operationId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public FeedbackUploadCancelParams build() {
            return new FeedbackUploadCancelParams(WireJson.required(operationId, "operationId"));
        }
    }
}

/**
 * Acknowledges a local cancellation request, not remote erasure.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record FeedbackUploadCancelResult(
    /** Whether cancellation was requested before the operation became terminal. */
    @JsonProperty("cancelRequested") Boolean cancelRequested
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
        private Boolean cancelRequested;

        /**
         * Sets the {@code cancelRequested} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cancelRequested(Boolean value) {
            this.cancelRequested = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public FeedbackUploadCancelResult build() {
            return new FeedbackUploadCancelResult(WireJson.required(cancelRequested, "cancelRequested"));
        }
    }
}

/**
 * Feedback upload destination resolved from the connection's credential environment. Exactly one field is present.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record FeedbackUploadConfigurationResult(
    /** Validated feedback upload service origin. */
    @JsonProperty("apiUrl") String apiUrl,
    /** Fixed safe text that explains why the configured destination is invalid. */
    @JsonProperty("errorMessage") String errorMessage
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
        private String apiUrl;
        private String errorMessage;

        /**
         * Sets the {@code apiUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder apiUrl(String value) {
            this.apiUrl = value;
            return this;
        }

        /**
         * Sets the {@code errorMessage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder errorMessage(String value) {
            this.errorMessage = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public FeedbackUploadConfigurationResult build() {
            return new FeedbackUploadConfigurationResult(apiUrl, errorMessage);
        }
    }
}

/**
 * Terminal outcome. The saved local file is retained on every outcome.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record FeedbackUploadOutcome(
    /** Acceptance, failure, or local cancellation. */
    @JsonProperty("status") FeedbackUploadStatus status,
    /** Acknowledged archive bytes. */
    @JsonProperty("uploadedBytes") Long uploadedBytes,
    /** Total compressed archive size, or zero when unavailable. */
    @JsonProperty("totalBytes") Long totalBytes,
    /** Fixed safe error text, excluding raw service responses and credentials. */
    @JsonProperty("errorMessage") String errorMessage,
    /** HTTP status associated with a failure when available. */
    @JsonProperty("httpStatus") Long httpStatus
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
        private FeedbackUploadStatus status;
        private Long uploadedBytes;
        private Long totalBytes;
        private String errorMessage;
        private Long httpStatus;

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder status(FeedbackUploadStatus value) {
            this.status = value;
            return this;
        }

        /**
         * Sets the {@code uploadedBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder uploadedBytes(Long value) {
            this.uploadedBytes = value;
            return this;
        }

        /**
         * Sets the {@code totalBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder totalBytes(Long value) {
            this.totalBytes = value;
            return this;
        }

        /**
         * Sets the {@code errorMessage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder errorMessage(String value) {
            this.errorMessage = value;
            return this;
        }

        /**
         * Sets the {@code httpStatus} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder httpStatus(Long value) {
            this.httpStatus = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public FeedbackUploadOutcome build() {
            return new FeedbackUploadOutcome(WireJson.required(status, "status"), WireJson.required(uploadedBytes, "uploadedBytes"), WireJson.required(totalBytes, "totalBytes"), errorMessage,
                    httpStatus);
        }
    }
}

/**
 * Current phase of the archive upload.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum FeedbackUploadPhase {
    /** The {@code created} variant. */
    CREATED("created"),
    /** The {@code packaging} variant. */
    PACKAGING("packaging"),
    /** The {@code creating_job} variant. */
    CREATING_JOB("creating_job"),
    /** The {@code staging_blocks} variant. */
    STAGING_BLOCKS("staging_blocks"),
    /** The {@code completing_job} variant. */
    COMPLETING_JOB("completing_job"),
    /** The {@code canceling} variant. */
    CANCELING("canceling"),
    /** The {@code accepted} variant. */
    ACCEPTED("accepted"),
    /** The {@code failed} variant. */
    FAILED("failed"),
    /** The {@code canceled} variant. */
    CANCELED("canceled");

    private final String value;
    FeedbackUploadPhase(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static FeedbackUploadPhase fromValue(String value) {
        return WireJson.enumValue(values(), FeedbackUploadPhase::getValue, value, "FeedbackUploadPhase");
    }
}

/**
 * Latest local progress snapshot for the saved archive.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record FeedbackUploadProgress(
    /** Current upload phase. */
    @JsonProperty("phase") FeedbackUploadPhase phase,
    /** Bytes acknowledged by the service, excluding repeated part retries. */
    @JsonProperty("uploadedBytes") Long uploadedBytes,
    /** Compressed archive byte count once the file has been hashed. */
    @JsonProperty("totalBytes") Long totalBytes,
    /** True when no further upload work remains. */
    @JsonProperty("terminal") Boolean terminal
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
        private FeedbackUploadPhase phase;
        private Long uploadedBytes;
        private Long totalBytes;
        private Boolean terminal;

        /**
         * Sets the {@code phase} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder phase(FeedbackUploadPhase value) {
            this.phase = value;
            return this;
        }

        /**
         * Sets the {@code uploadedBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder uploadedBytes(Long value) {
            this.uploadedBytes = value;
            return this;
        }

        /**
         * Sets the {@code totalBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder totalBytes(Long value) {
            this.totalBytes = value;
            return this;
        }

        /**
         * Sets the {@code terminal} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder terminal(Boolean value) {
            this.terminal = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public FeedbackUploadProgress build() {
            return new FeedbackUploadProgress(WireJson.required(phase, "phase"), WireJson.required(uploadedBytes, "uploadedBytes"), totalBytes, WireJson.required(terminal, "terminal"));
        }
    }
}

/**
 * Read local progress, optionally waiting for a changed revision or terminal outcome. Does not poll the service.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record FeedbackUploadReadParams(
    /** Opaque operation identifier returned by start. */
    @JsonProperty("operationId") String operationId,
    /** When supplied, wait until this revision changes or the operation settles. */
    @JsonProperty("afterRevision") Long afterRevision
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
        private String operationId;
        private Long afterRevision;

        /**
         * Sets the {@code operationId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder operationId(String value) {
            this.operationId = value;
            return this;
        }

        /**
         * Sets the {@code afterRevision} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder afterRevision(Long value) {
            this.afterRevision = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public FeedbackUploadReadParams build() {
            return new FeedbackUploadReadParams(WireJson.required(operationId, "operationId"), afterRevision);
        }
    }
}

/**
 * Connection-owned upload state. A launch-bound upload is retained until host shutdown; an account upload until its connection closes.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record FeedbackUploadSnapshot(
    /** Opaque identifier scoped to the owning connection. */
    @JsonProperty("operationId") String operationId,
    /** Monotonically increasing revision of the local snapshot. */
    @JsonProperty("revision") Long revision,
    /** Current local upload progress. */
    @JsonProperty("progress") FeedbackUploadProgress progress,
    /** Present exactly when the operation is terminal. */
    @JsonProperty("outcome") FeedbackUploadOutcome outcome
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
        private String operationId;
        private Long revision;
        private FeedbackUploadProgress progress;
        private FeedbackUploadOutcome outcome;

        /**
         * Sets the {@code operationId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder operationId(String value) {
            this.operationId = value;
            return this;
        }

        /**
         * Sets the {@code revision} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder revision(Long value) {
            this.revision = value;
            return this;
        }

        /**
         * Sets the {@code progress} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder progress(FeedbackUploadProgress value) {
            this.progress = value;
            return this;
        }

        /**
         * Sets the {@code outcome} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder outcome(FeedbackUploadOutcome value) {
            this.outcome = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public FeedbackUploadSnapshot build() {
            return new FeedbackUploadSnapshot(WireJson.required(operationId, "operationId"), WireJson.required(revision, "revision"), WireJson.required(progress, "progress"), outcome);
        }
    }
}

/**
 * Fresh consent to upload one saved CLI feedback archive with one saved GitHub.com account of this connection's original account owner.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record FeedbackUploadStartForAccountParams(
    /** Path of the saved gzip-compressed tar archive to upload. The runtime never deletes it. */
    @JsonProperty("archivePath") String archivePath,
    /** Opaque credential selector returned by account.getAllUsers. */
    @JsonProperty("selectionId") String selectionId,
    /** True only after the user has reviewed and affirmatively accepted the upload disclosure. */
    @JsonProperty("affirmativeConsent") Boolean affirmativeConsent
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
        private String archivePath;
        private String selectionId;
        private Boolean affirmativeConsent;

        /**
         * Sets the {@code archivePath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder archivePath(String value) {
            this.archivePath = value;
            return this;
        }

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
         * Sets the {@code affirmativeConsent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder affirmativeConsent(Boolean value) {
            this.affirmativeConsent = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public FeedbackUploadStartForAccountParams build() {
            return new FeedbackUploadStartForAccountParams(WireJson.required(archivePath, "archivePath"), WireJson.required(selectionId, "selectionId"),
                    WireJson.required(affirmativeConsent, "affirmativeConsent"));
        }
    }
}

/**
 * Fresh consent to upload the one archive and account authorized at host launch.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record FeedbackUploadStartParams(
    /** True only after the user has reviewed and affirmatively accepted the upload disclosure. */
    @JsonProperty("affirmativeConsent") Boolean affirmativeConsent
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
        private Boolean affirmativeConsent;

        /**
         * Sets the {@code affirmativeConsent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder affirmativeConsent(Boolean value) {
            this.affirmativeConsent = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public FeedbackUploadStartParams build() {
            return new FeedbackUploadStartParams(WireJson.required(affirmativeConsent, "affirmativeConsent"));
        }
    }
}

/**
 * Final acceptance-only upload outcome.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum FeedbackUploadStatus {
    /** The {@code accepted} variant. */
    ACCEPTED("accepted"),
    /** The {@code failed} variant. */
    FAILED("failed"),
    /** The {@code canceled} variant. */
    CANCELED("canceled");

    private final String value;
    FeedbackUploadStatus(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static FeedbackUploadStatus fromValue(String value) {
        return WireJson.enumValue(values(), FeedbackUploadStatus::getValue, value, "FeedbackUploadStatus");
    }
}
