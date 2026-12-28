/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.fasterxml.jackson.databind.JsonNode;
import com.microsoft.copilot.CopilotExperimental;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code user.settings} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerUserSettingsApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerUserSettingsApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Adds or removes one hook key in the user `disabledHooks` setting, rewriting settings.json in place and leaving every other setting untouched. Reports a typed outcome rather than failing the call, so a host can tell an unparseable settings file apart from a write that could not complete.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsSetHookDisabledResult> setHookDisabled(UserSettingsSetHookDisabledParams params) {
        return caller.invoke("user.settings.setHookDisabled", params, UserSettingsSetHookDisabledResult.class);
    }

    /**
     * Reads the user's settings document as `user.settings.loadWithWarning` does, without its warning, but from a caller-supplied configuration directory instead of the one the server resolved for itself. Use this when a consumer scopes a session to its own Copilot home — the SDK's per-session `configDir` override — so the settings read match the directory that session actually uses. An absent or empty `configDir` resolves the server's own home, making this identical to the `settings` that `user.settings.loadWithWarning` returns. Hook-validation relaxations are deliberately not caller-supplied: they continue to come from the server's environment, so a consumer cannot widen the host's hook policy through this method.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<JsonNode> loadForConfigDir(UserSettingsLoadForConfigDirParams params) {
        return caller.invoke("user.settings.loadForConfigDir", params, JsonNode.class);
    }

    /**
     * Reads normalized user settings for an explicit host context, preserving its paths and literal hook environment. Returns JSON text so that nested settings do not consume the JSON-RPC envelope's nesting budget.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<String> loadForConfigDirJson(UserSettingsLoadForConfigDirJsonParams params) {
        return caller.invoke("user.settings.loadForConfigDirJson", params, String.class);
    }

    /**
     * Reads a repository's checked-in settings document as stored, normalized, together with any diagnostic raised while reading it. This is the repository half of the layering `user.settings.get` reports: `user.settings.loadWithWarning` reads the user's own document, and this reads the one a repository checks in to govern the keys `user.settings.listGovernanceKeys` lists as repo-governable. A document that fails to parse, or that sets a key a repository may not govern, is reported through `warning` while the settings that did load are still returned, so a consumer surfaces the diagnostic and continues rather than failing the session. When `repoRoot` is the user's home directory the Claude-compatible configuration is skipped, so a home-directory session does not inherit a personal config as repository policy.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsLoadRepoResult> loadRepo(UserSettingsLoadRepoParams params) {
        return caller.invoke("user.settings.loadRepo", params, UserSettingsLoadRepoResult.class);
    }

    /**
     * Reads a repository's settings and merges them over a supplied user layer in one step, returning the settings a consumer should act on inside that repository. Use this rather than reading the two layers separately: the merge is per setting and collection-aware, so a repository adds to the collections it is allowed to influence without replacing the user's own entries, and a whole-document overlay would get that wrong. Any diagnostic raised while reading the repository layer is returned rather than printed, so the consumer decides how to surface it; the settings that did load are merged regardless.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsLoadAndMergeRepoResult> loadAndMergeRepo(UserSettingsLoadAndMergeRepoParams params) {
        return caller.invoke("user.settings.loadAndMergeRepo", params, UserSettingsLoadAndMergeRepoResult.class);
    }

    /**
     * Reports the on-disk path of the settings document `user.settings.loadWithWarning` and `user.settings.set` read and write. Resolved the same way those methods resolve it, so a host that shows or opens the settings file names the file the runtime actually uses, including the extensionless legacy `settings` file when that is what is present.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsPathResult> getPath() {
        return caller.invoke("user.settings.getPath", java.util.Map.of(), UserSettingsPathResult.class);
    }

    /**
     * Reads stored settings together with parser diagnostics. Omit context to keep the server's paths and hook environment. An optional trusted-host context selects both instead. The settings that did load remain available alongside the warning, so a consumer can report a partial read without discarding its result.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsLoadWithWarningResult> loadWithWarning() {
        return loadWithWarning(null);
    }

    /**
     * Reads stored settings together with parser diagnostics. Omit context to keep the server's paths and hook environment. An optional trusted-host context selects both instead. The settings that did load remain available alongside the warning, so a consumer can report a partial read without discarding its result.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsLoadWithWarningResult> loadWithWarning(UserSettingsLoadWithWarningParams params) {
        return caller.invoke("user.settings.loadWithWarning", params == null ? java.util.Map.of() : params, UserSettingsLoadWithWarningResult.class);
    }

    /**
     * Folds a user settings layer over a managed (enterprise policy) layer and returns the merged settings. The managed layer's governance keys win, `autoTier` resolves through its overridable form, and the two per-entry control maps (`enabledPlugins`, `extraKnownMarketplaces`) union across the layers and are then stamped back from the managed layer, so each entry an administrator declares wins while the user keeps control of the rest. The parameters are named for their layers rather than being a generic base/override pair: nothing about a settings object identifies which layer produced it, so the runtime cannot detect a transposed call, and transposing one resolves the governance keys in the user's favour instead of the administrator's. Supplying only one layer returns it unchanged, and supplying neither returns an empty object. Rejects a managed `autoTier` that is neither a user-configurable tier nor a single-key overridable form, rather than silently dropping it.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsMergeManagedAndUserResult> mergeManagedAndUser(UserSettingsMergeManagedAndUserParams params) {
        return caller.invoke("user.settings.mergeManagedAndUser", params, UserSettingsMergeManagedAndUserResult.class);
    }

    /**
     * Folds a repository's settings layer into the user layer. Each repo-overridable key carries a directional policy chosen so a repository can only add restrictions and never relax the user's own. The two per-entry managed control maps are the exception those directional rules cannot express — a repository may legitimately enable plugins and declare marketplaces — so they are re-stamped afterwards from the runtime's ambient managed policy. That makes the result depend on the runtime process's managed state and not on the arguments alone: a host must call this rather than reimplement the fold, or a repository could relax a restriction the administrator imposed. Rejects when either layer is not a JSON object.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsMergeRepoValueResult> mergeRepoValue(UserSettingsMergeRepoValueParams params) {
        return caller.invoke("user.settings.mergeRepoValue", params, UserSettingsMergeRepoValueResult.class);
    }

    /**
     * Runs the one-time migration that moves a staff account's update channel to stable, and records that it ran. Idempotent and self-gating: it takes a lock over the global-state file, re-reads the completion stamp inside it, and returns `current` rather than migrating twice, so two hosts racing at startup cannot both migrate. Only a `migrated` status means the persisted settings changed and the caller should reload them. An account on the experimental channel is deliberately left alone and reported as `excluded-experimental`.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsMigrateStaffUpdateChannelOnceResult> migrateStaffUpdateChannelOnce(UserSettingsMigrateStaffUpdateChannelOnceParams params) {
        return caller.invoke("user.settings.migrateStaffUpdateChannelOnce", params, UserSettingsMigrateStaffUpdateChannelOnceResult.class);
    }

    /**
     * Runs the one-time reset that clears a staff account's pinned model selection, and reports the timestamp the host should record. Idempotent and self-gating: the reset is gated on a fixed cutoff, so a caller that passes back the timestamp it recorded gets `didReset: false` rather than a second reset. It applies to staff accounts only; any other account is reported as not reset without the settings document being opened. Only `didReset: true` means the persisted settings changed, and only then are the updated settings returned for the host to adopt.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsResetStaffModelSelectionOnceResult> resetStaffModelSelectionOnce(UserSettingsResetStaffModelSelectionOnceParams params) {
        return caller.invoke("user.settings.resetStaffModelSelectionOnce", params, UserSettingsResetStaffModelSelectionOnceResult.class);
    }

    /**
     * Reports the top-level keys in the user settings document that the runtime does not recognize, phrased for display to the user. This is a separate question from the warning `user.settings.loadWithWarning` returns: that one describes parts of the document the loader had to ignore to load the rest, whereas an unknown key parses cleanly and is simply not a setting, so a host that surfaces only the load warning silently accepts a misspelled key that will never take effect. Nothing is reported when the document is absent, unreadable, or failed to load, because an unknown-key list derived from a document the runtime could not read would be misleading rather than helpful. Inspection never modifies the document.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsUnknownKeysWarningResult> getUnknownKeysWarning(UserSettingsGetUnknownKeysWarningParams params) {
        return caller.invoke("user.settings.getUnknownKeysWarning", params, UserSettingsUnknownKeysWarningResult.class);
    }

    /**
     * Resolves the effective runtime settings for a host that is about to start a session, layering the given overrides over the settings documents, the environment and the platform defaults. A host cannot assemble this itself: the precedence between a user document, a repository document, the managed layers and the environment is the runtime's own rule, and a host that re-implements it drifts from the server it is configuring. The working directory, environment and platform are taken as arguments rather than read from the server process, so a host resolving settings for a directory other than its own gets that directory's answer. Nothing is written; this only computes.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<JsonNode> buildRuntime(UserSettingsBuildRuntimeParams params) {
        return caller.invoke("user.settings.buildRuntime", params, JsonNode.class);
    }

    /**
     * Runs the one-time migration that moves a staff account's log level to the current default, and records that it ran. Idempotent and self-gating: it takes a lock over the global-state file and re-reads the completion stamp inside it, so two hosts racing at startup cannot both migrate. Only `refreshed` can have changed the persisted settings, and the settings it returns are the document re-read after the write, so a host should adopt them rather than reloading separately and racing the next writer.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsMigrateStaffLogLevelOnceResult> migrateStaffLogLevelOnce(UserSettingsMigrateStaffLogLevelOnceParams params) {
        return caller.invoke("user.settings.migrateStaffLogLevelOnce", params, UserSettingsMigrateStaffLogLevelOnceResult.class);
    }

    /**
     * Runs the one-time cleanup that removes obsolete CLI-owned settings and legacy rubber-duck keys from the user's settings document, and reports what it did. Idempotent and safe to call on every startup: with nothing obsolete left it reports `unchanged` and writes nothing. The cleanup preserves every key it does not recognize, so a setting written by a newer host is never dropped by an older one, and a document that fails to parse is reported `invalid` and left untouched rather than rewritten from a partial read. The cleaned document is not returned: it is written before this replies, so `user.settings.loadWithWarning` reads it authoritatively. A host that surfaces unrecognized keys through `user.settings.getUnknownKeysWarning` wants this first, because the keys this retires would otherwise be shown to the user as if they were misspelled settings.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsMigrateObsoleteOnDiskResult> migrateObsoleteOnDisk(UserSettingsMigrateObsoleteOnDiskParams params) {
        return caller.invoke("user.settings.migrateObsoleteOnDisk", params, UserSettingsMigrateObsoleteOnDiskResult.class);
    }

    /**
     * Lists every known user setting from settings.json, each with its effective value, its default, and whether it is at the default — so settings the user has never set still appear with their default value. Does not include repository- or enterprise-managed overrides that the runtime layers on top at session time.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<UserSettingsGetResult> get() {
        return caller.invoke("user.settings.get", java.util.Map.of(), UserSettingsGetResult.class);
    }

    /**
     * Resolves the on-disk locations of the settings files this runtime reads, so a consumer can show or open them. The user path is the same file `user.settings.get`, `user.settings.loadWithWarning`, and `user.settings.set` operate on. Supply `repoRoot` to also resolve that repository's checked-in and local settings paths. A path is reported whether or not the file exists.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsGetPathsResult> getPaths(UserSettingsGetPathsParams params) {
        return caller.invoke("user.settings.getPaths", params, UserSettingsGetPathsResult.class);
    }

    /**
     * Writes one or more user settings to settings.json, replacing each provided top-level key. A key whose value is null is removed.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> set(UserSettingsSetParams params) {
        return caller.invoke("user.settings.set", params, Void.class);
    }

    /**
     * Lists the top-level user-setting keys by who is allowed to govern them: `repo` keys a repository may override through `.github/copilot/settings.json`, `claudeRepo` keys a repository may override through a Claude-compatible config, and `managed` keys an enterprise policy may fix. The lists are static for a given runtime build and fail closed: a key absent from a list cannot be governed that way.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsGovernanceKeysResult> listGovernanceKeys() {
        return caller.invoke("user.settings.listGovernanceKeys", java.util.Map.of(), UserSettingsGovernanceKeysResult.class);
    }

    /**
     * Atomically edits one canonical user setting inside its settings-file lock. Reads, canonicalizes touched aliases, applies the edit, validates the resulting top-level setting and writes before releasing the lock. An explicit autoUpdatesChannel set completes the staff migration in the same transaction. Only a malformed existing file returns `invalid`; refused keys, invalid values and I/O errors reject the call. Optional trusted-host context selects paths and hook environment; configDir and context cannot be combined.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SettingsEditResult> edit(UserSettingsEditParams params) {
        return caller.invoke("user.settings.edit", params, SettingsEditResult.class);
    }

    /**
     * Atomically edits one canonical user setting inside its settings-file lock. Reads, canonicalizes touched aliases, applies the edit, validates the resulting top-level setting and writes before releasing the lock. An explicit autoUpdatesChannel set completes the staff migration in the same transaction. Only a malformed existing file returns `invalid`; refused keys, invalid values and I/O errors reject the call. Optional trusted-host context selects paths and hook environment; configDir and context cannot be combined.
     * <p>
     * Accepts the extensible request, including inputs added after the params record.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SettingsEditResult> edit(UserSettingsEditRequest request) {
        return caller.invoke("user.settings.edit", Objects.requireNonNull(request, "request"), SettingsEditResult.class);
    }

    /**
     * Rewrites legacy and snake_case setting names in a settings object to their canonical spelling. A caller editing settings.json must normalize before writing: a legacy key left in place survives the write, is re-normalized on the next load, and silently shadows the canonical value the write just stored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsNormalizeResult> normalize(UserSettingsNormalizeParams params) {
        return caller.invoke("user.settings.normalize", params, UserSettingsNormalizeResult.class);
    }

    /**
     * Diagnoses a set of already-loaded settings layers, reporting each key that will not take effect and why. Settings load tolerantly so that one bad key does not stop a session from starting; this method surfaces what was dropped so a caller can report it instead of silently ignoring the user's intent. Takes the layers as given rather than reading them, so a caller can diagnose exactly the content it is showing, including unsaved edits. Never echoes a setting's value, because a value may be a token or another secret. Marked internal because it exists to carry a CLI call site off the native addon, not to serve a consumer-facing need; it becomes public once an SDK consumer needs to inspect settings health itself.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsProblemsResult> diagnoseProblems(UserSettingsDiagnoseProblemsParams params) {
        return caller.invoke("user.settings.diagnoseProblems", params, UserSettingsProblemsResult.class);
    }

    /**
     * Validates one top-level setting subtree and writes just that key to settings.json as a single step. Doing both here closes the race a caller cannot close itself: between a separate preflight read and the write, the file may change. Rewriting only the touched key keeps legacy siblings out of settings.json. Answers a status rather than failing, so a validation problem and a write problem stay distinguishable.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsApplyTopKeyResult> applyTopKey(UserSettingsApplyTopKeyParams params) {
        return caller.invoke("user.settings.applyTopKey", params, UserSettingsApplyTopKeyResult.class);
    }

    /**
     * Writes or removes one raw user setting under the settings transaction and file locks. Preserves unrelated keys and legacy spellings, and records explicit mutations so startup cleanup cannot delete the user's choice. Unlike applyTopKey, this operation does not validate or canonicalize settings. Invalid or unreadable files are replaced by default, matching the existing raw writer; set refuseOnReadFailure=true to reject instead. Set refuseOnUnrecoverableReadFailure=true to refuse content no JSONC recovery pass can read as an object, while retaining lenient recovery unless refuseOnReadFailure is also true. Deletion requires delete=true; otherwise value must be present.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> writeKey(UserSettingsWriteKeyParams params) {
        return caller.invoke("user.settings.writeKey", params, Void.class);
    }

    /**
     * Replaces the user settings file's entire content in one write. A key absent from `settings` is removed, which is what distinguishes this from `user.settings.set`: that one merges, so it can never clear a key the caller has dropped. For a caller saving the result of a raw edit, a merge would silently resurrect every key the user deleted. Records the same one-time mutation marks a per-key write records, so a setting the user has now chosen explicitly stops being migrated for them.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> writeAll(UserSettingsWriteAllParams params) {
        return caller.invoke("user.settings.writeAll", params, Void.class);
    }

    /**
     * Replaces the entire user settings object only when the file still contains exactly expectedFileText, including whitespace and comments. The comparison and replacement share the settings transaction and file locks. Returns false without writing or recording mutations on a mismatch. A missing file compares as "{}\n"; other read errors and write errors reject. Successful writes record changes to showReasoning and logLevel for startup cleanup. An explicit context requires a trusted host or direct SDK caller; otherwise the configured host profile applies. Settings editors can use this operation to save raw edits without overwriting another writer.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Boolean> writeAllIfUnchanged(UserSettingsWriteAllIfUnchangedParams params) {
        return caller.invoke("user.settings.writeAllIfUnchanged", params, Boolean.class);
    }

    /**
     * Merges a partial object into one top-level user setting under its cross-process transaction and local file lock. Unlike `user.settings.set`, this preserves unnamed sub-fields when the stored and supplied values are objects; otherwise the supplied value replaces the stored value. Optional `ifFieldsMatch` checks shallow fields of the stored object under those same locks, with missing fields equivalent to JSON null. A mismatch leaves the file unchanged and returns `applied: false`. A match returns `applied: true`. Without a precondition, the update remains unconditional and omits `applied`. Returns the current stored value in `value`.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsUpdateResult> update(UserSettingsUpdateParams params) {
        return caller.invoke("user.settings.update", params, UserSettingsUpdateResult.class);
    }

    /**
     * Reads settings.json as stored for a caller that is about to edit it. Unlike `user.settings.get`, this returns file values rather than per-key metadata and defaults. Reports `missing` for an absent file and `invalid` when the existing file will not parse. Retired config.json and extensionless files are not read. An optional configDir overrides the configured host directory.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsLoadForEditResult> loadForEdit() {
        return loadForEdit(null);
    }

    /**
     * Reads settings.json as stored for a caller that is about to edit it. Unlike `user.settings.get`, this returns file values rather than per-key metadata and defaults. Reports `missing` for an absent file and `invalid` when the existing file will not parse. Retired config.json and extensionless files are not read. An optional configDir overrides the configured host directory.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsLoadForEditResult> loadForEdit(UserSettingsLoadForEditParams params) {
        return caller.invoke("user.settings.loadForEdit", params == null ? java.util.Map.of() : params, UserSettingsLoadForEditResult.class);
    }

    /**
     * Validates one top-level setting subtree without writing it, reporting each problem with the path it applies to. Scoped to a single top-level key on purpose: validating the whole file would reject an edit whenever an unrelated pre-existing field is malformed, locking the user out of the very tool that could fix it. Optional trusted-host context supplies the hook environment; omission keeps the existing process defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsValidateResult> validate(UserSettingsValidateParams params) {
        return caller.invoke("user.settings.validate", params, UserSettingsValidateResult.class);
    }

    /**
     * Validates one top-level setting subtree without writing it, reporting each problem with the path it applies to. Scoped to a single top-level key on purpose: validating the whole file would reject an edit whenever an unrelated pre-existing field is malformed, locking the user out of the very tool that could fix it. Optional trusted-host context supplies the hook environment; omission keeps the existing process defaults.
     * <p>
     * Accepts the extensible request, including inputs added after the params record.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsValidateResult> validate(UserSettingsValidateRequest request) {
        return caller.invoke("user.settings.validate", Objects.requireNonNull(request, "request"), UserSettingsValidateResult.class);
    }

    /**
     * Reads advisory repository-owned resource disables under explicit host paths and persisted workspace trust.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<RepositoryDisabledNamesResult> repositoryDisabledNames(UserSettingsRepositoryDisabledNamesParams params) {
        return caller.invoke("user.settings.repositoryDisabledNames", params, RepositoryDisabledNamesResult.class);
    }

    /**
     * Reads contextual user settings with the trusted repository overlay for one working directory.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<JsonNode> loadForWorkingDirectory(UserSettingsLoadForWorkingDirectoryParams params) {
        return caller.invoke("user.settings.loadForWorkingDirectory", params, JsonNode.class);
    }

    /**
     * Atomically writes and deletes top-level settings keys without replacing unrelated stored values or malformed documents.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<UserSettingsWriteKeysResult> writeKeys(UserSettingsWriteKeysParams params) {
        return caller.invoke("user.settings.writeKeys", params, UserSettingsWriteKeysResult.class);
    }

    /**
     * Atomically returns or creates the AHP environment compute identity under the explicit host settings context.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<String> getOrCreateAhpEnvironmentComputeId(UserSettingsGetOrCreateAhpEnvironmentComputeIdParams params) {
        return caller.invoke("user.settings.getOrCreateAhpEnvironmentComputeId", params, String.class);
    }

}

/**
 * What the one-time staff log-level migration did.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum StaffLogLevelMigrationStatus {
    /** The {@code ineligible} variant. */
    INELIGIBLE("ineligible"),
    /** The {@code current} variant. */
    CURRENT("current"),
    /** The {@code refreshed} variant. */
    REFRESHED("refreshed");

    private final String value;
    StaffLogLevelMigrationStatus(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static StaffLogLevelMigrationStatus fromValue(String value) {
        return WireJson.enumValue(values(), StaffLogLevelMigrationStatus::getValue, value, "StaffLogLevelMigrationStatus");
    }
}

/**
 * What the one-time staff update-channel migration did.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum StaffUpdateChannelMigrationStatus {
    /** The {@code ineligible} variant. */
    INELIGIBLE("ineligible"),
    /** The {@code current} variant. */
    CURRENT("current"),
    /** The {@code migrated} variant. */
    MIGRATED("migrated"),
    /** The {@code completed} variant. */
    COMPLETED("completed"),
    /** The {@code excluded-experimental} variant. */
    EXCLUDED_EXPERIMENTAL("excluded-experimental");

    private final String value;
    StaffUpdateChannelMigrationStatus(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static StaffUpdateChannelMigrationStatus fromValue(String value) {
        return WireJson.enumValue(values(), StaffUpdateChannelMigrationStatus::getValue, value, "StaffUpdateChannelMigrationStatus");
    }
}

/**
 * A single top-level setting subtree to validate and write.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = UserSettingsApplyTopKeyParams.$NullableDeserializer.class)
record UserSettingsApplyTopKeyParams(
    /** Canonical path of the setting the caller is editing. Currently informational only. */
    @JsonProperty("canonicalPath") List<String> canonicalPath,
    /** Top-level setting name to write. */
    @JsonProperty("topKey") String topKey,
    /** Value to write for the whole top-level key. Omitted when `delete` is true. Explicit null is preserved and validated as null. */
    @JsonProperty("value") Object value,
    /** True to remove the top-level key instead of writing it. */
    @JsonProperty("delete") Boolean delete,
    /** Records that the user chose an update channel explicitly, so the one-time staff channel migration stops reapplying. Honored only for the `autoUpdatesChannel` key. */
    @JsonProperty("completeStaffUpdateChannelMigration") Boolean completeStaffUpdateChannelMigration,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    UserSettingsApplyTopKeyParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private List<String> canonicalPath;
        private String topKey;
        private Object value;
        private boolean $presence2;
        private Boolean delete;
        private Boolean completeStaffUpdateChannelMigration;

        /**
         * Sets the {@code canonicalPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder canonicalPath(List<String> value) {
            this.canonicalPath = value;
            return this;
        }

        /**
         * Sets the {@code topKey} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder topKey(String value) {
            this.topKey = value;
            return this;
        }

        /**
         * Sets the {@code value} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder value(Object value) {
            this.value = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code delete} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder delete(Boolean value) {
            this.delete = value;
            return this;
        }

        /**
         * Sets the {@code completeStaffUpdateChannelMigration} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder completeStaffUpdateChannelMigration(Boolean value) {
            this.completeStaffUpdateChannelMigration = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsApplyTopKeyParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && value == null) $explicitNulls.add("value");
            return new UserSettingsApplyTopKeyParams(WireJson.required(canonicalPath, "canonicalPath"), WireJson.required(topKey, "topKey"), value, delete, completeStaffUpdateChannelMigration,
                    $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("value") && value == null) values.put("value", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<UserSettingsApplyTopKeyParams> {
        @Override
        public UserSettingsApplyTopKeyParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, UserSettingsApplyTopKeyParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "value");
            return new UserSettingsApplyTopKeyParams(WireJson.readProperty(context, tree, "canonicalPath", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), WireJson.readProperty(context, tree, "topKey", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "value", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "delete", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "completeStaffUpdateChannelMigration", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

/**
 * Outcome of validating and writing one top-level setting subtree.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = UserSettingsApplyTopKeyResult.$NullableDeserializer.class)
record UserSettingsApplyTopKeyResult(
    /** `ok` when the value was written, `validation-error` when it was rejected before any write, `write-error` when validation passed but the write failed. */
    @JsonProperty("status") String status,
    /** Problems found, present only when `status` is `validation-error`. */
    @JsonProperty("issues") List<UserSettingsValidationIssue> issues,
    /** Why the write failed, present only when `status` is `write-error`. */
    @JsonProperty("error") String error,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    UserSettingsApplyTopKeyResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String status;
        private List<UserSettingsValidationIssue> issues;
        private String error;
        private boolean $presence2;

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder status(String value) {
            this.status = value;
            return this;
        }

        /**
         * Sets the {@code issues} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder issues(List<UserSettingsValidationIssue> value) {
            this.issues = value;
            return this;
        }

        /**
         * Sets the {@code error} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder error(String value) {
            this.error = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsApplyTopKeyResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && error == null) $explicitNulls.add("error");
            return new UserSettingsApplyTopKeyResult(WireJson.required(status, "status"), issues, error, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("error") && error == null) values.put("error", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<UserSettingsApplyTopKeyResult> {
        @Override
        public UserSettingsApplyTopKeyResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, UserSettingsApplyTopKeyResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "error");
            return new UserSettingsApplyTopKeyResult(WireJson.readProperty(context, tree, "status", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "issues", new com.fasterxml.jackson.core.type.TypeReference<List<UserSettingsValidationIssue>>() {}), WireJson.readProperty(context, tree, "error", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * The overrides and host context to resolve effective runtime settings from.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsBuildRuntimeParams(
    /** Settings that take precedence over every document and environment layer, such as the values a host derived from its own command line. Keyed by setting name, with each value carried verbatim, so a host may pass keys this runtime does not recognize. Absent when the host contributes no overrides of its own. */
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("overrides") Map<String, Object> overrides,
    /** The directory the settings are being resolved for. This selects the repository-scoped document, so a host resolving settings for a directory other than its own process working directory must pass that directory here. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** The environment to read settings-bearing variables from. Passed explicitly rather than read from the server process so a host can resolve settings for an environment it is about to create rather than the one it runs in. */
    @JsonProperty("environment") Map<String, String> environment,
    /** The platform to apply platform-specific defaults for, in the same spelling the host's own runtime reports. */
    @JsonProperty("platform") String platform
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
        private Map<String, Object> overrides;
        private String workingDirectory;
        private Map<String, String> environment;
        private String platform;

        /**
         * Sets the {@code overrides} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder overrides(Map<String, Object> value) {
            this.overrides = value;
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
         * Sets the {@code environment} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder environment(Map<String, String> value) {
            this.environment = value;
            return this;
        }

        /**
         * Sets the {@code platform} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder platform(String value) {
            this.platform = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsBuildRuntimeParams build() {
            return new UserSettingsBuildRuntimeParams(overrides, WireJson.required(workingDirectory, "workingDirectory"), WireJson.required(environment, "environment"),
                    WireJson.required(platform, "platform"));
        }
    }
}

/**
 * The settings layers to diagnose.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsDiagnoseProblemsParams(
    /** Layers to diagnose, in the precedence order the caller applies them. */
    @JsonProperty("sources") List<UserSettingsProblemSource> sources,
    /** Whether the caller's own settings loader allows localhost and plaintext-HTTP hooks. `false` reports those hooks as problems even when the server's environment allows them. `true` or absent leaves the server's environment in charge; it never allows a hook the server rejects. */
    @JsonProperty("allowLocalhostHooks") Boolean allowLocalhostHooks,
    /** Whether the caller's own settings loader allows authorization-affecting HTTP hooks. `false` reports those hooks as problems even when the server's environment allows them. `true` or absent leaves the server's environment in charge; it never allows a hook the server rejects. */
    @JsonProperty("allowHttpAuthHooks") Boolean allowHttpAuthHooks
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
        private List<UserSettingsProblemSource> sources;
        private Boolean allowLocalhostHooks;
        private Boolean allowHttpAuthHooks;

        /**
         * Sets the {@code sources} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sources(List<UserSettingsProblemSource> value) {
            this.sources = value;
            return this;
        }

        /**
         * Sets the {@code allowLocalhostHooks} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder allowLocalhostHooks(Boolean value) {
            this.allowLocalhostHooks = value;
            return this;
        }

        /**
         * Sets the {@code allowHttpAuthHooks} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder allowHttpAuthHooks(Boolean value) {
            this.allowHttpAuthHooks = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsDiagnoseProblemsParams build() {
            return new UserSettingsDiagnoseProblemsParams(sources, allowLocalhostHooks, allowHttpAuthHooks);
        }
    }
}

/**
 * One atomic edit of a canonical setting in settings.json.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = UserSettingsEditParams.$NullableDeserializer.class)
record UserSettingsEditParams(
    /** Configuration directory to edit. Omitted or empty resolves the server's own home, as in `user.settings.loadForConfigDir`. */
    @JsonProperty("configDir") String configDir,
    /** Nonempty canonical path segments of the setting to edit, starting with its top-level key. */
    @JsonProperty("canonicalPath") List<String> canonicalPath,
    /** Set a scalar, add or remove a string list item, or remove the setting. The handler rejects a missing or incompatible value. */
    @JsonProperty("operation") SettingsEditOperation operation,
    /** Required boolean, string or number for set, required string for add-item and remove-item, and forbidden for remove. The runtime rejects all other JSON values. */
    @JsonProperty("value") Object value,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    UserSettingsEditParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String configDir;
        private List<String> canonicalPath;
        private SettingsEditOperation operation;
        private Object value;
        private boolean $presence3;

        /**
         * Sets the {@code configDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configDir(String value) {
            this.configDir = value;
            return this;
        }

        /**
         * Sets the {@code canonicalPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder canonicalPath(List<String> value) {
            this.canonicalPath = value;
            return this;
        }

        /**
         * Sets the {@code operation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder operation(SettingsEditOperation value) {
            this.operation = value;
            return this;
        }

        /**
         * Sets the {@code value} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder value(Object value) {
            this.value = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsEditParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && value == null) $explicitNulls.add("value");
            return new UserSettingsEditParams(configDir, WireJson.required(canonicalPath, "canonicalPath"), WireJson.required(operation, "operation"), value, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("value") && value == null) values.put("value", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<UserSettingsEditParams> {
        @Override
        public UserSettingsEditParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, UserSettingsEditParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "value");
            return new UserSettingsEditParams(WireJson.readProperty(context, tree, "configDir", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "canonicalPath", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), WireJson.readProperty(context, tree, "operation", new com.fasterxml.jackson.core.type.TypeReference<SettingsEditOperation>() {}), WireJson.readProperty(context, tree, "value", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * One atomic edit of a canonical setting in settings.json.
 * <p>
 * Required inputs are constructor arguments. Optional inputs have fluent setters.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
final class UserSettingsEditRequest {
    @com.fasterxml.jackson.annotation.JsonIgnore
    private final java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();

    /** Nonempty canonical path segments of the setting to edit, starting with its top-level key. */
    @JsonProperty("canonicalPath")
    private final List<String> canonicalPath;

    /** Set a scalar, add or remove a string list item, or remove the setting. The handler rejects a missing or incompatible value. */
    @JsonProperty("operation")
    private final SettingsEditOperation operation;

    /** Configuration directory to edit. Omitted or empty resolves the server's own home, as in `user.settings.loadForConfigDir`. */
    @JsonProperty("configDir")
    private String configDir;

    /** Required boolean, string or number for set, required string for add-item and remove-item, and forbidden for remove. The runtime rejects all other JSON values. */
    @JsonProperty("value")
    private Object value;

    /** Optional trusted-host paths and hook environment. Cannot be combined with configDir. */
    @JsonProperty("context")
    private UserSettingsHostContext context;

    /**
     * Creates a request with its required inputs.
     *
     * @param canonicalPath Nonempty canonical path segments of the setting to edit, starting with its top-level key.
     * @param operation Set a scalar, add or remove a string list item, or remove the setting. The handler rejects a missing or incompatible value.
     */
    public UserSettingsEditRequest(List<String> canonicalPath, SettingsEditOperation operation) {
        this.canonicalPath = Objects.requireNonNull(canonicalPath, "canonicalPath");
        this.operation = Objects.requireNonNull(operation, "operation");
    }

    /**
     * Returns the {@code canonicalPath} property.
     *
     * @return Nonempty canonical path segments of the setting to edit, starting with its top-level key.
     */
    public List<String> getCanonicalPath() {
        return canonicalPath;
    }

    /**
     * Returns the {@code operation} property.
     *
     * @return Set a scalar, add or remove a string list item, or remove the setting. The handler rejects a missing or incompatible value.
     */
    public SettingsEditOperation getOperation() {
        return operation;
    }

    /**
     * Returns the {@code configDir} property.
     *
     * @return Configuration directory to edit. Omitted or empty resolves the server's own home, as in `user.settings.loadForConfigDir`.
     */
    public String getConfigDir() {
        return configDir;
    }

    /**
     * Returns the {@code value} property.
     *
     * @return Required boolean, string or number for set, required string for add-item and remove-item, and forbidden for remove. The runtime rejects all other JSON values.
     */
    public Object getValue() {
        return value;
    }

    /**
     * Returns the {@code context} property.
     *
     * @return Optional trusted-host paths and hook environment. Cannot be combined with configDir.
     */
    public UserSettingsHostContext getContext() {
        return context;
    }

    /**
     * Sets the {@code configDir} property.
     *
     * @param value Configuration directory to edit. Omitted or empty resolves the server's own home, as in `user.settings.loadForConfigDir`.
     * @return this request
     */
    public UserSettingsEditRequest setConfigDir(String value) {
        this.configDir = value;
        return this;
    }

    /**
     * Sets the {@code value} property.
     *
     * @param value Required boolean, string or number for set, required string for add-item and remove-item, and forbidden for remove. The runtime rejects all other JSON values.
     * @return this request
     */
    public UserSettingsEditRequest setValue(Object value) {
        this.value = value;
        if (value == null) $explicitNulls.add("value");
        else $explicitNulls.remove("value");
        return this;
    }

    /**
     * Sets the {@code context} property.
     *
     * @param value Optional trusted-host paths and hook environment. Cannot be combined with configDir.
     * @return this request
     */
    public UserSettingsEditRequest setContext(UserSettingsHostContext value) {
        this.context = value;
        return this;
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("value") && value == null) values.put("value", null);
        return values;
    }
}

/**
 * Selects the settings document and hook environment for an explicit host.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsGetOrCreateAhpEnvironmentComputeIdParams(
    /** Host paths and environment used instead of the server process defaults. */
    @JsonProperty("context") UserSettingsHostContext context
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
        private UserSettingsHostContext context;

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(UserSettingsHostContext value) {
            this.context = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsGetOrCreateAhpEnvironmentComputeIdParams build() {
            return new UserSettingsGetOrCreateAhpEnvironmentComputeIdParams(WireJson.required(context, "context"));
        }
    }
}

/**
 * Selects which settings file paths to resolve.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsGetPathsParams(
    /** Absolute path of a repository root. Supply it to also resolve that repository's two settings file paths; omit it to resolve only the user path. */
    @JsonProperty("repoRoot") String repoRoot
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
        private String repoRoot;

        /**
         * Sets the {@code repoRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repoRoot(String value) {
            this.repoRoot = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsGetPathsParams build() {
            return new UserSettingsGetPathsParams(repoRoot);
        }
    }
}

/**
 * On-disk locations of the settings files this runtime reads. A path is reported whether or not the file exists.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = UserSettingsGetPathsResult.$NullableDeserializer.class)
record UserSettingsGetPathsResult(
    /** The user settings file: `settings.json` under the resolved Copilot home. This is the file `user.settings.get`, `user.settings.loadWithWarning`, and `user.settings.set` read and write. */
    @JsonProperty("userSettings") String userSettings,
    /** The repository's checked-in settings file, or null when no repository root was supplied. */
    @JsonProperty("repoSettings") String repoSettings,
    /** The repository's local, untracked settings file, or null when no repository root was supplied. */
    @JsonProperty("repoLocalSettings") String repoLocalSettings,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    UserSettingsGetPathsResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String userSettings;
        private String repoSettings;
        private boolean $presence1;
        private String repoLocalSettings;
        private boolean $presence2;

        /**
         * Sets the {@code userSettings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder userSettings(String value) {
            this.userSettings = value;
            return this;
        }

        /**
         * Sets the {@code repoSettings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repoSettings(String value) {
            this.repoSettings = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code repoLocalSettings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repoLocalSettings(String value) {
            this.repoLocalSettings = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsGetPathsResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && repoSettings == null) $explicitNulls.add("repoSettings");
            if ($presence2 && repoLocalSettings == null) $explicitNulls.add("repoLocalSettings");
            return new UserSettingsGetPathsResult(WireJson.required(userSettings, "userSettings"), repoSettings, repoLocalSettings, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("repoSettings") && repoSettings == null) values.put("repoSettings", null);
        if ($explicitNulls.contains("repoLocalSettings") && repoLocalSettings == null) values.put("repoLocalSettings", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<UserSettingsGetPathsResult> {
        @Override
        public UserSettingsGetPathsResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, UserSettingsGetPathsResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "repoSettings", "repoLocalSettings");
            return new UserSettingsGetPathsResult(WireJson.readProperty(context, tree, "userSettings", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "repoSettings", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "repoLocalSettings", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Selects the configuration directory whose user settings document should be inspected for unrecognized top-level keys.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsGetUnknownKeysWarningParams(
    /** The configuration directory, home directory and environment to resolve the settings document from. A host that scopes a session to its own Copilot home must pass that directory here, or the server's own home is inspected instead. */
    @JsonProperty("context") UserSettingsHostContext context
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
        private UserSettingsHostContext context;

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(UserSettingsHostContext value) {
            this.context = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsGetUnknownKeysWarningParams build() {
            return new UserSettingsGetUnknownKeysWarningParams(WireJson.required(context, "context"));
        }
    }
}

/**
 * Top-level user-setting keys grouped by who may govern them.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsGovernanceKeysResult(
    /** Top-level keys a repository may override through `.github/copilot/settings.json` or `.github/copilot/settings.local.json`. */
    @JsonProperty("repo") List<String> repo,
    /** Top-level keys a repository may override through a Claude-compatible repository config. */
    @JsonProperty("claudeRepo") List<String> claudeRepo,
    /** Top-level keys an enterprise policy may fix through managed settings. */
    @JsonProperty("managed") List<String> managed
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
        private List<String> repo;
        private List<String> claudeRepo;
        private List<String> managed;

        /**
         * Sets the {@code repo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repo(List<String> value) {
            this.repo = value;
            return this;
        }

        /**
         * Sets the {@code claudeRepo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder claudeRepo(List<String> value) {
            this.claudeRepo = value;
            return this;
        }

        /**
         * Sets the {@code managed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder managed(List<String> value) {
            this.managed = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsGovernanceKeysResult build() {
            return new UserSettingsGovernanceKeysResult(WireJson.required(repo, "repo"), WireJson.required(claudeRepo, "claudeRepo"), WireJson.required(managed, "managed"));
        }
    }
}

/**
 * A repository to read settings from, and the user layer they are merged over.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsLoadAndMergeRepoParams(
    /** Absolute path of the repository root whose settings to read. When this is the user's home directory, the Claude-compatible configuration is skipped, so a home-directory session does not inherit a personal config as if it were repository policy. */
    @JsonProperty("repoRoot") String repoRoot,
    /** The user's own settings, keyed by setting name. The repository layer is merged over this; a repository may only add to the collection settings it is allowed to influence, so a user setting it does not name survives unchanged. */
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("userSettings") Map<String, Object> userSettings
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
        private String repoRoot;
        private Map<String, Object> userSettings;

        /**
         * Sets the {@code repoRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repoRoot(String value) {
            this.repoRoot = value;
            return this;
        }

        /**
         * Sets the {@code userSettings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder userSettings(Map<String, Object> value) {
            this.userSettings = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsLoadAndMergeRepoParams build() {
            return new UserSettingsLoadAndMergeRepoParams(WireJson.required(repoRoot, "repoRoot"), WireJson.required(userSettings, "userSettings"));
        }
    }
}

/**
 * The settings a consumer should act on inside a repository, together with any diagnostic raised while reading the repository layer.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = UserSettingsLoadAndMergeRepoResult.$NullableDeserializer.class)
record UserSettingsLoadAndMergeRepoResult(
    /** The merged settings document, keyed by setting name. Equals the supplied user layer when the repository declares no settings. */
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("settings") Map<String, Object> settings,
    /** Why part of the repository document was ignored, as a single human-readable string joining every diagnostic with `; `. Null when it loaded cleanly. The settings that did load are still merged, so a consumer should surface this and continue rather than treat it as a failure. */
    @JsonProperty("warning") String warning,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    UserSettingsLoadAndMergeRepoResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Map<String, Object> settings;
        private String warning;
        private boolean $presence1;

        /**
         * Sets the {@code settings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder settings(Map<String, Object> value) {
            this.settings = value;
            return this;
        }

        /**
         * Sets the {@code warning} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder warning(String value) {
            this.warning = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsLoadAndMergeRepoResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && warning == null) $explicitNulls.add("warning");
            return new UserSettingsLoadAndMergeRepoResult(WireJson.required(settings, "settings"), warning, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("warning") && warning == null) values.put("warning", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<UserSettingsLoadAndMergeRepoResult> {
        @Override
        public UserSettingsLoadAndMergeRepoResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, UserSettingsLoadAndMergeRepoResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "warning");
            return new UserSettingsLoadAndMergeRepoResult(WireJson.readProperty(context, tree, "settings", new com.fasterxml.jackson.core.type.TypeReference<Map<String, Object>>() {}), WireJson.readProperty(context, tree, "warning", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Selects the settings document and hook environment for an explicit host.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsLoadForConfigDirJsonParams(
    /** Host paths and environment used instead of the server process defaults. */
    @JsonProperty("context") UserSettingsHostContext context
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
        private UserSettingsHostContext context;

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(UserSettingsHostContext value) {
            this.context = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsLoadForConfigDirJsonParams build() {
            return new UserSettingsLoadForConfigDirJsonParams(WireJson.required(context, "context"));
        }
    }
}

/**
 * Selects the configuration directory whose user settings to read.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsLoadForConfigDirParams(
    /** Copilot configuration directory to read the settings document from, taking precedence over the server's own `COPILOT_HOME` and default home. Omit it, or pass an empty string, to read the directory the server resolved for itself. */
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
        private String configDir;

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
        public UserSettingsLoadForConfigDirParams build() {
            return new UserSettingsLoadForConfigDirParams(configDir);
        }
    }
}

/**
 * Selects the configuration directory whose user settings to read.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsLoadForEditParams(
    /** Copilot configuration directory to read the settings document from, taking precedence over the server's own `COPILOT_HOME` and default home. Omit it, or pass an empty string, to read the directory the server resolved for itself. */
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
        private String configDir;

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
        public UserSettingsLoadForEditParams build() {
            return new UserSettingsLoadForEditParams(configDir);
        }
    }
}

/**
 * Contents of settings.json as stored, for a caller about to rewrite it.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = UserSettingsLoadForEditResult.$NullableDeserializer.class)
record UserSettingsLoadForEditResult(
    /** `ok` when the file parsed, `missing` when there is no file yet, `invalid` when the file exists but will not parse. */
    @JsonProperty("status") String status,
    /** Parsed contents, present only when `status` is `ok`. */
    @JsonProperty("settings") Object settings,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    UserSettingsLoadForEditResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String status;
        private Object settings;
        private boolean $presence1;

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder status(String value) {
            this.status = value;
            return this;
        }

        /**
         * Sets the {@code settings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder settings(Object value) {
            this.settings = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsLoadForEditResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && settings == null) $explicitNulls.add("settings");
            return new UserSettingsLoadForEditResult(WireJson.required(status, "status"), settings, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("settings") && settings == null) values.put("settings", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<UserSettingsLoadForEditResult> {
        @Override
        public UserSettingsLoadForEditResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, UserSettingsLoadForEditResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "settings");
            return new UserSettingsLoadForEditResult(WireJson.readProperty(context, tree, "status", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "settings", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * Reads a contextual user document with trusted repository settings for one working directory.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsLoadForWorkingDirectoryParams(
    /** Host paths and environment that select the user document. */
    @JsonProperty("context") UserSettingsHostContext context,
    /** Directory whose repository and persisted trust determine the overlay. */
    @JsonProperty("workingDirectory") String workingDirectory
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
        private UserSettingsHostContext context;
        private String workingDirectory;

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(UserSettingsHostContext value) {
            this.context = value;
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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsLoadForWorkingDirectoryParams build() {
            return new UserSettingsLoadForWorkingDirectoryParams(WireJson.required(context, "context"), WireJson.required(workingDirectory, "workingDirectory"));
        }
    }
}

/**
 * Selects the repository whose checked-in settings to read.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsLoadRepoParams(
    /** Absolute path of the repository root whose settings to read. When this is the user's home directory, the Claude-compatible configuration is skipped, so a home-directory session does not inherit a personal config as if it were repository policy. */
    @JsonProperty("repoRoot") String repoRoot,
    /** Host home directory and hook environment to resolve the repository settings with. Omit it to use the server's home directory and startup environment. */
    @JsonProperty("context") UserSettingsHostContext context,
    /** When true, report only where the repository's hooks would load from once the folder is trusted, in `hookSources`, and omit `settings` and `warning`. This probe reads the repository settings with bounded, non-blocking reads, so it is safe on an untrusted checkout whose settings file is a FIFO or another special file. */
    @JsonProperty("hookSourcesOnly") Boolean hookSourcesOnly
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
        private String repoRoot;
        private UserSettingsHostContext context;
        private Boolean hookSourcesOnly;

        /**
         * Sets the {@code repoRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repoRoot(String value) {
            this.repoRoot = value;
            return this;
        }

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(UserSettingsHostContext value) {
            this.context = value;
            return this;
        }

        /**
         * Sets the {@code hookSourcesOnly} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hookSourcesOnly(Boolean value) {
            this.hookSourcesOnly = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsLoadRepoParams build() {
            return new UserSettingsLoadRepoParams(WireJson.required(repoRoot, "repoRoot"), context, hookSourcesOnly);
        }
    }
}

/**
 * A repository's settings as stored, together with any diagnostic raised while reading them.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = UserSettingsLoadRepoResult.$NullableDeserializer.class)
record UserSettingsLoadRepoResult(
    /** The repository's settings document, keyed by setting name, with each value carried verbatim. Null when the repository declares no settings. */
    @JsonProperty("settings") Map<String, Object> settings,
    /** Why part of the document was ignored, as a single human-readable string joining every diagnostic with `; `. Null when the document loaded cleanly. The settings that did load are still reported, so a consumer should surface this and continue rather than treat it as a failure. */
    @JsonProperty("warning") String warning,
    /** Where the repository's hooks would load from once the folder is trusted. Present only when the request sets `hookSourcesOnly`. */
    @JsonProperty("hookSources") UserSettingsRepoHookSources hookSources,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    UserSettingsLoadRepoResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Map<String, Object> settings;
        private boolean $presence0;
        private String warning;
        private boolean $presence1;
        private UserSettingsRepoHookSources hookSources;

        /**
         * Sets the {@code settings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder settings(Map<String, Object> value) {
            this.settings = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code warning} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder warning(String value) {
            this.warning = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code hookSources} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hookSources(UserSettingsRepoHookSources value) {
            this.hookSources = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsLoadRepoResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && settings == null) $explicitNulls.add("settings");
            if ($presence1 && warning == null) $explicitNulls.add("warning");
            return new UserSettingsLoadRepoResult(settings, warning, hookSources, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("settings") && settings == null) values.put("settings", null);
        if ($explicitNulls.contains("warning") && warning == null) values.put("warning", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<UserSettingsLoadRepoResult> {
        @Override
        public UserSettingsLoadRepoResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, UserSettingsLoadRepoResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "settings", "warning");
            return new UserSettingsLoadRepoResult(WireJson.readProperty(context, tree, "settings", new com.fasterxml.jackson.core.type.TypeReference<Map<String, Object>>() {}), WireJson.readProperty(context, tree, "warning", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "hookSources", new com.fasterxml.jackson.core.type.TypeReference<UserSettingsRepoHookSources>() {}), $explicitNulls);
        }
    }
}

/**
 * Selects an optional trusted-host context for settings and parser diagnostics.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsLoadWithWarningParams(
    /** Optional host paths and hook environment. Omit to keep the server defaults. */
    @JsonProperty("context") UserSettingsHostContext context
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
        private UserSettingsHostContext context;

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(UserSettingsHostContext value) {
            this.context = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsLoadWithWarningParams build() {
            return new UserSettingsLoadWithWarningParams(context);
        }
    }
}

/**
 * The user's stored settings, together with any diagnostic raised while reading them.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = UserSettingsLoadWithWarningResult.$NullableDeserializer.class)
record UserSettingsLoadWithWarningResult(
    /** The stored user settings document, keyed by setting name, with each value carried verbatim. Empty when the file could not be read at all. */
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("settings") Map<String, Object> settings,
    /** Why part of the document was ignored, phrased for display to the user. Null when the document loaded cleanly. The settings that did load are still reported, so a consumer may surface this and continue rather than treat it as a failure. */
    @JsonProperty("warning") String warning,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    UserSettingsLoadWithWarningResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Map<String, Object> settings;
        private String warning;
        private boolean $presence1;

        /**
         * Sets the {@code settings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder settings(Map<String, Object> value) {
            this.settings = value;
            return this;
        }

        /**
         * Sets the {@code warning} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder warning(String value) {
            this.warning = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsLoadWithWarningResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && warning == null) $explicitNulls.add("warning");
            return new UserSettingsLoadWithWarningResult(WireJson.required(settings, "settings"), warning, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("warning") && warning == null) values.put("warning", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<UserSettingsLoadWithWarningResult> {
        @Override
        public UserSettingsLoadWithWarningResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, UserSettingsLoadWithWarningResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "warning");
            return new UserSettingsLoadWithWarningResult(WireJson.readProperty(context, tree, "settings", new com.fasterxml.jackson.core.type.TypeReference<Map<String, Object>>() {}), WireJson.readProperty(context, tree, "warning", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * The managed (enterprise policy) layer and the user layer to fold together. The field names carry the layer identity: nothing about a settings object identifies which layer produced it, so a generic base/override pair would let a caller transpose them and silently resolve the governance keys in the user's favour.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = UserSettingsMergeManagedAndUserParams.$NullableDeserializer.class)
record UserSettingsMergeManagedAndUserParams(
    /** The managed layer. Its governance keys win, and the per-entry `enabledPlugins` and `extraKnownMarketplaces` control maps are stamped back from it after the union. Omitted when the host is unmanaged. */
    @JsonProperty("managed") Object managed,
    /** The user's own settings layer. Wins on every key the managed layer does not govern. Omitted when the user has no settings yet. */
    @JsonProperty("user") Object user,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    UserSettingsMergeManagedAndUserParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object managed;
        private boolean $presence0;
        private Object user;
        private boolean $presence1;

        /**
         * Sets the {@code managed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder managed(Object value) {
            this.managed = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code user} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder user(Object value) {
            this.user = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsMergeManagedAndUserParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && managed == null) $explicitNulls.add("managed");
            if ($presence1 && user == null) $explicitNulls.add("user");
            return new UserSettingsMergeManagedAndUserParams(managed, user, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("managed") && managed == null) values.put("managed", null);
        if ($explicitNulls.contains("user") && user == null) values.put("user", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<UserSettingsMergeManagedAndUserParams> {
        @Override
        public UserSettingsMergeManagedAndUserParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, UserSettingsMergeManagedAndUserParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "managed", "user");
            return new UserSettingsMergeManagedAndUserParams(WireJson.readProperty(context, tree, "managed", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "user", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * The user layer folded over the managed layer.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsMergeManagedAndUserResult(
    /** The merged settings. An empty object when neither layer was supplied, so an unmanaged host with no user settings governs nothing. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("settingsJson") Object settingsJson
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
        private Object settingsJson;
        private boolean $presence0;

        /**
         * Sets the {@code settingsJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder settingsJson(Object value) {
            this.settingsJson = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsMergeManagedAndUserResult build() {
            return new UserSettingsMergeManagedAndUserResult(WireJson.required(settingsJson, "settingsJson", $presence0));
        }
    }
}

/**
 * The user layer and the repository layer to fold together.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = UserSettingsMergeRepoValueParams.$NullableDeserializer.class)
record UserSettingsMergeRepoValueParams(
    /** The user's settings, already resolved against any managed layer. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("userSettings") Object userSettings,
    /** The repository's checked-in settings layer. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("repoSettings") Object repoSettings,
    /** Root of the repository the layer was read from. When present, the repository's relative `directory` marketplaces are resolved against it before the merge. */
    @JsonProperty("repoRoot") String repoRoot,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    UserSettingsMergeRepoValueParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object userSettings;
        private boolean $presence0;
        private Object repoSettings;
        private boolean $presence1;
        private String repoRoot;
        private boolean $presence2;

        /**
         * Sets the {@code userSettings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder userSettings(Object value) {
            this.userSettings = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code repoSettings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repoSettings(Object value) {
            this.repoSettings = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code repoRoot} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repoRoot(String value) {
            this.repoRoot = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsMergeRepoValueParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && repoRoot == null) $explicitNulls.add("repoRoot");
            return new UserSettingsMergeRepoValueParams(WireJson.required(userSettings, "userSettings", $presence0), WireJson.required(repoSettings, "repoSettings", $presence1), repoRoot,
                    $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("repoRoot") && repoRoot == null) values.put("repoRoot", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<UserSettingsMergeRepoValueParams> {
        @Override
        public UserSettingsMergeRepoValueParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, UserSettingsMergeRepoValueParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "repoRoot");
            return new UserSettingsMergeRepoValueParams(WireJson.readProperty(context, tree, "userSettings", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "repoSettings", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "repoRoot", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * The repository layer folded into the user layer.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsMergeRepoValueResult(
    /** The merged settings, with the per-entry managed control maps re-stamped from the runtime's ambient managed policy. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("settingsJson") Object settingsJson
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
        private Object settingsJson;
        private boolean $presence0;

        /**
         * Sets the {@code settingsJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder settingsJson(Object value) {
            this.settingsJson = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsMergeRepoValueResult build() {
            return new UserSettingsMergeRepoValueResult(WireJson.required(settingsJson, "settingsJson", $presence0));
        }
    }
}

/**
 * Selects the configuration directory whose settings document to clean.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsMigrateObsoleteOnDiskParams(
    /** The configuration directory holding the settings document to clean. A host that scopes a session to its own Copilot home passes that directory here; omit it to clean the document under the home the server resolved for itself. The home directory and environment are deliberately not caller-supplied: they decide only the settings path root and the two hook-parsing flags, and those describe the process doing the reading rather than the caller. */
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
        private String configDir;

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
        public UserSettingsMigrateObsoleteOnDiskParams build() {
            return new UserSettingsMigrateObsoleteOnDiskParams(configDir);
        }
    }
}

/**
 * The outcome of the one-time obsolete-settings cleanup.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsMigrateObsoleteOnDiskResult(
    /** What the cleanup did. Only `changed` rewrote the document. The cleaned settings are not returned here: the document is written before this replies, so `user.settings.loadWithWarning` reads it authoritatively. */
    @JsonProperty("status") UserSettingsMigrateObsoleteOnDiskStatus status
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
        private UserSettingsMigrateObsoleteOnDiskStatus status;

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder status(UserSettingsMigrateObsoleteOnDiskStatus value) {
            this.status = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsMigrateObsoleteOnDiskResult build() {
            return new UserSettingsMigrateObsoleteOnDiskResult(WireJson.required(status, "status"));
        }
    }
}

/**
 * What the one-time obsolete-settings cleanup did to the document.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum UserSettingsMigrateObsoleteOnDiskStatus {
    /** The {@code missing} variant. */
    MISSING("missing"),
    /** The {@code invalid} variant. */
    INVALID("invalid"),
    /** The {@code unchanged} variant. */
    UNCHANGED("unchanged"),
    /** The {@code changed} variant. */
    CHANGED("changed");

    private final String value;
    UserSettingsMigrateObsoleteOnDiskStatus(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static UserSettingsMigrateObsoleteOnDiskStatus fromValue(String value) {
        return WireJson.enumValue(values(), UserSettingsMigrateObsoleteOnDiskStatus::getValue, value, "UserSettingsMigrateObsoleteOnDiskStatus");
    }
}

/**
 * Selects the configuration directory to run the one-time staff log-level migration against, and supplies the caller's record of whether it has already run.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsMigrateStaffLogLevelOnceParams(
    /** The configuration directory, home directory and environment to resolve the settings and global-state documents from. A host that scopes a session to its own Copilot home must pass that directory here, or the migration is evaluated against the server's own home instead. */
    @JsonProperty("context") UserSettingsHostContext context,
    /** When the caller last recorded this migration, as an ISO-8601 timestamp. Supplying it lets the runtime answer `current` without re-running the evaluation. */
    @JsonProperty("cachedCompletedAt") String cachedCompletedAt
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
        private UserSettingsHostContext context;
        private String cachedCompletedAt;

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(UserSettingsHostContext value) {
            this.context = value;
            return this;
        }

        /**
         * Sets the {@code cachedCompletedAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cachedCompletedAt(String value) {
            this.cachedCompletedAt = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsMigrateStaffLogLevelOnceParams build() {
            return new UserSettingsMigrateStaffLogLevelOnceParams(WireJson.required(context, "context"), cachedCompletedAt);
        }
    }
}

/**
 * The outcome of the one-time staff log-level migration.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsMigrateStaffLogLevelOnceResult(
    /** What the migration did. Only `refreshed` can have changed the persisted settings. */
    @JsonProperty("status") StaffLogLevelMigrationStatus status,
    /** When the migration was recorded as done, as an ISO-8601 timestamp. Absent only for `ineligible`, which records nothing. */
    @JsonProperty("completedAt") String completedAt,
    /** The settings document as it stands after the migration, keyed by setting name. Present only for `refreshed`, and only when the document could be re-read cleanly. */
    @JsonProperty("settings") Map<String, Object> settings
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
        private StaffLogLevelMigrationStatus status;
        private String completedAt;
        private Map<String, Object> settings;

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder status(StaffLogLevelMigrationStatus value) {
            this.status = value;
            return this;
        }

        /**
         * Sets the {@code completedAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder completedAt(String value) {
            this.completedAt = value;
            return this;
        }

        /**
         * Sets the {@code settings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder settings(Map<String, Object> value) {
            this.settings = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsMigrateStaffLogLevelOnceResult build() {
            return new UserSettingsMigrateStaffLogLevelOnceResult(WireJson.required(status, "status"), completedAt, settings);
        }
    }
}

/**
 * The filesystem and environment facts a user-settings file is resolved from. Passed explicitly rather than read from the runtime's own process, so a host whose configuration directory differs from its process environment resolves the file it means.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsMigrateStaffUpdateChannelOnceParams(
    /** The Copilot configuration directory, when the host set one. Takes precedence over `COPILOT_HOME` and the home directory. */
    @JsonProperty("configDir") String configDir,
    /** The user's home directory, used when neither a configuration directory nor `COPILOT_HOME` is set. */
    @JsonProperty("homeDirectory") String homeDirectory,
    /** The host's environment variables. `COPILOT_HOME` is read from here, as are the variables a settings hook may expand. */
    @JsonProperty("environment") Map<String, Object> environment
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
        private String configDir;
        private String homeDirectory;
        private Map<String, Object> environment;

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
         * Sets the {@code homeDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder homeDirectory(String value) {
            this.homeDirectory = value;
            return this;
        }

        /**
         * Sets the {@code environment} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder environment(Map<String, Object> value) {
            this.environment = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsMigrateStaffUpdateChannelOnceParams build() {
            return new UserSettingsMigrateStaffUpdateChannelOnceParams(configDir, WireJson.required(homeDirectory, "homeDirectory"), WireJson.required(environment, "environment"));
        }
    }
}

/**
 * The outcome of the one-time staff update-channel migration.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsMigrateStaffUpdateChannelOnceResult(
    /** What the migration did. Only `migrated` means the persisted settings changed. */
    @JsonProperty("status") StaffUpdateChannelMigrationStatus status,
    /** When the migration was recorded as done, as an ISO-8601 timestamp. Absent only for `ineligible`, which records nothing. */
    @JsonProperty("completedAt") String completedAt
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
        private StaffUpdateChannelMigrationStatus status;
        private String completedAt;

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder status(StaffUpdateChannelMigrationStatus value) {
            this.status = value;
            return this;
        }

        /**
         * Sets the {@code completedAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder completedAt(String value) {
            this.completedAt = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsMigrateStaffUpdateChannelOnceResult build() {
            return new UserSettingsMigrateStaffUpdateChannelOnceResult(WireJson.required(status, "status"), completedAt);
        }
    }
}

/**
 * Settings object whose key names should be canonicalized.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsNormalizeParams(
    /** Free-form settings object, possibly using legacy or snake_case key names. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("settings") Object settings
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
        private Object settings;
        private boolean $presence0;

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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsNormalizeParams build() {
            return new UserSettingsNormalizeParams(WireJson.required(settings, "settings", $presence0));
        }
    }
}

/**
 * Settings object with canonical key names.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsNormalizeResult(
    /** The same settings with every legacy or snake_case key renamed to its canonical spelling. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("settings") Object settings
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
        private Object settings;
        private boolean $presence0;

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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsNormalizeResult build() {
            return new UserSettingsNormalizeResult(WireJson.required(settings, "settings", $presence0));
        }
    }
}

/**
 * The on-disk location of the user's settings document.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsPathResult(
    /** Absolute path to the settings file this runtime reads and writes. Normally `settings.json` under the Copilot configuration directory; an extensionless legacy `settings` file is reported instead when it exists and `settings.json` does not. */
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
        public UserSettingsPathResult build() {
            return new UserSettingsPathResult(WireJson.required(path, "path"));
        }
    }
}

/**
 * One setting that will not take effect, and why.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsProblem(
    /** Stable identifier for this problem within the reported set, so a caller can track a selection across refreshes. */
    @JsonProperty("id") String id,
    /** What is wrong in machine-readable form, for a caller that wants to branch rather than display. */
    @JsonProperty("kind") String kind,
    /** Coarse grouping for the problem, for a caller that presents problems in sections. */
    @JsonProperty("category") String category,
    /** The settings layer the problem was found in. */
    @JsonProperty("source") UserSettingsProblemLocation source,
    /** The offending key as written in the file, when the problem is attributable to a single key. Absent when the whole file is at fault. */
    @JsonProperty("rawKey") String rawKey,
    /** Why the setting will not take effect. Never contains the setting's value, which may be a token or another secret. */
    @JsonProperty("explanation") String explanation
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
        private String id;
        private String kind;
        private String category;
        private UserSettingsProblemLocation source;
        private String rawKey;
        private String explanation;

        /**
         * Sets the {@code id} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder id(String value) {
            this.id = value;
            return this;
        }

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder kind(String value) {
            this.kind = value;
            return this;
        }

        /**
         * Sets the {@code category} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder category(String value) {
            this.category = value;
            return this;
        }

        /**
         * Sets the {@code source} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder source(UserSettingsProblemLocation value) {
            this.source = value;
            return this;
        }

        /**
         * Sets the {@code rawKey} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder rawKey(String value) {
            this.rawKey = value;
            return this;
        }

        /**
         * Sets the {@code explanation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder explanation(String value) {
            this.explanation = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsProblem build() {
            return new UserSettingsProblem(WireJson.required(id, "id"), WireJson.required(kind, "kind"), WireJson.required(category, "category"), WireJson.required(source, "source"), rawKey,
                    WireJson.required(explanation, "explanation"));
        }
    }
}

/**
 * The settings layer a problem was found in.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsProblemLocation(
    /** Which layer this is: `user`, `repo`, or `local`. */
    @JsonProperty("kind") String kind,
    /** The caller-supplied display label for the layer. */
    @JsonProperty("label") String label,
    /** Absolute path of the file backing this layer. */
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
        private String kind;
        private String label;
        private String filePath;

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder kind(String value) {
            this.kind = value;
            return this;
        }

        /**
         * Sets the {@code label} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder label(String value) {
            this.label = value;
            return this;
        }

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
        public UserSettingsProblemLocation build() {
            return new UserSettingsProblemLocation(WireJson.required(kind, "kind"), WireJson.required(label, "label"), WireJson.required(filePath, "filePath"));
        }
    }
}

/**
 * One already-loaded settings layer to diagnose.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsProblemSource(
    /** Which layer this is: `user`, `repo`, or `local`. */
    @JsonProperty("kind") String kind,
    /** Caller-chosen display label for the layer, echoed back on each problem so a caller can group by layer without re-deriving its own naming. */
    @JsonProperty("label") String label,
    /** Absolute path of the file backing this layer. */
    @JsonProperty("filePath") String filePath,
    /** The layer's settings exactly as loaded, unnormalized. Empty when the file is missing or failed to parse. */
    @JsonProperty("config") Map<String, Object> config,
    /** True when the file itself failed to parse, so its keys could not be read at all. */
    @JsonProperty("invalid") Boolean invalid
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
        private String kind;
        private String label;
        private String filePath;
        private Map<String, Object> config;
        private Boolean invalid;

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder kind(String value) {
            this.kind = value;
            return this;
        }

        /**
         * Sets the {@code label} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder label(String value) {
            this.label = value;
            return this;
        }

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
         * Sets the {@code config} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder config(Map<String, Object> value) {
            this.config = value;
            return this;
        }

        /**
         * Sets the {@code invalid} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder invalid(Boolean value) {
            this.invalid = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsProblemSource build() {
            return new UserSettingsProblemSource(WireJson.required(kind, "kind"), WireJson.required(label, "label"), WireJson.required(filePath, "filePath"), config, invalid);
        }
    }
}

/**
 * The settings that will not take effect across the given layers.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsProblemsResult(
    /** Each setting that will not take effect, and why. Empty when every layer is healthy. */
    @JsonProperty("problems") List<UserSettingsProblem> problems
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
        private List<UserSettingsProblem> problems;

        /**
         * Sets the {@code problems} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder problems(List<UserSettingsProblem> value) {
            this.problems = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsProblemsResult build() {
            return new UserSettingsProblemsResult(problems);
        }
    }
}

/**
 * Where a repository's hooks would load from once the folder is trusted.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsRepoHookSources(
    /** Absolute paths of the hook directories that hold at least one hook file: the conventional `.github/hooks` directory first, then each directory inside the repository that the repository settings list in `hookDirectories`. Empty when the repository settings set `disableAllHooks`. */
    @JsonProperty("directories") List<String> directories,
    /** Whether the repository settings declare hooks inline, in a non-empty `hooks` object. False when the repository settings set `disableAllHooks`. */
    @JsonProperty("hasInlineHooks") Boolean hasInlineHooks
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
        private List<String> directories;
        private Boolean hasInlineHooks;

        /**
         * Sets the {@code directories} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder directories(List<String> value) {
            this.directories = value;
            return this;
        }

        /**
         * Sets the {@code hasInlineHooks} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasInlineHooks(Boolean value) {
            this.hasInlineHooks = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsRepoHookSources build() {
            return new UserSettingsRepoHookSources(WireJson.required(directories, "directories"), WireJson.required(hasInlineHooks, "hasInlineHooks"));
        }
    }
}

/**
 * Reads only the trusted repository contribution to one resource disable list.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsRepositoryDisabledNamesParams(
    /** Host paths and environment that select the user document. */
    @JsonProperty("context") UserSettingsHostContext context,
    /** Directory whose repository and persisted trust determine the overlay. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** Resource disable list to inspect. */
    @JsonProperty("key") RepositoryDisabledKey key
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
        private UserSettingsHostContext context;
        private String workingDirectory;
        private RepositoryDisabledKey key;

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(UserSettingsHostContext value) {
            this.context = value;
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
         * Sets the {@code key} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder key(RepositoryDisabledKey value) {
            this.key = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsRepositoryDisabledNamesParams build() {
            return new UserSettingsRepositoryDisabledNamesParams(WireJson.required(context, "context"), WireJson.required(workingDirectory, "workingDirectory"), WireJson.required(key, "key"));
        }
    }
}

/**
 * Selects the configuration directory to run the one-time staff model-selection reset against, and supplies the caller's record of whether it has already run.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsResetStaffModelSelectionOnceParams(
    /** The configuration directory, home directory and environment to resolve the settings and global-state documents from. A host that scopes a session to its own Copilot home must pass that directory here, or the reset is evaluated against the server's own home instead. */
    @JsonProperty("context") UserSettingsHostContext context,
    /** Whether the signed-in account is a staff account. The reset applies only to staff, so anything other than `true` returns `didReset: false` without touching the settings document. */
    @JsonProperty("staff") Boolean staff,
    /** When the caller last recorded this reset, as an ISO-8601 timestamp. A timestamp at or after the cutoff means the reset already ran and is returned unchanged. */
    @JsonProperty("staffModelResetAt") String staffModelResetAt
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
        private UserSettingsHostContext context;
        private Boolean staff;
        private String staffModelResetAt;

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(UserSettingsHostContext value) {
            this.context = value;
            return this;
        }

        /**
         * Sets the {@code staff} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder staff(Boolean value) {
            this.staff = value;
            return this;
        }

        /**
         * Sets the {@code staffModelResetAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder staffModelResetAt(String value) {
            this.staffModelResetAt = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsResetStaffModelSelectionOnceParams build() {
            return new UserSettingsResetStaffModelSelectionOnceParams(WireJson.required(context, "context"), staff, staffModelResetAt);
        }
    }
}

/**
 * The outcome of the one-time staff model-selection reset.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsResetStaffModelSelectionOnceResult(
    /** Whether the persisted model selection was cleared. Only `true` means the settings document changed and the host should adopt the returned settings. */
    @JsonProperty("didReset") Boolean didReset,
    /** The timestamp the host should now record, as an ISO-8601 timestamp. Carries the caller's own value back unchanged when nothing was reset. */
    @JsonProperty("resetAt") String resetAt,
    /** The cutoff this reset is gated on, as an ISO-8601 timestamp. A recorded timestamp at or after it means the reset is already done. */
    @JsonProperty("cutoff") String cutoff,
    /** The settings document as it stands after the reset, keyed by setting name. Present only when `didReset` is true. */
    @JsonProperty("settings") Map<String, Object> settings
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
        private Boolean didReset;
        private String resetAt;
        private String cutoff;
        private Map<String, Object> settings;

        /**
         * Sets the {@code didReset} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder didReset(Boolean value) {
            this.didReset = value;
            return this;
        }

        /**
         * Sets the {@code resetAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder resetAt(String value) {
            this.resetAt = value;
            return this;
        }

        /**
         * Sets the {@code cutoff} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cutoff(String value) {
            this.cutoff = value;
            return this;
        }

        /**
         * Sets the {@code settings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder settings(Map<String, Object> value) {
            this.settings = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsResetStaffModelSelectionOnceResult build() {
            return new UserSettingsResetStaffModelSelectionOnceResult(WireJson.required(didReset, "didReset"), resetAt, WireJson.required(cutoff, "cutoff"), settings);
        }
    }
}

/**
 * One hook to disable or re-enable.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsSetHookDisabledParams(
    /** Path of the settings.json to rewrite. */
    @JsonProperty("settingsPath") String settingsPath,
    /** Durable content-hash key of the hook, as `hooks.discover` reports it in `disableKey`. */
    @JsonProperty("disableKey") String disableKey,
    /** True adds the key to `disabledHooks`, false removes it. */
    @JsonProperty("disabled") Boolean disabled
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
        private String settingsPath;
        private String disableKey;
        private Boolean disabled;

        /**
         * Sets the {@code settingsPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder settingsPath(String value) {
            this.settingsPath = value;
            return this;
        }

        /**
         * Sets the {@code disableKey} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder disableKey(String value) {
            this.disableKey = value;
            return this;
        }

        /**
         * Sets the {@code disabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder disabled(Boolean value) {
            this.disabled = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsSetHookDisabledParams build() {
            return new UserSettingsSetHookDisabledParams(WireJson.required(settingsPath, "settingsPath"), WireJson.required(disableKey, "disableKey"), WireJson.required(disabled, "disabled"));
        }
    }
}

/**
 * Outcome of rewriting the `disabledHooks` setting.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsSetHookDisabledResult(
    /** `ok` when the setting was written, `invalid` when settings.json could not be parsed and was left alone, `error` when the write itself failed. */
    @JsonProperty("status") String status,
    /** Why the write failed. Absent when the status is `ok`. */
    @JsonProperty("errorMessage") String errorMessage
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
        private String status;
        private String errorMessage;

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder status(String value) {
            this.status = value;
            return this;
        }

        /**
         * Sets the {@code errorMessage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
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
        public UserSettingsSetHookDisabledResult build() {
            return new UserSettingsSetHookDisabledResult(WireJson.required(status, "status"), errorMessage);
        }
    }
}

/**
 * The unrecognized top-level keys found in the user settings document, already phrased for display.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsUnknownKeysWarningResult(
    /** The warning to show the user, naming the unrecognized keys and the file they were found in. Absent when every top-level key is recognized, and also when the document is missing or could not be read, because an unknown-key list taken from a document the runtime could not load would name keys that may not be there. */
    @JsonProperty("warning") String warning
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
        private String warning;

        /**
         * Sets the {@code warning} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder warning(String value) {
            this.warning = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsUnknownKeysWarningResult build() {
            return new UserSettingsUnknownKeysWarningResult(warning);
        }
    }
}

/**
 * Names the user setting to merge into, and the partial object to merge.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsUpdateParams(
    /** Top-level user-setting key to merge into, such as `extensions`. */
    @JsonProperty("key") String key,
    /** Value to store for `key`. When both the stored value and this value are objects, their fields are shallow-merged and fields this object does not name are preserved. Otherwise this value replaces the stored value. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("value") Object value,
    /** Optional shallow field precondition checked against the stored object under the same cross-process transaction as the update. Missing fields compare as JSON null. Field values compare recursively; integer and floating-point representations of the same number compare equally without rounding integers to floating point. A mismatch leaves the file unchanged. Omit this object for an unconditional update. */
    @JsonProperty("ifFieldsMatch") Map<String, Object> ifFieldsMatch,
    /** Copilot configuration directory to write the settings document in, taking precedence over the server's own `COPILOT_HOME` and default home. Omit it, or pass an empty string, to use the directory the server resolved for itself. */
    @JsonProperty("configDir") String configDir,
    /** Single-component name for the settings document at `&lt;configDir>/settings/&lt;subDir>.json`; path separators, `.` and `..` are rejected. Omit it, or pass an empty string, to use the main settings document. */
    @JsonProperty("subDir") String subDir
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
        private String key;
        private Object value;
        private boolean $presence1;
        private Map<String, Object> ifFieldsMatch;
        private String configDir;
        private String subDir;

        /**
         * Sets the {@code key} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder key(String value) {
            this.key = value;
            return this;
        }

        /**
         * Sets the {@code value} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder value(Object value) {
            this.value = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code ifFieldsMatch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ifFieldsMatch(Map<String, Object> value) {
            this.ifFieldsMatch = value;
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
         * Sets the {@code subDir} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder subDir(String value) {
            this.subDir = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsUpdateParams build() {
            return new UserSettingsUpdateParams(WireJson.required(key, "key"), WireJson.required(value, "value", $presence1), ifFieldsMatch, configDir, subDir);
        }
    }
}

/**
 * The stored value of the user setting after the merge.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsUpdateResult(
    /** The key's stored value after the write: the merged object when both the stored value and the supplied value are objects, otherwise the supplied value. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("value") Object value,
    /** Whether a conditional update was applied. False means its precondition did not match and value contains the unchanged stored value. Omitted for an unconditional update. */
    @JsonProperty("applied") Boolean applied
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
        private Object value;
        private boolean $presence0;
        private Boolean applied;

        /**
         * Sets the {@code value} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder value(Object value) {
            this.value = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code applied} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder applied(Boolean value) {
            this.applied = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsUpdateResult build() {
            return new UserSettingsUpdateResult(WireJson.required(value, "value", $presence0), applied);
        }
    }
}

/**
 * A single top-level setting subtree to validate.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = UserSettingsValidateParams.$NullableDeserializer.class)
record UserSettingsValidateParams(
    /** Top-level setting name to validate. */
    @JsonProperty("topKey") String topKey,
    /** Value to validate. Omitted when `delete` is true. */
    @JsonProperty("value") Object value,
    /** True to validate a removal of this key. The current settings file is not read. */
    @JsonProperty("delete") Boolean delete,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    UserSettingsValidateParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String topKey;
        private Object value;
        private boolean $presence1;
        private Boolean delete;

        /**
         * Sets the {@code topKey} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder topKey(String value) {
            this.topKey = value;
            return this;
        }

        /**
         * Sets the {@code value} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder value(Object value) {
            this.value = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code delete} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder delete(Boolean value) {
            this.delete = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsValidateParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && value == null) $explicitNulls.add("value");
            return new UserSettingsValidateParams(WireJson.required(topKey, "topKey"), value, delete, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("value") && value == null) values.put("value", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<UserSettingsValidateParams> {
        @Override
        public UserSettingsValidateParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, UserSettingsValidateParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "value");
            return new UserSettingsValidateParams(WireJson.readProperty(context, tree, "topKey", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "value", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "delete", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

/**
 * A single top-level setting subtree to validate.
 * <p>
 * Required inputs are constructor arguments. Optional inputs have fluent setters.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
final class UserSettingsValidateRequest {
    @com.fasterxml.jackson.annotation.JsonIgnore
    private final java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();

    /** Top-level setting name to validate. */
    @JsonProperty("topKey")
    private final String topKey;

    /** Value to validate. Omitted when `delete` is true. */
    @JsonProperty("value")
    private Object value;

    /** True to validate a removal of this key. The current settings file is not read. */
    @JsonProperty("delete")
    private Boolean delete;

    /** Optional trusted-host context whose environment controls hook validation. */
    @JsonProperty("context")
    private UserSettingsHostContext context;

    /**
     * Creates a request with its required inputs.
     *
     * @param topKey Top-level setting name to validate.
     */
    public UserSettingsValidateRequest(String topKey) {
        this.topKey = Objects.requireNonNull(topKey, "topKey");
    }

    /**
     * Returns the {@code topKey} property.
     *
     * @return Top-level setting name to validate.
     */
    public String getTopKey() {
        return topKey;
    }

    /**
     * Returns the {@code value} property.
     *
     * @return Value to validate. Omitted when `delete` is true.
     */
    public Object getValue() {
        return value;
    }

    /**
     * Returns the {@code delete} property.
     *
     * @return True to validate a removal of this key. The current settings file is not read.
     */
    public Boolean getDelete() {
        return delete;
    }

    /**
     * Returns the {@code context} property.
     *
     * @return Optional trusted-host context whose environment controls hook validation.
     */
    public UserSettingsHostContext getContext() {
        return context;
    }

    /**
     * Sets the {@code value} property.
     *
     * @param value Value to validate. Omitted when `delete` is true.
     * @return this request
     */
    public UserSettingsValidateRequest setValue(Object value) {
        this.value = value;
        if (value == null) $explicitNulls.add("value");
        else $explicitNulls.remove("value");
        return this;
    }

    /**
     * Sets the {@code delete} property.
     *
     * @param value True to validate a removal of this key. The current settings file is not read.
     * @return this request
     */
    public UserSettingsValidateRequest setDelete(Boolean value) {
        this.delete = value;
        return this;
    }

    /**
     * Sets the {@code context} property.
     *
     * @param value Optional trusted-host context whose environment controls hook validation.
     * @return this request
     */
    public UserSettingsValidateRequest setContext(UserSettingsHostContext value) {
        this.context = value;
        return this;
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("value") && value == null) values.put("value", null);
        return values;
    }
}

/**
 * Outcome of validating one top-level setting subtree.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsValidateResult(
    /** True when the subtree is valid. */
    @JsonProperty("ok") Boolean ok,
    /** Problems found, empty when `ok` is true. */
    @JsonProperty("issues") List<UserSettingsValidationIssue> issues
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
        private List<UserSettingsValidationIssue> issues;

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
         * Sets the {@code issues} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder issues(List<UserSettingsValidationIssue> value) {
            this.issues = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsValidateResult build() {
            return new UserSettingsValidateResult(WireJson.required(ok, "ok"), issues);
        }
    }
}

/**
 * One problem found while validating a setting value.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsValidationIssue(
    /** Where in the settings tree the problem sits, as object keys and array indices. The first element is the top-level key; a whole-value problem is reported as that single key. */
    @JsonProperty("path") List<Object> path,
    /** Human-readable description of the problem. */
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
        private List<Object> path;
        private String message;

        /**
         * Sets the {@code path} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder path(List<Object> value) {
            this.path = value;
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
        public UserSettingsValidationIssue build() {
            return new UserSettingsValidationIssue(WireJson.required(path, "path"), WireJson.required(message, "message"));
        }
    }
}

/**
 * A whole-file settings replacement guarded by the exact original file text.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsWriteAllIfUnchangedParams(
    /** Settings object that replaces the entire file when the precondition matches. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("settings") Object settings,
    /** Exact original file text, including whitespace and comments. A missing file compares as "{}\n". */
    @JsonProperty("expectedFileText") String expectedFileText,
    /** Optional trusted-host context that selects the settings file. Omit it to use the configured host profile. */
    @JsonProperty("context") UserSettingsHostContext context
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
        private Object settings;
        private boolean $presence0;
        private String expectedFileText;
        private UserSettingsHostContext context;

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
         * Sets the {@code expectedFileText} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder expectedFileText(String value) {
            this.expectedFileText = value;
            return this;
        }

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(UserSettingsHostContext value) {
            this.context = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsWriteAllIfUnchangedParams build() {
            return new UserSettingsWriteAllIfUnchangedParams(WireJson.required(settings, "settings", $presence0), WireJson.required(expectedFileText, "expectedFileText"), context);
        }
    }
}

/**
 * The whole content to store in the user settings file.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsWriteAllParams(
    /** The settings object to store. It replaces the file's entire content, so a key absent here is removed. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("settings") Object settings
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
        private Object settings;
        private boolean $presence0;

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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsWriteAllParams build() {
            return new UserSettingsWriteAllParams(WireJson.required(settings, "settings", $presence0));
        }
    }
}

/**
 * A raw top-level setting edit with explicit read-failure behavior.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsWriteKeyParams(
    /** The top-level setting to write without canonicalizing legacy siblings. */
    @JsonProperty("key") String key,
    /** Optional host paths and environment. Omit to use the server's settings home. */
    @JsonProperty("context") UserSettingsHostContext context,
    /** The value to store. Explicit null is retained. Pass null when deleting. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("value") Object value,
    /** Remove the key instead of writing it. Defaults to false. */
    @JsonProperty("delete") Boolean delete,
    /** Refuse to replace an unreadable or invalid file. Defaults to false. */
    @JsonProperty("refuseOnReadFailure") Boolean refuseOnReadFailure,
    /** Refuse content no JSONC recovery pass reads as an object. Defaults to false.
Recoverable content can still be repaired when refuseOnReadFailure is false. */
    @JsonProperty("refuseOnUnrecoverableReadFailure") Boolean refuseOnUnrecoverableReadFailure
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
        private String key;
        private UserSettingsHostContext context;
        private Object value;
        private boolean $presence2;
        private Boolean delete;
        private Boolean refuseOnReadFailure;
        private Boolean refuseOnUnrecoverableReadFailure;

        /**
         * Sets the {@code key} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder key(String value) {
            this.key = value;
            return this;
        }

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(UserSettingsHostContext value) {
            this.context = value;
            return this;
        }

        /**
         * Sets the {@code value} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder value(Object value) {
            this.value = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code delete} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder delete(Boolean value) {
            this.delete = value;
            return this;
        }

        /**
         * Sets the {@code refuseOnReadFailure} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder refuseOnReadFailure(Boolean value) {
            this.refuseOnReadFailure = value;
            return this;
        }

        /**
         * Sets the {@code refuseOnUnrecoverableReadFailure} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder refuseOnUnrecoverableReadFailure(Boolean value) {
            this.refuseOnUnrecoverableReadFailure = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsWriteKeyParams build() {
            return new UserSettingsWriteKeyParams(WireJson.required(key, "key"), context, WireJson.required(value, "value", $presence2), delete, refuseOnReadFailure, refuseOnUnrecoverableReadFailure);
        }
    }
}

/**
 * An atomic set of top-level settings updates that preserves unrelated stored values.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsWriteKeysParams(
    /** Host paths and environment that select the target document. */
    @JsonProperty("context") UserSettingsHostContext context,
    /** Top-level values to write. Stored null remains a value, not deletion. */
    @JsonInclude(value = JsonInclude.Include.NON_NULL, content = JsonInclude.Include.ALWAYS)
    @JsonProperty("settings") Map<String, Object> settings,
    /** Top-level keys to remove in the same transaction. */
    @JsonProperty("deleteKeys") List<String> deleteKeys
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
        private UserSettingsHostContext context;
        private Map<String, Object> settings;
        private List<String> deleteKeys;

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(UserSettingsHostContext value) {
            this.context = value;
            return this;
        }

        /**
         * Sets the {@code settings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder settings(Map<String, Object> value) {
            this.settings = value;
            return this;
        }

        /**
         * Sets the {@code deleteKeys} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deleteKeys(List<String> value) {
            this.deleteKeys = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsWriteKeysParams build() {
            return new UserSettingsWriteKeysParams(WireJson.required(context, "context"), WireJson.required(settings, "settings"), WireJson.required(deleteKeys, "deleteKeys"));
        }
    }
}

/**
 * Reports whether the atomic update succeeded or the existing document was invalid.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record UserSettingsWriteKeysResult(
    /** Either ok, or invalid when no safe document could be read and nothing changed. */
    @JsonProperty("status") String status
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
        private String status;

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder status(String value) {
            this.status = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public UserSettingsWriteKeysResult build() {
            return new UserSettingsWriteKeysResult(WireJson.required(status, "status"));
        }
    }
}
