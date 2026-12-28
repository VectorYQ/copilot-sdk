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
 * API methods for the {@code permissions} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerPermissionsApi {

    private final RpcCaller caller;

    /** API methods for the {@code permissions.extensionApprovals} sub-namespace. */
    public final ServerPermissionsExtensionApprovalsApi extensionApprovals;
    /** API methods for the {@code permissions.locations} sub-namespace. */
    final ServerPermissionsLocationsApi locations;
    /** API methods for the {@code permissions.folderTrust} sub-namespace. */
    public final ServerPermissionsFolderTrustApi folderTrust;

    /** @param caller the RPC transport function */
    ServerPermissionsApi(RpcCaller caller) {
        this.caller = caller;
        this.extensionApprovals = new ServerPermissionsExtensionApprovalsApi(caller);
        this.locations = new ServerPermissionsLocationsApi(caller);
        this.folderTrust = new ServerPermissionsFolderTrustApi(caller);
    }

    /**
     * Interprets a verbatim managed `permissions` slice into the three policy questions a host asks before granting elevated permissions: whether bypass-permissions mode is forbidden, whether a policy exists that this build could not determine, and whether the layer supplies permission rules the session must enforce. An absent or empty slice means no managed policy applies. The runtime and its permission service share one policy type, so a new managed permission setting is interpreted in exactly one place; a host that reimplements the reading would silently diverge the first time that set grows. Hosts must fail closed on an undetermined policy rather than treating it as permission granted.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<PermissionsEvaluateManagedPolicyResult> evaluateManagedPolicy(PermissionsEvaluateManagedPolicyParams params) {
        return caller.invoke("permissions.evaluateManagedPolicy", params, PermissionsEvaluateManagedPolicyResult.class);
    }

}

/**
 * Managed policy to interpret, supplied as either a legacy permissions slice or full settings. The two inputs are mutually exclusive.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = PermissionsEvaluateManagedPolicyParams.$NullableDeserializer.class)
record PermissionsEvaluateManagedPolicyParams(
    /** Legacy permissions-only input: the `permissions` object from a managed settings layer, for example `{"disableBypassPermissionsMode":"disable"}`. Mutually exclusive with settings. Omitted or null means no permissions-only policy applies. */
    @JsonProperty("permissions") Object permissions,
    /** Full managed settings object, including root permissions and sandbox.permissions, used to evaluate default and sandboxed bypass restrictions together. Mutually exclusive with permissions. Omit both inputs when no managed policy applies. */
    @JsonProperty("settings") Object settings,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    PermissionsEvaluateManagedPolicyParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object permissions;
        private boolean $presence0;
        private Object settings;
        private boolean $presence1;

        /**
         * Sets the {@code permissions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder permissions(Object value) {
            this.permissions = value;
            this.$presence0 = true;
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
        public PermissionsEvaluateManagedPolicyParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && permissions == null) $explicitNulls.add("permissions");
            if ($presence1 && settings == null) $explicitNulls.add("settings");
            return new PermissionsEvaluateManagedPolicyParams(permissions, settings, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("permissions") && permissions == null) values.put("permissions", null);
        if ($explicitNulls.contains("settings") && settings == null) values.put("settings", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<PermissionsEvaluateManagedPolicyParams> {
        @Override
        public PermissionsEvaluateManagedPolicyParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, PermissionsEvaluateManagedPolicyParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "permissions", "settings");
            return new PermissionsEvaluateManagedPolicyParams(WireJson.readProperty(context, tree, "permissions", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "settings", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * The policy questions a host asks before granting elevated permissions.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record PermissionsEvaluateManagedPolicyResult(
    /** True when managed policy blocks bypass-permissions mode in both sandboxed and unsandboxed contexts. A false result does not authorize bypass or establish that a sandbox is available. */
    @JsonProperty("bypassPermissionsDisabled") Boolean bypassPermissionsDisabled,
    /** True when a managed policy exists but this build could not determine its meaning. Hosts fail closed on it rather than assuming permission was granted. */
    @JsonProperty("policyUndetermined") Boolean policyUndetermined,
    /** True when the managed layer supplies permission rules that the session must enforce. */
    @JsonProperty("permissionRulesActive") Boolean permissionRulesActive,
    /** True when managed policy forbids assisted permissions mode, so hosts must not start or switch to it. Omitted by runtimes that predate the field. */
    @JsonProperty("assistedPermissionsDisabled") Boolean assistedPermissionsDisabled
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
        private Boolean bypassPermissionsDisabled;
        private Boolean policyUndetermined;
        private Boolean permissionRulesActive;
        private Boolean assistedPermissionsDisabled;

        /**
         * Sets the {@code bypassPermissionsDisabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder bypassPermissionsDisabled(Boolean value) {
            this.bypassPermissionsDisabled = value;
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
         * Sets the {@code permissionRulesActive} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder permissionRulesActive(Boolean value) {
            this.permissionRulesActive = value;
            return this;
        }

        /**
         * Sets the {@code assistedPermissionsDisabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder assistedPermissionsDisabled(Boolean value) {
            this.assistedPermissionsDisabled = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public PermissionsEvaluateManagedPolicyResult build() {
            return new PermissionsEvaluateManagedPolicyResult(WireJson.required(bypassPermissionsDisabled, "bypassPermissionsDisabled"), WireJson.required(policyUndetermined, "policyUndetermined"),
                    WireJson.required(permissionRulesActive, "permissionRulesActive"), assistedPermissionsDisabled);
        }
    }
}
