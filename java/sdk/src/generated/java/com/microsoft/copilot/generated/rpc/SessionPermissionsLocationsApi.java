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
 * API methods for the {@code permissions.locations} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionPermissionsLocationsApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionPermissionsLocationsApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Resolves the permission location key and type for a working directory. Sessions sharing another session's permission service use that owner's working directory.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsLocationsResolveResult> resolve(SessionPermissionsLocationsResolveParams params) {
        return caller.invoke("session.permissions.locations.resolve", RpcMapper.sessionParams(params, this.sessionId), SessionPermissionsLocationsResolveResult.class);
    }

    /**
     * Applies persisted location-scoped tool approvals and allowed directories for a working directory to this session's permission service. Sessions sharing another session's permission service use that owner's working directory.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsLocationsApplyResult> apply(SessionPermissionsLocationsApplyParams params) {
        return caller.invoke("session.permissions.locations.apply", RpcMapper.sessionParams(params, this.sessionId), SessionPermissionsLocationsApplyResult.class);
    }

    /**
     * Reports whether an approval saved for the session's location approves MCP sampling requests from a server. Each saved approval is matched on its own kind, so an approval for the tools of a server that happens to be named like a rule kind is not read as a sampling approval, which the rules `apply` reports cannot tell apart. Reading installs the location's saved approvals only when they have not been loaded yet and never restores approvals removed from the session. Blanket approval and launch rules are not considered. Marked internal because it carries one CLI decision; it can become public once an SDK consumer needs it.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Boolean> checkSamplingApproval(SessionPermissionsLocationsCheckSamplingApprovalParams params) {
        return caller.invoke("session.permissions.locations.checkSamplingApproval", RpcMapper.sessionParams(params, this.sessionId), Boolean.class);
    }

    /**
     * Persists a tool approval for a permission location and applies its rules to this session's live permission service.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionPermissionsLocationsAddToolApprovalResult> addToolApproval(SessionPermissionsLocationsAddToolApprovalParams params) {
        return caller.invoke("session.permissions.locations.addToolApproval", RpcMapper.sessionParams(params, this.sessionId), SessionPermissionsLocationsAddToolApprovalResult.class);
    }

}

/**
 * MCP server whose sampling requests to check against the approvals saved for the session's location.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionPermissionsLocationsCheckSamplingApprovalParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Name of the MCP server that sent the sampling request */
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
        public SessionPermissionsLocationsCheckSamplingApprovalParams build() {
            return new SessionPermissionsLocationsCheckSamplingApprovalParams(sessionId, WireJson.required(serverName, "serverName"));
        }
    }
}
