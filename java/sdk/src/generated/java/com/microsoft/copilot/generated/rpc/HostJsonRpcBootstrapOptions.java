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
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    HostJsonRpcBootstrapOptions {}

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
