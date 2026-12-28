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
 * API methods for the {@code globalState} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerGlobalStateApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerGlobalStateApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Reads the host's machine-wide state: which plugins are installed and the one-off flags and timestamps that record what the user has already been shown or migrated. This is the state that outlives a single session and a single workspace, so a host reads it to decide whether to run a first-launch step, offer an onboarding prompt, or skip one it has already completed. The stored credentials are deliberately not part of this result; a caller that needs an authenticated identity asks the account methods for it instead. Reading is non-destructive and every field is optional, because a fresh install has recorded nothing yet.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GlobalStateLoadResult> load() {
        return caller.invoke("globalState.load", java.util.Map.of(), GlobalStateLoadResult.class);
    }

    /**
     * Reads the host's machine-wide state exactly as `globalState.load` does, but from a caller-supplied configuration directory instead of the one the server resolved for itself. Use this when a consumer scopes a session to its own Copilot home — the SDK's per-session `configDir` override — so the state read matches the directory that session actually uses. An absent or empty `configDir` resolves the server's own home, making this identical to `globalState.load`. The stored credentials are omitted here for the same reason they are omitted from `globalState.load`: a caller that needs an authenticated identity asks the account methods instead, so pointing this at another directory cannot be used to read the credentials kept in it.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GlobalStateLoadResult> loadForConfigDir(GlobalStateLoadForConfigDirParams params) {
        return caller.invoke("globalState.loadForConfigDir", params, GlobalStateLoadResult.class);
    }

    /**
     * Records one top-level key in the host's machine-wide state, the counterpart to `globalState.load`. A host calls this to remember that it has shown an onboarding step, asked a one-off question, or completed a migration, so the next run can skip it. Only the named key is replaced and the rest of the document is preserved, which lets two writers record different flags without overwriting each other; passing no value removes the key instead. Only the keys a host records itself are writable: `appTipShown`, `askedSetupTerminals`, `autoFeedbackLastPromptedAt`, `feedbackNudgeLastShownAt`, `firstLaunchAt`, `recentModelIds`, `sandboxCredentialProxyCaDeclined` and `sandboxOnboardingShown`. Every other key is refused, including `installedPlugins`, the stored credentials, `trustedFolders`, the staff flags and the signed-in accounts. Plugin enablement must use the plugin APIs, which apply repository and managed-policy checks.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> writeKey(GlobalStateWriteKeyParams params) {
        return caller.invoke("globalState.writeKey", params, Void.class);
    }

    /**
     * Reports whether the normalized state contains any keys and identifies a state file that JSONC recovery cannot read. Credential values and excluded fields never cross this boundary. Hosts use this to report a damaged profile or distinguish an existing profile from a fresh installation, even when every stored field is excluded from globalState.load. An absent or empty configDir uses the server's configured home.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<GlobalStateDiagnosticsResult> getDiagnostics(GlobalStateGetDiagnosticsParams params) {
        return caller.invoke("globalState.getDiagnostics", params, GlobalStateDiagnosticsResult.class);
    }

}

/**
 * Read-only state health for hosts that report recovery problems or first-launch status.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GlobalStateDiagnosticsResult.$NullableDeserializer.class)
record GlobalStateDiagnosticsResult(
    /** Whether the normalized state contains any keys, including keys excluded from SDK reads. */
    @JsonProperty("hasState") Boolean hasState,
    /** State file that JSONC recovery cannot read as an object; absent for missing or readable files. */
    @JsonProperty("unreadablePath") String unreadablePath,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GlobalStateDiagnosticsResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Boolean hasState;
        private String unreadablePath;
        private boolean $presence1;

        /**
         * Sets the {@code hasState} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasState(Boolean value) {
            this.hasState = value;
            return this;
        }

        /**
         * Sets the {@code unreadablePath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder unreadablePath(String value) {
            this.unreadablePath = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GlobalStateDiagnosticsResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && unreadablePath == null) $explicitNulls.add("unreadablePath");
            return new GlobalStateDiagnosticsResult(WireJson.required(hasState, "hasState"), unreadablePath, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("unreadablePath") && unreadablePath == null) values.put("unreadablePath", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GlobalStateDiagnosticsResult> {
        @Override
        public GlobalStateDiagnosticsResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GlobalStateDiagnosticsResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "unreadablePath");
            return new GlobalStateDiagnosticsResult(WireJson.readProperty(context, tree, "hasState", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "unreadablePath", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Selects the configuration directory whose machine-wide state to read.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GlobalStateGetDiagnosticsParams(
    /** Copilot configuration directory to read the state document from, taking precedence over the server's own `COPILOT_HOME` and default home. Omit it, or pass an empty string, to read the directory the server resolved for itself. */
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
        public GlobalStateGetDiagnosticsParams build() {
            return new GlobalStateGetDiagnosticsParams(configDir);
        }
    }
}

/**
 * Selects the configuration directory whose machine-wide state to read.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GlobalStateLoadForConfigDirParams(
    /** Copilot configuration directory to read the state document from, taking precedence over the server's own `COPILOT_HOME` and default home. Omit it, or pass an empty string, to read the directory the server resolved for itself. */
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
        public GlobalStateLoadForConfigDirParams build() {
            return new GlobalStateLoadForConfigDirParams(configDir);
        }
    }
}

/**
 * The host's machine-wide state. Every field is optional because a fresh install has recorded nothing yet, so a reader must treat an absent field as `not yet`, never as a negative answer. Stored credentials are deliberately absent from this shape.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record GlobalStateLoadResult(
    /** Plugins installed on this machine. */
    @JsonProperty("installedPlugins") List<InstalledPlugin> installedPlugins,
    /** Models the user selected recently, most recent first. */
    @JsonProperty("recentModelIds") List<String> recentModelIds,
    /** When the host first ran on this machine. */
    @JsonProperty("firstLaunchAt") String firstLaunchAt,
    /** Terminals the user has already been asked to set up, so the host does not ask twice. */
    @JsonProperty("askedSetupTerminals") List<String> askedSetupTerminals,
    /** Folders where the user declined the init prompt, so it stays hidden there. */
    @JsonProperty("suppressInitFolders") List<String> suppressInitFolders,
    /** Whether the sandbox onboarding has been shown. */
    @JsonProperty("sandboxOnboardingShown") Boolean sandboxOnboardingShown,
    /** Whether the user declined to trust the sandbox credential proxy CA. */
    @JsonProperty("sandboxCredentialProxyCaDeclined") Boolean sandboxCredentialProxyCaDeclined,
    /** Whether the app tip has been shown. */
    @JsonProperty("appTipShown") Boolean appTipShown,
    /** Whether the one-off cleanup of stored reasoning summaries has run. */
    @JsonProperty("reasoningSummariesCleanupDone") Boolean reasoningSummariesCleanupDone,
    /** Account used for the most recent sign-in. */
    @JsonProperty("lastLoggedInUser") LoggedInUser lastLoggedInUser,
    /** Every account the host has signed in to on this machine. */
    @JsonProperty("loggedInUsers") List<LoggedInUser> loggedInUsers,
    /** Whether the user is a GitHub or Microsoft staff member, which unlocks internal-only behavior. */
    @JsonProperty("staff") Boolean staff,
    /** Whether the user was recognized as GitHub staff. */
    @JsonProperty("staffGithub") Boolean staffGitHub,
    /** Whether the user was recognized as Microsoft staff. */
    @JsonProperty("staffMicrosoft") Boolean staffMicrosoft,
    /** When the staff-only model reset last ran. */
    @JsonProperty("staffModelResetAt") String staffModelResetAt,
    /** When the staff-only log level migration last ran. */
    @JsonProperty("staffLogLevelMigrationAt") String staffLogLevelMigrationAt,
    /** When the staff-only update channel migration last ran. */
    @JsonProperty("staffUpdateChannelMigrationAt") String staffUpdateChannelMigrationAt,
    /** Folders the user has marked as trusted. */
    @JsonProperty("trustedFolders") List<String> trustedFolders,
    /** When the Auto-feedback hint was last shown, as an ISO 8601 timestamp. It enforces the once-per-day cap for non-staff users across restarts. */
    @JsonProperty("autoFeedbackLastPromptedAt") String autoFeedbackLastPromptedAt,
    /** When the bad-session feedback nudge was last shown, as an ISO 8601 timestamp. It enforces the nudge's roughly monthly cap (weekly for staff) across restarts. */
    @JsonProperty("feedbackNudgeLastShownAt") String feedbackNudgeLastShownAt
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
        private List<InstalledPlugin> installedPlugins;
        private List<String> recentModelIds;
        private String firstLaunchAt;
        private List<String> askedSetupTerminals;
        private List<String> suppressInitFolders;
        private Boolean sandboxOnboardingShown;
        private Boolean sandboxCredentialProxyCaDeclined;
        private Boolean appTipShown;
        private Boolean reasoningSummariesCleanupDone;
        private LoggedInUser lastLoggedInUser;
        private List<LoggedInUser> loggedInUsers;
        private Boolean staff;
        private Boolean staffGitHub;
        private Boolean staffMicrosoft;
        private String staffModelResetAt;
        private String staffLogLevelMigrationAt;
        private String staffUpdateChannelMigrationAt;
        private List<String> trustedFolders;
        private String autoFeedbackLastPromptedAt;
        private String feedbackNudgeLastShownAt;

        /**
         * Sets the {@code installedPlugins} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder installedPlugins(List<InstalledPlugin> value) {
            this.installedPlugins = value;
            return this;
        }

        /**
         * Sets the {@code recentModelIds} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder recentModelIds(List<String> value) {
            this.recentModelIds = value;
            return this;
        }

        /**
         * Sets the {@code firstLaunchAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder firstLaunchAt(String value) {
            this.firstLaunchAt = value;
            return this;
        }

        /**
         * Sets the {@code askedSetupTerminals} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder askedSetupTerminals(List<String> value) {
            this.askedSetupTerminals = value;
            return this;
        }

        /**
         * Sets the {@code suppressInitFolders} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder suppressInitFolders(List<String> value) {
            this.suppressInitFolders = value;
            return this;
        }

        /**
         * Sets the {@code sandboxOnboardingShown} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sandboxOnboardingShown(Boolean value) {
            this.sandboxOnboardingShown = value;
            return this;
        }

        /**
         * Sets the {@code sandboxCredentialProxyCaDeclined} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sandboxCredentialProxyCaDeclined(Boolean value) {
            this.sandboxCredentialProxyCaDeclined = value;
            return this;
        }

        /**
         * Sets the {@code appTipShown} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder appTipShown(Boolean value) {
            this.appTipShown = value;
            return this;
        }

        /**
         * Sets the {@code reasoningSummariesCleanupDone} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reasoningSummariesCleanupDone(Boolean value) {
            this.reasoningSummariesCleanupDone = value;
            return this;
        }

        /**
         * Sets the {@code lastLoggedInUser} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder lastLoggedInUser(LoggedInUser value) {
            this.lastLoggedInUser = value;
            return this;
        }

        /**
         * Sets the {@code loggedInUsers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder loggedInUsers(List<LoggedInUser> value) {
            this.loggedInUsers = value;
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
         * Sets the {@code staffGithub} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder staffGitHub(Boolean value) {
            this.staffGitHub = value;
            return this;
        }

        /**
         * Sets the {@code staffMicrosoft} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder staffMicrosoft(Boolean value) {
            this.staffMicrosoft = value;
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
         * Sets the {@code staffLogLevelMigrationAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder staffLogLevelMigrationAt(String value) {
            this.staffLogLevelMigrationAt = value;
            return this;
        }

        /**
         * Sets the {@code staffUpdateChannelMigrationAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder staffUpdateChannelMigrationAt(String value) {
            this.staffUpdateChannelMigrationAt = value;
            return this;
        }

        /**
         * Sets the {@code trustedFolders} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder trustedFolders(List<String> value) {
            this.trustedFolders = value;
            return this;
        }

        /**
         * Sets the {@code autoFeedbackLastPromptedAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder autoFeedbackLastPromptedAt(String value) {
            this.autoFeedbackLastPromptedAt = value;
            return this;
        }

        /**
         * Sets the {@code feedbackNudgeLastShownAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder feedbackNudgeLastShownAt(String value) {
            this.feedbackNudgeLastShownAt = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GlobalStateLoadResult build() {
            return new GlobalStateLoadResult(installedPlugins, recentModelIds, firstLaunchAt, askedSetupTerminals, suppressInitFolders, sandboxOnboardingShown, sandboxCredentialProxyCaDeclined,
                    appTipShown, reasoningSummariesCleanupDone, lastLoggedInUser, loggedInUsers, staff, staffGitHub, staffMicrosoft, staffModelResetAt, staffLogLevelMigrationAt,
                    staffUpdateChannelMigrationAt, trustedFolders, autoFeedbackLastPromptedAt, feedbackNudgeLastShownAt);
        }
    }
}

/**
 * A single top-level key to record in the host's machine-wide state. The write replaces only that key and leaves the rest of the document untouched, so two writers recording different one-off flags do not overwrite each other. The stored credential keys cannot be written through this method.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = GlobalStateWriteKeyParams.$NullableDeserializer.class)
record GlobalStateWriteKeyParams(
    /** Copilot configuration directory to write the state document in, taking precedence over the server's own `COPILOT_HOME` and default home. Omit it, or pass an empty string, to write the directory the server resolved for itself. Mirrors `globalState.loadForConfigDir`, so a caller can read and write the same directory. */
    @JsonProperty("configDir") String configDir,
    /** Top-level key to write, named as it appears in the result of `globalState.load`. It must be one of the writable keys that `globalState.writeKey` lists. */
    @JsonProperty("key") String key,
    /** Value to store for the key. Omit it, or pass null, to remove the key instead. */
    @JsonProperty("value") Object value,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    GlobalStateWriteKeyParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String configDir;
        private String key;
        private Object value;
        private boolean $presence2;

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
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GlobalStateWriteKeyParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && value == null) $explicitNulls.add("value");
            return new GlobalStateWriteKeyParams(configDir, WireJson.required(key, "key"), value, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("value") && value == null) values.put("value", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<GlobalStateWriteKeyParams> {
        @Override
        public GlobalStateWriteKeyParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, GlobalStateWriteKeyParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "value");
            return new GlobalStateWriteKeyParams(WireJson.readProperty(context, tree, "configDir", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "key", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "value", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * An account the host has signed in to, identified by the server it lives on and the login it uses there. The same person can appear more than once when they use both github.com and an Enterprise server.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record LoggedInUser(
    /** Host the account belongs to, such as `github.com` or an Enterprise server. */
    @JsonProperty("host") String host,
    /** Account login on that host. */
    @JsonProperty("login") String login,
    /** Account kind, when the host recorded one. Consumers must tolerate new strings. */
    @JsonProperty("kind") String kind,
    /** Source account this account was derived from, when one was recorded. */
    @JsonProperty("derivedFrom") String derivedFrom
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
        private String host;
        private String login;
        private String kind;
        private String derivedFrom;

        /**
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder host(String value) {
            this.host = value;
            return this;
        }

        /**
         * Sets the {@code login} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder login(String value) {
            this.login = value;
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
         * Sets the {@code derivedFrom} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder derivedFrom(String value) {
            this.derivedFrom = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public LoggedInUser build() {
            return new LoggedInUser(WireJson.required(host, "host"), WireJson.required(login, "login"), kind, derivedFrom);
        }
    }
}
