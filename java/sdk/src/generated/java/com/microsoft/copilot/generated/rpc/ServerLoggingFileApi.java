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
 * API methods for the {@code logging.file} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerLoggingFileApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerLoggingFileApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Opens the exact file target granted out of band to this SDK connection by its native host. Requests cannot select paths. The resource closes on disconnect.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<LoggingFileOpenResult> open(LoggingFileOpenParams params) {
        return caller.invoke("logging.file.open", params, LoggingFileOpenResult.class);
    }

    /**
     * Appends a redacted record through the runtime logger. Await writes in order before flushing or closing.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> write(LoggingFileWriteParams params) {
        return caller.invoke("logging.file.write", params, Void.class);
    }

    /**
     * Waits for preceding writes to reach the owned file and reports writer failures.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> flush(LoggingFileFlushParams params) {
        return caller.invoke("logging.file.flush", params, Void.class);
    }

    /**
     * Flushes and closes the owned file logger, reporting flush errors even when closing succeeds. The identifier cannot be reused.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> close(LoggingFileCloseParams params) {
        return caller.invoke("logging.file.close", params, Void.class);
    }

    /**
     * Returns the AHP companion file of an owned process log once its writer has created it, and fails with a recorded write failure. Marked internal because it exists to carry the CLI's incoming-connections log display off the napi boundary.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<FileLogAhpPathResult> ahpPath(LoggingFileAhpPathParams params) {
        return caller.invoke("logging.file.ahpPath", params, FileLogAhpPathResult.class);
    }

}

/**
 * The AHP companion log of an owned process log.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record FileLogAhpPathResult(
    /** The companion file, once its writer has created it. Absent before then and after close. */
    @JsonProperty("path") String path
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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public FileLogAhpPathResult build() {
            return new FileLogAhpPathResult(path);
        }
    }
}

/**
 * Identifies a file logger owned by the originating SDK connection generation.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record LoggingFileAhpPathParams(
    /** Opaque identifier returned by logging.file.open. */
    @JsonProperty("logId") String logId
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
        private String logId;

        /**
         * Sets the {@code logId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder logId(String value) {
            this.logId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public LoggingFileAhpPathParams build() {
            return new LoggingFileAhpPathParams(WireJson.required(logId, "logId"));
        }
    }
}
