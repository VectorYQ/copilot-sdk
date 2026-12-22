/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code host} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerHostApi {

    private final RpcCaller caller;

    /** API methods for the {@code host.transports} sub-namespace. */
    public final ServerHostTransportsApi transports;
    /** API methods for the {@code host.callbacks} sub-namespace. */
    public final ServerHostCallbacksApi callbacks;
    /** API methods for the {@code host.events} sub-namespace. */
    final ServerHostEventsApi events;

    /** @param caller the RPC transport function */
    ServerHostApi(RpcCaller caller) {
        this.caller = caller;
        this.transports = new ServerHostTransportsApi(caller);
        this.callbacks = new ServerHostCallbacksApi(caller);
        this.events = new ServerHostEventsApi(caller);
    }

    /**
     * Reads or atomically creates the stable compute UUID used by hosted environments in the selected canonical settings document. Preserves concurrent edits and refuses malformed files or identities.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<HostComputeIdentityResult> getOrCreateComputeId(HostGetOrCreateComputeIdParams params) {
        return caller.invoke("host.getOrCreateComputeId", params, HostComputeIdentityResult.class);
    }

    /**
     * Publishes an attached resident session for this listener's lifetime without copying it.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<HostPublishSessionResult> publishSession(HostPublishSessionParams params) {
        return caller.invoke("host.publishSession", params, HostPublishSessionResult.class);
    }

    /**
     * Runs the admitted CLI host's private credential lifecycle protocol. The runtime retains each transaction and its displaced registration. Callback admission uses the original connection in this same engine. This is host migration plumbing, not a public credential API.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<HostCredentialLifecycleResult> credentials(HostCredentialsParams params) {
        return caller.invoke("host.credentials", params, HostCredentialLifecycleResult.class);
    }

    /**
     * Withdraws a live or dormant application publication from an owned live host and revokes AHP attachments without deleting local session history, worktrees, or ongoing work. Returns false when already absent; rejects nonapplication publications.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<HostUnpublishSessionResult> unpublishSession(HostUnpublishSessionParams params) {
        return caller.invoke("host.unpublishSession", params, HostUnpublishSessionResult.class);
    }

    /**
     * Reads the complete advertised live and dormant session catalog of an existing host owned by this connection. Does not start hosting, subscribe to sessions, or guarantee resumability.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<HostListSessionsResult> listSessions(HostListSessionsParams params) {
        return caller.invoke("host.listSessions", params, HostListSessionsResult.class);
    }

    /**
     * Requests app-owned materialization over the owning SDK participant.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<HostSessionCreateResult> createSession(HostCreateSessionParams params) {
        return caller.invoke("host.createSession", params, HostSessionCreateResult.class);
    }

    /**
     * Releases app ownership retention after AHP detaches.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> releaseSession(HostReleaseSessionParams params) {
        return caller.invoke("host.releaseSession", params, Void.class);
    }

    /**
     * Starts a connection-owned AHP host with explicit localServer and/or githubEnvironment transports as a supervised SDK participant.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<HostStartResult> start(HostStartParams params) {
        return caller.invoke("host.start", params, HostStartResult.class);
    }

    /**
     * Stops a listener owned by this SDK connection and joins its cleanup without deleting sessions.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> dispose(HostDisposeParams params) {
        return caller.invoke("host.dispose", params, Void.class);
    }

    /**
     * Applies supplied session-default fields to this SDK-owned runtime host. Only its original native SDK owner can update defaults. Omitted fields and existing sessions stay unchanged. configDirectory is startup-only and is rejected here. Hosts can resolve policy through the runtime before configuring defaults and starting transports.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> configureSessionDefaults(HostConfigureSessionDefaultsParams params) {
        return caller.invoke("host.configureSessionDefaults", params, Void.class);
    }

    /**
     * Validates explicit GitHub-account MCP server approvals and retains the native grants on this canonical host. Only the original runtime controller may call this method, before sessions use the policy. Returns the remaining explicit MCP configuration without exporting approval handles.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<HostPrepareMcpGitHubAuthResult> prepareMcpGithubAuth(HostPrepareMcpGithubAuthParams params) {
        return caller.invoke("host.prepareMcpGithubAuth", params, HostPrepareMcpGitHubAuthResult.class);
    }

    /**
     * Supplies resolved application facts to a runtime started with applicationTelemetry enabled. Only the original SDK controller can configure this process pipeline. Configuration is accepted once, before telemetry initialization completes; credentials remain with the live runtime auth owner.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> configureTelemetry(HostConfigureTelemetryParams params) {
        return caller.invoke("host.configureTelemetry", params, Void.class);
    }

    /**
     * Publishes the original SDK controller's existing local foreground selection without requesting a UI switch. Null clears selection. Publication requests return an exact cleanup receipt; conditional clears preserve successor selections. Only the original runtime controller can publish, and the selected local session must belong to this host.
     *
     * @return a future that completes with the {@code HostForegroundSessionUpdate} value,
     *     or {@code null} when the result is absent. Callers must handle the
     *     {@code null} completion value.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<HostForegroundSessionUpdate> setForegroundSession(HostSetForegroundSessionParams params) {
        return caller.invoke("host.setForegroundSession", params, HostForegroundSessionUpdate.class);
    }

    /**
     * Retains an existing local session for the original SDK controller independently of foreground selection. The runtime binds the lease to its session generation and controller connection. Controller disconnection releases the lease.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<HostRetainSessionResult> retainSession(HostRetainSessionParams params) {
        return caller.invoke("host.retainSession", params, HostRetainSessionResult.class);
    }

    /**
     * Releases a retention lease only on its original SDK controller connection. Returns false for a foreign, unknown, or already released lease. Does not close the session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<HostReleaseSessionRetentionResult> releaseSessionRetention(HostReleaseSessionRetentionParams params) {
        return caller.invoke("host.releaseSessionRetention", params, HostReleaseSessionRetentionResult.class);
    }

    /**
     * Changes remote creation admission on a host owned by this SDK connection without disconnecting clients. Acknowledgement means subsequent admissions use the new policy; already-admitted creation may complete.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> setSessionCreationPolicy(HostSetSessionCreationPolicyParams params) {
        return caller.invoke("host.setSessionCreationPolicy", params, Void.class);
    }

    /**
     * Resolves current authenticated credentials and remote-control policy only for the runtime-owned Mission Control hosting participant.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<HostEnvironmentCredentials> getEnvironmentCredentials() {
        return caller.invoke("host.getEnvironmentCredentials", java.util.Map.of(), HostEnvironmentCredentials.class);
    }

    /**
     * Returns listener settings only to the supervised hosting participant over its SDK connection.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<HostConfiguration> getConfiguration() {
        return caller.invoke("host.getConfiguration", java.util.Map.of(), HostConfiguration.class);
    }

    /**
     * Resolves the host account credential without applying Mission Control transport policy, only for its supervised GitHub hosting participant.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<HostEnvironmentCredentials> getAuthenticationCredentials() {
        return caller.invoke("host.getAuthenticationCredentials", java.util.Map.of(), HostEnvironmentCredentials.class);
    }

    /**
     * Validates a decrypted admission credential through the owning application, only for its supervised custom-authentication participant.
     *
     * @return a future that completes with the {@code HostAuthenticationResult} value,
     *     or {@code null} when the result is absent. Callers must handle the
     *     {@code null} completion value.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<HostAuthenticationResult> authenticate(HostAuthenticateParams params) {
        return caller.invoke("host.authenticate", params, HostAuthenticationResult.class);
    }

    /**
     * Cancels a supervised participant's pending admission validation.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> cancelAuthentication(HostCancelAuthenticationParams params) {
        return caller.invoke("host.cancelAuthentication", params, Void.class);
    }

    /**
     * Reports a supervised hosting participant's bound AHP endpoint after its SDK handshake.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> ready(HostReadyParams params) {
        return caller.invoke("host.ready", params, Void.class);
    }

}
