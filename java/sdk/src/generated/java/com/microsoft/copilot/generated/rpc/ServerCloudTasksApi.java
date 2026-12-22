/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code cloudTasks} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerCloudTasksApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerCloudTasksApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Builds remote-session metadata from an accepted Mission Control task and the host's repository context. An IDE or SDK host uses this after cloud-task creation to register the same session identity, timestamps, name, ordered session ids, and environment id as the CLI. This pure operation makes no network request and creates no session. Nonempty repository owners take precedence over the account owner. Service-owned task fields remain unrestricted. Extensions cannot use this host operation.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksBuildSessionMetadataResult> buildSessionMetadata(CloudTasksBuildSessionMetadataParams params) {
        return caller.invoke("cloudTasks.buildSessionMetadata", params, CloudTasksBuildSessionMetadataResult.class);
    }

    /**
     * Selects the ordered session logs and boundary prompts for an existing remote task record. IDE and SDK hosts can reconstruct remote history with the same task-session ordering as the CLI. This pure operation does not fetch logs, create sessions, or resolve credentials. Explicit nonempty sessionIds preserve caller order; an empty or omitted list uses the task's sessions in creation order. Unlike cloudTasks.getSessionReplay, this accepts a task the host already fetched and permits explicit session selection. Extensions cannot call this internal host operation.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksPlanSessionLogsResult> planSessionLogs(CloudTasksPlanSessionLogsParams params) {
        return caller.invoke("cloudTasks.planSessionLogs", params, CloudTasksPlanSessionLogsResult.class);
    }

    /**
     * Starts a cloud coding-agent task, the remote run whose record `cloudTasks.get` later reads. Answered above any session because the task it creates is not a background task inside one. Hosts other than the CLI want this: a GitHub App or an SDK consumer that hands work to a cloud agent creates the same task under the same credential, and resolving it here keeps one credential, endpoint and validation path. Target the task either by repository, supplying both `repositoryOwner` and `repositoryName`, or by `owner` alone for an account-level run. The result separates a rejected request from a failed one: when `ok` is false, `reason` categorises the rejection and `message` carries the explanation to show, while `failure` describes the HTTP call itself and is present only when one was actually made.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksCreateResult> create(CloudTasksCreateParams params) {
        return caller.invoke("cloudTasks.create", params, CloudTasksCreateResult.class);
    }

    /**
     * Deletes one cloud coding-agent task, the remote run `cloudTasks.create` started. The deletion is a soft one: the service withdraws the task from its listings rather than destroying the record, so a host removing a run from its own UI is the intended caller. Answered above any session for the same reason as `cloudTasks.get` -- the task is remote and has no local counterpart. Hosts other than the CLI want this: a GitHub App or an SDK consumer that manages cloud agent runs withdraws the same record under the same credential, and resolving it here keeps one credential-resolution and endpoint path. The runtime resolves each token from `authInfo` or `authContextId`. A host may preserve an explicit `baseUrl`; omission derives the endpoint from `authInfo`. Set `requireCredential` to stop before HTTP when no nonempty GitHub credential resolves; `credentialResolved` then distinguishes that case from an HTTP failure. Omission preserves the existing request and result behavior. HTTP failures retain `statusCode`, `errorMessage` and `errorPayloadJson` instead of being raised as errors.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksDeleteResult> delete(CloudTasksDeleteParams params) {
        return caller.invoke("cloudTasks.delete", params, CloudTasksDeleteResult.class);
    }

    /**
     * Lists remote task metadata for an explicit account, with numbered pagination, optional full-catalog scans and structured HTTP failures. SDK hosts and the CLI use the same credential, Mission Control endpoint and repository-enrichment pipeline.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksListResult> list(CloudTasksListParams params) {
        return caller.invoke("cloudTasks.list", params, CloudTasksListResult.class);
    }

    /**
     * Reads one cloud coding-agent task from Mission Control, through GitHub's API gateway. This is the task a cloud agent runs on a host's behalf, not a background task inside a session, so it is answered above any session and the `tasks` group does not cover it. Hosts other than the CLI want this: a GitHub App or an SDK consumer that shows the state of a cloud agent run must read the same task record, and resolving it here keeps one credential-resolution, task-URL and circuit-breaker path instead of each host rebuilding them. The result is the HTTP outcome rather than the task itself: a caller must read `ok` and `statusCode` before `payloadJson`, because a 404 is reported as a non-ok result rather than an error, which is what lets a caller tell "no such task" apart from "the API call failed".
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksGetResult> get(CloudTasksGetParams params) {
        return caller.invoke("cloudTasks.get", params, CloudTasksGetResult.class);
    }

    /**
     * Reads a Mission Control session to resolve its environment and connection target. SDK hosts and ACP clients use this before attaching to a cloud session. The runtime resolves the credential and endpoint for each request; HTTP failures remain structured results.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksGetResult> getSession(CloudTasksGetSessionParams params) {
        return caller.invoke("cloudTasks.getSession", params, CloudTasksGetResult.class);
    }

    /**
     * Checks whether a GitHub repository can host a multiplayer cloud task. The runtime resolves the repository's numeric GitHub id and asks Mission Control under the supplied credential, so no raw token crosses the SDK boundary and a repository the user cannot see is reported as `repository_required`. `baseUrl` is the host-selected Mission Control endpoint, including any configured staging override. Read `repositoryFound` first, then `ok`; a failed Mission Control request carries `statusCode` and `errorMessage`, while a successful one carries `eligible` and an optional service-provided `reason`.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksGetMultiplayerEligibilityResult> getMultiplayerEligibility(CloudTasksGetMultiplayerEligibilityParams params) {
        return caller.invoke("cloudTasks.getMultiplayerEligibility", params, CloudTasksGetMultiplayerEligibilityResult.class);
    }

    /**
     * Reads the logs a cloud coding-agent session produced, from Mission Control through GitHub's API gateway. Answered above any session, for the same reason as `cloudTasks.get`: the session being asked about runs remotely and has no local counterpart. Read `resolved` first. It is false when no Copilot API URL could be resolved for the credential, which is a different outcome from a request that was made and failed, and a caller that treats the two alike will report a transport error for an account that simply has no API endpoint. When `resolved` is true, `debugMessages` carries the diagnostics the fetch produced and should be logged whatever the outcome, `errorString` reports a retrieval fault, and only then do `ok` and `statusCode` describe the HTTP result.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksGetSessionLogsResult> getSessionLogs(CloudTasksGetSessionLogsParams params) {
        return caller.invoke("cloudTasks.getSessionLogs", params, CloudTasksGetSessionLogsResult.class);
    }

    /**
     * Assembles a task's event timeline from recorded Mission Control session logs in caller order. SDK hosts with cached logs or a selected subset use this without another network request. Empty log arrays contribute nothing; prompts precede their session's converted events, and only the first session.start remains. This operation creates no local session and needs no credentials.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksAssembleSessionEventsResult> assembleSessionEvents(CloudTasksAssembleSessionEventsParams params) {
        return caller.invoke("cloudTasks.assembleSessionEvents", params, CloudTasksAssembleSessionEventsResult.class);
    }

    /**
     * Replays a cloud task's recorded event timeline and returns the event log a session resumed from it would hold. The runtime resumes the timeline into a temporary session that no host owns, reads its whole log through the same filtering and externalization as `session.eventLog.read`, and removes the session before it answers. Replay can compact history and remove transient events, so the result can differ from the input. An empty timeline is a task that has not started and returns no events. Use this to inspect or export a remote task's history without a session handle. This operation makes no network request and needs no credentials.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksReplaySessionEventsResult> replaySessionEvents(CloudTasksReplaySessionEventsParams params) {
        return caller.invoke("cloudTasks.replaySessionEvents", params, CloudTasksReplaySessionEventsResult.class);
    }

    /**
     * Reconstructs the session a cloud coding-agent task recorded, by reading that task's events and ordering them for replay. Answered above any session, for the same reason as `cloudTasks.get`: the session being rebuilt ran remotely and has no local counterpart. Hosts other than the CLI want this: an SDK consumer attaching to a run in progress, an ACP client resuming one, or a GitHub App rendering a task's transcript all rebuild the same history from the same events, and resolving it here keeps one credential, endpoint, ordering and anchor-detection path. A newly created task has no events yet, so this polls for them and fails once they do not arrive. Read `preStart` before either list: when it is true the session has not started, `replayEventsJson` is deliberately empty because there is no history to reconstruct, and only `observedEventsJson` is meaningful.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksGetSessionReplayResult> getSessionReplay(CloudTasksGetSessionReplayParams params) {
        return caller.invoke("cloudTasks.getSessionReplay", params, CloudTasksGetSessionReplayResult.class);
    }

    /**
     * Reads whether one cloud coding-agent task is shared, from the Mission Control service. Answered above any session, for the same reason as `cloudTasks.get`: the task is a remote record with no local counterpart. Hosts other than the CLI want this: an SDK consumer or a GitHub App that offers a "share this run" affordance must read the same flag from the same service, and resolving it here keeps one credential-resolution and endpoint path. The credential is resolved from `authInfo` inside the runtime rather than being carried across the door, so no caller handles a raw token. Read `credentialResolved` first: it is false when the account has no usable credential, in which case no request was made at all, which a caller must not report as a failed request.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksSharingStatusResult> getSharingStatus(CloudTasksGetSharingStatusParams params) {
        return caller.invoke("cloudTasks.getSharingStatus", params, CloudTasksSharingStatusResult.class);
    }

    /**
     * Changes whether one cloud coding-agent task is shared, through the Mission Control service, and reports the status the task carries afterwards. The companion to `cloudTasks.getSharingStatus` and answered above any session for the same reason. The status is sent verbatim and is not narrowed to a closed set, because the service owns these values. The credential is resolved from `authInfo` inside the runtime rather than being carried across the door. Read `credentialResolved` first: it is false when the account has no usable credential, in which case nothing was changed and no request was made.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksSharingStatusResult> setSharingStatus(CloudTasksSetSharingStatusParams params) {
        return caller.invoke("cloudTasks.setSharingStatus", params, CloudTasksSharingStatusResult.class);
    }

    /**
     * Finds a cloud task identifier from a cloud history session UUID. IDEs and SDK hosts use this lookup before opening a cloud task link. Multiple task mappings remain ambiguous, and history without a task mapping remains cloud-only. The runtime resolves current account credentials for each request and does not open or take ownership of the remote session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksLookupCloudHistoryIdResult> lookupCloudHistoryId(CloudTasksLookupCloudHistoryIdParams params) {
        return caller.invoke("cloudTasks.lookupCloudHistoryId", params, CloudTasksLookupCloudHistoryIdResult.class);
    }

    /**
     * Finds the session a caller should open for one cloud coding-agent task. A task identifier alone does not say what to open: the run may already exist locally, it may exist only in the cloud, or it may be a task that cannot be resumed at all. Resolving that needs a local session scan and a Mission Control lookup that agree on identity, which is why it is answered here rather than left to each host. Hosts other than the CLI want it: an IDE or a GitHub App that opens a run from a task link faces the same three outcomes. Read `kind` before any other field. `local-session` carries `sessionId`, `remote-session` carries `metadataJson`, `unresumable-task` means the task exists but cannot be continued, and `none` means no session matched. A failed service call is reported as `error` rather than raised, so a caller can surface the service's own message. Pass every local session identifier already rejected in `ignoredLocalSessionIds` and call again to get the next candidate; that is how a host skips a local session it could not load.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksResolveTaskIdResult> resolveTaskId(CloudTasksResolveTaskIdParams params) {
        return caller.invoke("cloudTasks.resolveTaskId", params, CloudTasksResolveTaskIdResult.class);
    }

    /**
     * Resolves one resume value to the session a host should open. The value can be a local session identifier or prefix, or a cloud task identifier. The runtime checks persisted local sessions first, then, when `authInfo` is present, the Mission Control task and its sessions, and decides whether a remote session can be hosted in the working directory. Hosts other than the CLI want this: an IDE or SDK host that resumes by identifier faces the same local, hosted, handoff and repository-mismatch outcomes. The runtime resolves the current credential for each request. A failed service call is reported in the error fields rather than raised. Read `kind` before any other field. When the caller cannot load a returned local candidate, it calls again with the matching skip flag or with the identifier in `ignoredLocalSessionIds`.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksResolveResumeTargetResult> resolveResumeTarget(CloudTasksResolveResumeTargetParams params) {
        return caller.invoke("cloudTasks.resolveResumeTarget", params, CloudTasksResolveResumeTargetResult.class);
    }

    /**
     * Resolves task type, expiration timestamp, and state before a host reconstructs a remote session. IDE and SDK hosts need the same collaborator classification and explicit-override rules as the CLI. This operation reads the supplied Mission Control record without network requests or session creation. The service owns the task record's shape; unknown fields do not affect resolution. Explicit taskType and state values take precedence, including empty strings. The host applies any Date override after this call.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CloudTasksResolveSessionFacetsResult> resolveSessionFacets(CloudTasksResolveSessionFacetsParams params) {
        return caller.invoke("cloudTasks.resolveSessionFacets", params, CloudTasksResolveSessionFacetsResult.class);
    }

}
