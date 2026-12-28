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

/**
 * Starts a transport on the caller's existing runtime host. Requires private admission of the owning native SDK connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record HostTransportsStartParams(
    /** Protocol to serve. */
    @JsonProperty("protocol") HostTransportProtocol protocol,
    /** TCP listener or process standard streams. */
    @JsonProperty("transport") HostTransportKind transport,
    /** TCP address. Omitted values bind the IPv4 loopback address.
ACP accepts only loopback addresses. Non-loopback JSON-RPC requires a connection token. */
    @JsonProperty("hostname") String hostname,
    /** TCP port. Zero or omission requests an available port. */
    @JsonProperty("port") Long port,
    /** SDK JSON-RPC connection token. Required for non-loopback JSON-RPC listeners; unsupported for ACP. */
    @JsonProperty("connectionToken") String connectionToken,
    /** Required ACP launcher inputs. Omit for JSON-RPC. */
    @JsonProperty("acp") HostAcpTransportOptions acp,
    /** Optional JSON-RPC host bootstrap. Requires the owning native SDK connection. */
    @JsonProperty("bootstrap") HostJsonRpcBootstrapOptions bootstrap
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public HostTransportsStartParams {}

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
        private HostTransportProtocol protocol;
        private HostTransportKind transport;
        private String hostname;
        private Long port;
        private String connectionToken;
        private HostAcpTransportOptions acp;
        private HostJsonRpcBootstrapOptions bootstrap;

        /**
         * Sets the {@code protocol} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder protocol(HostTransportProtocol value) {
            this.protocol = value;
            return this;
        }

        /**
         * Sets the {@code transport} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder transport(HostTransportKind value) {
            this.transport = value;
            return this;
        }

        /**
         * Sets the {@code hostname} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder hostname(String value) {
            this.hostname = value;
            return this;
        }

        /**
         * Sets the {@code port} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder port(Long value) {
            this.port = value;
            return this;
        }

        /**
         * Sets the {@code connectionToken} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder connectionToken(String value) {
            this.connectionToken = value;
            return this;
        }

        /**
         * Sets the {@code acp} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder acp(HostAcpTransportOptions value) {
            this.acp = value;
            return this;
        }

        /**
         * Sets the {@code bootstrap} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder bootstrap(HostJsonRpcBootstrapOptions value) {
            this.bootstrap = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HostTransportsStartParams build() {
            return new HostTransportsStartParams(WireJson.required(protocol, "protocol"), WireJson.required(transport, "transport"), hostname, port, connectionToken, acp, bootstrap);
        }
    }
}

/**
 * Startup inputs for a hosted JSON-RPC service, including IDE background hosts and automation workers.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record HostJsonRpcBootstrapOptions(
    /** Reserve unused local storage and use this default ID for standard-stream session creation. */
    @JsonProperty("newSessionId") String newSessionId,
    /** Resolve and preload a local session or a hostable remote task before accepting connections. */
    @JsonProperty("resume") String resume,
    /** Provider configuration used to preload a session. */
    @JsonProperty("providerContextId") String providerContextId,
    /** Enable remote task hosting and steering. */
    @JsonProperty("remote") Boolean remote,
    /** Host preference for session export. */
    @JsonProperty("remoteExport") Boolean remoteExport,
    /** Explicit session synchronization preference. */
    @JsonProperty("syncSession") Boolean syncSession,
    /** Whether this host allows remote sessions. */
    @JsonProperty("remoteSessions") Boolean remoteSessions,
    /** Create a foreground session and publish local discovery until this transport stops. */
    @JsonProperty("managedSession") HostManagedSessionOptions managedSession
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
        private String newSessionId;
        private String resume;
        private String providerContextId;
        private Boolean remote;
        private Boolean remoteExport;
        private Boolean syncSession;
        private Boolean remoteSessions;
        private HostManagedSessionOptions managedSession;

        /**
         * Sets the {@code newSessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder newSessionId(String value) {
            this.newSessionId = value;
            return this;
        }

        /**
         * Sets the {@code resume} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder resume(String value) {
            this.resume = value;
            return this;
        }

        /**
         * Sets the {@code providerContextId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder providerContextId(String value) {
            this.providerContextId = value;
            return this;
        }

        /**
         * Sets the {@code remote} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder remote(Boolean value) {
            this.remote = value;
            return this;
        }

        /**
         * Sets the {@code remoteExport} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder remoteExport(Boolean value) {
            this.remoteExport = value;
            return this;
        }

        /**
         * Sets the {@code syncSession} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder syncSession(Boolean value) {
            this.syncSession = value;
            return this;
        }

        /**
         * Sets the {@code remoteSessions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder remoteSessions(Boolean value) {
            this.remoteSessions = value;
            return this;
        }

        /**
         * Sets the {@code managedSession} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder managedSession(HostManagedSessionOptions value) {
            this.managedSession = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HostJsonRpcBootstrapOptions build() {
            return new HostJsonRpcBootstrapOptions(newSessionId, resume, providerContextId, remote, remoteExport, syncSession, remoteSessions, managedSession);
        }
    }
}

/**
 * Foreground-session inputs for a locally discoverable background host.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record HostManagedSessionOptions(
    /** Application launch identity used by ownership-checked exit cleanup. */
    @JsonProperty("startedAt") String startedAt,
    /** Initial model selection. */
    @JsonProperty("model") String model,
    /** Initial execution limits. */
    @JsonProperty("limits") SessionLimitsConfig limits,
    /** Custom agent selected before discovery publication. */
    @JsonProperty("agent") String agent,
    /** Initial friendly session name. */
    @JsonProperty("name") String name,
    /** Working directory for the foreground session. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** Approve tools and allow unrestricted paths and URLs. */
    @JsonProperty("allowAll") Boolean allowAll,
    /** Approve tool requests without an interactive prompt. */
    @JsonProperty("allowAllTools") Boolean allowAllTools,
    /** Allow unrestricted paths. */
    @JsonProperty("allowAllPaths") Boolean allowAllPaths,
    /** Allow unrestricted URLs. */
    @JsonProperty("allowAllUrls") Boolean allowAllUrls,
    /** Operating-system home directory used for local discovery. */
    @JsonProperty("homeDirectory") String homeDirectory,
    /** Optional application state root used for local discovery. */
    @JsonProperty("copilotHome") String copilotHome,
    /** Application version recorded in discovery. */
    @JsonProperty("version") String version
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
        private String startedAt;
        private String model;
        private SessionLimitsConfig limits;
        private String agent;
        private String name;
        private String workingDirectory;
        private Boolean allowAll;
        private Boolean allowAllTools;
        private Boolean allowAllPaths;
        private Boolean allowAllUrls;
        private String homeDirectory;
        private String copilotHome;
        private String version;

        /**
         * Sets the {@code startedAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder startedAt(String value) {
            this.startedAt = value;
            return this;
        }

        /**
         * Sets the {@code model} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder model(String value) {
            this.model = value;
            return this;
        }

        /**
         * Sets the {@code limits} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder limits(SessionLimitsConfig value) {
            this.limits = value;
            return this;
        }

        /**
         * Sets the {@code agent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder agent(String value) {
            this.agent = value;
            return this;
        }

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
         * Sets the {@code workingDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder workingDirectory(String value) {
            this.workingDirectory = value;
            return this;
        }

        /**
         * Sets the {@code allowAll} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder allowAll(Boolean value) {
            this.allowAll = value;
            return this;
        }

        /**
         * Sets the {@code allowAllTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder allowAllTools(Boolean value) {
            this.allowAllTools = value;
            return this;
        }

        /**
         * Sets the {@code allowAllPaths} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder allowAllPaths(Boolean value) {
            this.allowAllPaths = value;
            return this;
        }

        /**
         * Sets the {@code allowAllUrls} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder allowAllUrls(Boolean value) {
            this.allowAllUrls = value;
            return this;
        }

        /**
         * Sets the {@code homeDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder homeDirectory(String value) {
            this.homeDirectory = value;
            return this;
        }

        /**
         * Sets the {@code copilotHome} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder copilotHome(String value) {
            this.copilotHome = value;
            return this;
        }

        /**
         * Sets the {@code version} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder version(String value) {
            this.version = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HostManagedSessionOptions build() {
            return new HostManagedSessionOptions(WireJson.required(startedAt, "startedAt"), model, limits, agent, name, WireJson.required(workingDirectory, "workingDirectory"), allowAll,
                    allowAllTools, allowAllPaths, allowAllUrls, WireJson.required(homeDirectory, "homeDirectory"), copilotHome, WireJson.required(version, "version"));
        }
    }
}
