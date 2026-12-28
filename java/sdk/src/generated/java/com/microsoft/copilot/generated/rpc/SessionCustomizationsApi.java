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
 * API methods for the {@code customizations} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class SessionCustomizationsApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionCustomizationsApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Reads current enterprise restrictions on this session's customization surfaces without fetching policy or changing the session. Clients can use this advisory snapshot for their controls; the runtime independently enforces policy when customizations load.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CustomizationPolicy> getPolicy() {
        return caller.invoke("session.customizations.getPolicy", java.util.Map.of("sessionId", this.sessionId), CustomizationPolicy.class);
    }

    /**
     * For local sessions, reconciles repository context and discovered instructions, plugins, skills, agents, hooks, MCP servers, and extensions after files appear or change under the working directory. Independent component failures are returned in outcomes and errors; a rejected call can have partially applied earlier steps. Remote sessions must reload on their agent host instead. The model-facing context is rebuilt on the next turn.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<CustomizationsReloadResult> reload() {
        return caller.invoke("session.customizations.reload", java.util.Map.of("sessionId", this.sessionId), CustomizationsReloadResult.class);
    }

}

/**
 * Current enterprise restrictions on session customizations. Malformed managed policy fails closed. MCP also remains restricted while its policy is pending; other surfaces reflect resolved policy.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record CustomizationPolicy(
    /** Surfaces whose user and workspace customizations are blocked: skills, agents, hooks, mcp, or extensions. */
    @JsonProperty("lockedSurfaces") List<String> lockedSurfaces,
    /** Whether only managed MCP servers are eligible. */
    @JsonProperty("allowManagedMcpServersOnly") Boolean allowManagedMcpServersOnly,
    /** Whether only managed and managed-plugin hooks are eligible. */
    @JsonProperty("allowManagedHooksOnly") Boolean allowManagedHooksOnly,
    /** Plugin keys forced on by managed policy. Only a full plugin-name@marketplace-name identity authorizes a plugin under managed-only restrictions; bare names do not. */
    @JsonProperty("managedForceEnabledPluginKeys") List<String> managedForceEnabledPluginKeys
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
        private List<String> lockedSurfaces;
        private Boolean allowManagedMcpServersOnly;
        private Boolean allowManagedHooksOnly;
        private List<String> managedForceEnabledPluginKeys;

        /**
         * Sets the {@code lockedSurfaces} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder lockedSurfaces(List<String> value) {
            this.lockedSurfaces = value;
            return this;
        }

        /**
         * Sets the {@code allowManagedMcpServersOnly} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder allowManagedMcpServersOnly(Boolean value) {
            this.allowManagedMcpServersOnly = value;
            return this;
        }

        /**
         * Sets the {@code allowManagedHooksOnly} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder allowManagedHooksOnly(Boolean value) {
            this.allowManagedHooksOnly = value;
            return this;
        }

        /**
         * Sets the {@code managedForceEnabledPluginKeys} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder managedForceEnabledPluginKeys(List<String> value) {
            this.managedForceEnabledPluginKeys = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CustomizationPolicy build() {
            return new CustomizationPolicy(WireJson.required(lockedSurfaces, "lockedSurfaces"), WireJson.required(allowManagedMcpServersOnly, "allowManagedMcpServersOnly"),
                    WireJson.required(allowManagedHooksOnly, "allowManagedHooksOnly"), WireJson.required(managedForceEnabledPluginKeys, "managedForceEnabledPluginKeys"));
        }
    }
}
