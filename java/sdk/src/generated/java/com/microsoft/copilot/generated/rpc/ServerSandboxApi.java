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
import java.util.Map;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code sandbox} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerSandboxApi {

    private final RpcCaller caller;

    /** API methods for the {@code sandbox.proxyCa} sub-namespace. */
    public final ServerSandboxProxyCaApi proxyCa;
    /** API methods for the {@code sandbox.proxySecret} sub-namespace. */
    final ServerSandboxProxySecretApi proxySecret;
    /** API methods for the {@code sandbox.settings} sub-namespace. */
    final ServerSandboxSettingsApi settings;

    /** @param caller the RPC transport function */
    ServerSandboxApi(RpcCaller caller) {
        this.caller = caller;
        this.proxyCa = new ServerSandboxProxyCaApi(caller);
        this.proxySecret = new ServerSandboxProxySecretApi(caller);
        this.settings = new ServerSandboxSettingsApi(caller);
    }

    /**
     * Atomically consumes the first-enable sandbox onboarding marker in the supplied host context. Reports whether this call first recorded the marker, including prior consumption through the sandbox enable command. The caller owns its onboarding message.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SandboxConsumeOnboardingResult> consumeOnboarding(SandboxConsumeOnboardingParams params) {
        return caller.invoke("sandbox.consumeOnboarding", params, SandboxConsumeOnboardingResult.class);
    }

    /**
     * Returns the runtime's writable temporary directory for local hosts that stage files for sandboxed tools. On macOS without TMPDIR, this is the runtime's private directory, not another host library's independent private directory. Remote clients must not interpret this runtime-local filesystem path.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<String> getTemporaryDirectory() {
        return caller.invoke("sandbox.getTemporaryDirectory", java.util.Map.of(), String.class);
    }

    /**
     * Returns sandbox opt-out capability and managed-policy notices from the same authoritative policy rules. Hosts use this projection to keep status labels and policy notices consistent without duplicating policy defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SandboxPolicyPresentationResult> getPolicyPresentation(SandboxGetPolicyPresentationParams params) {
        return caller.invoke("sandbox.getPolicyPresentation", params, SandboxPolicyPresentationResult.class);
    }

    /**
     * Probes how shell commands start under the managed learning policy and explains why a host cannot apply permissive learning mode. Hosts must await this probe instead of assuming denial capture support.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SandboxLearningModeStartResult> getLearningModeStart(SandboxGetLearningModeStartParams params) {
        return caller.invoke("sandbox.getLearningModeStart", params, SandboxLearningModeStartResult.class);
    }

    /**
     * Normalizes a sandbox credential host pattern or proxy URL with the runtime validation rule before a host saves it. Invalid host patterns fail the request; invalid proxy URLs return no accepted value.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SandboxNormalizeInputResult> normalizeInput(SandboxNormalizeInputParams params) {
        return caller.invoke("sandbox.normalizeInput", params, SandboxNormalizeInputResult.class);
    }

    /**
     * Compares sandbox configurations under runtime identity rules, ignoring managed routing provenance and inactive routing flags. Hosts use this result to avoid restarting services when their effective policy does not change.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Boolean> configsEqual(SandboxConfigsEqualParams params) {
        return caller.invoke("sandbox.configsEqual", params, Boolean.class);
    }

    /**
     * Raises a user's sandbox settings to an administrator's managed sandbox floor and returns the result a session should actually run under. The floor can only tighten: an enterprise force-on is reflected even when the user's own `enabled` is false, and a user cannot lower a setting the floor raised. The result is normalized through the declared sandbox shape, so a key reorder or an undeclared passthrough key is not mistaken for a policy change by callers that diff two results. A host must call this rather than merge the two layers itself, because reimplementing the direction of the fold is what turns an administrator's floor into a suggestion.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SandboxResolveFlooredConfigResult> resolveFlooredConfig(SandboxResolveFlooredConfigParams params) {
        return caller.invoke("sandbox.resolveFlooredConfig", params, SandboxResolveFlooredConfigResult.class);
    }

    /**
     * Builds the effective filesystem policy one `@`-file picker checks its suggestions against, so Git discovery and grant canonicalization run once for the picker's lifetime instead of on every debounced keystroke. Returns no policy when the sandbox is absent or disabled, which the paired filter reads as "keep every candidate". A host must pair this with `sandbox.filterPickerCandidates` rather than resolve a grant list itself, because the picker's grants are narrower than a file tool's — the same path a built-in tool may read can be one the picker must not offer.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SandboxPreparePickerPolicyResult> preparePickerPolicy(SandboxPreparePickerPolicyParams params) {
        return caller.invoke("sandbox.preparePickerPolicy", params, SandboxPreparePickerPolicyResult.class);
    }

    /**
     * Checks a batch of `@`-file picker suggestions against a policy prepared by `sandbox.preparePickerPolicy` and returns one allow decision per candidate, positionally aligned with the request. Batched deliberately: each check canonicalizes a path component-by-component through the real filesystem, so one call amortizes that over a single hop rather than dozens while the user types. A directory the policy does not itself allow can still be kept as a waypoint to an allowed subtree. An absent policy keeps every candidate.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SandboxFilterPickerCandidatesResult> filterPickerCandidates(SandboxFilterPickerCandidatesParams params) {
        return caller.invoke("sandbox.filterPickerCandidates", params, SandboxFilterPickerCandidatesResult.class);
    }

    /**
     * The sandbox a single named feature actually launches under, which is not the same as the session's sandbox. A feature is routed out of the sandbox by its own flag — `sandboxMcpServers`, `sandboxLspServers` — so an enabled session can still start one server confined and another free. Returns a disabled sandbox rather than an error when the host has no sandbox slice at all, so an absent config and an opted-out feature read alike at the launch site. A host must ask per feature rather than reuse the session config, because reading only `enabled` confines a server the user opted out of, or reports as sandboxed one that is not.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SandboxEffectiveForOptionalResult> resolveForOptional(SandboxResolveForOptionalParams params) {
        return caller.invoke("sandbox.resolveForOptional", params, SandboxEffectiveForOptionalResult.class);
    }

    /**
     * Reports whether this machine can run an OS-level command sandbox at all. A host must ask before it offers sandboxing, because the answer is a property of the machine rather than of any setting: on Linux it depends on bubblewrap being installed, and on Windows on the OS build supporting BaseContainer. Probing it requires spawning a process the first time, so the answer is cached for the life of the runtime. A host that assumes support and enables the sandbox anyway produces a session in which every shell command fails.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Boolean> checkPlatformSupport() {
        return caller.invoke("sandbox.checkPlatformSupport", java.util.Map.of(), Boolean.class);
    }

    /**
     * Reports whether this Windows host's BaseContainer implementation can reach the host's loopback interface directly, which is what a local-network policy needs to avoid routing through the egress proxy. Like `sandbox.checkPlatformSupport`, the answer is a property of the machine's OS build rather than of any setting, and resolving it the first time spawns a platform probe. A host that offers the direct local-network option on a machine that lacks the capability produces a session whose sandboxed commands cannot reach local services. Always false off Windows.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Boolean> checkWindowsHostLoopbackSupport() {
        return caller.invoke("sandbox.checkWindowsHostLoopbackSupport", java.util.Map.of(), Boolean.class);
    }

    /**
     * The explanation a host shows when it refuses an explicit request to turn the sandbox on for a machine that cannot run one. Carries the platform-specific remedy — install bubblewrap, update Windows — and the documentation link, so a host that got `false` from `sandbox.checkPlatformSupport` does not have to compose its own reason and cannot describe the same machine differently from the runtime's own spawn path.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<String> getUnsupportedMessage() {
        return caller.invoke("sandbox.getUnsupportedMessage", java.util.Map.of(), String.class);
    }

    /**
     * The notice a host shows when a stored `sandbox` setting is being ignored for this session because the machine cannot enforce it. Distinct from `sandbox.getUnsupportedMessage`, which refuses an explicit request: this one reports that a setting the user already saved is inert, states that commands will run unsandboxed, and confirms the stored setting itself is left alone. A host that stays silent here leaves the user believing a sandbox is active.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<String> getUnsupportedSettingDisabledNotice() {
        return caller.invoke("sandbox.getUnsupportedSettingDisabledNotice", java.util.Map.of(), String.class);
    }

    /**
     * The warning a host prints at startup when a session asked for a sandbox on a machine that cannot run one. The third of the unsupported notices, and the only one that depends on the policy in force: it names the remedy the reader can actually act on, which is the stored setting for an unmanaged host, an administrator for a managed one, and waiting for the policy to resolve when the sandbox stayed on only because the policy could not be determined. Returns no notice when the machine does support a sandbox, so a host can call it unconditionally on the startup path. A host that composes its own warning tells a managed user to change a setting their policy will overwrite.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SandboxUnsupportedStartupNoticeResult> getUnsupportedStartupNotice(SandboxGetUnsupportedStartupNoticeParams params) {
        return caller.invoke("sandbox.getUnsupportedStartupNotice", params, SandboxUnsupportedStartupNoticeResult.class);
    }

    /**
     * The warning to show before a user adds a sandbox path grant, when the sandbox backend cannot honor it. On Windows a read/write grant on a drive root such as `C:\` or `V:\` is accepted but gives no access to the files inside it, so the warning steers the user to a specific folder. A read-only grant on a drive root works and gets no warning. The grant is still stored as written: this only advises. Returns no warning on other platforms and for paths that are not a drive root, so a host can call it unconditionally while the user types. A host must ask rather than test the path itself, because which volume shapes the backend honors is a property of the backend, and a host-side check goes stale when it changes.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SandboxPathGrantWarningResult> getPathGrantWarning(SandboxGetPathGrantWarningParams params) {
        return caller.invoke("sandbox.getPathGrantWarning", params, SandboxPathGrantWarningResult.class);
    }

    /**
     * Whether one slash command stays reachable while sandbox enforcement is unavailable and the session is otherwise blocked. The permitted set is deliberately narrow — commands that only report state, and the few that let the user repair or leave the situation — and it is keyed on the arguments as well as the name, so `/sandbox status` is admitted where `/sandbox enable` is not. A host must ask rather than keep its own list: a command this returns false for is one the runtime would refuse anyway, and a divergent list either strands the user with no way out or admits a command that acts on an unenforced session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Boolean> checkEnforcementCommand(SandboxCheckEnforcementCommandParams params) {
        return caller.invoke("sandbox.checkEnforcementCommand", params, Boolean.class);
    }

    /**
     * Returns the documentation URL a host should point a user at when it declines or downgrades a sandbox setting. The runtime owns the address so every surface cites the same page and a host does not hard-code a link that later moves.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<SandboxDocsUrlResult> getDocsUrl() {
        return caller.invoke("sandbox.getDocsUrl", java.util.Map.of(), SandboxDocsUrlResult.class);
    }

    /**
     * Reports whether the host running this runtime can run the command sandbox, without starting a session or spawning a sandboxed command.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SandboxGetHostSupportResult> getHostSupport() {
        return caller.invoke("sandbox.getHostSupport", java.util.Map.of(), SandboxGetHostSupportResult.class);
    }

    /**
     * Lists every host dependency the command sandbox needs for both filesystem and network isolation, with whether each is met, and the fixed command that installs the missing ones. Each requirement is checked directly rather than through the sandbox backend's own probe, which stops at the first missing piece. Changes nothing on the host. Only Linux has installable dependencies.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SandboxCheckRequirementsResult> checkRequirements() {
        return caller.invoke("sandbox.checkRequirements", java.util.Map.of(), SandboxCheckRequirementsResult.class);
    }

    /**
     * Checks that the command sandbox works by running it: an explicit Bubblewrap launch, a sandbox that must enforce read/write, read-only and denied paths, and a request from inside the sandbox. Use it after installing the missing requirements to decide whether the repair worked and whether the runtime process must restart before sessions can use the sandbox. Can take tens of seconds on a slow network.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<SandboxVerifyRequirementsResult> verifyRequirements() {
        return caller.invoke("sandbox.verifyRequirements", java.util.Map.of(), SandboxVerifyRequirementsResult.class);
    }

}

/**
 * One slash command, as typed, to test against the enforcement-block allowlist.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxCheckEnforcementCommandParams(
    /** The command name as the user typed it, with or without its leading slash. */
    @JsonProperty("commandName") String commandName,
    /** The command's arguments, in order. Pass an empty array for a bare command: several entries in the allowlist admit the bare form and refuse every argument. */
    @JsonProperty("args") List<String> args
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
        private String commandName;
        private List<String> args;

        /**
         * Sets the {@code commandName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder commandName(String value) {
            this.commandName = value;
            return this;
        }

        /**
         * Sets the {@code args} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder args(List<String> value) {
            this.args = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxCheckEnforcementCommandParams build() {
            return new SandboxCheckEnforcementCommandParams(WireJson.required(commandName, "commandName"), WireJson.required(args, "args"));
        }
    }
}

/**
 * Sandbox configurations to compare under runtime identity rules.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SandboxConfigsEqualParams.$NullableDeserializer.class)
record SandboxConfigsEqualParams(
    /** Previous configuration. Absent means no sandbox. */
    @JsonProperty("a") Object a,
    /** New configuration. Absent means no sandbox. */
    @JsonProperty("b") Object b,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SandboxConfigsEqualParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object a;
        private boolean $presence0;
        private Object b;
        private boolean $presence1;

        /**
         * Sets the {@code a} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder a(Object value) {
            this.a = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code b} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder b(Object value) {
            this.b = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxConfigsEqualParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && a == null) $explicitNulls.add("a");
            if ($presence1 && b == null) $explicitNulls.add("b");
            return new SandboxConfigsEqualParams(a, b, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("a") && a == null) values.put("a", null);
        if ($explicitNulls.contains("b") && b == null) values.put("b", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SandboxConfigsEqualParams> {
        @Override
        public SandboxConfigsEqualParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SandboxConfigsEqualParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "a", "b");
            return new SandboxConfigsEqualParams(WireJson.readProperty(context, tree, "a", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "b", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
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
record SandboxConsumeOnboardingParams(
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
        public SandboxConsumeOnboardingParams build() {
            return new SandboxConsumeOnboardingParams(configDir, WireJson.required(homeDirectory, "homeDirectory"), WireJson.required(environment, "environment"));
        }
    }
}

/**
 * The result of atomically consuming the user's first-enable sandbox marker.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxConsumeOnboardingResult(
    /** True only when this call first records that the user saw sandbox onboarding. False when a previous call or sandbox enable command already recorded the marker. */
    @JsonProperty("firstEnable") Boolean firstEnable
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
        private Boolean firstEnable;

        /**
         * Sets the {@code firstEnable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder firstEnable(Boolean value) {
            this.firstEnable = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxConsumeOnboardingResult build() {
            return new SandboxConsumeOnboardingResult(WireJson.required(firstEnable, "firstEnable"));
        }
    }
}

/**
 * The documentation URL a host cites when it declines or downgrades a sandbox setting.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxDocsUrlResult(
    /** Documentation URL describing the sandbox and the settings that control it. */
    @JsonProperty("url") String url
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
        private String url;

        /**
         * Sets the {@code url} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder url(String value) {
            this.url = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxDocsUrlResult build() {
            return new SandboxDocsUrlResult(WireJson.required(url, "url"));
        }
    }
}

/**
 * The sandbox a named feature actually launches under.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxEffectiveForOptionalResult(
    /** The effective sandbox config for the requested feature, or a disabled sandbox when the feature is routed out of it. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("sandboxJson") Object sandboxJson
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
        private Object sandboxJson;
        private boolean $presence0;

        /**
         * Sets the {@code sandboxJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sandboxJson(Object value) {
            this.sandboxJson = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxEffectiveForOptionalResult build() {
            return new SandboxEffectiveForOptionalResult(WireJson.required(sandboxJson, "sandboxJson", $presence0));
        }
    }
}

/**
 * A batch of file-picker candidates to check against a prepared policy.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SandboxFilterPickerCandidatesParams.$NullableDeserializer.class)
record SandboxFilterPickerCandidatesParams(
    /** The candidates to check, in the order the answers are returned. */
    @JsonProperty("candidates") List<SandboxPickerCandidate> candidates,
    /** The session's working directory, matching the one the policy was prepared from. */
    @JsonProperty("cwd") String cwd,
    /** The policy returned by `sandbox.preparePickerPolicy`. Omitted keeps every candidate. */
    @JsonProperty("sandbox") Object sandbox,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SandboxFilterPickerCandidatesParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private List<SandboxPickerCandidate> candidates;
        private String cwd;
        private Object sandbox;
        private boolean $presence2;

        /**
         * Sets the {@code candidates} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder candidates(List<SandboxPickerCandidate> value) {
            this.candidates = value;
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
         * Sets the {@code sandbox} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sandbox(Object value) {
            this.sandbox = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxFilterPickerCandidatesParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && sandbox == null) $explicitNulls.add("sandbox");
            return new SandboxFilterPickerCandidatesParams(WireJson.required(candidates, "candidates"), WireJson.required(cwd, "cwd"), sandbox, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("sandbox") && sandbox == null) values.put("sandbox", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SandboxFilterPickerCandidatesParams> {
        @Override
        public SandboxFilterPickerCandidatesParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SandboxFilterPickerCandidatesParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "sandbox");
            return new SandboxFilterPickerCandidatesParams(WireJson.readProperty(context, tree, "candidates", new com.fasterxml.jackson.core.type.TypeReference<List<SandboxPickerCandidate>>() {}), WireJson.readProperty(context, tree, "cwd", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "sandbox", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * Per-candidate allow decisions, positionally aligned with the request.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxFilterPickerCandidatesResult(
    /** One decision per candidate, in the same order. Always the same length as the request's `candidates`. */
    @JsonProperty("allowed") List<Boolean> allowed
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
        private List<Boolean> allowed;

        /**
         * Sets the {@code allowed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder allowed(List<Boolean> value) {
            this.allowed = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxFilterPickerCandidatesResult build() {
            return new SandboxFilterPickerCandidatesResult(WireJson.required(allowed, "allowed"));
        }
    }
}

/**
 * Effective sandbox and managed policy used for the learning-mode probe.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SandboxGetLearningModeStartParams.$NullableDeserializer.class)
record SandboxGetLearningModeStartParams(
    /** Effective sandbox configuration. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("config") Object config,
    /** Authoritative managed sandbox floor. */
    @JsonProperty("managedSandbox") Object managedSandbox,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SandboxGetLearningModeStartParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object config;
        private boolean $presence0;
        private Object managedSandbox;
        private boolean $presence1;

        /**
         * Sets the {@code config} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder config(Object value) {
            this.config = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code managedSandbox} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder managedSandbox(Object value) {
            this.managedSandbox = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxGetLearningModeStartParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && managedSandbox == null) $explicitNulls.add("managedSandbox");
            return new SandboxGetLearningModeStartParams(WireJson.required(config, "config", $presence0), managedSandbox, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("managedSandbox") && managedSandbox == null) values.put("managedSandbox", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SandboxGetLearningModeStartParams> {
        @Override
        public SandboxGetLearningModeStartParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SandboxGetLearningModeStartParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "managedSandbox");
            return new SandboxGetLearningModeStartParams(WireJson.readProperty(context, tree, "config", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "managedSandbox", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * The path a user is about to grant.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxGetPathGrantWarningParams(
    /** The grant as it will reach the sandbox: unquoted, anchored to the session's working directory and normalized. A relative path can give a false negative. */
    @JsonProperty("resolvedPath") String resolvedPath,
    /** Whether the grant is read-only. Omitted means read/write, which gets the stricter advice. */
    @JsonProperty("readOnly") Boolean readOnly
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
        private String resolvedPath;
        private Boolean readOnly;

        /**
         * Sets the {@code resolvedPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder resolvedPath(String value) {
            this.resolvedPath = value;
            return this;
        }

        /**
         * Sets the {@code readOnly} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder readOnly(Boolean value) {
            this.readOnly = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxGetPathGrantWarningParams build() {
            return new SandboxGetPathGrantWarningParams(WireJson.required(resolvedPath, "resolvedPath"), readOnly);
        }
    }
}

/**
 * Policy values a host needs to describe the effective sandbox.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxGetPolicyPresentationParams(
    /** Effective sandbox configuration, after managed composition. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("config") Object config,
    /** Explicit sandbox flag, before feature gating. */
    @JsonProperty("sandboxFlag") Boolean sandboxFlag,
    /** Saved user preference before the managed floor applies. */
    @JsonProperty("userSandboxEnabled") Boolean userSandboxEnabled,
    /** Whether managed policy requires the sandbox. */
    @JsonProperty("managedRequiresSandbox") Boolean managedRequiresSandbox,
    /** Whether unresolved policy enabled the fail-closed sandbox floor. */
    @JsonProperty("enabledByUndeterminedPolicy") Boolean enabledByUndeterminedPolicy,
    /** Whether the managed policy remains unresolved. */
    @JsonProperty("policyUndetermined") Boolean policyUndetermined,
    /** Whether managed policy allows an individual command bypass. */
    @JsonProperty("allowBypass") Boolean allowBypass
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
        private Object config;
        private boolean $presence0;
        private Boolean sandboxFlag;
        private Boolean userSandboxEnabled;
        private Boolean managedRequiresSandbox;
        private Boolean enabledByUndeterminedPolicy;
        private Boolean policyUndetermined;
        private Boolean allowBypass;

        /**
         * Sets the {@code config} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder config(Object value) {
            this.config = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code sandboxFlag} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sandboxFlag(Boolean value) {
            this.sandboxFlag = value;
            return this;
        }

        /**
         * Sets the {@code userSandboxEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder userSandboxEnabled(Boolean value) {
            this.userSandboxEnabled = value;
            return this;
        }

        /**
         * Sets the {@code managedRequiresSandbox} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder managedRequiresSandbox(Boolean value) {
            this.managedRequiresSandbox = value;
            return this;
        }

        /**
         * Sets the {@code enabledByUndeterminedPolicy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder enabledByUndeterminedPolicy(Boolean value) {
            this.enabledByUndeterminedPolicy = value;
            return this;
        }

        /**
         * Sets the {@code policyUndetermined} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyUndetermined(Boolean value) {
            this.policyUndetermined = value;
            return this;
        }

        /**
         * Sets the {@code allowBypass} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder allowBypass(Boolean value) {
            this.allowBypass = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxGetPolicyPresentationParams build() {
            return new SandboxGetPolicyPresentationParams(WireJson.required(config, "config", $presence0), sandboxFlag, userSandboxEnabled, managedRequiresSandbox, enabledByUndeterminedPolicy,
                    policyUndetermined, allowBypass);
        }
    }
}

/**
 * The managed sandbox policy in force, which selects which remedy the notice offers.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SandboxGetUnsupportedStartupNoticeParams.$NullableDeserializer.class)
record SandboxGetUnsupportedStartupNoticeParams(
    /** The managed `sandbox` slice, when a policy supplies one. The notice treats the sandbox as enforced only when this both enables it and sets `failIfUnavailable`, because a managed sandbox that tolerates being unavailable still leaves the user able to turn it off. */
    @JsonProperty("managedSandbox") Object managedSandbox,
    /** True when the sandbox stayed on only because the managed policy could not be determined. Distinguishes a policy that positively enforces the sandbox from one that merely failed to resolve, which is the difference between telling the user to contact an administrator and telling them to wait. Defaults to false. */
    @JsonProperty("enabledByUndeterminedPolicy") Boolean enabledByUndeterminedPolicy,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SandboxGetUnsupportedStartupNoticeParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object managedSandbox;
        private boolean $presence0;
        private Boolean enabledByUndeterminedPolicy;

        /**
         * Sets the {@code managedSandbox} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder managedSandbox(Object value) {
            this.managedSandbox = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code enabledByUndeterminedPolicy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder enabledByUndeterminedPolicy(Boolean value) {
            this.enabledByUndeterminedPolicy = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxGetUnsupportedStartupNoticeParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && managedSandbox == null) $explicitNulls.add("managedSandbox");
            return new SandboxGetUnsupportedStartupNoticeParams(managedSandbox, enabledByUndeterminedPolicy, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("managedSandbox") && managedSandbox == null) values.put("managedSandbox", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SandboxGetUnsupportedStartupNoticeParams> {
        @Override
        public SandboxGetUnsupportedStartupNoticeParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SandboxGetUnsupportedStartupNoticeParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "managedSandbox");
            return new SandboxGetUnsupportedStartupNoticeParams(WireJson.readProperty(context, tree, "managedSandbox", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "enabledByUndeterminedPolicy", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

/**
 * Normalization rule for a sandbox setting.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum SandboxInputKind {
    /** The {@code hostPattern} variant. */
    HOSTPATTERN("hostPattern"),
    /** The {@code proxyUrl} variant. */
    PROXYURL("proxyUrl"),
    /** The {@code proxyResolutionUrl} variant. */
    PROXYRESOLUTIONURL("proxyResolutionUrl");

    private final String value;
    SandboxInputKind(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static SandboxInputKind fromValue(String value) {
        return WireJson.enumValue(values(), SandboxInputKind::getValue, value, "SandboxInputKind");
    }
}

/**
 * How shell commands start under the managed learning policy.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxLearningModeStartResult(
    /** Whether the host can allow and record denials. */
    @JsonProperty("relaxed") Boolean relaxed,
    /** Explanation when the host cannot apply the managed learning policy. */
    @JsonProperty("notice") String notice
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
        private Boolean relaxed;
        private String notice;

        /**
         * Sets the {@code relaxed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder relaxed(Boolean value) {
            this.relaxed = value;
            return this;
        }

        /**
         * Sets the {@code notice} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder notice(String value) {
            this.notice = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxLearningModeStartResult build() {
            return new SandboxLearningModeStartResult(WireJson.required(relaxed, "relaxed"), notice);
        }
    }
}

/**
 * One sandbox value to normalize before saving it.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxNormalizeInputParams(
    /** Runtime rule to apply. */
    @JsonProperty("kind") SandboxInputKind kind,
    /** User-entered value. */
    @JsonProperty("value") String value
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
        private SandboxInputKind kind;
        private String value;

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder kind(SandboxInputKind value) {
            this.kind = value;
            return this;
        }

        /**
         * Sets the {@code value} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder value(String value) {
            this.value = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxNormalizeInputParams build() {
            return new SandboxNormalizeInputParams(WireJson.required(kind, "kind"), WireJson.required(value, "value"));
        }
    }
}

/**
 * Normalized value, absent when the runtime rejects a proxy URL.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxNormalizeInputResult(
    /** Accepted value. Invalid host patterns produce a request error. */
    @JsonProperty("value") String value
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
        private String value;

        /**
         * Sets the {@code value} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder value(String value) {
            this.value = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxNormalizeInputResult build() {
            return new SandboxNormalizeInputResult(value);
        }
    }
}

/**
 * Advice for a path grant, when it needs any.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxPathGrantWarningResult(
    /** The user-facing warning. Absent when the grant needs none, so a host can call unconditionally and show only what it gets. */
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
        public SandboxPathGrantWarningResult build() {
            return new SandboxPathGrantWarningResult(warning);
        }
    }
}

/**
 * One file-picker suggestion offered up for the sandbox filesystem check.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxPickerCandidate(
    /** Absolute path the suggestion would attach. */
    @JsonProperty("path") String path,
    /** Whether the suggestion is a directory. A directory the policy does not itself allow may still be needed as a waypoint to an allowed subtree. */
    @JsonProperty("isDirectory") Boolean isDirectory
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
        private Boolean isDirectory;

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
         * Sets the {@code isDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder isDirectory(Boolean value) {
            this.isDirectory = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxPickerCandidate build() {
            return new SandboxPickerCandidate(WireJson.required(path, "path"), WireJson.required(isDirectory, "isDirectory"));
        }
    }
}

/**
 * Authoritative policy labels and opt-out capability for a host.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxPolicyPresentationResult(
    /** Whether the effective policy permits a session opt-out. */
    @JsonProperty("allowsOptOut") Boolean allowsOptOut,
    /** Notice used when the user declines an advisory managed floor. */
    @JsonProperty("advisoryFloorDeclinedNotice") String advisoryFloorDeclinedNotice,
    /** Notice when managed policy overrides an explicit flag. */
    @JsonProperty("flagOverriddenByPolicyNotice") String flagOverriddenByPolicyNotice,
    /** Notice when managed policy enables the sandbox. */
    @JsonProperty("managedFloorNotice") String managedFloorNotice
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
        private Boolean allowsOptOut;
        private String advisoryFloorDeclinedNotice;
        private String flagOverriddenByPolicyNotice;
        private String managedFloorNotice;

        /**
         * Sets the {@code allowsOptOut} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder allowsOptOut(Boolean value) {
            this.allowsOptOut = value;
            return this;
        }

        /**
         * Sets the {@code advisoryFloorDeclinedNotice} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder advisoryFloorDeclinedNotice(String value) {
            this.advisoryFloorDeclinedNotice = value;
            return this;
        }

        /**
         * Sets the {@code flagOverriddenByPolicyNotice} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder flagOverriddenByPolicyNotice(String value) {
            this.flagOverriddenByPolicyNotice = value;
            return this;
        }

        /**
         * Sets the {@code managedFloorNotice} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder managedFloorNotice(String value) {
            this.managedFloorNotice = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxPolicyPresentationResult build() {
            return new SandboxPolicyPresentationResult(WireJson.required(allowsOptOut, "allowsOptOut"), WireJson.required(advisoryFloorDeclinedNotice, "advisoryFloorDeclinedNotice"),
                    flagOverriddenByPolicyNotice, managedFloorNotice);
        }
    }
}

/**
 * The working directory and sandbox settings to build a file-picker policy from.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SandboxPreparePickerPolicyParams.$NullableDeserializer.class)
record SandboxPreparePickerPolicyParams(
    /** The session's working directory. Git discovery and grant canonicalization are resolved against it. */
    @JsonProperty("cwd") String cwd,
    /** The session's resolved `sandbox` slice. Omitted, or disabled, yields no policy and every candidate is kept. */
    @JsonProperty("sandbox") Object sandbox,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SandboxPreparePickerPolicyParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String cwd;
        private Object sandbox;
        private boolean $presence1;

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
         * Sets the {@code sandbox} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sandbox(Object value) {
            this.sandbox = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxPreparePickerPolicyParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && sandbox == null) $explicitNulls.add("sandbox");
            return new SandboxPreparePickerPolicyParams(WireJson.required(cwd, "cwd"), sandbox, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("sandbox") && sandbox == null) values.put("sandbox", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SandboxPreparePickerPolicyParams> {
        @Override
        public SandboxPreparePickerPolicyParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SandboxPreparePickerPolicyParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "sandbox");
            return new SandboxPreparePickerPolicyParams(WireJson.readProperty(context, tree, "cwd", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "sandbox", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * The prepared file-picker policy, or none when the sandbox is disabled.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SandboxPreparePickerPolicyResult.$NullableDeserializer.class)
record SandboxPreparePickerPolicyResult(
    /** The prepared policy to pass back to `sandbox.filterPickerCandidates`. Absent when the sandbox is disabled or absent, in which case filtering keeps every candidate. */
    @JsonProperty("sandboxJson") Object sandboxJson,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SandboxPreparePickerPolicyResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object sandboxJson;
        private boolean $presence0;

        /**
         * Sets the {@code sandboxJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sandboxJson(Object value) {
            this.sandboxJson = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxPreparePickerPolicyResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && sandboxJson == null) $explicitNulls.add("sandboxJson");
            return new SandboxPreparePickerPolicyResult(sandboxJson, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("sandboxJson") && sandboxJson == null) values.put("sandboxJson", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SandboxPreparePickerPolicyResult> {
        @Override
        public SandboxPreparePickerPolicyResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SandboxPreparePickerPolicyResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "sandboxJson");
            return new SandboxPreparePickerPolicyResult(WireJson.readProperty(context, tree, "sandboxJson", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * The user's sandbox settings and the managed sandbox floor to raise them to.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SandboxResolveFlooredConfigParams.$NullableDeserializer.class)
record SandboxResolveFlooredConfigParams(
    /** The user's own `sandbox` settings slice. Omitted when the user has configured none, which still yields the managed floor rather than a disabled sandbox. */
    @JsonProperty("userSandbox") Object userSandbox,
    /** The effective managed `sandbox` slice acting as a floor. Omitted when no administrator policy applies, in which case the user's own settings stand unchanged. */
    @JsonProperty("managedSandbox") Object managedSandbox,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SandboxResolveFlooredConfigParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object userSandbox;
        private boolean $presence0;
        private Object managedSandbox;
        private boolean $presence1;

        /**
         * Sets the {@code userSandbox} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder userSandbox(Object value) {
            this.userSandbox = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code managedSandbox} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder managedSandbox(Object value) {
            this.managedSandbox = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxResolveFlooredConfigParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && userSandbox == null) $explicitNulls.add("userSandbox");
            if ($presence1 && managedSandbox == null) $explicitNulls.add("managedSandbox");
            return new SandboxResolveFlooredConfigParams(userSandbox, managedSandbox, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("userSandbox") && userSandbox == null) values.put("userSandbox", null);
        if ($explicitNulls.contains("managedSandbox") && managedSandbox == null) values.put("managedSandbox", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SandboxResolveFlooredConfigParams> {
        @Override
        public SandboxResolveFlooredConfigParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SandboxResolveFlooredConfigParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "userSandbox", "managedSandbox");
            return new SandboxResolveFlooredConfigParams(WireJson.readProperty(context, tree, "userSandbox", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "managedSandbox", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * The user's sandbox settings raised to the managed floor.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxResolveFlooredConfigResult(
    /** The floored sandbox config, normalized through the declared sandbox shape so only declared fields in a fixed order are present. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("sandboxJson") Object sandboxJson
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
        private Object sandboxJson;
        private boolean $presence0;

        /**
         * Sets the {@code sandboxJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sandboxJson(Object value) {
            this.sandboxJson = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxResolveFlooredConfigResult build() {
            return new SandboxResolveFlooredConfigResult(WireJson.required(sandboxJson, "sandboxJson", $presence0));
        }
    }
}

/**
 * A sandbox config and the per-feature routing flag to resolve it for.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SandboxResolveForOptionalParams.$NullableDeserializer.class)
record SandboxResolveForOptionalParams(
    /** The session's resolved `sandbox` slice. Omitted when the host has none, which yields a disabled sandbox rather than an error. */
    @JsonProperty("sandbox") Object sandbox,
    /** The routing flag naming the feature being launched, such as `sandboxMcpServers` or `sandboxLspServers`. */
    @JsonProperty("routingFlag") String routingFlag,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SandboxResolveForOptionalParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object sandbox;
        private boolean $presence0;
        private String routingFlag;

        /**
         * Sets the {@code sandbox} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sandbox(Object value) {
            this.sandbox = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code routingFlag} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder routingFlag(String value) {
            this.routingFlag = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxResolveForOptionalParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && sandbox == null) $explicitNulls.add("sandbox");
            return new SandboxResolveForOptionalParams(sandbox, WireJson.required(routingFlag, "routingFlag"), $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("sandbox") && sandbox == null) values.put("sandbox", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SandboxResolveForOptionalParams> {
        @Override
        public SandboxResolveForOptionalParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SandboxResolveForOptionalParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "sandbox");
            return new SandboxResolveForOptionalParams(WireJson.readProperty(context, tree, "sandbox", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "routingFlag", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * The startup warning, absent when the machine can run a sandbox.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxUnsupportedStartupNoticeResult(
    /** The user-facing warning, carrying the platform remedy and the recovery the policy in force actually allows. Absent when this machine supports a sandbox, so a host can call unconditionally and print only what it gets. */
    @JsonProperty("notice") String notice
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
        private String notice;

        /**
         * Sets the {@code notice} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder notice(String value) {
            this.notice = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxUnsupportedStartupNoticeResult build() {
            return new SandboxUnsupportedStartupNoticeResult(notice);
        }
    }
}
