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
import com.microsoft.copilot.generated.PolicyHelperDiagnostic;
import com.microsoft.copilot.generated.PolicyHelperFailure;
import java.util.List;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code managedSettings} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerManagedSettingsApi {

    private final RpcCaller caller;

    /** API methods for the {@code managedSettings.permissions} sub-namespace. */
    public final ServerManagedSettingsPermissionsApi permissions;

    /** @param caller the RPC transport function */
    ServerManagedSettingsApi(RpcCaller caller) {
        this.caller = caller;
        this.permissions = new ServerManagedSettingsPermissionsApi(caller);
    }

    /**
     * Discovers device-managed settings the way the runtime's own device layer does, and reports the sandbox floor and the load outcome alongside the validated document. This differs from `managedSettings.read` in three ways a policy-enforcing host depends on: a document that validates to an empty object is reported as absent rather than as an empty policy, a discovery error does not suppress a document that still validates, and a failure is reported as a flag rather than only as error text. Hosts that compose the device layer into an effective policy use this, because `managedSettings.read` cannot distinguish "no device policy" from "device policy could not be read" and would silently hand the user's own layer the win.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ManagedSettingsReadDeviceResult> readDevice() {
        return caller.invoke("managedSettings.readDevice", java.util.Map.of(), ManagedSettingsReadDeviceResult.class);
    }

    /**
     * Retains the supplied managed layers as this runtime process's startup policy and re-applies the result to every live session. Hosts that own their own short-lived process policy use this, so a guarded mutation is checked against the policy the host actually fetched. Retaining is a whole-process replacement rather than a merge, so a host that already resolved a good policy must not retain a partial one over it. The failure flags are honest inputs rather than assumptions: reporting a fetch or load that failed keeps the layers already retained, and the interim fail-closed state, instead of clearing them.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> retainPolicy(ManagedSettingsRetainPolicyParams params) {
        return caller.invoke("managedSettings.retainPolicy", params, Void.class);
    }

    /**
     * Stamps an effective managed policy's individually-controlled entries onto a user settings document, returning the settings a host should actually act on. The managed layer wins on every plugin spec and marketplace name it names, and leaves everything it does not name as the user wrote it. Hosts use this rather than merging the two documents themselves, because the merge is per entry rather than per document and a whole-document overlay would either discard the user's unmanaged entries or let a user entry outrank a managed one. Omitting the managed layer returns the settings unchanged, which is what an unmanaged host wants. Rejects when either document is present but is not a JSON object rather than treating it as absent, since silently dropping a malformed policy hands the user's layer the win on exactly the entries the policy exists to control.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ManagedSettingsApplyControlsResult> applyControls(ManagedSettingsApplyControlsParams params) {
        return caller.invoke("managedSettings.applyControls", params, ManagedSettingsApplyControlsResult.class);
    }

    /**
     * Validates the managed settings a client is supplying for a session it is about to open, and returns them reduced to the keys a client is allowed to set. A client-supplied policy is not the same thing as an administrator's: it may only narrow permissions, so this accepts `permissions` and rejects every other key outright rather than ignoring it. Rejecting is the point — a host that silently dropped an unsupported key would report a policy as applied while running without it. Hosts call this before opening the session rather than letting the open fail, so a malformed policy is reported against the request that carried it. The runtime applies the same rule again when the session starts, so this cannot be used to smuggle a wider document past it. An accepted document that sets nothing comes back as an empty object, which is distinct from supplying nothing at all.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ManagedSettingsParseClientValueResult> parseClientValue(ManagedSettingsParseClientValueParams params) {
        return caller.invoke("managedSettings.parseClientValue", params, ManagedSettingsParseClientValueResult.class);
    }

    /**
     * Composes the supplied server, device/MDM, device sandbox floor and policy-helper layers into the single effective managed policy a host should enforce, resolving each key across the layers by the runtime's own precedence rules. Hosts that assemble managed layers themselves use this so their precedence matches the runtime's exactly instead of reimplementing it. The composition is not a pure function of its inputs: an advisory sandbox force-on that arrived over the server channel is declined when this host cannot run a sandbox, so the result reflects the runtime host's capabilities, and the returned settings carry `sandboxAdvisoryFloorDeclined: true` when that happened. Enforced channels (device/MDM and policy helper) are never declined, and a server force-on carrying `failIfUnavailable` is preserved so the session fails loudly instead of quietly running unsandboxed. Rejects when a supplied layer is present but is not a JSON object, rather than treating it as unmanaged, because silently dropping a malformed policy would hand the user's own layer the win on exactly the keys the policy exists to control.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ManagedSettingsResolveEffectiveValueResult> resolveEffectiveValue(ManagedSettingsResolveEffectiveValueParams params) {
        return caller.invoke("managedSettings.resolveEffectiveValue", params, ManagedSettingsResolveEffectiveValueResult.class);
    }

    /**
     * Decides what a host must do to its bypass-permissions state after a managed-policy resolution lands, given the state already in force and the account now signed in. A host holds two pieces of state — which layer disabled bypass mode, and for a server-delivered disable, the account it was pinned to — and cannot decide the next step from the new policy alone. Three rules make that so, and each one is a control rather than a preference. A device/MDM disable outranks the account, so a later server answer never lifts it. An unknown policy, which is what a failed fetch or a refusal this build cannot enforce yields, preserves whatever is in force instead of reverting to permissive. And a server disable is lifted only when the account it was pinned to is no longer the signed-in one, which is what makes signing in to an unrestricted account recover without a restart while a reconnect on the same restricted account does not. Hosts call this rather than reimplementing it because getting the pinning backwards either strands a disable on an account that never carried one or drops one that still applies. `setDisabledState` is omitted when the host must leave its stored flag untouched, which is distinct from being told to set it to false.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ManagedSettingsResolveBypassDisableTransitionResult> resolveBypassDisableTransition(ManagedSettingsResolveBypassDisableTransitionParams params) {
        return caller.invoke("managedSettings.resolveBypassDisableTransition", params, ManagedSettingsResolveBypassDisableTransitionResult.class);
    }

    /**
     * Resolves managed (enterprise policy) settings for a host from every layer at once: the account's server-delivered policy, the device/MDM layer, and a platform policy helper. Hosts use this instead of fetching and composing the layers themselves, because the per-layer precedence and the fail-closed rules that apply when a layer cannot be confirmed are the runtime's own and must match the policy a session will later enforce. It does not retain or apply anything to process-global policy state, so a host may call it before any session exists — which is the point, since plugin activation and one-shot commands resolve policy before a session is available to carry it. The returned per-layer outcome flags are load-bearing rather than diagnostic: a host must distinguish an unmanaged device from a managed device whose policy could not be confirmed, and apply its fail-closed gates in the second case. Reports its diagnostics in `logMessages` rather than logging them, so a host that runs before a log sink exists still sees them.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ManagedSettingsIngestResult> ingest(ManagedSettingsIngestParams params) {
        return caller.invoke("managedSettings.ingest", params, ManagedSettingsIngestResult.class);
    }

    /**
     * Resolves managed policy and retains its complete authoritative layers and fail-closed decisions for a trusted host that owns process startup policy. Unlike a separate ingest followed by retainPolicy, this keeps typed network restrictions, permission floors, helper authority, and source provenance inside the runtime. One-shot plugin hosts use the returned effective policy before guarded mutations. Session-owning hosts should use normal session policy resolution instead.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ManagedSettingsIngestAndRetainResult> ingestAndRetain(ManagedSettingsIngestAndRetainParams params) {
        return caller.invoke("managedSettings.ingestAndRetain", params, ManagedSettingsIngestAndRetainResult.class);
    }

    /**
     * Resolves the managed (enterprise policy) settings a host must enforce from startup, and judges the account against the enterprise sign-in pin in the same pass. This composes the layers the way `managedSettings.ingest` does and then answers the two questions a host cannot answer for itself: which fail-closed floors apply when a layer could not be confirmed, and whether this credential is allowed to sign in at all. The sign-in verdict is the reason a host must not assemble this itself from `managedSettings.ingest` — a pinned organization is an access control, and a host that composed the layers but skipped the pin would let a developer sign in with a personal or another enterprise's account and escape every control that keys off the signed-in identity. The verdict is computed on every resolution, including one that is not retained, so declining to apply policy never widens access. Set `retainAndApply` to keep the resolved policy as this runtime process's startup policy; leave it false to resolve without side effects.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ManagedSettingsResolveStartupPolicyResult> resolveStartupPolicy(ManagedSettingsResolveStartupPolicyParams params) {
        return caller.invoke("managedSettings.resolveStartupPolicy", params, ManagedSettingsResolveStartupPolicyResult.class);
    }

    /**
     * Resolves the managed `remoteControl` policy for an account on its own, for a host deciding whether a remote-control session may start. Composes the same layers as `managedSettings.ingest` and returns only that one key, so a host does not have to know which layer won. An absent policy means the account is unmanaged for this capability and the host may proceed; that default is safe only while absence really does mean "no policy", so a service refusal that says an account policy exists which this client is too old to enforce resolves to an explicit disabled policy instead of to absence. A resolution that cannot be completed is rejected rather than answered as absence, for the same reason.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ManagedSettingsLoadRemoteControlResult> loadRemoteControl(ManagedSettingsLoadRemoteControlParams params) {
        return caller.invoke("managedSettings.loadRemoteControl", params, ManagedSettingsLoadRemoteControlResult.class);
    }

    /**
     * Evaluates the device-channel enterprise sign-in pin (MDM plist, registry, or managed-settings file) against a credential, without resolving any server-delivered policy. This is the gate an entry point runs before it branches, and the only one that can refuse a developer's first sign-in: it is local, needs no credential, and a server-delivered pin only ever reaches accounts already inside the organization. It fails closed by construction — a discovery that cannot determine whether a pin exists refuses rather than allows, because a control that fails open under a triggerable condition is not a control. Hosts that also want the server channel should call `managedSettings.resolveStartupPolicy`, which folds both channels into one verdict.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ForceLoginOrgsDecision> resolveDeviceForceLoginOrgsGate(ManagedSettingsResolveDeviceForceLoginOrgsGateParams params) {
        return caller.invoke("managedSettings.resolveDeviceForceLoginOrgsGate", params, ForceLoginOrgsDecision.class);
    }

    /**
     * Discovers device-managed settings from production MDM and managed-file sources, validates them against the runtime-owned managed-settings schema, and returns the canonical JSON without requiring a session. `managedSettings.resolve` returns the same device settings together with the account's server policy.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ManagedSettingsReadResult> read() {
        return caller.invoke("managedSettings.read", java.util.Map.of(), ManagedSettingsReadResult.class);
    }

    /**
     * Force-refreshes enterprise managed settings for every account: wipes the persistent server-policy cache (the whole `&lt;cacheHome>/managed-settings` directory) and drops this runtime process's in-memory retained server policy. It does not itself fetch policy — the effect is that the next time a session resolves managed settings for an account, that resolution re-fetches the account's org policy from the network instead of serving a cached response. Note that `managedSettings.read` returns only device/MDM settings and never triggers the account server-policy fetch, so a host implementing "sync account policy" should call `managedSettings.resolve` or start a fresh session resolution rather than treat a subsequent `managedSettings.read` as the refreshed org policy. Mirrors the invalidation a sign-out performs, broadened from the one signing-out account to all of them; device/MDM layers describe the machine, not the account, and are left untouched. Rejects if the on-disk cache cannot be removed.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<Void> clearCache() {
        return caller.invoke("managedSettings.clearCache", java.util.Map.of(), Void.class);
    }

    /**
     * Resolves the effective enterprise managed settings without a session, from the device channel and, when an account is available, the account's server policy through the same per-account cache sessions use. A cached server policy less than an hour old is used without a fetch; otherwise the policy is fetched, and when the fetch fails a cached policy up to 24 hours old is used instead, unless `forceRemoteSettingsRefresh` requires a live fetch. With no account requested or signed in, it reports device policy only; signing out removes the account's cached policy. It can fetch server policy over the network when the cache is stale, so call it off latency-critical paths such as startup rather than before listing models. The policy helper is not run. `layers` lists each channel's document before merging, and `values` and `meta` carry typed effective values and their lock state for the keys typed so far.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ManagedSettingsResolveResult> resolve() {
        return resolve(null);
    }

    /**
     * Resolves the effective enterprise managed settings without a session, from the device channel and, when an account is available, the account's server policy through the same per-account cache sessions use. A cached server policy less than an hour old is used without a fetch; otherwise the policy is fetched, and when the fetch fails a cached policy up to 24 hours old is used instead, unless `forceRemoteSettingsRefresh` requires a live fetch. With no account requested or signed in, it reports device policy only; signing out removes the account's cached policy. It can fetch server policy over the network when the cache is stale, so call it off latency-critical paths such as startup rather than before listing models. The policy helper is not run. `layers` lists each channel's document before merging, and `values` and `meta` carry typed effective values and their lock state for the keys typed so far.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ManagedSettingsResolveResult> resolve(ManagedSettingsResolveParams params) {
        return caller.invoke("managedSettings.resolve", params == null ? java.util.Map.of() : params, ManagedSettingsResolveResult.class);
    }

    /**
     * Returns the managed-settings authoring JSON schema with descriptive `x-composition` annotations aligned with the shared settings-engine vocabulary. These annotations are not a complete runtime composition contract: model, effortLevel, and contextTier remain coupled. Use `managedSettings.compose` for the runtime's effective result. Performs no I/O.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ManagedSettingsSchemaResult> schema() {
        return caller.invoke("managedSettings.schema", java.util.Map.of(), ManagedSettingsSchemaResult.class);
    }

    /**
     * Validates a candidate managed-settings document the way the runtime validates delivered policy, without applying it. Reports errors that would reject the document, warnings for content the runtime ignores, and the canonical document it would apply. Document text nested more than 64 levels deep is rejected. Performs no I/O.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ManagedSettingsValidateResult> validate(ManagedSettingsValidateParams params) {
        return caller.invoke("managedSettings.validate", params, ManagedSettingsValidateResult.class);
    }

    /**
     * Merges candidate managed-settings documents for the device, server, and policy-helper channels into the effective settings the runtime would enforce on this host, using the same precedence and composition rules as live resolution, without applying them. Like live resolution, a server's advisory sandbox force-enable is declined on a host that cannot run the sandbox. Does not fetch policy or read policy files, but may perform blocking OS or subprocess probes for sandbox support. Preview documents are limited to 1 MiB and 64 levels of nesting.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<ManagedSettingsComposeResult> compose(ManagedSettingsComposeParams params) {
        return caller.invoke("managedSettings.compose", params, ManagedSettingsComposeResult.class);
    }

}

/**
 * A user settings document and the effective managed policy whose controlled entries should be stamped onto it.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ManagedSettingsApplyControlsParams.$NullableDeserializer.class)
record ManagedSettingsApplyControlsParams(
    /** The user settings document to stamp. Entries the managed layer does not name are returned exactly as supplied. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("settings") Object settings,
    /** The effective managed policy, as composed by `managedSettings.resolveEffectiveValue`. Omit it on an unmanaged host: the settings then come back unchanged. */
    @JsonProperty("managed") Object managed,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ManagedSettingsApplyControlsParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object managed;
        private boolean $presence1;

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
         * Sets the {@code managed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder managed(Object value) {
            this.managed = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ManagedSettingsApplyControlsParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && managed == null) $explicitNulls.add("managed");
            return new ManagedSettingsApplyControlsParams(WireJson.required(settings, "settings", $presence0), managed, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("managed") && managed == null) values.put("managed", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ManagedSettingsApplyControlsParams> {
        @Override
        public ManagedSettingsApplyControlsParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ManagedSettingsApplyControlsParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "managed");
            return new ManagedSettingsApplyControlsParams(WireJson.readProperty(context, tree, "settings", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "managed", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * The user settings with the managed layer's controlled entries stamped on.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ManagedSettingsApplyControlsResult(
    /** The resulting settings document. */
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
        public ManagedSettingsApplyControlsResult build() {
            return new ManagedSettingsApplyControlsResult(WireJson.required(settingsJson, "settingsJson", $presence0));
        }
    }
}

/**
 * Which layer disabled bypass-permissions mode. The layer matters because only a server-delivered disable is pinned to an account and can later be lifted by signing in elsewhere.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ManagedSettingsBypassDisableSource {
    /** The {@code user} variant. */
    USER("user"),
    /** The {@code managed} variant. */
    MANAGED("managed"),
    /** The {@code mdm} variant. */
    MDM("mdm");

    private final String value;
    ManagedSettingsBypassDisableSource(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ManagedSettingsBypassDisableSource fromValue(String value) {
        return WireJson.enumValue(values(), ManagedSettingsBypassDisableSource::getValue, value, "ManagedSettingsBypassDisableSource");
    }
}

/**
 * What the managed-policy resolution said about bypass-permissions mode. `unknown` is a third answer rather than a missing one, and the caller must send it explicitly when it has no verdict.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ManagedSettingsBypassPolicyResolution {
    /** The {@code allowed} variant. */
    ALLOWED("allowed"),
    /** The {@code disabled} variant. */
    DISABLED("disabled"),
    /** The {@code unknown} variant. */
    UNKNOWN("unknown");

    private final String value;
    ManagedSettingsBypassPolicyResolution(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ManagedSettingsBypassPolicyResolution fromValue(String value) {
        return WireJson.enumValue(values(), ManagedSettingsBypassPolicyResolution::getValue, value, "ManagedSettingsBypassPolicyResolution");
    }
}

/**
 * Inputs describing the host and account an ingestion should resolve managed policy for.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ManagedSettingsIngestAndRetainParams.$NullableDeserializer.class)
record ManagedSettingsIngestAndRetainParams(
    /** Caller identity for a policy helper before session registration. Omit to keep the runtime default. This does not change clientName on managed-service requests. */
    @JsonProperty("policyHelperClientName") String policyHelperClientName,
    /** The policy-helper invocation reason. Defaults to sessionStart. */
    @JsonProperty("policyHelperReason") ManagedSettingsPolicyHelperReason policyHelperReason,
    /** Whether to run ingestion. Omit or set false to return an empty result without discovering or fetching policy. */
    @JsonProperty("selfFetch") Boolean selfFetch,
    /** The authenticated identity to resolve policy for. Omitted before sign-in, in which case no server layer is fetched. */
    @JsonProperty("authInfo") Object authInfo,
    /** The environment variable selected by the host for explicit-token authentication. Its value comes from this request's environment; session credentials keep their owner. */
    @JsonProperty("authTokenEnvVar") String authTokenEnvVar,
    /** The session whose credential store and working directory the policy helper should use. Omit it when no session exists yet and the process-wide store applies. */
    @JsonProperty("sessionId") String sessionId,
    /** A device layer supplied by the host instead of discovered from the machine. Pair it with `hasDeviceResponse` so an explicit absence is distinguishable from an omitted override. */
    @JsonProperty("deviceResponse") Object deviceResponse,
    /** Whether `deviceResponse` is an override at all. True with a null `deviceResponse` asserts the device layer is empty; false discovers it from the machine. */
    @JsonProperty("hasDeviceResponse") Boolean hasDeviceResponse,
    /** Whether to ignore a cached server policy when reading, forcing the resolution to come from a live fetch. */
    @JsonProperty("bypassCacheRead") Boolean bypassCacheRead,
    /** How this ingestion may use the on-disk server-policy cache. Defaults to the runtime's own policy when omitted. */
    @JsonProperty("serverPolicyCacheMode") ManagedSettingsServerPolicyCacheMode serverPolicyCacheMode,
    /** Whether a configured platform policy helper may be run to produce an enforced helper layer. */
    @JsonProperty("policyHelperEnabled") Boolean policyHelperEnabled,
    /** Directory the policy helper runs in when this ingestion is not owned by a registered session. A host resolving policy before its session exists must pass this, or a directory-sensitive helper judges the wrong repository. */
    @JsonProperty("policyHelperWorkingDirectory") String policyHelperWorkingDirectory,
    /** User agent to send with the policy fetch. */
    @JsonProperty("userAgent") String userAgent,
    /** Name of the embedding client, reported to the managed-settings service as `client_id` so it can refuse to deliver a policy this client is too old to enforce. Omit it and the runtime reports a generic identity; the runtime version sent alongside is the gate that actually matters. */
    @JsonProperty("clientName") String clientName,
    /** The host's environment variables, read for cache location and policy overrides. Supplied by the host rather than read from the runtime process so a command that selected its own configuration home is honored. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("environment") Object environment,
    /** The host's platform, in Node's `process.platform` spelling, used to locate platform-specific cache and policy paths. */
    @JsonProperty("platform") String platform,
    /** The host's home directory, used to resolve cache and managed-file locations. */
    @JsonProperty("homeDirectory") String homeDirectory,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ManagedSettingsIngestAndRetainParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String policyHelperClientName;
        private ManagedSettingsPolicyHelperReason policyHelperReason;
        private Boolean selfFetch;
        private Object authInfo;
        private boolean $presence3;
        private String authTokenEnvVar;
        private String sessionId;
        private Object deviceResponse;
        private boolean $presence6;
        private Boolean hasDeviceResponse;
        private Boolean bypassCacheRead;
        private ManagedSettingsServerPolicyCacheMode serverPolicyCacheMode;
        private Boolean policyHelperEnabled;
        private String policyHelperWorkingDirectory;
        private String userAgent;
        private String clientName;
        private Object environment;
        private boolean $presence14;
        private String platform;
        private String homeDirectory;

        /**
         * Sets the {@code policyHelperClientName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperClientName(String value) {
            this.policyHelperClientName = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperReason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperReason(ManagedSettingsPolicyHelperReason value) {
            this.policyHelperReason = value;
            return this;
        }

        /**
         * Sets the {@code selfFetch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder selfFetch(Boolean value) {
            this.selfFetch = value;
            return this;
        }

        /**
         * Sets the {@code authInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder authInfo(Object value) {
            this.authInfo = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code authTokenEnvVar} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder authTokenEnvVar(String value) {
            this.authTokenEnvVar = value;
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
         * Sets the {@code deviceResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceResponse(Object value) {
            this.deviceResponse = value;
            this.$presence6 = true;
            return this;
        }

        /**
         * Sets the {@code hasDeviceResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasDeviceResponse(Boolean value) {
            this.hasDeviceResponse = value;
            return this;
        }

        /**
         * Sets the {@code bypassCacheRead} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder bypassCacheRead(Boolean value) {
            this.bypassCacheRead = value;
            return this;
        }

        /**
         * Sets the {@code serverPolicyCacheMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverPolicyCacheMode(ManagedSettingsServerPolicyCacheMode value) {
            this.serverPolicyCacheMode = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperEnabled(Boolean value) {
            this.policyHelperEnabled = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperWorkingDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperWorkingDirectory(String value) {
            this.policyHelperWorkingDirectory = value;
            return this;
        }

        /**
         * Sets the {@code userAgent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder userAgent(String value) {
            this.userAgent = value;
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
         * Sets the {@code environment} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder environment(Object value) {
            this.environment = value;
            this.$presence14 = true;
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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ManagedSettingsIngestAndRetainParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && authInfo == null) $explicitNulls.add("authInfo");
            if ($presence6 && deviceResponse == null) $explicitNulls.add("deviceResponse");
            return new ManagedSettingsIngestAndRetainParams(policyHelperClientName, policyHelperReason, selfFetch, authInfo, authTokenEnvVar, sessionId, deviceResponse, hasDeviceResponse,
                    bypassCacheRead, serverPolicyCacheMode, policyHelperEnabled, policyHelperWorkingDirectory, WireJson.required(userAgent, "userAgent"), clientName,
                    WireJson.required(environment, "environment", $presence14), WireJson.required(platform, "platform"), WireJson.required(homeDirectory, "homeDirectory"), $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("authInfo") && authInfo == null) values.put("authInfo", null);
        if ($explicitNulls.contains("deviceResponse") && deviceResponse == null) values.put("deviceResponse", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ManagedSettingsIngestAndRetainParams> {
        @Override
        public ManagedSettingsIngestAndRetainParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ManagedSettingsIngestAndRetainParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "authInfo", "deviceResponse");
            return new ManagedSettingsIngestAndRetainParams(WireJson.readProperty(context, tree, "policyHelperClientName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "policyHelperReason", new com.fasterxml.jackson.core.type.TypeReference<ManagedSettingsPolicyHelperReason>() {}), WireJson.readProperty(context, tree, "selfFetch", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "authInfo", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "authTokenEnvVar", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "deviceResponse", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "hasDeviceResponse", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "bypassCacheRead", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "serverPolicyCacheMode", new com.fasterxml.jackson.core.type.TypeReference<ManagedSettingsServerPolicyCacheMode>() {}), WireJson.readProperty(context, tree, "policyHelperEnabled", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "policyHelperWorkingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "userAgent", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "clientName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "environment", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "platform", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "homeDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * The resolved host policy and the separate outcome of retaining it. A read-only host may display the ingestion after a retention failure; mutation hosts must stop.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ManagedSettingsIngestAndRetainResult(
    /** The complete policy ingestion, available even when retention failed. */
    @JsonProperty("ingestion") ManagedSettingsIngestResult ingestion,
    /** Why the runtime could not retain the policy. Omitted after successful retention. A host must not perform mutations when this field is present. */
    @JsonProperty("retentionError") String retentionError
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
        private ManagedSettingsIngestResult ingestion;
        private String retentionError;

        /**
         * Sets the {@code ingestion} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ingestion(ManagedSettingsIngestResult value) {
            this.ingestion = value;
            return this;
        }

        /**
         * Sets the {@code retentionError} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder retentionError(String value) {
            this.retentionError = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ManagedSettingsIngestAndRetainResult build() {
            return new ManagedSettingsIngestAndRetainResult(WireJson.required(ingestion, "ingestion"), retentionError);
        }
    }
}

/**
 * Inputs describing the host and account an ingestion should resolve managed policy for.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ManagedSettingsIngestParams.$NullableDeserializer.class)
record ManagedSettingsIngestParams(
    /** Caller identity for a policy helper before session registration. Omit to keep the runtime default. This does not change clientName on managed-service requests. */
    @JsonProperty("policyHelperClientName") String policyHelperClientName,
    /** The policy-helper invocation reason. Defaults to sessionStart. */
    @JsonProperty("policyHelperReason") ManagedSettingsPolicyHelperReason policyHelperReason,
    /** Whether to run ingestion. Omit or set false to return an empty result without discovering or fetching policy. */
    @JsonProperty("selfFetch") Boolean selfFetch,
    /** The authenticated identity to resolve policy for. Omitted before sign-in, in which case no server layer is fetched. */
    @JsonProperty("authInfo") Object authInfo,
    /** The environment variable selected by the host for explicit-token authentication. Its value comes from this request's environment; session credentials keep their owner. */
    @JsonProperty("authTokenEnvVar") String authTokenEnvVar,
    /** The session whose credential store and working directory the policy helper should use. Omit it when no session exists yet and the process-wide store applies. */
    @JsonProperty("sessionId") String sessionId,
    /** A device layer supplied by the host instead of discovered from the machine. Pair it with `hasDeviceResponse` so an explicit absence is distinguishable from an omitted override. */
    @JsonProperty("deviceResponse") Object deviceResponse,
    /** Whether `deviceResponse` is an override at all. True with a null `deviceResponse` asserts the device layer is empty; false discovers it from the machine. */
    @JsonProperty("hasDeviceResponse") Boolean hasDeviceResponse,
    /** Whether to ignore a cached server policy when reading, forcing the resolution to come from a live fetch. */
    @JsonProperty("bypassCacheRead") Boolean bypassCacheRead,
    /** How this ingestion may use the on-disk server-policy cache. Defaults to the runtime's own policy when omitted. */
    @JsonProperty("serverPolicyCacheMode") ManagedSettingsServerPolicyCacheMode serverPolicyCacheMode,
    /** Whether a configured platform policy helper may be run to produce an enforced helper layer. */
    @JsonProperty("policyHelperEnabled") Boolean policyHelperEnabled,
    /** Directory the policy helper runs in when this ingestion is not owned by a registered session. A host resolving policy before its session exists must pass this, or a directory-sensitive helper judges the wrong repository. */
    @JsonProperty("policyHelperWorkingDirectory") String policyHelperWorkingDirectory,
    /** User agent to send with the policy fetch. */
    @JsonProperty("userAgent") String userAgent,
    /** Name of the embedding client, reported to the managed-settings service as `client_id` so it can refuse to deliver a policy this client is too old to enforce. Omit it and the runtime reports a generic identity; the runtime version sent alongside is the gate that actually matters. */
    @JsonProperty("clientName") String clientName,
    /** The host's environment variables, read for cache location and policy overrides. Supplied by the host rather than read from the runtime process so a command that selected its own configuration home is honored. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("environment") Object environment,
    /** The host's platform, in Node's `process.platform` spelling, used to locate platform-specific cache and policy paths. */
    @JsonProperty("platform") String platform,
    /** The host's home directory, used to resolve cache and managed-file locations. */
    @JsonProperty("homeDirectory") String homeDirectory,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ManagedSettingsIngestParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String policyHelperClientName;
        private ManagedSettingsPolicyHelperReason policyHelperReason;
        private Boolean selfFetch;
        private Object authInfo;
        private boolean $presence3;
        private String authTokenEnvVar;
        private String sessionId;
        private Object deviceResponse;
        private boolean $presence6;
        private Boolean hasDeviceResponse;
        private Boolean bypassCacheRead;
        private ManagedSettingsServerPolicyCacheMode serverPolicyCacheMode;
        private Boolean policyHelperEnabled;
        private String policyHelperWorkingDirectory;
        private String userAgent;
        private String clientName;
        private Object environment;
        private boolean $presence14;
        private String platform;
        private String homeDirectory;

        /**
         * Sets the {@code policyHelperClientName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperClientName(String value) {
            this.policyHelperClientName = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperReason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperReason(ManagedSettingsPolicyHelperReason value) {
            this.policyHelperReason = value;
            return this;
        }

        /**
         * Sets the {@code selfFetch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder selfFetch(Boolean value) {
            this.selfFetch = value;
            return this;
        }

        /**
         * Sets the {@code authInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder authInfo(Object value) {
            this.authInfo = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code authTokenEnvVar} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder authTokenEnvVar(String value) {
            this.authTokenEnvVar = value;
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
         * Sets the {@code deviceResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceResponse(Object value) {
            this.deviceResponse = value;
            this.$presence6 = true;
            return this;
        }

        /**
         * Sets the {@code hasDeviceResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasDeviceResponse(Boolean value) {
            this.hasDeviceResponse = value;
            return this;
        }

        /**
         * Sets the {@code bypassCacheRead} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder bypassCacheRead(Boolean value) {
            this.bypassCacheRead = value;
            return this;
        }

        /**
         * Sets the {@code serverPolicyCacheMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverPolicyCacheMode(ManagedSettingsServerPolicyCacheMode value) {
            this.serverPolicyCacheMode = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperEnabled(Boolean value) {
            this.policyHelperEnabled = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperWorkingDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperWorkingDirectory(String value) {
            this.policyHelperWorkingDirectory = value;
            return this;
        }

        /**
         * Sets the {@code userAgent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder userAgent(String value) {
            this.userAgent = value;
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
         * Sets the {@code environment} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder environment(Object value) {
            this.environment = value;
            this.$presence14 = true;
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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ManagedSettingsIngestParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && authInfo == null) $explicitNulls.add("authInfo");
            if ($presence6 && deviceResponse == null) $explicitNulls.add("deviceResponse");
            return new ManagedSettingsIngestParams(policyHelperClientName, policyHelperReason, selfFetch, authInfo, authTokenEnvVar, sessionId, deviceResponse, hasDeviceResponse, bypassCacheRead,
                    serverPolicyCacheMode, policyHelperEnabled, policyHelperWorkingDirectory, WireJson.required(userAgent, "userAgent"), clientName,
                    WireJson.required(environment, "environment", $presence14), WireJson.required(platform, "platform"), WireJson.required(homeDirectory, "homeDirectory"), $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("authInfo") && authInfo == null) values.put("authInfo", null);
        if ($explicitNulls.contains("deviceResponse") && deviceResponse == null) values.put("deviceResponse", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ManagedSettingsIngestParams> {
        @Override
        public ManagedSettingsIngestParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ManagedSettingsIngestParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "authInfo", "deviceResponse");
            return new ManagedSettingsIngestParams(WireJson.readProperty(context, tree, "policyHelperClientName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "policyHelperReason", new com.fasterxml.jackson.core.type.TypeReference<ManagedSettingsPolicyHelperReason>() {}), WireJson.readProperty(context, tree, "selfFetch", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "authInfo", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "authTokenEnvVar", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "deviceResponse", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "hasDeviceResponse", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "bypassCacheRead", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "serverPolicyCacheMode", new com.fasterxml.jackson.core.type.TypeReference<ManagedSettingsServerPolicyCacheMode>() {}), WireJson.readProperty(context, tree, "policyHelperEnabled", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "policyHelperWorkingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "userAgent", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "clientName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "environment", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "platform", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "homeDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * The managed policy layers an ingestion resolved, together with the per-layer outcome flags a host needs to decide how much to trust the result. The flags are reported rather than folded into the settings because a host must be able to distinguish an unmanaged device from a managed device whose policy could not be confirmed, and apply its fail-closed gates in the second case.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ManagedSettingsIngestResult.$NullableDeserializer.class)
record ManagedSettingsIngestResult(
    /** The effective managed settings composed from every resolved layer. Omitted when no layer set anything, so an unmanaged host locks nothing. */
    @JsonProperty("settings") Object settings,
    /** The effective managed permissions layer, when the resolved policy carries one. */
    @JsonProperty("permissions") Object permissions,
    /** The server fetch failed and no cached entry stood in for it, so the server layer is unconfirmed and fail-closed gates apply. */
    @JsonProperty("serverFetchFailed") Boolean serverFetchFailed,
    /** No usable token was available, so no server fetch was attempted. */
    @JsonProperty("serverTokenUnavailable") Boolean serverTokenUnavailable,
    /** The error that made the server fetch fail, when one did. */
    @JsonProperty("serverFetchError") String serverFetchError,
    /** How the server layer was resolved. */
    @JsonProperty("serverResolution") ManagedSettingsServerPolicyResolution serverResolution,
    /** The server fetch failed in a way a later retry could succeed at, as opposed to a refusal that no retry will change. */
    @JsonProperty("serverRetryableFailure") Boolean serverRetryableFailure,
    /** A live fetch failed but a recent cached entry was served in its place, so `serverFetchFailed` stays false. Lets a consumer distinguish a clean fetch from a cache-backed fallback. */
    @JsonProperty("serverCacheFallback") Boolean serverCacheFallback,
    /** A server-managed policy is known to exist even though `serverResponse` is intentionally unset. Consumers should OR this with the presence of `serverResponse` when deciding whether the device is managed, so a fresh start during an outage still applies the fail-closed gates instead of treating the device as unmanaged. */
    @JsonProperty("serverSourceFound") Boolean serverSourceFound,
    /** The account's server-delivered policy, when one was resolved. */
    @JsonProperty("serverResponse") Object serverResponse,
    /** The sandbox object from a cached server policy that a forced refresh declined to serve in full. Folded back into the effective sandbox layer so an outage during a forced refresh still synthesizes the fail-closed sandbox floor from the administrator's known intent. */
    @JsonProperty("serverSandboxFloor") Object serverSandboxFloor,
    /** Whether `serverSandboxFloor` came from in-memory forced-refresh evidence whose `enabled: true` remains advisory on hosts without sandbox support unless another layer sets `failIfUnavailable: true`. */
    @JsonProperty("serverSandboxFloorAdvisory") Boolean serverSandboxFloorAdvisory,
    /** The server fetch failed while a policy demanded a fresh confirmation, which is the strict posture an enterprise opted into rather than an ordinary transient failure. */
    @JsonProperty("serverForcedRefreshFailure") Boolean serverForcedRefreshFailure,
    /** The server refused to deliver a policy because this client is too old to enforce it, carrying the user-facing sentence describing the refusal. No retry will help; the remedy is a client update. Gates that exist only because of managed policy should deny on this rather than falling back to their unmanaged default. */
    @JsonProperty("serverClientUpdateRequired") String serverClientUpdateRequired,
    /** Minimum client version requested by a successful response. Advisory only; the delivered policy remains active. */
    @JsonProperty("serverClientUpdateRequested") String serverClientUpdateRequested,
    /** The synthesized fail-closed permissions layer applied in place of a policy a refused client may not enforce. */
    @JsonProperty("serverPermissionsFloor") Object serverPermissionsFloor,
    /** The device layer discovered from the machine, when one exists. */
    @JsonProperty("deviceResponse") Object deviceResponse,
    /** The device layer could not be read, so it is unconfirmed rather than known-absent. */
    @JsonProperty("deviceLoadFailed") Boolean deviceLoadFailed,
    /** The sandbox floor contributed by the device layer. */
    @JsonProperty("deviceSandboxFloor") Object deviceSandboxFloor,
    /** A device-managed policy is known to exist. */
    @JsonProperty("deviceSourceFound") Boolean deviceSourceFound,
    /** Whether the device layer's sandbox intent could not be determined, so a consumer must not read its absence as permission to run unsandboxed. */
    @JsonProperty("deviceSandboxUndetermined") Boolean deviceSandboxUndetermined,
    /** The layer produced by the platform policy helper, when one ran. */
    @JsonProperty("policyHelperResponse") Object policyHelperResponse,
    /** Which channel registered the policy helper that produced the helper layer. */
    @JsonProperty("policyHelperAuthority") ManagedSettingsPolicyHelperAuthority policyHelperAuthority,
    /** The policy helper was configured but could not be run or its output could not be read. */
    @JsonProperty("policyHelperLoadFailed") Boolean policyHelperLoadFailed,
    /** Structured latest Policy Helper failure for this ingestion, when one occurred. */
    @JsonProperty("policyHelperFailure") PolicyHelperFailure policyHelperFailure,
    /** User-facing warnings the policy helper reported with a successful result in this ingestion. Omitted when it reported none. */
    @JsonProperty("policyHelperDiagnostics") List<PolicyHelperDiagnostic> policyHelperDiagnostics,
    /** A policy helper is configured for this host. */
    @JsonProperty("policyHelperConfigured") Boolean policyHelperConfigured,
    /** The policy helper's failure must be treated as fail-closed rather than ignored. */
    @JsonProperty("policyHelperFailClosed") Boolean policyHelperFailClosed,
    /** Diagnostics emitted while resolving the layers, in the order they occurred. */
    @JsonProperty("logMessages") List<ManagedSettingsLogMessage> logMessages,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ManagedSettingsIngestResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object permissions;
        private boolean $presence1;
        private Boolean serverFetchFailed;
        private Boolean serverTokenUnavailable;
        private String serverFetchError;
        private ManagedSettingsServerPolicyResolution serverResolution;
        private Boolean serverRetryableFailure;
        private Boolean serverCacheFallback;
        private Boolean serverSourceFound;
        private Object serverResponse;
        private boolean $presence9;
        private Object serverSandboxFloor;
        private boolean $presence10;
        private Boolean serverSandboxFloorAdvisory;
        private Boolean serverForcedRefreshFailure;
        private String serverClientUpdateRequired;
        private String serverClientUpdateRequested;
        private Object serverPermissionsFloor;
        private boolean $presence15;
        private Object deviceResponse;
        private boolean $presence16;
        private Boolean deviceLoadFailed;
        private Object deviceSandboxFloor;
        private boolean $presence18;
        private Boolean deviceSourceFound;
        private Boolean deviceSandboxUndetermined;
        private Object policyHelperResponse;
        private boolean $presence21;
        private ManagedSettingsPolicyHelperAuthority policyHelperAuthority;
        private Boolean policyHelperLoadFailed;
        private PolicyHelperFailure policyHelperFailure;
        private List<PolicyHelperDiagnostic> policyHelperDiagnostics;
        private Boolean policyHelperConfigured;
        private Boolean policyHelperFailClosed;
        private List<ManagedSettingsLogMessage> logMessages;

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
         * Sets the {@code permissions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder permissions(Object value) {
            this.permissions = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code serverFetchFailed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverFetchFailed(Boolean value) {
            this.serverFetchFailed = value;
            return this;
        }

        /**
         * Sets the {@code serverTokenUnavailable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverTokenUnavailable(Boolean value) {
            this.serverTokenUnavailable = value;
            return this;
        }

        /**
         * Sets the {@code serverFetchError} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverFetchError(String value) {
            this.serverFetchError = value;
            return this;
        }

        /**
         * Sets the {@code serverResolution} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverResolution(ManagedSettingsServerPolicyResolution value) {
            this.serverResolution = value;
            return this;
        }

        /**
         * Sets the {@code serverRetryableFailure} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverRetryableFailure(Boolean value) {
            this.serverRetryableFailure = value;
            return this;
        }

        /**
         * Sets the {@code serverCacheFallback} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverCacheFallback(Boolean value) {
            this.serverCacheFallback = value;
            return this;
        }

        /**
         * Sets the {@code serverSourceFound} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverSourceFound(Boolean value) {
            this.serverSourceFound = value;
            return this;
        }

        /**
         * Sets the {@code serverResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverResponse(Object value) {
            this.serverResponse = value;
            this.$presence9 = true;
            return this;
        }

        /**
         * Sets the {@code serverSandboxFloor} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverSandboxFloor(Object value) {
            this.serverSandboxFloor = value;
            this.$presence10 = true;
            return this;
        }

        /**
         * Sets the {@code serverSandboxFloorAdvisory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverSandboxFloorAdvisory(Boolean value) {
            this.serverSandboxFloorAdvisory = value;
            return this;
        }

        /**
         * Sets the {@code serverForcedRefreshFailure} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverForcedRefreshFailure(Boolean value) {
            this.serverForcedRefreshFailure = value;
            return this;
        }

        /**
         * Sets the {@code serverClientUpdateRequired} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverClientUpdateRequired(String value) {
            this.serverClientUpdateRequired = value;
            return this;
        }

        /**
         * Sets the {@code serverClientUpdateRequested} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverClientUpdateRequested(String value) {
            this.serverClientUpdateRequested = value;
            return this;
        }

        /**
         * Sets the {@code serverPermissionsFloor} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverPermissionsFloor(Object value) {
            this.serverPermissionsFloor = value;
            this.$presence15 = true;
            return this;
        }

        /**
         * Sets the {@code deviceResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceResponse(Object value) {
            this.deviceResponse = value;
            this.$presence16 = true;
            return this;
        }

        /**
         * Sets the {@code deviceLoadFailed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceLoadFailed(Boolean value) {
            this.deviceLoadFailed = value;
            return this;
        }

        /**
         * Sets the {@code deviceSandboxFloor} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceSandboxFloor(Object value) {
            this.deviceSandboxFloor = value;
            this.$presence18 = true;
            return this;
        }

        /**
         * Sets the {@code deviceSourceFound} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceSourceFound(Boolean value) {
            this.deviceSourceFound = value;
            return this;
        }

        /**
         * Sets the {@code deviceSandboxUndetermined} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceSandboxUndetermined(Boolean value) {
            this.deviceSandboxUndetermined = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperResponse(Object value) {
            this.policyHelperResponse = value;
            this.$presence21 = true;
            return this;
        }

        /**
         * Sets the {@code policyHelperAuthority} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperAuthority(ManagedSettingsPolicyHelperAuthority value) {
            this.policyHelperAuthority = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperLoadFailed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperLoadFailed(Boolean value) {
            this.policyHelperLoadFailed = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperFailure} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperFailure(PolicyHelperFailure value) {
            this.policyHelperFailure = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperDiagnostics} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperDiagnostics(List<PolicyHelperDiagnostic> value) {
            this.policyHelperDiagnostics = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperConfigured} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperConfigured(Boolean value) {
            this.policyHelperConfigured = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperFailClosed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperFailClosed(Boolean value) {
            this.policyHelperFailClosed = value;
            return this;
        }

        /**
         * Sets the {@code logMessages} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder logMessages(List<ManagedSettingsLogMessage> value) {
            this.logMessages = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ManagedSettingsIngestResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && settings == null) $explicitNulls.add("settings");
            if ($presence1 && permissions == null) $explicitNulls.add("permissions");
            if ($presence9 && serverResponse == null) $explicitNulls.add("serverResponse");
            if ($presence10 && serverSandboxFloor == null) $explicitNulls.add("serverSandboxFloor");
            if ($presence15 && serverPermissionsFloor == null) $explicitNulls.add("serverPermissionsFloor");
            if ($presence16 && deviceResponse == null) $explicitNulls.add("deviceResponse");
            if ($presence18 && deviceSandboxFloor == null) $explicitNulls.add("deviceSandboxFloor");
            if ($presence21 && policyHelperResponse == null) $explicitNulls.add("policyHelperResponse");
            return new ManagedSettingsIngestResult(settings, permissions, WireJson.required(serverFetchFailed, "serverFetchFailed"),
                    WireJson.required(serverTokenUnavailable, "serverTokenUnavailable"), serverFetchError, WireJson.required(serverResolution, "serverResolution"),
                    WireJson.required(serverRetryableFailure, "serverRetryableFailure"), WireJson.required(serverCacheFallback, "serverCacheFallback"),
                    WireJson.required(serverSourceFound, "serverSourceFound"), serverResponse, serverSandboxFloor, serverSandboxFloorAdvisory,
                    WireJson.required(serverForcedRefreshFailure, "serverForcedRefreshFailure"), serverClientUpdateRequired, serverClientUpdateRequested, serverPermissionsFloor, deviceResponse,
                    WireJson.required(deviceLoadFailed, "deviceLoadFailed"), deviceSandboxFloor, WireJson.required(deviceSourceFound, "deviceSourceFound"),
                    WireJson.required(deviceSandboxUndetermined, "deviceSandboxUndetermined"), policyHelperResponse, policyHelperAuthority,
                    WireJson.required(policyHelperLoadFailed, "policyHelperLoadFailed"), policyHelperFailure, policyHelperDiagnostics,
                    WireJson.required(policyHelperConfigured, "policyHelperConfigured"), WireJson.required(policyHelperFailClosed, "policyHelperFailClosed"),
                    WireJson.required(logMessages, "logMessages"), $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("settings") && settings == null) values.put("settings", null);
        if ($explicitNulls.contains("permissions") && permissions == null) values.put("permissions", null);
        if ($explicitNulls.contains("serverResponse") && serverResponse == null) values.put("serverResponse", null);
        if ($explicitNulls.contains("serverSandboxFloor") && serverSandboxFloor == null) values.put("serverSandboxFloor", null);
        if ($explicitNulls.contains("serverPermissionsFloor") && serverPermissionsFloor == null) values.put("serverPermissionsFloor", null);
        if ($explicitNulls.contains("deviceResponse") && deviceResponse == null) values.put("deviceResponse", null);
        if ($explicitNulls.contains("deviceSandboxFloor") && deviceSandboxFloor == null) values.put("deviceSandboxFloor", null);
        if ($explicitNulls.contains("policyHelperResponse") && policyHelperResponse == null) values.put("policyHelperResponse", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ManagedSettingsIngestResult> {
        @Override
        public ManagedSettingsIngestResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ManagedSettingsIngestResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "settings", "permissions", "serverResponse", "serverSandboxFloor", "serverPermissionsFloor", "deviceResponse", "deviceSandboxFloor", "policyHelperResponse");
            return new ManagedSettingsIngestResult(WireJson.readProperty(context, tree, "settings", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "permissions", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "serverFetchFailed", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "serverTokenUnavailable", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "serverFetchError", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "serverResolution", new com.fasterxml.jackson.core.type.TypeReference<ManagedSettingsServerPolicyResolution>() {}), WireJson.readProperty(context, tree, "serverRetryableFailure", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "serverCacheFallback", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "serverSourceFound", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "serverResponse", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "serverSandboxFloor", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "serverSandboxFloorAdvisory", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "serverForcedRefreshFailure", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "serverClientUpdateRequired", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "serverClientUpdateRequested", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "serverPermissionsFloor", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "deviceResponse", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "deviceLoadFailed", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "deviceSandboxFloor", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "deviceSourceFound", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "deviceSandboxUndetermined", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "policyHelperResponse", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "policyHelperAuthority", new com.fasterxml.jackson.core.type.TypeReference<ManagedSettingsPolicyHelperAuthority>() {}), WireJson.readProperty(context, tree, "policyHelperLoadFailed", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "policyHelperFailure", new com.fasterxml.jackson.core.type.TypeReference<PolicyHelperFailure>() {}), WireJson.readProperty(context, tree, "policyHelperDiagnostics", new com.fasterxml.jackson.core.type.TypeReference<List<PolicyHelperDiagnostic>>() {}), WireJson.readProperty(context, tree, "policyHelperConfigured", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "policyHelperFailClosed", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "logMessages", new com.fasterxml.jackson.core.type.TypeReference<List<ManagedSettingsLogMessage>>() {}), $explicitNulls);
        }
    }
}

/**
 * Inputs describing the host and account whose managed remote-control policy should be resolved. Mirrors `managedSettings.ingest`, and deliberately carries no retention decision: reading this gate never becomes this runtime process's startup policy.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ManagedSettingsLoadRemoteControlParams.$NullableDeserializer.class)
record ManagedSettingsLoadRemoteControlParams(
    /** Optional policy-helper caller identity. Does not change the managed-service clientName. */
    @JsonProperty("policyHelperClientName") String policyHelperClientName,
    /** The policy-helper invocation reason. Defaults to sessionStart. */
    @JsonProperty("policyHelperReason") ManagedSettingsPolicyHelperReason policyHelperReason,
    /** Whether to run ingestion. Omit or set false to return an empty result without discovering or fetching policy. */
    @JsonProperty("selfFetch") Boolean selfFetch,
    /** The authenticated identity to resolve policy for. Omitted before sign-in, in which case no server layer is fetched. */
    @JsonProperty("authInfo") Object authInfo,
    /** The environment variable selected by the host for explicit-token authentication. Its value comes from this request's environment; session credentials keep their owner. */
    @JsonProperty("authTokenEnvVar") String authTokenEnvVar,
    /** A device layer supplied by the host instead of discovered from the machine. Pair it with `hasDeviceResponse` so an explicit absence is distinguishable from an omitted override. */
    @JsonProperty("deviceResponse") Object deviceResponse,
    /** Whether `deviceResponse` is an override at all. True with a null `deviceResponse` asserts the device layer is empty; false discovers it from the machine. */
    @JsonProperty("hasDeviceResponse") Boolean hasDeviceResponse,
    /** Whether a configured platform policy helper may be run to produce an enforced helper layer. */
    @JsonProperty("policyHelperEnabled") Boolean policyHelperEnabled,
    /** User agent to send with the policy fetch. */
    @JsonProperty("userAgent") String userAgent,
    /** Name of the embedding client, reported to the managed-settings service as `client_id` so it can refuse to deliver a policy this client is too old to enforce. That refusal is exactly what turns into an explicit `disabled` below, so a host that omits this field forfeits the protection. */
    @JsonProperty("clientName") String clientName,
    /** The host's environment variables, read for cache location and policy overrides. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("environment") Object environment,
    /** The host's platform, in Node's `process.platform` spelling, used to locate platform-specific cache and policy paths. */
    @JsonProperty("platform") String platform,
    /** The host's home directory, used to resolve cache and managed-file locations. */
    @JsonProperty("homeDirectory") String homeDirectory,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ManagedSettingsLoadRemoteControlParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String policyHelperClientName;
        private ManagedSettingsPolicyHelperReason policyHelperReason;
        private Boolean selfFetch;
        private Object authInfo;
        private boolean $presence3;
        private String authTokenEnvVar;
        private Object deviceResponse;
        private boolean $presence5;
        private Boolean hasDeviceResponse;
        private Boolean policyHelperEnabled;
        private String userAgent;
        private String clientName;
        private Object environment;
        private boolean $presence10;
        private String platform;
        private String homeDirectory;

        /**
         * Sets the {@code policyHelperClientName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperClientName(String value) {
            this.policyHelperClientName = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperReason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperReason(ManagedSettingsPolicyHelperReason value) {
            this.policyHelperReason = value;
            return this;
        }

        /**
         * Sets the {@code selfFetch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder selfFetch(Boolean value) {
            this.selfFetch = value;
            return this;
        }

        /**
         * Sets the {@code authInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder authInfo(Object value) {
            this.authInfo = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code authTokenEnvVar} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder authTokenEnvVar(String value) {
            this.authTokenEnvVar = value;
            return this;
        }

        /**
         * Sets the {@code deviceResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceResponse(Object value) {
            this.deviceResponse = value;
            this.$presence5 = true;
            return this;
        }

        /**
         * Sets the {@code hasDeviceResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasDeviceResponse(Boolean value) {
            this.hasDeviceResponse = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperEnabled(Boolean value) {
            this.policyHelperEnabled = value;
            return this;
        }

        /**
         * Sets the {@code userAgent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder userAgent(String value) {
            this.userAgent = value;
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
         * Sets the {@code environment} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder environment(Object value) {
            this.environment = value;
            this.$presence10 = true;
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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ManagedSettingsLoadRemoteControlParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && authInfo == null) $explicitNulls.add("authInfo");
            if ($presence5 && deviceResponse == null) $explicitNulls.add("deviceResponse");
            return new ManagedSettingsLoadRemoteControlParams(policyHelperClientName, policyHelperReason, selfFetch, authInfo, authTokenEnvVar, deviceResponse, hasDeviceResponse, policyHelperEnabled,
                    WireJson.required(userAgent, "userAgent"), clientName, WireJson.required(environment, "environment", $presence10), WireJson.required(platform, "platform"),
                    WireJson.required(homeDirectory, "homeDirectory"), $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("authInfo") && authInfo == null) values.put("authInfo", null);
        if ($explicitNulls.contains("deviceResponse") && deviceResponse == null) values.put("deviceResponse", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ManagedSettingsLoadRemoteControlParams> {
        @Override
        public ManagedSettingsLoadRemoteControlParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ManagedSettingsLoadRemoteControlParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "authInfo", "deviceResponse");
            return new ManagedSettingsLoadRemoteControlParams(WireJson.readProperty(context, tree, "policyHelperClientName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "policyHelperReason", new com.fasterxml.jackson.core.type.TypeReference<ManagedSettingsPolicyHelperReason>() {}), WireJson.readProperty(context, tree, "selfFetch", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "authInfo", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "authTokenEnvVar", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "deviceResponse", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "hasDeviceResponse", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "policyHelperEnabled", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "userAgent", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "clientName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "environment", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "platform", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "homeDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * The managed remote-control policy in force for an account, if any. An absent policy means the account is unmanaged for this capability, which a host reads as allowed — so absence here is a positive statement that no policy applies, never a stand-in for a resolution that failed. A resolution that cannot be completed is rejected instead.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ManagedSettingsLoadRemoteControlResult.$NullableDeserializer.class)
record ManagedSettingsLoadRemoteControlResult(
    /** The account's `remoteControl` policy document. Absent when no managed policy governs remote control for this account. Reported as an explicit disabled policy, rather than as absence, when the service refused to deliver a policy this client is too old to enforce. */
    @JsonProperty("remoteControl") Object remoteControl,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ManagedSettingsLoadRemoteControlResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object remoteControl;
        private boolean $presence0;

        /**
         * Sets the {@code remoteControl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder remoteControl(Object value) {
            this.remoteControl = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ManagedSettingsLoadRemoteControlResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && remoteControl == null) $explicitNulls.add("remoteControl");
            return new ManagedSettingsLoadRemoteControlResult(remoteControl, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("remoteControl") && remoteControl == null) values.put("remoteControl", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ManagedSettingsLoadRemoteControlResult> {
        @Override
        public ManagedSettingsLoadRemoteControlResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ManagedSettingsLoadRemoteControlResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "remoteControl");
            return new ManagedSettingsLoadRemoteControlResult(WireJson.readProperty(context, tree, "remoteControl", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * Severity of a diagnostic emitted while ingesting managed settings.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ManagedSettingsLogLevel {
    /** The {@code debug} variant. */
    DEBUG("debug"),
    /** The {@code info} variant. */
    INFO("info"),
    /** The {@code warning} variant. */
    WARNING("warning"),
    /** The {@code error} variant. */
    ERROR("error");

    private final String value;
    ManagedSettingsLogLevel(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ManagedSettingsLogLevel fromValue(String value) {
        return WireJson.enumValue(values(), ManagedSettingsLogLevel::getValue, value, "ManagedSettingsLogLevel");
    }
}

/**
 * One diagnostic emitted while ingesting managed settings. Returned rather than logged by the runtime so the host decides where ingestion diagnostics go, which matters because an ingestion runs before a session exists to carry a log sink.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ManagedSettingsLogMessage(
    /** Severity of this diagnostic. */
    @JsonProperty("level") ManagedSettingsLogLevel level,
    /** Human-readable diagnostic text. */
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
        private ManagedSettingsLogLevel level;
        private String message;

        /**
         * Sets the {@code level} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder level(ManagedSettingsLogLevel value) {
            this.level = value;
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
        public ManagedSettingsLogMessage build() {
            return new ManagedSettingsLogMessage(WireJson.required(level, "level"), WireJson.required(message, "message"));
        }
    }
}

/**
 * The client-supplied managed settings to validate and normalize. Omitting them is valid and yields no policy.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ManagedSettingsParseClientValueParams.$NullableDeserializer.class)
record ManagedSettingsParseClientValueParams(
    /** The managed settings a client is supplying for a session it is about to open. Omit them when the client is imposing no policy of its own. */
    @JsonProperty("settings") Object settings,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ManagedSettingsParseClientValueParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        public ManagedSettingsParseClientValueParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && settings == null) $explicitNulls.add("settings");
            return new ManagedSettingsParseClientValueParams(settings, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("settings") && settings == null) values.put("settings", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ManagedSettingsParseClientValueParams> {
        @Override
        public ManagedSettingsParseClientValueParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ManagedSettingsParseClientValueParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "settings");
            return new ManagedSettingsParseClientValueParams(WireJson.readProperty(context, tree, "settings", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * The accepted managed settings, reduced to the keys a client is allowed to set.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ManagedSettingsParseClientValueResult.$NullableDeserializer.class)
record ManagedSettingsParseClientValueResult(
    /** The normalized settings. Omitted when the client supplied none. An accepted document that sets nothing comes back as an empty object, which is distinct from omission. */
    @JsonProperty("settingsJson") Object settingsJson,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ManagedSettingsParseClientValueResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        public ManagedSettingsParseClientValueResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && settingsJson == null) $explicitNulls.add("settingsJson");
            return new ManagedSettingsParseClientValueResult(settingsJson, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("settingsJson") && settingsJson == null) values.put("settingsJson", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ManagedSettingsParseClientValueResult> {
        @Override
        public ManagedSettingsParseClientValueResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ManagedSettingsParseClientValueResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "settingsJson");
            return new ManagedSettingsParseClientValueResult(WireJson.readProperty(context, tree, "settingsJson", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * Which channel registered the policy helper that produced a helper layer.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ManagedSettingsPolicyHelperAuthority {
    /** The {@code device} variant. */
    DEVICE("device"),
    /** The {@code server} variant. */
    SERVER("server"),
    /** The {@code environment} variant. */
    ENVIRONMENT("environment");

    private final String value;
    ManagedSettingsPolicyHelperAuthority(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ManagedSettingsPolicyHelperAuthority fromValue(String value) {
        return WireJson.enumValue(values(), ManagedSettingsPolicyHelperAuthority::getValue, value, "ManagedSettingsPolicyHelperAuthority");
    }
}

/**
 * The operation that requires a policy-helper response.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ManagedSettingsPolicyHelperReason {
    /** The {@code sessionStart} variant. */
    SESSIONSTART("sessionStart"),
    /** The {@code pluginActivation} variant. */
    PLUGINACTIVATION("pluginActivation");

    private final String value;
    ManagedSettingsPolicyHelperReason(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ManagedSettingsPolicyHelperReason fromValue(String value) {
        return WireJson.enumValue(values(), ManagedSettingsPolicyHelperReason::getValue, value, "ManagedSettingsPolicyHelperReason");
    }
}

/**
 * The device-managed settings layer, with the sandbox floor and the load outcome a host needs to compose it into an effective policy.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ManagedSettingsReadDeviceResult.$NullableDeserializer.class)
record ManagedSettingsReadDeviceResult(
    /** Validated, canonical device-managed settings. Omitted when no device policy was discovered, when the discovered document failed validation, or when it validated to an empty object — an empty document carries no policy, and reporting it as present would outrank layers that do. */
    @JsonProperty("settings") Object settings,
    /** Sandbox floor read from the discovered document before validation, so a document that is otherwise rejected can still raise the floor it declared. */
    @JsonProperty("sandboxFloor") Object sandboxFloor,
    /** Whether discovery or validation failed. A host must treat this as "policy unknown" rather than "no policy": absent settings with this set false mean the device genuinely has none. */
    @JsonProperty("loadFailed") Boolean loadFailed,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ManagedSettingsReadDeviceResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object sandboxFloor;
        private boolean $presence1;
        private Boolean loadFailed;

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
         * Sets the {@code sandboxFloor} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sandboxFloor(Object value) {
            this.sandboxFloor = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code loadFailed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder loadFailed(Boolean value) {
            this.loadFailed = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ManagedSettingsReadDeviceResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && settings == null) $explicitNulls.add("settings");
            if ($presence1 && sandboxFloor == null) $explicitNulls.add("sandboxFloor");
            return new ManagedSettingsReadDeviceResult(settings, sandboxFloor, WireJson.required(loadFailed, "loadFailed"), $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("settings") && settings == null) values.put("settings", null);
        if ($explicitNulls.contains("sandboxFloor") && sandboxFloor == null) values.put("sandboxFloor", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ManagedSettingsReadDeviceResult> {
        @Override
        public ManagedSettingsReadDeviceResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ManagedSettingsReadDeviceResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "settings", "sandboxFloor");
            return new ManagedSettingsReadDeviceResult(WireJson.readProperty(context, tree, "settings", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "sandboxFloor", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "loadFailed", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

/**
 * The bypass-permissions state a host holds today, the account now signed in, and what the managed-policy resolution said.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ManagedSettingsResolveBypassDisableTransitionParams(
    /** Which layer currently disables bypass mode. Omit it when nothing does. */
    @JsonProperty("currentSource") ManagedSettingsBypassDisableSource currentSource,
    /** The account a `managed` disable is pinned to. Omit it when the current source is not `managed`; it is ignored for the other sources. */
    @JsonProperty("currentManagedIdentity") String currentManagedIdentity,
    /** The account signed in now. A `managed` disable pinned to a different account is lifted. */
    @JsonProperty("activeIdentity") String activeIdentity,
    /** What the resolution said about bypass mode. Send `unknown` rather than omitting the field when there is no verdict. */
    @JsonProperty("policy") ManagedSettingsBypassPolicyResolution policy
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
        private ManagedSettingsBypassDisableSource currentSource;
        private String currentManagedIdentity;
        private String activeIdentity;
        private ManagedSettingsBypassPolicyResolution policy;

        /**
         * Sets the {@code currentSource} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder currentSource(ManagedSettingsBypassDisableSource value) {
            this.currentSource = value;
            return this;
        }

        /**
         * Sets the {@code currentManagedIdentity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder currentManagedIdentity(String value) {
            this.currentManagedIdentity = value;
            return this;
        }

        /**
         * Sets the {@code activeIdentity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder activeIdentity(String value) {
            this.activeIdentity = value;
            return this;
        }

        /**
         * Sets the {@code policy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policy(ManagedSettingsBypassPolicyResolution value) {
            this.policy = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ManagedSettingsResolveBypassDisableTransitionParams build() {
            return new ManagedSettingsResolveBypassDisableTransitionParams(currentSource, currentManagedIdentity, WireJson.required(activeIdentity, "activeIdentity"),
                    WireJson.required(policy, "policy"));
        }
    }
}

/**
 * The bypass-permissions state a host should hold after the resolution, and what it must do to get there.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ManagedSettingsResolveBypassDisableTransitionResult(
    /** Which layer disables bypass mode after this resolution. Omitted when none does, which is what a lifted disable looks like. */
    @JsonProperty("source") ManagedSettingsBypassDisableSource source,
    /** The account the returned `managed` source is pinned to. Store it alongside `source`; the next call needs it to decide whether an account switch lifts the disable. */
    @JsonProperty("managedIdentity") String managedIdentity,
    /** The value to store in the host's own bypass-disabled flag. Omitted means leave it exactly as it is, which is not the same as being told to store `false`. */
    @JsonProperty("setDisabledState") Boolean setDisabledState,
    /** Whether a bypass-permissions session already running must be turned off. True only when this resolution newly disables bypass mode, so a host that is already compliant is not interrupted. */
    @JsonProperty("suppressRuntimeAllowAll") Boolean suppressRuntimeAllowAll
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
        private ManagedSettingsBypassDisableSource source;
        private String managedIdentity;
        private Boolean setDisabledState;
        private Boolean suppressRuntimeAllowAll;

        /**
         * Sets the {@code source} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder source(ManagedSettingsBypassDisableSource value) {
            this.source = value;
            return this;
        }

        /**
         * Sets the {@code managedIdentity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder managedIdentity(String value) {
            this.managedIdentity = value;
            return this;
        }

        /**
         * Sets the {@code setDisabledState} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder setDisabledState(Boolean value) {
            this.setDisabledState = value;
            return this;
        }

        /**
         * Sets the {@code suppressRuntimeAllowAll} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder suppressRuntimeAllowAll(Boolean value) {
            this.suppressRuntimeAllowAll = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ManagedSettingsResolveBypassDisableTransitionResult build() {
            return new ManagedSettingsResolveBypassDisableTransitionResult(source, managedIdentity, setDisabledState, WireJson.required(suppressRuntimeAllowAll, "suppressRuntimeAllowAll"));
        }
    }
}

/**
 * The credential and environment to evaluate the device-channel sign-in pin against.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ManagedSettingsResolveDeviceForceLoginOrgsGateParams.$NullableDeserializer.class)
record ManagedSettingsResolveDeviceForceLoginOrgsGateParams(
    /** Resolve the current credential from this connection's original auth owner only when device policy enforces a pin. Refreshes membership and preserves credential-resolution diagnostics. Defaults to false, which evaluates authInfo as supplied. Cannot be combined with authInfo; requires an original auth-owner binding. */
    @JsonProperty("resolveCurrentAuth") Boolean resolveCurrentAuth,
    /** The authenticated identity to judge. Omitted when signed out, which is the case the device channel exists to serve: it can refuse a first sign-in before any credential exists. */
    @JsonProperty("authInfo") Object authInfo,
    /** The host's environment variables. Read for the variables that would make an identity's membership snapshot forgeable, so a credential whose provenance cannot be trusted is refused rather than accepted. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("environment") Object environment,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ManagedSettingsResolveDeviceForceLoginOrgsGateParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Boolean resolveCurrentAuth;
        private Object authInfo;
        private boolean $presence1;
        private Object environment;
        private boolean $presence2;

        /**
         * Sets the {@code resolveCurrentAuth} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder resolveCurrentAuth(Boolean value) {
            this.resolveCurrentAuth = value;
            return this;
        }

        /**
         * Sets the {@code authInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder authInfo(Object value) {
            this.authInfo = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code environment} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder environment(Object value) {
            this.environment = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ManagedSettingsResolveDeviceForceLoginOrgsGateParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && authInfo == null) $explicitNulls.add("authInfo");
            return new ManagedSettingsResolveDeviceForceLoginOrgsGateParams(resolveCurrentAuth, authInfo, WireJson.required(environment, "environment", $presence2), $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("authInfo") && authInfo == null) values.put("authInfo", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ManagedSettingsResolveDeviceForceLoginOrgsGateParams> {
        @Override
        public ManagedSettingsResolveDeviceForceLoginOrgsGateParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ManagedSettingsResolveDeviceForceLoginOrgsGateParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "authInfo");
            return new ManagedSettingsResolveDeviceForceLoginOrgsGateParams(WireJson.readProperty(context, tree, "resolveCurrentAuth", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "authInfo", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "environment", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * The managed-settings layers to compose into an effective policy. Every layer is optional; omitting all of them yields no effective policy.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ManagedSettingsResolveEffectiveValueParams.$NullableDeserializer.class)
record ManagedSettingsResolveEffectiveValueParams(
    /** The account's server-delivered org policy, as returned by a managed-settings fetch. Omitted before sign-in or when the fetch has not landed. */
    @JsonProperty("server") Object server,
    /** The device layer: native MDM and managed-file settings describing the machine rather than the account. */
    @JsonProperty("mdm") Object mdm,
    /** The device sandbox floor, folded into the device layer under `sandbox` before composition. */
    @JsonProperty("deviceSandboxFloor") Object deviceSandboxFloor,
    /** The policy-helper layer, an enforced channel sourced from a platform policy helper process. */
    @JsonProperty("policyHelper") Object policyHelper,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ManagedSettingsResolveEffectiveValueParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object server;
        private boolean $presence0;
        private Object mdm;
        private boolean $presence1;
        private Object deviceSandboxFloor;
        private boolean $presence2;
        private Object policyHelper;
        private boolean $presence3;

        /**
         * Sets the {@code server} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder server(Object value) {
            this.server = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code mdm} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder mdm(Object value) {
            this.mdm = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code deviceSandboxFloor} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceSandboxFloor(Object value) {
            this.deviceSandboxFloor = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code policyHelper} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelper(Object value) {
            this.policyHelper = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ManagedSettingsResolveEffectiveValueParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && server == null) $explicitNulls.add("server");
            if ($presence1 && mdm == null) $explicitNulls.add("mdm");
            if ($presence2 && deviceSandboxFloor == null) $explicitNulls.add("deviceSandboxFloor");
            if ($presence3 && policyHelper == null) $explicitNulls.add("policyHelper");
            return new ManagedSettingsResolveEffectiveValueParams(server, mdm, deviceSandboxFloor, policyHelper, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("server") && server == null) values.put("server", null);
        if ($explicitNulls.contains("mdm") && mdm == null) values.put("mdm", null);
        if ($explicitNulls.contains("deviceSandboxFloor") && deviceSandboxFloor == null) values.put("deviceSandboxFloor", null);
        if ($explicitNulls.contains("policyHelper") && policyHelper == null) values.put("policyHelper", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ManagedSettingsResolveEffectiveValueParams> {
        @Override
        public ManagedSettingsResolveEffectiveValueParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ManagedSettingsResolveEffectiveValueParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "server", "mdm", "deviceSandboxFloor", "policyHelper");
            return new ManagedSettingsResolveEffectiveValueParams(WireJson.readProperty(context, tree, "server", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "mdm", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "deviceSandboxFloor", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "policyHelper", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * The effective managed policy composed from the supplied layers.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ManagedSettingsResolveEffectiveValueResult.$NullableDeserializer.class)
record ManagedSettingsResolveEffectiveValueResult(
    /** The composed effective managed settings. Omitted when no layer sets anything, so an unmanaged host locks nothing. Carries `sandboxAdvisoryFloorDeclined: true` when an advisory server force-on was dropped because this host cannot run the sandbox. */
    @JsonProperty("settingsJson") Object settingsJson,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ManagedSettingsResolveEffectiveValueResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        public ManagedSettingsResolveEffectiveValueResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && settingsJson == null) $explicitNulls.add("settingsJson");
            return new ManagedSettingsResolveEffectiveValueResult(settingsJson, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("settingsJson") && settingsJson == null) values.put("settingsJson", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ManagedSettingsResolveEffectiveValueResult> {
        @Override
        public ManagedSettingsResolveEffectiveValueResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ManagedSettingsResolveEffectiveValueResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "settingsJson");
            return new ManagedSettingsResolveEffectiveValueResult(WireJson.readProperty(context, tree, "settingsJson", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * Inputs describing the host and account a startup policy resolution should run for. Mirrors `managedSettings.ingest`, and adds the decision of whether the resolved policy is retained for this runtime process.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ManagedSettingsResolveStartupPolicyParams.$NullableDeserializer.class)
record ManagedSettingsResolveStartupPolicyParams(
    /** Caller identity for a policy helper before session registration. Omit to keep the runtime default. This does not change clientName on managed-service requests. */
    @JsonProperty("policyHelperClientName") String policyHelperClientName,
    /** The policy-helper invocation reason. Defaults to sessionStart. */
    @JsonProperty("policyHelperReason") ManagedSettingsPolicyHelperReason policyHelperReason,
    /** Whether to run ingestion. Omit or set false to return an empty result without discovering or fetching policy. */
    @JsonProperty("selfFetch") Boolean selfFetch,
    /** The authenticated identity to resolve policy for. Omitted before sign-in, in which case no server layer is fetched and the sign-in pin is evaluated against no credential. */
    @JsonProperty("authInfo") Object authInfo,
    /** The environment variable selected by the host for explicit-token authentication. Its value comes from this request's environment; session credentials keep their owner. */
    @JsonProperty("authTokenEnvVar") String authTokenEnvVar,
    /** The session whose credential store, working directory and client kind the resolution should use. Omit it when no session exists yet and the process-wide store applies. A resolution whose session names a credential other than `authInfo` is returned but not retained, so a stale sign-in cannot apply policy for an account that has already been switched away from. */
    @JsonProperty("sessionId") String sessionId,
    /** A device layer supplied by the host instead of discovered from the machine. Pair it with `hasDeviceResponse` so an explicit absence is distinguishable from an omitted override. */
    @JsonProperty("deviceResponse") Object deviceResponse,
    /** Whether `deviceResponse` is an override at all. True with a null `deviceResponse` asserts the device layer is empty; false discovers it from the machine. */
    @JsonProperty("hasDeviceResponse") Boolean hasDeviceResponse,
    /** Whether to ignore a cached server policy when reading, forcing the resolution to come from a live fetch. */
    @JsonProperty("bypassCacheRead") Boolean bypassCacheRead,
    /** How this resolution may use the on-disk server-policy cache. Defaults to the runtime's own policy when omitted. Rejected when combined with `bypassCacheRead`, because the two express the same decision and accepting both would leave the caller unsure which one the runtime honored. */
    @JsonProperty("serverPolicyCacheMode") ManagedSettingsServerPolicyCacheMode serverPolicyCacheMode,
    /** Whether a configured platform policy helper may be run to produce an enforced helper layer. */
    @JsonProperty("policyHelperEnabled") Boolean policyHelperEnabled,
    /** Directory the policy helper runs in when this resolution is not owned by a registered session. A host resolving policy before its session exists must pass this, or a directory-sensitive helper judges the wrong repository. */
    @JsonProperty("policyHelperWorkingDirectory") String policyHelperWorkingDirectory,
    /** User agent to send with the policy fetch. */
    @JsonProperty("userAgent") String userAgent,
    /** Name of the embedding client, reported to the managed-settings service as `client_id` so it can refuse to deliver a policy this client is too old to enforce. */
    @JsonProperty("clientName") String clientName,
    /** The host's environment variables, read for cache location, policy overrides, and the variables that would make a membership snapshot forgeable. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("environment") Object environment,
    /** The host's platform, in Node's `process.platform` spelling, used to locate platform-specific cache and policy paths. */
    @JsonProperty("platform") String platform,
    /** The host's home directory, used to resolve cache and managed-file locations. */
    @JsonProperty("homeDirectory") String homeDirectory,
    /** Whether to retain the resolved policy as this runtime process's startup policy, so later work in the process enforces it. Set false to resolve without side effects, which is what a protocol host wants before session creation: its sessions apply the complete policy through the normal lifecycle, and retaining here would let a readiness credential affect unrelated sessions. The returned verdict is identical either way — this decides only whether the process keeps it. */
    @JsonProperty("retainAndApply") Boolean retainAndApply,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ManagedSettingsResolveStartupPolicyParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String policyHelperClientName;
        private ManagedSettingsPolicyHelperReason policyHelperReason;
        private Boolean selfFetch;
        private Object authInfo;
        private boolean $presence3;
        private String authTokenEnvVar;
        private String sessionId;
        private Object deviceResponse;
        private boolean $presence6;
        private Boolean hasDeviceResponse;
        private Boolean bypassCacheRead;
        private ManagedSettingsServerPolicyCacheMode serverPolicyCacheMode;
        private Boolean policyHelperEnabled;
        private String policyHelperWorkingDirectory;
        private String userAgent;
        private String clientName;
        private Object environment;
        private boolean $presence14;
        private String platform;
        private String homeDirectory;
        private Boolean retainAndApply;

        /**
         * Sets the {@code policyHelperClientName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperClientName(String value) {
            this.policyHelperClientName = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperReason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperReason(ManagedSettingsPolicyHelperReason value) {
            this.policyHelperReason = value;
            return this;
        }

        /**
         * Sets the {@code selfFetch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder selfFetch(Boolean value) {
            this.selfFetch = value;
            return this;
        }

        /**
         * Sets the {@code authInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder authInfo(Object value) {
            this.authInfo = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code authTokenEnvVar} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder authTokenEnvVar(String value) {
            this.authTokenEnvVar = value;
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
         * Sets the {@code deviceResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceResponse(Object value) {
            this.deviceResponse = value;
            this.$presence6 = true;
            return this;
        }

        /**
         * Sets the {@code hasDeviceResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasDeviceResponse(Boolean value) {
            this.hasDeviceResponse = value;
            return this;
        }

        /**
         * Sets the {@code bypassCacheRead} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder bypassCacheRead(Boolean value) {
            this.bypassCacheRead = value;
            return this;
        }

        /**
         * Sets the {@code serverPolicyCacheMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverPolicyCacheMode(ManagedSettingsServerPolicyCacheMode value) {
            this.serverPolicyCacheMode = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperEnabled(Boolean value) {
            this.policyHelperEnabled = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperWorkingDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperWorkingDirectory(String value) {
            this.policyHelperWorkingDirectory = value;
            return this;
        }

        /**
         * Sets the {@code userAgent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder userAgent(String value) {
            this.userAgent = value;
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
         * Sets the {@code environment} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder environment(Object value) {
            this.environment = value;
            this.$presence14 = true;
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
         * Sets the {@code retainAndApply} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder retainAndApply(Boolean value) {
            this.retainAndApply = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ManagedSettingsResolveStartupPolicyParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && authInfo == null) $explicitNulls.add("authInfo");
            if ($presence6 && deviceResponse == null) $explicitNulls.add("deviceResponse");
            return new ManagedSettingsResolveStartupPolicyParams(policyHelperClientName, policyHelperReason, selfFetch, authInfo, authTokenEnvVar, sessionId, deviceResponse, hasDeviceResponse,
                    bypassCacheRead, serverPolicyCacheMode, policyHelperEnabled, policyHelperWorkingDirectory, WireJson.required(userAgent, "userAgent"), clientName,
                    WireJson.required(environment, "environment", $presence14), WireJson.required(platform, "platform"), WireJson.required(homeDirectory, "homeDirectory"),
                    WireJson.required(retainAndApply, "retainAndApply"), $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("authInfo") && authInfo == null) values.put("authInfo", null);
        if ($explicitNulls.contains("deviceResponse") && deviceResponse == null) values.put("deviceResponse", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ManagedSettingsResolveStartupPolicyParams> {
        @Override
        public ManagedSettingsResolveStartupPolicyParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ManagedSettingsResolveStartupPolicyParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "authInfo", "deviceResponse");
            return new ManagedSettingsResolveStartupPolicyParams(WireJson.readProperty(context, tree, "policyHelperClientName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "policyHelperReason", new com.fasterxml.jackson.core.type.TypeReference<ManagedSettingsPolicyHelperReason>() {}), WireJson.readProperty(context, tree, "selfFetch", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "authInfo", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "authTokenEnvVar", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "deviceResponse", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "hasDeviceResponse", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "bypassCacheRead", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "serverPolicyCacheMode", new com.fasterxml.jackson.core.type.TypeReference<ManagedSettingsServerPolicyCacheMode>() {}), WireJson.readProperty(context, tree, "policyHelperEnabled", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "policyHelperWorkingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "userAgent", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "clientName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "environment", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "platform", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "homeDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "retainAndApply", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}

/**
 * The startup policy a resolution composed, the per-layer outcome flags a host needs to decide how much to trust it, and the enterprise sign-in verdict for the credential it ran against. The flags are reported rather than folded into the settings because a host must distinguish an unmanaged device from a managed device whose policy could not be confirmed, and apply its fail-closed gates in the second case.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ManagedSettingsResolveStartupPolicyResult.$NullableDeserializer.class)
record ManagedSettingsResolveStartupPolicyResult(
    /** How the current runtime resolved the server layer. */
    @JsonProperty("serverResolution") ManagedSettingsServerPolicyResolution serverResolution,
    /** Advisory minimum client version from a successful server response. */
    @JsonProperty("clientUpdateRequested") String clientUpdateRequested,
    /** The account's server-delivered policy, when one was resolved. */
    @JsonProperty("serverResponse") Object serverResponse,
    /** The device layer discovered from the machine, when one exists. */
    @JsonProperty("deviceResponse") Object deviceResponse,
    /** The sandbox floor contributed by the device layer. */
    @JsonProperty("deviceSandboxFloor") Object deviceSandboxFloor,
    /** The resolved device-only sandbox floor, including any fail-closed floor synthesized when a device policy source was observed but could not be read or had a malformed sandbox key. */
    @JsonProperty("deviceEffectiveSandboxFloor") Object deviceEffectiveSandboxFloor,
    /** True when deviceEffectiveSandboxFloor forces the sandbox on only because device policy could not be confirmed. */
    @JsonProperty("deviceSandboxEnabledByUndeterminedPolicy") Boolean deviceSandboxEnabledByUndeterminedPolicy,
    /** The layer produced by the platform policy helper, when one ran. */
    @JsonProperty("policyHelperResponse") Object policyHelperResponse,
    /** The server fetch failed and no cached entry stood in for it, so the server layer is unconfirmed and fail-closed gates apply. */
    @JsonProperty("serverFetchFailed") Boolean serverFetchFailed,
    /** The device layer could not be read, so it is unconfirmed rather than known-absent. */
    @JsonProperty("deviceLoadFailed") Boolean deviceLoadFailed,
    /** The policy helper was configured but could not be run, or its output could not be read. */
    @JsonProperty("policyHelperLoadFailed") Boolean policyHelperLoadFailed,
    /** Structured latest Policy Helper failure for this startup resolution, when one occurred. */
    @JsonProperty("policyHelperFailure") PolicyHelperFailure policyHelperFailure,
    /** Warnings the Policy Helper reported with a successful result in this startup resolution. Omitted when it reported none. */
    @JsonProperty("policyHelperDiagnostics") List<PolicyHelperDiagnostic> policyHelperDiagnostics,
    /** Telemetry describing which layers answered and how, for the host to report alongside its own startup events. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("telemetry") Object telemetry,
    /** The effective sandbox floor composed across every layer, which a host must apply rather than its own default. */
    @JsonProperty("sandboxFloor") Object sandboxFloor,
    /** Some layer of the policy could not be confirmed, so its absence must not be read as permission. Folds in a failed server fetch as well as an unreadable device layer. */
    @JsonProperty("policyUndetermined") Boolean policyUndetermined,
    /** The permissions layer specifically could not be confirmed, so permission gates apply their fail-closed posture. */
    @JsonProperty("permissionPolicyUndetermined") Boolean permissionPolicyUndetermined,
    /** A managed policy is known to apply to this host, from a discovered source or a resolved document. */
    @JsonProperty("managedPolicyPresent") Boolean managedPolicyPresent,
    /** The sandbox was enabled because policy could not be confirmed rather than because an administrator asked for it. Lets a host explain a sandbox the user did not configure. */
    @JsonProperty("sandboxEnabledByUndeterminedPolicy") Boolean sandboxEnabledByUndeterminedPolicy,
    /** The enterprise sign-in verdict for the credential this resolution ran against, evaluated over the effective policy so a server-delivered pin is honored alongside a device one. Computed on every resolution, including one that was not retained, so a host that declines to apply policy still cannot proceed past a pin. */
    @JsonProperty("forceLoginOrgs") ForceLoginOrgsDecision forceLoginOrgs,
    /** The server refused to deliver a policy because this client is too old to enforce it, carrying the user-facing sentence describing the refusal. No retry will help; the remedy is a client update. */
    @JsonProperty("clientUpdateRequired") String clientUpdateRequired,
    /** Warnings raised while resolving, in the order they occurred. */
    @JsonProperty("warnings") List<String> warnings,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ManagedSettingsResolveStartupPolicyResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private ManagedSettingsServerPolicyResolution serverResolution;
        private String clientUpdateRequested;
        private Object serverResponse;
        private boolean $presence2;
        private Object deviceResponse;
        private boolean $presence3;
        private Object deviceSandboxFloor;
        private boolean $presence4;
        private Object deviceEffectiveSandboxFloor;
        private boolean $presence5;
        private Boolean deviceSandboxEnabledByUndeterminedPolicy;
        private Object policyHelperResponse;
        private boolean $presence7;
        private Boolean serverFetchFailed;
        private Boolean deviceLoadFailed;
        private Boolean policyHelperLoadFailed;
        private PolicyHelperFailure policyHelperFailure;
        private List<PolicyHelperDiagnostic> policyHelperDiagnostics;
        private Object telemetry;
        private boolean $presence13;
        private Object sandboxFloor;
        private boolean $presence14;
        private Boolean policyUndetermined;
        private Boolean permissionPolicyUndetermined;
        private Boolean managedPolicyPresent;
        private Boolean sandboxEnabledByUndeterminedPolicy;
        private ForceLoginOrgsDecision forceLoginOrgs;
        private String clientUpdateRequired;
        private List<String> warnings;

        /**
         * Sets the {@code serverResolution} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverResolution(ManagedSettingsServerPolicyResolution value) {
            this.serverResolution = value;
            return this;
        }

        /**
         * Sets the {@code clientUpdateRequested} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientUpdateRequested(String value) {
            this.clientUpdateRequested = value;
            return this;
        }

        /**
         * Sets the {@code serverResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverResponse(Object value) {
            this.serverResponse = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code deviceResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceResponse(Object value) {
            this.deviceResponse = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code deviceSandboxFloor} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceSandboxFloor(Object value) {
            this.deviceSandboxFloor = value;
            this.$presence4 = true;
            return this;
        }

        /**
         * Sets the {@code deviceEffectiveSandboxFloor} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceEffectiveSandboxFloor(Object value) {
            this.deviceEffectiveSandboxFloor = value;
            this.$presence5 = true;
            return this;
        }

        /**
         * Sets the {@code deviceSandboxEnabledByUndeterminedPolicy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceSandboxEnabledByUndeterminedPolicy(Boolean value) {
            this.deviceSandboxEnabledByUndeterminedPolicy = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperResponse(Object value) {
            this.policyHelperResponse = value;
            this.$presence7 = true;
            return this;
        }

        /**
         * Sets the {@code serverFetchFailed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverFetchFailed(Boolean value) {
            this.serverFetchFailed = value;
            return this;
        }

        /**
         * Sets the {@code deviceLoadFailed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceLoadFailed(Boolean value) {
            this.deviceLoadFailed = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperLoadFailed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperLoadFailed(Boolean value) {
            this.policyHelperLoadFailed = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperFailure} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperFailure(PolicyHelperFailure value) {
            this.policyHelperFailure = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperDiagnostics} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperDiagnostics(List<PolicyHelperDiagnostic> value) {
            this.policyHelperDiagnostics = value;
            return this;
        }

        /**
         * Sets the {@code telemetry} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder telemetry(Object value) {
            this.telemetry = value;
            this.$presence13 = true;
            return this;
        }

        /**
         * Sets the {@code sandboxFloor} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sandboxFloor(Object value) {
            this.sandboxFloor = value;
            this.$presence14 = true;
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
         * Sets the {@code permissionPolicyUndetermined} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder permissionPolicyUndetermined(Boolean value) {
            this.permissionPolicyUndetermined = value;
            return this;
        }

        /**
         * Sets the {@code managedPolicyPresent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder managedPolicyPresent(Boolean value) {
            this.managedPolicyPresent = value;
            return this;
        }

        /**
         * Sets the {@code sandboxEnabledByUndeterminedPolicy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sandboxEnabledByUndeterminedPolicy(Boolean value) {
            this.sandboxEnabledByUndeterminedPolicy = value;
            return this;
        }

        /**
         * Sets the {@code forceLoginOrgs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder forceLoginOrgs(ForceLoginOrgsDecision value) {
            this.forceLoginOrgs = value;
            return this;
        }

        /**
         * Sets the {@code clientUpdateRequired} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientUpdateRequired(String value) {
            this.clientUpdateRequired = value;
            return this;
        }

        /**
         * Sets the {@code warnings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder warnings(List<String> value) {
            this.warnings = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ManagedSettingsResolveStartupPolicyResult build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && serverResponse == null) $explicitNulls.add("serverResponse");
            if ($presence3 && deviceResponse == null) $explicitNulls.add("deviceResponse");
            if ($presence4 && deviceSandboxFloor == null) $explicitNulls.add("deviceSandboxFloor");
            if ($presence5 && deviceEffectiveSandboxFloor == null) $explicitNulls.add("deviceEffectiveSandboxFloor");
            if ($presence7 && policyHelperResponse == null) $explicitNulls.add("policyHelperResponse");
            if ($presence14 && sandboxFloor == null) $explicitNulls.add("sandboxFloor");
            return new ManagedSettingsResolveStartupPolicyResult(WireJson.required(serverResolution, "serverResolution"), clientUpdateRequested, serverResponse, deviceResponse, deviceSandboxFloor,
                    deviceEffectiveSandboxFloor, deviceSandboxEnabledByUndeterminedPolicy, policyHelperResponse, WireJson.required(serverFetchFailed, "serverFetchFailed"),
                    WireJson.required(deviceLoadFailed, "deviceLoadFailed"), WireJson.required(policyHelperLoadFailed, "policyHelperLoadFailed"), policyHelperFailure, policyHelperDiagnostics,
                    WireJson.required(telemetry, "telemetry", $presence13), sandboxFloor, WireJson.required(policyUndetermined, "policyUndetermined"),
                    WireJson.required(permissionPolicyUndetermined, "permissionPolicyUndetermined"), WireJson.required(managedPolicyPresent, "managedPolicyPresent"),
                    WireJson.required(sandboxEnabledByUndeterminedPolicy, "sandboxEnabledByUndeterminedPolicy"), WireJson.required(forceLoginOrgs, "forceLoginOrgs"), clientUpdateRequired,
                    WireJson.required(warnings, "warnings"), $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("serverResponse") && serverResponse == null) values.put("serverResponse", null);
        if ($explicitNulls.contains("deviceResponse") && deviceResponse == null) values.put("deviceResponse", null);
        if ($explicitNulls.contains("deviceSandboxFloor") && deviceSandboxFloor == null) values.put("deviceSandboxFloor", null);
        if ($explicitNulls.contains("deviceEffectiveSandboxFloor") && deviceEffectiveSandboxFloor == null) values.put("deviceEffectiveSandboxFloor", null);
        if ($explicitNulls.contains("policyHelperResponse") && policyHelperResponse == null) values.put("policyHelperResponse", null);
        if ($explicitNulls.contains("sandboxFloor") && sandboxFloor == null) values.put("sandboxFloor", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ManagedSettingsResolveStartupPolicyResult> {
        @Override
        public ManagedSettingsResolveStartupPolicyResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ManagedSettingsResolveStartupPolicyResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "serverResponse", "deviceResponse", "deviceSandboxFloor", "deviceEffectiveSandboxFloor", "policyHelperResponse", "sandboxFloor");
            return new ManagedSettingsResolveStartupPolicyResult(WireJson.readProperty(context, tree, "serverResolution", new com.fasterxml.jackson.core.type.TypeReference<ManagedSettingsServerPolicyResolution>() {}), WireJson.readProperty(context, tree, "clientUpdateRequested", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "serverResponse", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "deviceResponse", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "deviceSandboxFloor", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "deviceEffectiveSandboxFloor", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "deviceSandboxEnabledByUndeterminedPolicy", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "policyHelperResponse", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "serverFetchFailed", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "deviceLoadFailed", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "policyHelperLoadFailed", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "policyHelperFailure", new com.fasterxml.jackson.core.type.TypeReference<PolicyHelperFailure>() {}), WireJson.readProperty(context, tree, "policyHelperDiagnostics", new com.fasterxml.jackson.core.type.TypeReference<List<PolicyHelperDiagnostic>>() {}), WireJson.readProperty(context, tree, "telemetry", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "sandboxFloor", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "policyUndetermined", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "permissionPolicyUndetermined", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "managedPolicyPresent", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "sandboxEnabledByUndeterminedPolicy", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "forceLoginOrgs", new com.fasterxml.jackson.core.type.TypeReference<ForceLoginOrgsDecision>() {}), WireJson.readProperty(context, tree, "clientUpdateRequired", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "warnings", new com.fasterxml.jackson.core.type.TypeReference<List<String>>() {}), $explicitNulls);
        }
    }
}

/**
 * The managed layers to retain as this process's startup policy, with the outcome of fetching each one.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ManagedSettingsRetainPolicyParams.$NullableDeserializer.class)
record ManagedSettingsRetainPolicyParams(
    /** The resolved server policy. A known source can lack a response after a forced-refresh failure. */
    @JsonProperty("serverResponse") Object serverResponse,
    /** The device/MDM policy layer. */
    @JsonProperty("deviceResponse") Object deviceResponse,
    /** Sandbox floor declared by the device layer, carried separately so a document that failed validation can still raise the floor. */
    @JsonProperty("deviceSandboxFloor") Object deviceSandboxFloor,
    /** Whether a device policy source demonstrably exists. This, not a read error, is the evidence a device is managed, so a fail-closed policy gates on it. */
    @JsonProperty("deviceSourceFound") Boolean deviceSourceFound,
    /** Whether any managed policy source exists, independently of fetch failures. */
    @JsonProperty("managedPolicyPresent") Boolean managedPolicyPresent,
    /** Whether the server policy source exists, even when its response is unavailable. */
    @JsonProperty("serverSourceFound") Boolean serverSourceFound,
    /** Whether a required fresh server-policy confirmation failed. */
    @JsonProperty("serverForcedRefreshFailure") Boolean serverForcedRefreshFailure,
    /** Preserve the retained server layer during a device-only resolution. */
    @JsonProperty("preserveServerState") Boolean preserveServerState,
    /** Whether the device sandbox intent is unreadable independently of its other settings. */
    @JsonProperty("deviceSandboxUndetermined") Boolean deviceSandboxUndetermined,
    /** Whether the shared sandbox policy is undetermined. Diagnostic errors alone do not imply this flag. */
    @JsonProperty("sandboxFloorUndetermined") Boolean sandboxFloorUndetermined,
    /** Whether permission policy is undetermined. Sandbox-only uncertainty does not imply this flag. */
    @JsonProperty("permissionPolicyUndetermined") Boolean permissionPolicyUndetermined,
    /** Whether uncertainty alone enabled the shared sandbox floor. */
    @JsonProperty("sandboxEnabledByUndeterminedPolicy") Boolean sandboxEnabledByUndeterminedPolicy,
    /** Shared server/device sandbox floor, excluding session-local helper policy. */
    @JsonProperty("sharedSandboxFloor") Object sharedSandboxFloor,
    /** Whether the server fetch failed. Report it honestly: true keeps the already-retained server layer rather than replacing it with an absent one. */
    @JsonProperty("serverFetchFailed") Boolean serverFetchFailed,
    /** Whether the device load failed. Report it honestly, for the same reason as `serverFetchFailed`. */
    @JsonProperty("deviceLoadFailed") Boolean deviceLoadFailed,
    /** The policy helper's response: the third managed layer that a process owning its startup policy resolves. It is retained with the other two so that every ambient read in this process, including the mutation guards and the governed marketplace allowlist that the `plugins.*` handlers derive, sees the whole policy the process fetched. A session-owning process omits it, because it resolves a helper per session against that session's working directory. */
    @JsonProperty("policyHelperResponse") Object policyHelperResponse,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ManagedSettingsRetainPolicyParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object serverResponse;
        private boolean $presence0;
        private Object deviceResponse;
        private boolean $presence1;
        private Object deviceSandboxFloor;
        private boolean $presence2;
        private Boolean deviceSourceFound;
        private Boolean managedPolicyPresent;
        private Boolean serverSourceFound;
        private Boolean serverForcedRefreshFailure;
        private Boolean preserveServerState;
        private Boolean deviceSandboxUndetermined;
        private Boolean sandboxFloorUndetermined;
        private Boolean permissionPolicyUndetermined;
        private Boolean sandboxEnabledByUndeterminedPolicy;
        private Object sharedSandboxFloor;
        private boolean $presence12;
        private Boolean serverFetchFailed;
        private Boolean deviceLoadFailed;
        private Object policyHelperResponse;
        private boolean $presence15;

        /**
         * Sets the {@code serverResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverResponse(Object value) {
            this.serverResponse = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code deviceResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceResponse(Object value) {
            this.deviceResponse = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code deviceSandboxFloor} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceSandboxFloor(Object value) {
            this.deviceSandboxFloor = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code deviceSourceFound} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceSourceFound(Boolean value) {
            this.deviceSourceFound = value;
            return this;
        }

        /**
         * Sets the {@code managedPolicyPresent} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder managedPolicyPresent(Boolean value) {
            this.managedPolicyPresent = value;
            return this;
        }

        /**
         * Sets the {@code serverSourceFound} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverSourceFound(Boolean value) {
            this.serverSourceFound = value;
            return this;
        }

        /**
         * Sets the {@code serverForcedRefreshFailure} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverForcedRefreshFailure(Boolean value) {
            this.serverForcedRefreshFailure = value;
            return this;
        }

        /**
         * Sets the {@code preserveServerState} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder preserveServerState(Boolean value) {
            this.preserveServerState = value;
            return this;
        }

        /**
         * Sets the {@code deviceSandboxUndetermined} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceSandboxUndetermined(Boolean value) {
            this.deviceSandboxUndetermined = value;
            return this;
        }

        /**
         * Sets the {@code sandboxFloorUndetermined} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sandboxFloorUndetermined(Boolean value) {
            this.sandboxFloorUndetermined = value;
            return this;
        }

        /**
         * Sets the {@code permissionPolicyUndetermined} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder permissionPolicyUndetermined(Boolean value) {
            this.permissionPolicyUndetermined = value;
            return this;
        }

        /**
         * Sets the {@code sandboxEnabledByUndeterminedPolicy} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sandboxEnabledByUndeterminedPolicy(Boolean value) {
            this.sandboxEnabledByUndeterminedPolicy = value;
            return this;
        }

        /**
         * Sets the {@code sharedSandboxFloor} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sharedSandboxFloor(Object value) {
            this.sharedSandboxFloor = value;
            this.$presence12 = true;
            return this;
        }

        /**
         * Sets the {@code serverFetchFailed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serverFetchFailed(Boolean value) {
            this.serverFetchFailed = value;
            return this;
        }

        /**
         * Sets the {@code deviceLoadFailed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deviceLoadFailed(Boolean value) {
            this.deviceLoadFailed = value;
            return this;
        }

        /**
         * Sets the {@code policyHelperResponse} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder policyHelperResponse(Object value) {
            this.policyHelperResponse = value;
            this.$presence15 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ManagedSettingsRetainPolicyParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && serverResponse == null) $explicitNulls.add("serverResponse");
            if ($presence1 && deviceResponse == null) $explicitNulls.add("deviceResponse");
            if ($presence2 && deviceSandboxFloor == null) $explicitNulls.add("deviceSandboxFloor");
            if ($presence12 && sharedSandboxFloor == null) $explicitNulls.add("sharedSandboxFloor");
            if ($presence15 && policyHelperResponse == null) $explicitNulls.add("policyHelperResponse");
            return new ManagedSettingsRetainPolicyParams(serverResponse, deviceResponse, deviceSandboxFloor, WireJson.required(deviceSourceFound, "deviceSourceFound"),
                    WireJson.required(managedPolicyPresent, "managedPolicyPresent"), WireJson.required(serverSourceFound, "serverSourceFound"),
                    WireJson.required(serverForcedRefreshFailure, "serverForcedRefreshFailure"), WireJson.required(preserveServerState, "preserveServerState"),
                    WireJson.required(deviceSandboxUndetermined, "deviceSandboxUndetermined"), WireJson.required(sandboxFloorUndetermined, "sandboxFloorUndetermined"),
                    WireJson.required(permissionPolicyUndetermined, "permissionPolicyUndetermined"), WireJson.required(sandboxEnabledByUndeterminedPolicy, "sandboxEnabledByUndeterminedPolicy"),
                    sharedSandboxFloor, WireJson.required(serverFetchFailed, "serverFetchFailed"), WireJson.required(deviceLoadFailed, "deviceLoadFailed"), policyHelperResponse, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("serverResponse") && serverResponse == null) values.put("serverResponse", null);
        if ($explicitNulls.contains("deviceResponse") && deviceResponse == null) values.put("deviceResponse", null);
        if ($explicitNulls.contains("deviceSandboxFloor") && deviceSandboxFloor == null) values.put("deviceSandboxFloor", null);
        if ($explicitNulls.contains("sharedSandboxFloor") && sharedSandboxFloor == null) values.put("sharedSandboxFloor", null);
        if ($explicitNulls.contains("policyHelperResponse") && policyHelperResponse == null) values.put("policyHelperResponse", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ManagedSettingsRetainPolicyParams> {
        @Override
        public ManagedSettingsRetainPolicyParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ManagedSettingsRetainPolicyParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "serverResponse", "deviceResponse", "deviceSandboxFloor", "sharedSandboxFloor", "policyHelperResponse");
            return new ManagedSettingsRetainPolicyParams(WireJson.readProperty(context, tree, "serverResponse", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "deviceResponse", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "deviceSandboxFloor", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "deviceSourceFound", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "managedPolicyPresent", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "serverSourceFound", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "serverForcedRefreshFailure", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "preserveServerState", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "deviceSandboxUndetermined", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "sandboxFloorUndetermined", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "permissionPolicyUndetermined", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "sandboxEnabledByUndeterminedPolicy", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "sharedSandboxFloor", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "serverFetchFailed", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "deviceLoadFailed", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "policyHelperResponse", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * How an ingestion may use the on-disk server-policy cache.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ManagedSettingsServerPolicyCacheMode {
    /** The {@code preferFresh} variant. */
    PREFERFRESH("preferFresh"),
    /** The {@code cacheOnly} variant. */
    CACHEONLY("cacheOnly"),
    /** The {@code fallbackOnly} variant. */
    FALLBACKONLY("fallbackOnly"),
    /** The {@code disabled} variant. */
    DISABLED("disabled");

    private final String value;
    ManagedSettingsServerPolicyCacheMode(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ManagedSettingsServerPolicyCacheMode fromValue(String value) {
        return WireJson.enumValue(values(), ManagedSettingsServerPolicyCacheMode::getValue, value, "ManagedSettingsServerPolicyCacheMode");
    }
}

/**
 * How the server layer of an ingestion was resolved.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ManagedSettingsServerPolicyResolution {
    /** The {@code live} variant. */
    LIVE("live"),
    /** The {@code freshCache} variant. */
    FRESHCACHE("freshCache"),
    /** The {@code cacheMiss} variant. */
    CACHEMISS("cacheMiss"),
    /** The {@code fallbackCache} variant. */
    FALLBACKCACHE("fallbackCache"),
    /** The {@code failOpen} variant. */
    FAILOPEN("failOpen"),
    /** The {@code failClosed} variant. */
    FAILCLOSED("failClosed"),
    /** The {@code skippedNoToken} variant. */
    SKIPPEDNOTOKEN("skippedNoToken");

    private final String value;
    ManagedSettingsServerPolicyResolution(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ManagedSettingsServerPolicyResolution fromValue(String value) {
        return WireJson.enumValue(values(), ManagedSettingsServerPolicyResolution::getValue, value, "ManagedSettingsServerPolicyResolution");
    }
}
