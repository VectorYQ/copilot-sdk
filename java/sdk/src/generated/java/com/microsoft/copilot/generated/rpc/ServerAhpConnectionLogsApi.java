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
import java.util.List;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code ahp.connectionLogs} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerAhpConnectionLogsApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerAhpConnectionLogsApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Opens a redacted diagnostic log owned by this admitted SDK connection, before any relay authentication starts.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AhpConnectionLogRequest> open(AhpConnectionLogsOpenParams params) {
        return caller.invoke("ahp.connectionLogs.open", params, AhpConnectionLogRequest.class);
    }

    /**
     * Appends diagnostic text through the runtime's live secret filter to an owned connection log.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> write(AhpConnectionLogsWriteParams params) {
        return caller.invoke("ahp.connectionLogs.write", params, Void.class);
    }

    /**
     * Waits for an owned connection log's admitted writes to reach its file.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> flush(AhpConnectionLogsFlushParams params) {
        return caller.invoke("ahp.connectionLogs.flush", params, Void.class);
    }

    /**
     * Flushes and closes an owned connection log. The log lifetime is independent of relay authentication and retries.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> close(AhpConnectionLogsCloseParams params) {
        return caller.invoke("ahp.connectionLogs.close", params, Void.class);
    }

}

/**
 * Identifies a diagnostic log owned by the originating SDK connection.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionLogRequest(
    /** Opaque identifier returned by ahp.connectionLogs.open. */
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
        public AhpConnectionLogRequest build() {
            return new AhpConnectionLogRequest(WireJson.required(logId, "logId"));
        }
    }
}

/**
 * Identifies a diagnostic log owned by the originating SDK connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionLogsCloseParams(
    /** Opaque identifier returned by ahp.connectionLogs.open. */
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
        public AhpConnectionLogsCloseParams build() {
            return new AhpConnectionLogsCloseParams(WireJson.required(logId, "logId"));
        }
    }
}

/**
 * Identifies a diagnostic log owned by the originating SDK connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionLogsFlushParams(
    /** Opaque identifier returned by ahp.connectionLogs.open. */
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
        public AhpConnectionLogsFlushParams build() {
            return new AhpConnectionLogsFlushParams(WireJson.required(logId, "logId"));
        }
    }
}

/**
 * Opens a diagnostic log before outgoing authentication starts.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionLogsOpenParams(
    /** Absolute destination for the connection log. */
    @JsonProperty("path") String path,
    /** Serialized environment metadata for the log header. */
    @JsonProperty("environmentJson") String environmentJson,
    /** Initial values to redact, in addition to the runtime's live secret filter. */
    @JsonProperty("secretValues") List<String> secretValues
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
        private String environmentJson;
        private List<String> secretValues;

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
         * Sets the {@code environmentJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder environmentJson(String value) {
            this.environmentJson = value;
            return this;
        }

        /**
         * Sets the {@code secretValues} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder secretValues(List<String> value) {
            this.secretValues = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AhpConnectionLogsOpenParams build() {
            return new AhpConnectionLogsOpenParams(WireJson.required(path, "path"), WireJson.required(environmentJson, "environmentJson"), WireJson.required(secretValues, "secretValues"));
        }
    }
}

/**
 * Appends a redacted diagnostic message to a connection log.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AhpConnectionLogsWriteParams(
    /** Opaque connection-owned log identifier. */
    @JsonProperty("logId") String logId,
    /** Diagnostic text to redact and append. */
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
        private String logId;
        private String message;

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
        public AhpConnectionLogsWriteParams build() {
            return new AhpConnectionLogsWriteParams(WireJson.required(logId, "logId"), WireJson.required(message, "message"));
        }
    }
}
