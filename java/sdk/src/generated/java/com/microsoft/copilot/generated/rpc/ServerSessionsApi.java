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
import java.util.Objects;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code sessions} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerSessionsApi {

    private final RpcCaller caller;

    /** API methods for the {@code sessions.forgeProposals} sub-namespace. */
    final ServerSessionsForgeProposalsApi forgeProposals;

    /** @param caller the RPC transport function */
    ServerSessionsApi(RpcCaller caller) {
        this.caller = caller;
        this.forgeProposals = new ServerSessionsForgeProposalsApi(caller);
    }

    /**
     * Validates an explicit session name with the canonical session naming rules and returns an optional error.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionsValidateNameResult> validateName(SessionsValidateNameParams params) {
        return caller.invoke("sessions.validateName", params, SessionsValidateNameResult.class);
    }

    /**
     * Validates semantic session JSONL and imports canonical events into a fresh local session with rollback. Dry runs perform no authentication, network calls, or writes.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionsImportSemanticResult> importSemantic(SessionsImportSemanticParams params) {
        return caller.invoke("sessions.importSemantic", params, SessionsImportSemanticResult.class);
    }

    /**
     * Validates semantic session JSONL and imports a new local session. Dry runs create no session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsImportResult> import_(SessionsImportParams params) {
        return caller.invoke("sessions.import", params, SessionsImportResult.class);
    }

    /**
     * Validates semantic session JSONL and imports a new local session. Dry runs create no session.
     * <p>
     * Accepts the extensible request, including inputs added after the params record.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsImportResult> import_(SessionImportRequest request) {
        return caller.invoke("sessions.import", Objects.requireNonNull(request, "request"), SessionsImportResult.class);
    }

    /**
     * Creates or resumes a local session and returns the opened session ID.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsOpenResult> open(SessionsOpenParams params) {
        return caller.invoke("sessions.open", params, SessionsOpenResult.class);
    }

    /**
     * Creates a new session by forking persisted history from an existing session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsForkResult> fork(SessionsForkParams params) {
        return caller.invoke("sessions.fork", params, SessionsForkResult.class);
    }

    /**
     * Connects to an existing remote session and exposes it as an SDK session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsConnectResult> connect(SessionsConnectParams params) {
        return caller.invoke("sessions.connect", params, SessionsConnectResult.class);
    }

    /**
     * Lists sessions, optionally filtered by source and working-directory context. Returned entries are discriminated by `isRemote`: local entries carry only the lightweight `LocalSessionMetadataValue` shape; remote entries carry the full `RemoteSessionMetadataValue` shape (repository, PR number, taskType, etc.).
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsListResult> list() {
        return list(null);
    }

    /**
     * Lists sessions, optionally filtered by source and working-directory context. Returned entries are discriminated by `isRemote`: local entries carry only the lightweight `LocalSessionMetadataValue` shape; remote entries carry the full `RemoteSessionMetadataValue` shape (repository, PR number, taskType, etc.).
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsListResult> list(SessionsListParams params) {
        return caller.invoke("sessions.list", params == null ? java.util.Map.of() : params, SessionsListResult.class);
    }

    /**
     * Lists canonical live session identities owned by this engine. Includes SDK and protocol sessions without scanning saved history or consulting terminal views.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionsListActiveResult> listActive() {
        return listActive(null);
    }

    /**
     * Lists canonical live session identities owned by this engine. Includes SDK and protocol sessions without scanning saved history or consulting terminal views.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionsListActiveResult> listActive(SessionsListActiveParams params) {
        return caller.invoke("sessions.listActive", params == null ? java.util.Map.of() : params, SessionsListActiveResult.class);
    }

    /**
     * Reads lightweight persisted metadata for one local session without opening it.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionsGetMetadataResult> getMetadata(SessionsGetMetadataParams params) {
        return caller.invoke("sessions.getMetadata", params, SessionsGetMetadataResult.class);
    }

    /**
     * Lists persisted local sessions with optional exact working-directory, repository, detached-session, and result-limit pushdown. Hydrates disk-backed session metadata lazily in newest-modified, ascending-ID order until the limit is satisfied.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionList> listLocal(SessionsListLocalParams params) {
        return caller.invoke("sessions.listLocal", params, SessionList.class);
    }

    /**
     * Lists one step of the signed-in user's Mission Control tasks, including archived tasks, as remote session metadata. Each step follows the task list's `Link: rel="next"` header (falling back to the next page number when there is none) for up to one active and one archived page, and returns a continuation for the next step. HTTP failures are reported in `failure` rather than as an RPC error so callers keep the status, payload and `retryAfterMs`.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionsListRemotePageResult> listRemotePage(SessionsListRemotePageParams params) {
        return caller.invoke("sessions.listRemotePage", params, SessionsListRemotePageResult.class);
    }

    /**
     * Reads client-owned metadata for multiple persisted local sessions without opening them. Results preserve request order and report missing, corrupt, unsupported, or temporarily unavailable sessions independently.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<List<Object>> getClientMetadata(SessionsGetClientMetadataParams params) {
        return caller.invoke("sessions.getClientMetadata", params, RpcMapper.INSTANCE.getTypeFactory().constructCollectionType(List.class, Object.class));
    }

    /**
     * Reads a page of durable events directly from a local session's persisted journal without creating, resuming, or activating the session. The first read pins the currently opened journal generation and its byte-length boundary; opaque cursor continuations remain on that generation across runtime-owned compaction, truncation, and rewrite operations, which replace the live path atomically, and events appended after the boundary are excluded. For cold hydration, await the first successful page before activation and establish lossless live-event buffering before resume; merge subsequent live events by ID, preserving persisted order and letting live payloads win. Continuations are process-local, single-use capabilities bound to the originating session and storage context and must be paged sequentially; concurrent or repeated use of the same cursor expires that duplicate read rather than reading the generation twice. A complete snapshot has cursorStatus 'ok' and hasMore false. Snapshots expire after five idle minutes, with at most eight retained per process and idle-only eviction under pressure; completion and cancelled-worker exit release their handles. No transcript copy is created, but retained handles may keep replaced files' disk blocks alive until release. A recorded built-in ask_user response, its direct durable session.binary_asset children, and any intervening ancestry-transparent receipts are returned as one chronological reconstruction unit; the children are otherwise private, and binaryReferences 'keep' omits them because the response's images stay referenced by the tool.execution_complete that follows it. When that unit is the page's first item it may exceed the requested event count or soft 1 MiB serialized event-array budget so the response is never exposed without its image records, but a later unit is deferred after the budget is exhausted. One other oversized event is returned alone to guarantee progress. Working memory also includes a record/lookahead and asset resolution; resolving the first binary reference may scan the full pinned generation to build a bounded offset index; binaryReferences 'keep' skips asset resolution. If the snapshot expires, is evicted, is cancelled before a continuation is established, or becomes unreadable after an observable unsupported in-place shortening, the continuation returns cursorStatus 'expired' with an empty terminal page and never falls back to a different generation. A missing or initially unreadable journal is an RPC error. Persisted history excludes ephemeral events and may omit payloads that are reconstructed only for an active session; use the active session event stream for post-resume live events.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsReadPersistedEventsResult> readPersistedEvents(SessionsReadPersistedEventsParams params) {
        return caller.invoke("sessions.readPersistedEvents", params, SessionsReadPersistedEventsResult.class);
    }

    /**
     * Reads one binary asset that a local session's history references by assetId, such as a reference returned by session.eventLog.read or sessions.readPersistedEvents with binaryReferences 'keep', without creating, resuming, or activating the session. An active session answers from its asset registry and stored history; otherwise, or when the active session cannot answer, the runtime reads the persisted journal, including archived predecessor journals that still exist and checkpoint copies that outlived a deleted predecessor. The result omits the asset when the history holds no usable record with this id. A missing or unreadable journal is an RPC error, like sessions.readPersistedEvents. An inactive read may scan the whole persisted history. It opens the journal from the same limited pool as sessions.readPersistedEvents snapshots, but never evicts an idle snapshot to do so: when the pool is full it fails with the same capacity error, and the caller can retry after an active read finishes or an idle snapshot expires.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsReadBinaryAssetResult> readBinaryAsset(SessionsReadBinaryAssetParams params) {
        return caller.invoke("sessions.readBinaryAsset", params, SessionsReadBinaryAssetResult.class);
    }

    /**
     * Lists recent local session IDs that contain user-visible history, omitting housekeeping-only sessions.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionsListNonEmptySessionIdsResult> listNonEmptySessionIds(SessionsListNonEmptySessionIdsParams params) {
        return caller.invoke("sessions.listNonEmptySessionIds", params, SessionsListNonEmptySessionIdsResult.class);
    }

    /**
     * Finds the local session bound to a GitHub task ID, if any.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsFindByTaskIdResult> findByTaskId(SessionsFindByTaskIdParams params) {
        return caller.invoke("sessions.findByTaskId", params, SessionsFindByTaskIdResult.class);
    }

    /**
     * Resolves a UUID prefix to a unique session ID, if exactly one session matches.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsFindByPrefixResult> findByPrefix(SessionsFindByPrefixParams params) {
        return caller.invoke("sessions.findByPrefix", params, SessionsFindByPrefixResult.class);
    }

    /**
     * Resolves a UUID prefix across resident and persisted sessions, including incomplete and detached sessions. Requires a trusted in-process CLI host.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionsFindByPrefixResult> resolvePersistedPrefix(SessionsResolvePersistedPrefixParams params) {
        return caller.invoke("sessions.resolvePersistedPrefix", params, SessionsFindByPrefixResult.class);
    }

    /**
     * Applies process-exit flush limits to every current session before a trusted in-process host closes its protocol connections. This changes neither admission nor session lifetime; the host still owns its shutdown order.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> prepareProcessExit() {
        return caller.invoke("sessions.prepareProcessExit", java.util.Map.of(), Void.class);
    }

    /**
     * Finds all exact friendly-name candidates in the configured or explicitly selected local session profile without opening sessions or reading history. Matches persisted workspace names, not deprecated summaries. Unreadable or malformed candidate metadata is skipped. A missing store returns no matches; other store enumeration errors fail the request.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsFindByNameResult> findByName(SessionsFindByNameParams params) {
        return caller.invoke("sessions.findByName", params, SessionsFindByNameResult.class);
    }

    /**
     * Returns the most-relevant prior session for a given working-directory context.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsGetLastForContextResult> getLastForContext(SessionsGetLastForContextParams params) {
        return caller.invoke("sessions.getLastForContext", params, SessionsGetLastForContextResult.class);
    }

    /**
     * Checks whether a local session's persisted event-log path exists, including an empty log, without opening the session or scanning the session catalog. Hosts use this to prefer an exact local session over a remote task or a UUID-prefix lookup. Metadata-only sessions without a log return false.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsHasEventsResult> hasEvents(SessionsHasEventsParams params) {
        return caller.invoke("sessions.hasEvents", params, SessionsHasEventsResult.class);
    }

    /**
     * Computes the absolute path to a session's persisted events.jsonl file. Internal: filesystem paths are only meaningful in-process (CLI and runtime share a filesystem). Currently used by the CLI's contribution-graph feature to read historical events directly. Remote SDK consumers must not depend on this; a proper event-query API would replace it if the contribution graph ever needed to work over the wire.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionsGetEventFilePathResult> getEventFilePath(SessionsGetEventFilePathParams params) {
        return caller.invoke("sessions.getEventFilePath", params, SessionsGetEventFilePathResult.class);
    }

    /**
     * Returns the on-disk byte size of each session's workspace directory.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsGetSizesResult> getSizes() {
        return caller.invoke("sessions.getSizes", java.util.Map.of(), SessionsGetSizesResult.class);
    }

    /**
     * Returns the subset of the supplied session IDs that are currently held by another running process.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsCheckInUseResult> checkInUse(SessionsCheckInUseParams params) {
        return caller.invoke("sessions.checkInUse", params, SessionsCheckInUseResult.class);
    }

    /**
     * Returns a session's persisted remote-steerable flag, if any has been recorded. Internal: this is CLI-specific book-keeping used by `--continue` / `--resume` to inherit the prior session's remote-steerable preference. SDK consumers that want similar behavior should manage their own persistence around start/stop calls rather than relying on this runtime-side flag.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionsGetPersistedRemoteSteerableResult> getPersistedRemoteSteerable(SessionsGetPersistedRemoteSteerableParams params) {
        return caller.invoke("sessions.getPersistedRemoteSteerable", params, SessionsGetPersistedRemoteSteerableResult.class);
    }

    /**
     * Closes a session: emits shutdown, flushes pending events, releases the in-use lock, and disposes the active session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> close(SessionsCloseParams params) {
        return caller.invoke("sessions.close", params, Void.class);
    }

    /**
     * Closes, deactivates, and deletes a set of sessions, returning the bytes freed per session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsBulkDeleteResult> bulkDelete(SessionsBulkDeleteParams params) {
        return caller.invoke("sessions.bulkDelete", params, SessionsBulkDeleteResult.class);
    }

    /**
     * Deletes one local session from disk after running the same lifecycle hooks as the session manager.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> delete(SessionsDeleteParams params) {
        return caller.invoke("sessions.delete", params, Void.class);
    }

    /**
     * Deletes sessions older than the given threshold, with optional dry-run and exclusion list.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsPruneOldResult> pruneOld(SessionsPruneOldParams params) {
        return caller.invoke("sessions.pruneOld", params, SessionsPruneOldResult.class);
    }

    /**
     * Flushes a session's pending events to disk.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> save(SessionsSaveParams params) {
        return caller.invoke("sessions.save", params, Void.class);
    }

    /**
     * Flushes a session's pending events to disk.
     * <p>
     * Accepts the extensible request, including inputs added after the params record.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> save(SessionsSaveRequest request) {
        return caller.invoke("sessions.save", Objects.requireNonNull(request, "request"), Void.class);
    }

    /**
     * Releases the in-use lock held by this process for a session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> releaseLock(SessionsReleaseLockParams params) {
        return caller.invoke("sessions.releaseLock", params, Void.class);
    }

    /**
     * Atomically claims the in-use lock for an unused local session ID before the session is created. Internal: backs the CLI's `--new-session-id` collision check. A later create with the same ID takes over the claim, and `sessions.releaseLock` releases it.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionsReserveNewResult> reserveNew(SessionsReserveNewParams params) {
        return caller.invoke("sessions.reserveNew", params, SessionsReserveNewResult.class);
    }

    /**
     * Backfills missing summary and context fields on the supplied session metadata records.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsEnrichMetadataResult> enrichMetadata(SessionsEnrichMetadataParams params) {
        return caller.invoke("sessions.enrichMetadata", params, SessionsEnrichMetadataResult.class);
    }

    /**
     * Creates the workspace record for a session that has not been opened yet. A host that hands a session off to another application — writing the record and then launching that application against the session ID — needs the record on disk before any session exists to carry it, which the session-scoped workspace methods cannot do. Replaces any existing record and resets the checkpoint index. When writing to the local filesystem, a stored `fork_count` survives on disk. Returns the record it built, so a surviving stored `fork_count` can differ from the answer.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionsCreateWorkspaceResult> createWorkspace(SessionsCreateWorkspaceParams params) {
        return caller.invoke("sessions.createWorkspace", params, SessionsCreateWorkspaceResult.class);
    }

    /**
     * Reads a session's workspace record straight from disk, without opening the session. Resuming by session ID has to know where the session lives before it can connect, so the lookup cannot come from the session-scoped workspace methods, which resolve their location from a live session's context. Returns no record when the file is absent.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionsLoadWorkspaceResult> loadWorkspace(SessionsLoadWorkspaceParams params) {
        return caller.invoke("sessions.loadWorkspace", params, SessionsLoadWorkspaceResult.class);
    }

    /**
     * Merges fields into a session's workspace record on disk, creating the record when it is absent. The counterpart to `sessions.loadWorkspace`, for the same before-the-session-exists case. It preserves stored workspace-schema fields the request does not supply, does not preserve stored keys outside the workspace schema, and never replaces a stored `fork_count`.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> updateWorkspaceFields(SessionsUpdateWorkspaceFieldsParams params) {
        return caller.invoke("sessions.updateWorkspaceFields", params, Void.class);
    }

    /**
     * Reloads user, plugin, and (optionally) repo hooks on the active session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> reloadPluginHooks(SessionsReloadPluginHooksParams params) {
        return caller.invoke("sessions.reloadPluginHooks", params, Void.class);
    }

    /**
     * Reloads user, plugin, and (optionally) repo hooks on the active session.
     * <p>
     * Accepts the extensible request, including inputs added after the params record.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> reloadPluginHooks(SessionsReloadPluginHooksRequest request) {
        return caller.invoke("sessions.reloadPluginHooks", Objects.requireNonNull(request, "request"), Void.class);
    }

    /**
     * Loads previously-deferred repo-level hooks on the active session, returning queued startup prompts.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsLoadDeferredRepoHooksResult> loadDeferredRepoHooks(SessionsLoadDeferredRepoHooksParams params) {
        return caller.invoke("sessions.loadDeferredRepoHooks", params, SessionsLoadDeferredRepoHooksResult.class);
    }

    /**
     * Replaces the manager-wide additional plugins registered with the session manager.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> setAdditionalPlugins(SessionsSetAdditionalPluginsParams params) {
        return caller.invoke("sessions.setAdditionalPlugins", params, Void.class);
    }

    /**
     * Gets the dynamic-context board entry count associated with a session, when available. Internal: this exists solely so CLI telemetry events (`rem_spawn_gate`, `rem_consolidation_complete`) can pair START / END board counts around the detached rem-agent spawn. "Dynamic context board" is a runtime-internal concept that is not part of the public SDK contract; the long-term plan is to relocate the telemetry emission into the runtime so this method can be deleted entirely.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SessionsGetBoardEntryCountResult> getBoardEntryCount(SessionsGetBoardEntryCountParams params) {
        return caller.invoke("sessions.getBoardEntryCount", params, SessionsGetBoardEntryCountResult.class);
    }

    /**
     * Attaches the runtime-managed remote-control singleton to a session, awaiting initial setup. If remote control is already attached to a different session, the singleton is transferred (preserving the underlying Mission Control connection). Returns the final status.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsStartRemoteControlResult> startRemoteControl(SessionsStartRemoteControlParams params) {
        return caller.invoke("sessions.startRemoteControl", params, SessionsStartRemoteControlResult.class);
    }

    /**
     * Atomically rebinds the remote-control singleton to a different session, preserving the underlying Mission Control connection. When `expectedFromSessionId` is provided and does not match the singleton's current `attachedSessionId`, the transfer is rejected with `transferred: false` and the current status is returned unchanged.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsTransferRemoteControlResult> transferRemoteControl(SessionsTransferRemoteControlParams params) {
        return caller.invoke("sessions.transferRemoteControl", params, SessionsTransferRemoteControlResult.class);
    }

    /**
     * Patches the steering state of the active remote-control singleton. When remote control is off, this is a no-op and the off status is returned. Today only `enabled: true` is actionable on the underlying exporter; passing `false` is reserved for future use.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsSetRemoteControlSteeringResult> setRemoteControlSteering(SessionsSetRemoteControlSteeringParams params) {
        return caller.invoke("sessions.setRemoteControlSteering", params, SessionsSetRemoteControlSteeringResult.class);
    }

    /**
     * Stops the remote-control singleton. When `expectedSessionId` is provided and does not match the singleton's current `attachedSessionId`, the stop is rejected with `stopped: false` and the current status is returned unchanged (unless `force` is set, in which case the singleton is unconditionally torn down).
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsStopRemoteControlResult> stopRemoteControl() {
        return stopRemoteControl(null);
    }

    /**
     * Stops the remote-control singleton. When `expectedSessionId` is provided and does not match the singleton's current `attachedSessionId`, the stop is rejected with `stopped: false` and the current status is returned unchanged (unless `force` is set, in which case the singleton is unconditionally torn down).
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsStopRemoteControlResult> stopRemoteControl(SessionsStopRemoteControlParams params) {
        return caller.invoke("sessions.stopRemoteControl", params == null ? java.util.Map.of() : params, SessionsStopRemoteControlResult.class);
    }

    /**
     * Returns the current state of the remote-control singleton, including the attached session id and frontend URL when active.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SessionsGetRemoteControlStatusResult> getRemoteControlStatus() {
        return caller.invoke("sessions.getRemoteControlStatus", java.util.Map.of(), SessionsGetRemoteControlStatusResult.class);
    }

    /**
     * Attaches (or detaches) an in-process ExtensionController delegate for the given session in a local host adapter. Pass `controller: undefined` to detach. Internal because the controller cannot cross the JSON-RPC boundary; the runtime manages its own session extension service.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> configureSessionExtensions(SessionsConfigureSessionExtensionsParams params) {
        return caller.invoke("sessions.configureSessionExtensions", params, Void.class);
    }

}

/**
 * One Mission Control task shaped as remote session metadata, with the host identity hints needed to resolve it.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteSessionPageEntry(
    /** Remote session metadata for the task. */
    @JsonProperty("metadata") RemoteSessionMetadataValue metadata,
    /** Kind of the task's current environment, when Mission Control reports one. */
    @JsonProperty("environmentKind") String environmentKind,
    /** ID of the task's current environment, when Mission Control reports one. */
    @JsonProperty("environmentId") String environmentId,
    /** Session ID on the host running the task's latest session, when known. */
    @JsonProperty("hostSessionId") String hostSessionId,
    /** Whether Mission Control reports at least one underlying session for the task. */
    @JsonProperty("hasSession") Boolean hasSession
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
        private RemoteSessionMetadataValue metadata;
        private String environmentKind;
        private String environmentId;
        private String hostSessionId;
        private Boolean hasSession;

        /**
         * Sets the {@code metadata} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder metadata(RemoteSessionMetadataValue value) {
            this.metadata = value;
            return this;
        }

        /**
         * Sets the {@code environmentKind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder environmentKind(String value) {
            this.environmentKind = value;
            return this;
        }

        /**
         * Sets the {@code environmentId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder environmentId(String value) {
            this.environmentId = value;
            return this;
        }

        /**
         * Sets the {@code hostSessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostSessionId(String value) {
            this.hostSessionId = value;
            return this;
        }

        /**
         * Sets the {@code hasSession} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasSession(Boolean value) {
            this.hasSession = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteSessionPageEntry build() {
            return new RemoteSessionPageEntry(WireJson.required(metadata, "metadata"), environmentKind, environmentId, hostSessionId, hasSession);
        }
    }
}

/**
 * Why a remote listing step failed, with the HTTP details needed to rebuild the caller's typed error.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = RemoteSessionPageFailure.$NullableDeserializer.class)
record RemoteSessionPageFailure(
    /** Human-readable failure message. */
    @JsonProperty("message") String message,
    /** HTTP status code of the failed request, when there was a response. */
    @JsonProperty("statusCode") Long statusCode,
    /** Category of the failure, such as `github`. */
    @JsonProperty("errorKind") String errorKind,
    /** Parsed error response body, when there was one. */
    @JsonProperty("errorPayload") Object errorPayload,
    /** Whether the step ran out of time. */
    @JsonProperty("timedOut") Boolean timedOut,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    RemoteSessionPageFailure { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

    /**
     * Returns a named builder.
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
        private String message;
        private Long statusCode;
        private String errorKind;
        private Object errorPayload;
        private boolean $presence3;
        private Boolean timedOut;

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
         * Sets the {@code statusCode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder statusCode(Long value) {
            this.statusCode = value;
            return this;
        }

        /**
         * Sets the {@code errorKind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder errorKind(String value) {
            this.errorKind = value;
            return this;
        }

        /**
         * Sets the {@code errorPayload} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder errorPayload(Object value) {
            this.errorPayload = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code timedOut} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder timedOut(Boolean value) {
            this.timedOut = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteSessionPageFailure build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && errorPayload == null) $explicitNulls.add("errorPayload");
            return new RemoteSessionPageFailure(WireJson.required(message, "message"), statusCode, errorKind, errorPayload, WireJson.required(timedOut, "timedOut"), $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("errorPayload") && errorPayload == null) values.put("errorPayload", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<RemoteSessionPageFailure> {
        @Override
        public RemoteSessionPageFailure deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, RemoteSessionPageFailure.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "errorPayload");
            return new RemoteSessionPageFailure(WireJson.readProperty(context, tree, "message", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "statusCode", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "errorKind", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "errorPayload", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "timedOut", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

/**
 * Conversation records accepted by a semantic session import.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SemanticSessionImportCounts(
    /** Sessions persisted; zero for a dry run. */
    @JsonProperty("sessions") Long sessions,
    /** Message records. */
    @JsonProperty("messages") Long messages,
    /** Tool call records. */
    @JsonProperty("toolCalls") Long toolCalls,
    /** Tool result records. */
    @JsonProperty("toolResults") Long toolResults,
    /** User attachments. */
    @JsonProperty("attachments") Long attachments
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
        private Long sessions;
        private Long messages;
        private Long toolCalls;
        private Long toolResults;
        private Long attachments;

        /**
         * Sets the {@code sessions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessions(Long value) {
            this.sessions = value;
            return this;
        }

        /**
         * Sets the {@code messages} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder messages(Long value) {
            this.messages = value;
            return this;
        }

        /**
         * Sets the {@code toolCalls} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder toolCalls(Long value) {
            this.toolCalls = value;
            return this;
        }

        /**
         * Sets the {@code toolResults} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder toolResults(Long value) {
            this.toolResults = value;
            return this;
        }

        /**
         * Sets the {@code attachments} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder attachments(Long value) {
            this.attachments = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SemanticSessionImportCounts build() {
            return new SemanticSessionImportCounts(WireJson.required(sessions, "sessions"), WireJson.required(messages, "messages"), WireJson.required(toolCalls, "toolCalls"),
                    WireJson.required(toolResults, "toolResults"), WireJson.required(attachments, "attachments"));
        }
    }
}

/**
 * A working-directory context together with the client that produced it.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionWorkingDirectoryContextWithClient(
    /** Current working directory path */
    @JsonProperty("cwd") String cwd,
    /** Root directory of the git repository */
    @JsonProperty("gitRoot") String gitRoot,
    /** Repository identifier derived from the git remote URL */
    @JsonProperty("repository") String repository,
    /** Hosting platform type of the repository */
    @JsonProperty("hostType") String hostType,
    /** Current git branch name */
    @JsonProperty("branch") String branch,
    /** Raw host string from the git remote URL */
    @JsonProperty("repositoryHost") String repositoryHost,
    /** Head commit of the current git branch */
    @JsonProperty("headCommit") String headCommit,
    /** Merge-base commit SHA */
    @JsonProperty("baseCommit") String baseCommit,
    /** Name of the client that created the session */
    @JsonProperty("clientName") String clientName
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
        private String cwd;
        private String gitRoot;
        private String repository;
        private String hostType;
        private String branch;
        private String repositoryHost;
        private String headCommit;
        private String baseCommit;
        private String clientName;

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Sets the {@code gitRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gitRoot(String value) {
            this.gitRoot = value;
            return this;
        }

        /**
         * Sets the {@code repository} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repository(String value) {
            this.repository = value;
            return this;
        }

        /**
         * Sets the {@code hostType} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostType(String value) {
            this.hostType = value;
            return this;
        }

        /**
         * Sets the {@code branch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder branch(String value) {
            this.branch = value;
            return this;
        }

        /**
         * Sets the {@code repositoryHost} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repositoryHost(String value) {
            this.repositoryHost = value;
            return this;
        }

        /**
         * Sets the {@code headCommit} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder headCommit(String value) {
            this.headCommit = value;
            return this;
        }

        /**
         * Sets the {@code baseCommit} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder baseCommit(String value) {
            this.baseCommit = value;
            return this;
        }

        /**
         * Sets the {@code clientName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientName(String value) {
            this.clientName = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionWorkingDirectoryContextWithClient build() {
            return new SessionWorkingDirectoryContextWithClient(WireJson.required(cwd, "cwd"), gitRoot, repository, hostType, branch, repositoryHost, headCommit, baseCommit, clientName);
        }
    }
}

/**
 * Runtime-owned extension discovery and launch controls for a local host.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsConfigureSessionExtensionsParams(
    /** Session to attach the extension controller delegate to. */
    @JsonProperty("sessionId") String sessionId,
    /** In-process ExtensionController delegate (CLI-only optimization). Marked internal: this field is excluded from the public SDK surface. The post-SDK extension surface exposes list/enable/disable/reload via dedicated RPCs served by the runtime. */
    @JsonProperty("controller") Object controller,
    /** Whether discovered extension processes may run. */
    @JsonProperty("launchProcesses") Boolean launchProcesses,
    /** Keep compatible extension processes instead of restarting them. */
    @JsonProperty("retainProcessesIfUnchanged") Boolean retainProcessesIfUnchanged,
    /** Whether extension management operations are enabled. */
    @JsonProperty("managementToolsEnabled") Boolean managementToolsEnabled,
    /** Whether the model receives extension management tools. */
    @JsonProperty("exposeManagementTools") Boolean exposeManagementTools,
    /** Discovery sources allowed by the host's trust decision. */
    @JsonProperty("includeSources") List<String> includeSources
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
        private String sessionId;
        private Object controller;
        private Boolean launchProcesses;
        private Boolean retainProcessesIfUnchanged;
        private Boolean managementToolsEnabled;
        private Boolean exposeManagementTools;
        private List<String> includeSources;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code controller} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder controller(Object value) {
            this.controller = value;
            return this;
        }

        /**
         * Sets the {@code launchProcesses} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder launchProcesses(Boolean value) {
            this.launchProcesses = value;
            return this;
        }

        /**
         * Sets the {@code retainProcessesIfUnchanged} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder retainProcessesIfUnchanged(Boolean value) {
            this.retainProcessesIfUnchanged = value;
            return this;
        }

        /**
         * Sets the {@code managementToolsEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder managementToolsEnabled(Boolean value) {
            this.managementToolsEnabled = value;
            return this;
        }

        /**
         * Sets the {@code exposeManagementTools} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder exposeManagementTools(Boolean value) {
            this.exposeManagementTools = value;
            return this;
        }

        /**
         * Sets the {@code includeSources} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder includeSources(List<String> value) {
            this.includeSources = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsConfigureSessionExtensionsParams build() {
            return new SessionsConfigureSessionExtensionsParams(WireJson.required(sessionId, "sessionId"), controller, launchProcesses, retainProcessesIfUnchanged, managementToolsEnabled,
                    exposeManagementTools, includeSources);
        }
    }
}

/**
 * Identity, state location and starting context for a workspace record.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsCreateWorkspaceParams(
    /** Session ID the workspace record belongs to */
    @JsonProperty("sessionId") String sessionId,
    /** Directory the session's state is written under when no session filesystem provider is configured. Ignored when a provider is configured; the provider's session state path is used instead. */
    @JsonProperty("sessionStatePath") String sessionStatePath,
    /** `windows` (any letter case) selects Windows path rules. Any other value selects POSIX path rules. */
    @JsonProperty("convention") String convention,
    /** Starting working-directory context. The record keeps `cwd`, `gitRoot`, `repository`, `hostType`, `branch`, and `clientName`. Other fields, including `repositoryHost`, `headCommit`, and `baseCommit`, are ignored. `hostType` must be `github` or `ado`. */
    @JsonProperty("context") SessionWorkingDirectoryContextWithClient context,
    /** User-supplied display name for the workspace */
    @JsonProperty("name") String name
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
        private String sessionId;
        private String sessionStatePath;
        private String convention;
        private SessionWorkingDirectoryContextWithClient context;
        private String name;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code sessionStatePath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionStatePath(String value) {
            this.sessionStatePath = value;
            return this;
        }

        /**
         * Sets the {@code convention} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder convention(String value) {
            this.convention = value;
            return this;
        }

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(SessionWorkingDirectoryContextWithClient value) {
            this.context = value;
            return this;
        }

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder name(String value) {
            this.name = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsCreateWorkspaceParams build() {
            return new SessionsCreateWorkspaceParams(WireJson.required(sessionId, "sessionId"), WireJson.required(sessionStatePath, "sessionStatePath"), WireJson.required(convention, "convention"),
                    context, name);
        }
    }
}

/**
 * The workspace record that was written.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsCreateWorkspaceResult(
    /** The created workspace record, as JSON */
    @JsonProperty("workspaceJson") String workspaceJson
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
        private String workspaceJson;

        /**
         * Sets the {@code workspaceJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder workspaceJson(String value) {
            this.workspaceJson = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsCreateWorkspaceResult build() {
            return new SessionsCreateWorkspaceResult(WireJson.required(workspaceJson, "workspaceJson"));
        }
    }
}

/**
 * Session ID to delete from disk.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionsDeleteParams.$NullableDeserializer.class)
record SessionsDeleteParams(
    /** Session ID to delete */
    @JsonProperty("sessionId") String sessionId,
    /** Internal resolved session directory path to delete */
    @JsonProperty("sessionPath") String sessionPath,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionsDeleteParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

    /**
     * Returns a named builder.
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
        private String sessionId;
        private String sessionPath;
        private boolean $presence1;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code sessionPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionPath(String value) {
            this.sessionPath = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsDeleteParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && sessionPath == null) $explicitNulls.add("sessionPath");
            return new SessionsDeleteParams(WireJson.required(sessionId, "sessionId"), sessionPath, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("sessionPath") && sessionPath == null) values.put("sessionPath", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionsDeleteParams> {
        @Override
        public SessionsDeleteParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionsDeleteParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "sessionPath");
            return new SessionsDeleteParams(WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "sessionPath", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Session ID whose board entry count should be returned.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsGetBoardEntryCountParams(
    /** Session ID whose board entry count should be returned. */
    @JsonProperty("sessionId") String sessionId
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
        private String sessionId;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsGetBoardEntryCountParams build() {
            return new SessionsGetBoardEntryCountParams(WireJson.required(sessionId, "sessionId"));
        }
    }
}

/**
 * Dynamic-context board entry count, when available.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsGetBoardEntryCountResult(
    /** Board entry count, when available. */
    @JsonProperty("count") Long count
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
        private Long count;

        /**
         * Sets the {@code count} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder count(Long value) {
            this.count = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsGetBoardEntryCountResult build() {
            return new SessionsGetBoardEntryCountResult(count);
        }
    }
}

/**
 * Session ID whose event-log file path to compute.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsGetEventFilePathParams(
    /** Session ID whose event-log file path to compute */
    @JsonProperty("sessionId") String sessionId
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
        private String sessionId;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsGetEventFilePathParams build() {
            return new SessionsGetEventFilePathParams(WireJson.required(sessionId, "sessionId"));
        }
    }
}

/**
 * Absolute path to the session's events.jsonl file on disk.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsGetEventFilePathResult(
    /** Absolute path to the session's events.jsonl file */
    @JsonProperty("filePath") String filePath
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
        private String filePath;

        /**
         * Sets the {@code filePath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder filePath(String value) {
            this.filePath = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsGetEventFilePathResult build() {
            return new SessionsGetEventFilePathResult(WireJson.required(filePath, "filePath"));
        }
    }
}

/**
 * Session ID whose persisted metadata should be read.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsGetMetadataParams(
    /** When true, read only journal file metadata. Omit summary, workspace context, and detached status without reading journal contents. Defaults to false. */
    @JsonProperty("fileMetadataOnly") Boolean fileMetadataOnly,
    /** Session ID to inspect */
    @JsonProperty("sessionId") String sessionId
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
        private Boolean fileMetadataOnly;
        private String sessionId;

        /**
         * Sets the {@code fileMetadataOnly} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder fileMetadataOnly(Boolean value) {
            this.fileMetadataOnly = value;
            return this;
        }

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsGetMetadataParams build() {
            return new SessionsGetMetadataParams(fileMetadataOnly, WireJson.required(sessionId, "sessionId"));
        }
    }
}

/**
 * Persisted local session metadata when the session exists.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsGetMetadataResult(
    /** Local session metadata, omitted when the session does not exist. */
    @JsonProperty("session") LocalSessionMetadataValue session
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
        private LocalSessionMetadataValue session;

        /**
         * Sets the {@code session} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder session(LocalSessionMetadataValue value) {
            this.session = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsGetMetadataResult build() {
            return new SessionsGetMetadataResult(session);
        }
    }
}

/**
 * Session ID to look up the persisted remote-steerable flag for.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsGetPersistedRemoteSteerableParams(
    /** Session ID to look up the persisted remote-steerable flag for */
    @JsonProperty("sessionId") String sessionId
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
        private String sessionId;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsGetPersistedRemoteSteerableParams build() {
            return new SessionsGetPersistedRemoteSteerableParams(WireJson.required(sessionId, "sessionId"));
        }
    }
}

/**
 * The session's persisted remote-steerable flag, or omitted when no value has been persisted.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsGetPersistedRemoteSteerableResult(
    /** The session's persisted remote-steerable flag if recorded; omitted when no value has been persisted */
    @JsonProperty("remoteSteerable") Boolean remoteSteerable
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
        private Boolean remoteSteerable;

        /**
         * Sets the {@code remoteSteerable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder remoteSteerable(Boolean value) {
            this.remoteSteerable = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsGetPersistedRemoteSteerableResult build() {
            return new SessionsGetPersistedRemoteSteerableResult(remoteSteerable);
        }
    }
}

/**
 * Semantic conversation input for local import or validation.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionsImportSemanticParams.$NullableDeserializer.class)
record SessionsImportSemanticParams(
    /** Runtime settings overrides, with the original caller's configuration root. */
    @JsonProperty("settings") Object settings,
    /** Semantic session JSONL, not native session events. */
    @JsonProperty("jsonl") String jsonl,
    /** Absolute input path used to resolve attachment references. */
    @JsonProperty("inputPath") String inputPath,
    /** Default working directory when the document supplies none. */
    @JsonProperty("defaultWorkingDirectory") String defaultWorkingDirectory,
    /** Validate without authentication, network access, or writes. */
    @JsonProperty("dryRun") Boolean dryRun,
    /** Explicit working directory override. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** Explicit session name override. */
    @JsonProperty("name") String name,
    /** Name of the embedding client. */
    @JsonProperty("clientName") String clientName,
    /** Structured client kind used by runtime behavior gates. */
    @JsonProperty("clientKind") String clientKind,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionsImportSemanticParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

    /**
     * Returns a named builder.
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
        private Object settings;
        private boolean $presence0;
        private String jsonl;
        private String inputPath;
        private String defaultWorkingDirectory;
        private Boolean dryRun;
        private String workingDirectory;
        private String name;
        private String clientName;
        private String clientKind;

        /**
         * Sets the {@code settings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder settings(Object value) {
            this.settings = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code jsonl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder jsonl(String value) {
            this.jsonl = value;
            return this;
        }

        /**
         * Sets the {@code inputPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder inputPath(String value) {
            this.inputPath = value;
            return this;
        }

        /**
         * Sets the {@code defaultWorkingDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder defaultWorkingDirectory(String value) {
            this.defaultWorkingDirectory = value;
            return this;
        }

        /**
         * Sets the {@code dryRun} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder dryRun(Boolean value) {
            this.dryRun = value;
            return this;
        }

        /**
         * Sets the {@code workingDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder workingDirectory(String value) {
            this.workingDirectory = value;
            return this;
        }

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder name(String value) {
            this.name = value;
            return this;
        }

        /**
         * Sets the {@code clientName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientName(String value) {
            this.clientName = value;
            return this;
        }

        /**
         * Sets the {@code clientKind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientKind(String value) {
            this.clientKind = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsImportSemanticParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && settings == null) $explicitNulls.add("settings");
            return new SessionsImportSemanticParams(settings, WireJson.required(jsonl, "jsonl"), WireJson.required(inputPath, "inputPath"),
                    WireJson.required(defaultWorkingDirectory, "defaultWorkingDirectory"), dryRun, workingDirectory, name, clientName, clientKind, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("settings") && settings == null) values.put("settings", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionsImportSemanticParams> {
        @Override
        public SessionsImportSemanticParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionsImportSemanticParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "settings");
            return new SessionsImportSemanticParams(WireJson.readProperty(context, tree, "settings", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "jsonl", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "inputPath", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "defaultWorkingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "dryRun", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "workingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "name", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "clientName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "clientKind", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Semantic session import outcome.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsImportSemanticResult(
    /** Whether validation and persistence succeeded. */
    @JsonProperty("ok") Boolean ok,
    /** Stable operation code. */
    @JsonProperty("code") String code,
    /** Human-readable operation result. */
    @JsonProperty("message") String message,
    /** External session identifier from the document. */
    @JsonProperty("externalId") String externalId,
    /** Runtime session identifier after persistence, or incomplete rollback. */
    @JsonProperty("sessionId") String sessionId,
    /** Whether the call only validated input. */
    @JsonProperty("dryRun") Boolean dryRun,
    /** Imported or validated record counts. */
    @JsonProperty("imported") SemanticSessionImportCounts imported,
    /** Input or persistence diagnostics. */
    @JsonProperty("diagnostics") List<SemanticImportDiagnostic> diagnostics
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
        private Boolean ok;
        private String code;
        private String message;
        private String externalId;
        private String sessionId;
        private Boolean dryRun;
        private SemanticSessionImportCounts imported;
        private List<SemanticImportDiagnostic> diagnostics;

        /**
         * Sets the {@code ok} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ok(Boolean value) {
            this.ok = value;
            return this;
        }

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
         * Sets the {@code externalId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder externalId(String value) {
            this.externalId = value;
            return this;
        }

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code dryRun} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder dryRun(Boolean value) {
            this.dryRun = value;
            return this;
        }

        /**
         * Sets the {@code imported} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder imported(SemanticSessionImportCounts value) {
            this.imported = value;
            return this;
        }

        /**
         * Sets the {@code diagnostics} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder diagnostics(List<SemanticImportDiagnostic> value) {
            this.diagnostics = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsImportSemanticResult build() {
            return new SessionsImportSemanticResult(WireJson.required(ok, "ok"), WireJson.required(code, "code"), WireJson.required(message, "message"), externalId, sessionId,
                    WireJson.required(dryRun, "dryRun"), WireJson.required(imported, "imported"), WireJson.required(diagnostics, "diagnostics"));
        }
    }
}

/**
 * Cheap activity flags from one canonical local session.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsListActiveActivity(
    /** Native identity of this session. */
    @JsonProperty("sessionId") String sessionId,
    /** Whether this session's agent turn is active, excluding its queue processor. */
    @JsonProperty("turnControllerActive") Boolean turnControllerActive,
    /** Whether a turn, queue processor, or other resume work is active. */
    @JsonProperty("hasActiveResumeWork") Boolean hasActiveResumeWork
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
        private String sessionId;
        private Boolean turnControllerActive;
        private Boolean hasActiveResumeWork;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code turnControllerActive} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder turnControllerActive(Boolean value) {
            this.turnControllerActive = value;
            return this;
        }

        /**
         * Sets the {@code hasActiveResumeWork} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasActiveResumeWork(Boolean value) {
            this.hasActiveResumeWork = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsListActiveActivity build() {
            return new SessionsListActiveActivity(WireJson.required(sessionId, "sessionId"), WireJson.required(turnControllerActive, "turnControllerActive"),
                    WireJson.required(hasActiveResumeWork, "hasActiveResumeWork"));
        }
    }
}

/**
 * Optional private projections of canonical live membership.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsListActiveParams(
    /** Include cheap activity flags. Only the original runtime controller may request them. */
    @JsonProperty("includeActivity") Boolean includeActivity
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
        private Boolean includeActivity;

        /**
         * Sets the {@code includeActivity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder includeActivity(Boolean value) {
            this.includeActivity = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsListActiveParams build() {
            return new SessionsListActiveParams(includeActivity);
        }
    }
}

/**
 * Canonical live membership owned by this runtime engine.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsListActiveResult(
    /** Native identities of the engine's live sessions, including protocol-created sessions. */
    @JsonProperty("sessionIds") List<String> sessionIds,
    /** Requested activity flags. Omitted by default; unreadable state fails the request. */
    @JsonProperty("activity") List<SessionsListActiveActivity> activity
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
        private List<String> sessionIds;
        private List<SessionsListActiveActivity> activity;

        /**
         * Sets the {@code sessionIds} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionIds(List<String> value) {
            this.sessionIds = value;
            return this;
        }

        /**
         * Sets the {@code activity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder activity(List<SessionsListActiveActivity> value) {
            this.activity = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsListActiveResult build() {
            return new SessionsListActiveResult(WireJson.required(sessionIds, "sessionIds"), activity);
        }
    }
}

/**
 * Lists persisted local sessions with optional filter and result limit pushdown.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsListLocalParams(
    /** Maximum number of matching local sessions to return, ordered newest modified time first with ascending session ID tie-breaking. */
    @JsonProperty("limit") Long limit,
    /** Exact working directory filter, compared after lexical path normalization (case-insensitively on Windows). */
    @JsonProperty("cwd") String cwd,
    /** Repository filter (`owner/repo`), matched ASCII case-insensitively. */
    @JsonProperty("repository") String repository,
    /** Whether to include detached sessions. Defaults to `false` when omitted. */
    @JsonProperty("includeDetached") Boolean includeDetached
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
        private Long limit;
        private String cwd;
        private String repository;
        private Boolean includeDetached;

        /**
         * Sets the {@code limit} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder limit(Long value) {
            this.limit = value;
            return this;
        }

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Sets the {@code repository} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repository(String value) {
            this.repository = value;
            return this;
        }

        /**
         * Sets the {@code includeDetached} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder includeDetached(Boolean value) {
            this.includeDetached = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsListLocalParams build() {
            return new SessionsListLocalParams(limit, cwd, repository, includeDetached);
        }
    }
}

/**
 * Limit for non-empty local session IDs.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsListNonEmptySessionIdsParams(
    /** Maximum number of session IDs to return. */
    @JsonProperty("limit") Long limit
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
        private Long limit;

        /**
         * Sets the {@code limit} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder limit(Long value) {
            this.limit = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsListNonEmptySessionIdsParams build() {
            return new SessionsListNonEmptySessionIdsParams(limit);
        }
    }
}

/**
 * Recent local session IDs that contain user-visible history.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsListNonEmptySessionIdsResult(
    /** Session IDs ordered newest-first. */
    @JsonProperty("sessionIds") List<String> sessionIds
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
        private List<String> sessionIds;

        /**
         * Sets the {@code sessionIds} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionIds(List<String> value) {
            this.sessionIds = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsListNonEmptySessionIdsResult build() {
            return new SessionsListNonEmptySessionIdsResult(WireJson.required(sessionIds, "sessionIds"));
        }
    }
}

/**
 * Requests the next step of a Mission Control task listing that follows `Link: rel="next"` pagination.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsListRemotePageParams(
    /** Opaque continuation from the previous step's result. Omit to start a listing. Continuations are only valid in the runtime process that returned them. */
    @JsonProperty("continuation") String continuation,
    /** Most raw Mission Control records this step may accept, before deduplication or filtering. Pass the listing's remaining record budget: when a step has to drop records from a page to fit, it ends the listing and returns no continuation, because resuming would skip them. */
    @JsonProperty("maxRecords") Long maxRecords,
    /** Integration identifier to send to Mission Control, so the listing is attributed to the calling client. Defaults to the runtime's integration identifier. */
    @JsonProperty("integrationId") String integrationId,
    /** Signed-in account to list tasks for, as an account selection identifier. When set, the step fails rather than falling back to another account if this one is no longer signed in. Defaults to the runtime's current account. */
    @JsonProperty("selectionId") String selectionId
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
        private String continuation;
        private Long maxRecords;
        private String integrationId;
        private String selectionId;

        /**
         * Sets the {@code continuation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder continuation(String value) {
            this.continuation = value;
            return this;
        }

        /**
         * Sets the {@code maxRecords} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder maxRecords(Long value) {
            this.maxRecords = value;
            return this;
        }

        /**
         * Sets the {@code integrationId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder integrationId(String value) {
            this.integrationId = value;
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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsListRemotePageParams build() {
            return new SessionsListRemotePageParams(continuation, WireJson.required(maxRecords, "maxRecords"), integrationId, selectionId);
        }
    }
}

/**
 * One step of a Mission Control task listing: up to one active page and one archived page.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsListRemotePageResult(
    /** Remote sessions from this step. Tasks can repeat across steps; callers deduplicate by session ID. */
    @JsonProperty("sessions") List<RemoteSessionPageEntry> sessions,
    /** Continuation for the next step. Omitted when the listing is complete or the step failed. */
    @JsonProperty("continuation") String continuation,
    /** Raw Mission Control records accepted this step, before deduplication or filtering. */
    @JsonProperty("recordCount") Long recordCount,
    /** Milliseconds Mission Control asked callers to wait before listing again, from a `Retry-After` response header. */
    @JsonProperty("retryAfterMs") Long retryAfterMs,
    /** Set when the step failed; `sessions` is then empty. */
    @JsonProperty("failure") RemoteSessionPageFailure failure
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
        private List<RemoteSessionPageEntry> sessions;
        private String continuation;
        private Long recordCount;
        private Long retryAfterMs;
        private RemoteSessionPageFailure failure;

        /**
         * Sets the {@code sessions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessions(List<RemoteSessionPageEntry> value) {
            this.sessions = value;
            return this;
        }

        /**
         * Sets the {@code continuation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder continuation(String value) {
            this.continuation = value;
            return this;
        }

        /**
         * Sets the {@code recordCount} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder recordCount(Long value) {
            this.recordCount = value;
            return this;
        }

        /**
         * Sets the {@code retryAfterMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder retryAfterMs(Long value) {
            this.retryAfterMs = value;
            return this;
        }

        /**
         * Sets the {@code failure} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder failure(RemoteSessionPageFailure value) {
            this.failure = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsListRemotePageResult build() {
            return new SessionsListRemotePageResult(WireJson.required(sessions, "sessions"), continuation, WireJson.required(recordCount, "recordCount"), retryAfterMs, failure);
        }
    }
}

/**
 * Where the session's state lives, as a root directory and the session ID under it.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsLoadWorkspaceParams(
    /** Root directory every session's state directory sits under */
    @JsonProperty("sessionsHome") String sessionsHome,
    /** Session ID naming the state directory under the sessions home. Rejected when it is absolute or contains a parent component, so it cannot escape the sessions home. */
    @JsonProperty("sessionId") String sessionId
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
        private String sessionsHome;
        private String sessionId;

        /**
         * Sets the {@code sessionsHome} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionsHome(String value) {
            this.sessionsHome = value;
            return this;
        }

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsLoadWorkspaceParams build() {
            return new SessionsLoadWorkspaceParams(WireJson.required(sessionsHome, "sessionsHome"), WireJson.required(sessionId, "sessionId"));
        }
    }
}

/**
 * The workspace record on disk, omitted when the session has none.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsLoadWorkspaceResult(
    /** The workspace record, as JSON. Omitted when the record does not exist. */
    @JsonProperty("workspaceJson") String workspaceJson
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
        private String workspaceJson;

        /**
         * Sets the {@code workspaceJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder workspaceJson(String value) {
            this.workspaceJson = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsLoadWorkspaceResult build() {
            return new SessionsLoadWorkspaceResult(workspaceJson);
        }
    }
}

/**
 * Caller-supplied session ID to reserve for a new local session.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsReserveNewParams(
    /** Session ID to reserve */
    @JsonProperty("sessionId") String sessionId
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
        private String sessionId;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsReserveNewParams build() {
            return new SessionsReserveNewParams(WireJson.required(sessionId, "sessionId"));
        }
    }
}

/**
 * Outcome of reserving a caller-supplied session ID.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsReserveNewResult(
    /** True when this process now holds the in-use lock for the unused session ID. False when the ID already has persisted history or a live owner. */
    @JsonProperty("reserved") Boolean reserved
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
        private Boolean reserved;

        /**
         * Sets the {@code reserved} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reserved(Boolean value) {
            this.reserved = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsReserveNewResult build() {
            return new SessionsReserveNewResult(WireJson.required(reserved, "reserved"));
        }
    }
}

/**
 * UUID prefix to resolve to a unique session ID.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsResolvePersistedPrefixParams(
    /** UUID prefix (>=7 hex chars, &lt;36 chars). Returns the unique session ID, or undefined when there is no match or the prefix matches multiple sessions. */
    @JsonProperty("prefix") String prefix,
    /** Configuration directory containing the session state. Omitted to use the server's configured home. */
    @JsonProperty("configDir") String configDir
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
        private String prefix;
        private String configDir;

        /**
         * Sets the {@code prefix} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder prefix(String value) {
            this.prefix = value;
            return this;
        }

        /**
         * Sets the {@code configDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder configDir(String value) {
            this.configDir = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsResolvePersistedPrefixParams build() {
            return new SessionsResolvePersistedPrefixParams(WireJson.required(prefix, "prefix"), configDir);
        }
    }
}

/**
 * Where the session's state lives, plus workspace-schema fields to merge into its workspace record. Stored keys outside the schema are not preserved, and a stored `fork_count` is never replaced.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsUpdateWorkspaceFieldsParams(
    /** Root directory every session's state directory sits under */
    @JsonProperty("sessionsHome") String sessionsHome,
    /** Session ID naming the state directory under the sessions home. Rejected when it is absolute or contains a parent component, so it cannot escape the sessions home. */
    @JsonProperty("sessionId") String sessionId,
    /** Workspace-schema fields to merge into the record, as a JSON object. Fields the object omits keep their stored values, except stored keys outside the schema are not preserved and a stored `fork_count` is never replaced. */
    @JsonProperty("fieldsJson") String fieldsJson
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
        private String sessionsHome;
        private String sessionId;
        private String fieldsJson;

        /**
         * Sets the {@code sessionsHome} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionsHome(String value) {
            this.sessionsHome = value;
            return this;
        }

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code fieldsJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder fieldsJson(String value) {
            this.fieldsJson = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsUpdateWorkspaceFieldsParams build() {
            return new SessionsUpdateWorkspaceFieldsParams(WireJson.required(sessionsHome, "sessionsHome"), WireJson.required(sessionId, "sessionId"), WireJson.required(fieldsJson, "fieldsJson"));
        }
    }
}

/**
 * A friendly name to validate before a session mutation.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsValidateNameParams(
    /** Original name, without whitespace normalization. */
    @JsonProperty("name") String name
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
        private String name;

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder name(String value) {
            this.name = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsValidateNameParams build() {
            return new SessionsValidateNameParams(WireJson.required(name, "name"));
        }
    }
}

/**
 * The shared session-name policy decision.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsValidateNameResult(
    /** Validation error; absent when the name is valid. */
    @JsonProperty("error") String error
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
        private String error;

        /**
         * Sets the {@code error} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder error(String value) {
            this.error = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsValidateNameResult build() {
            return new SessionsValidateNameResult(error);
        }
    }
}
