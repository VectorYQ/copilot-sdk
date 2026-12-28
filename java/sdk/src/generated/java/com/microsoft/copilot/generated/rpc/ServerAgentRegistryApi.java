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
 * API methods for the {@code agentRegistry} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerAgentRegistryApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerAgentRegistryApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Spawns a managed-server child with the supplied configuration and returns a discriminated-union result. The caller (typically the CLI controller) is responsible for attaching to the spawned child and sending any follow-up prompt. When the controller-local spawn gate is closed the server returns JSON-RPC MethodNotFound.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<AgentRegistrySpawnResult> spawn(AgentRegistrySpawnParams params) {
        return caller.invoke("agentRegistry.spawn", params, AgentRegistrySpawnResult.class);
    }

    /**
     * Creates the local agent registry with mode 0700. Requires a trusted SDK host or runtime-direct caller.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AgentRegistryEnsureDirResult> ensureDir(AgentRegistryEnsureDirParams params) {
        return caller.invoke("agentRegistry.ensureDir", params, AgentRegistryEnsureDirResult.class);
    }

    /**
     * Removes a local agent entry. An absent entry succeeds. Requires a trusted SDK host or runtime-direct caller.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AgentRegistryRemoveEntryResult> removeEntry(AgentRegistryRemoveEntryParams params) {
        return caller.invoke("agentRegistry.removeEntry", params, AgentRegistryRemoveEntryResult.class);
    }

    /**
     * Lists live local agents without connection credentials. Only stale entries are removed; dead-pid entries remain on disk. Requires a trusted SDK host or runtime-direct caller.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AgentRegistryListEntriesResult> listEntries(AgentRegistryListEntriesParams params) {
        return caller.invoke("agentRegistry.listEntries", params, AgentRegistryListEntriesResult.class);
    }

}

/**
 * The location of a local agent registry.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentRegistryEnsureDirParams(
    /** Explicit Copilot home, or absent to use the home directory. */
    @JsonProperty("copilotHome") String copilotHome,
    /** The caller's home directory. */
    @JsonProperty("homeDir") String homeDir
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
        private String copilotHome;
        private String homeDir;

        /**
         * Sets the {@code copilotHome} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder copilotHome(String value) {
            this.copilotHome = value;
            return this;
        }

        /**
         * Sets the {@code homeDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder homeDir(String value) {
            this.homeDir = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentRegistryEnsureDirParams build() {
            return new AgentRegistryEnsureDirParams(copilotHome, WireJson.required(homeDir, "homeDir"));
        }
    }
}

/**
 * The resolved registry directory and any creation failure.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentRegistryEnsureDirResult(
    /** The resolved directory, also present on failure. */
    @JsonProperty("path") String path,
    /** The creation failure, if any. */
    @JsonProperty("error") AgentRegistryError error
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
        private AgentRegistryError error;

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
         * Sets the {@code error} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder error(AgentRegistryError value) {
            this.error = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentRegistryEnsureDirResult build() {
            return new AgentRegistryEnsureDirResult(WireJson.required(path, "path"), error);
        }
    }
}

/**
 * A filesystem error, with its original platform code.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentRegistryError(
    /** The platform error code. */
    @JsonProperty("code") String code,
    /** The filesystem error detail. */
    @JsonProperty("message") String message,
    /** The affected path. */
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
        private String code;
        private String message;
        private String path;

        /**
         * Sets the {@code code} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder code(String value) {
            this.code = value;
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
        public AgentRegistryError build() {
            return new AgentRegistryError(WireJson.required(code, "code"), message, path);
        }
    }
}

/**
 * Options for local agent discovery.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentRegistryListEntriesParams(
    /** Explicit Copilot home, or absent to use the home directory. */
    @JsonProperty("copilotHome") String copilotHome,
    /** The caller's home directory. */
    @JsonProperty("homeDir") String homeDir,
    /** A publisher to exclude. */
    @JsonProperty("excludePid") Long excludePid,
    /** Maximum heartbeat age in milliseconds. */
    @JsonProperty("staleMs") Double staleMs,
    /** Override the current epoch time for deterministic discovery. */
    @JsonProperty("nowMs") Double nowMs,
    /** Override process liveness checks. */
    @JsonProperty("pidAliveOverride") Boolean pidAliveOverride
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
        private String copilotHome;
        private String homeDir;
        private Long excludePid;
        private Double staleMs;
        private Double nowMs;
        private Boolean pidAliveOverride;

        /**
         * Sets the {@code copilotHome} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder copilotHome(String value) {
            this.copilotHome = value;
            return this;
        }

        /**
         * Sets the {@code homeDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder homeDir(String value) {
            this.homeDir = value;
            return this;
        }

        /**
         * Sets the {@code excludePid} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder excludePid(Long value) {
            this.excludePid = value;
            return this;
        }

        /**
         * Sets the {@code staleMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder staleMs(Double value) {
            this.staleMs = value;
            return this;
        }

        /**
         * Sets the {@code nowMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder nowMs(Double value) {
            this.nowMs = value;
            return this;
        }

        /**
         * Sets the {@code pidAliveOverride} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder pidAliveOverride(Boolean value) {
            this.pidAliveOverride = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentRegistryListEntriesParams build() {
            return new AgentRegistryListEntriesParams(copilotHome, WireJson.required(homeDir, "homeDir"), excludePid, staleMs, nowMs, pidAliveOverride);
        }
    }
}

/**
 * Live agent metadata without connection credentials.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentRegistryListEntriesResult(
    /** The live local agents. */
    @JsonProperty("entries") List<AgentRegistryLiveTargetEntry> entries,
    /** The discovery failure, if any. */
    @JsonProperty("error") AgentRegistryError error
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
        private List<AgentRegistryLiveTargetEntry> entries;
        private AgentRegistryError error;

        /**
         * Sets the {@code entries} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder entries(List<AgentRegistryLiveTargetEntry> value) {
            this.entries = value;
            return this;
        }

        /**
         * Sets the {@code error} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder error(AgentRegistryError value) {
            this.error = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentRegistryListEntriesResult build() {
            return new AgentRegistryListEntriesResult(WireJson.required(entries, "entries"), error);
        }
    }
}

/**
 * A local agent entry identified by its publisher.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentRegistryRemoveEntryParams(
    /** Explicit Copilot home, or absent to use the home directory. */
    @JsonProperty("copilotHome") String copilotHome,
    /** The caller's home directory. */
    @JsonProperty("homeDir") String homeDir,
    /** The publisher's process identifier. */
    @JsonProperty("pid") Long pid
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
        private String copilotHome;
        private String homeDir;
        private Long pid;

        /**
         * Sets the {@code copilotHome} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder copilotHome(String value) {
            this.copilotHome = value;
            return this;
        }

        /**
         * Sets the {@code homeDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder homeDir(String value) {
            this.homeDir = value;
            return this;
        }

        /**
         * Sets the {@code pid} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder pid(Long value) {
            this.pid = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentRegistryRemoveEntryParams build() {
            return new AgentRegistryRemoveEntryParams(copilotHome, WireJson.required(homeDir, "homeDir"), WireJson.required(pid, "pid"));
        }
    }
}

/**
 * The outcome of removing a registry entry, with no success payload.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AgentRegistryRemoveEntryResult(
    /** The operation failure, if any. */
    @JsonProperty("error") AgentRegistryError error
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
        private AgentRegistryError error;

        /**
         * Sets the {@code error} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder error(AgentRegistryError value) {
            this.error = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AgentRegistryRemoveEntryResult build() {
            return new AgentRegistryRemoveEntryResult(error);
        }
    }
}
