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
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    CustomizationPolicy {}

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
            if (lockedSurfaces == null) throw new IllegalStateException("Missing required property: lockedSurfaces");
            if (allowManagedMcpServersOnly == null) throw new IllegalStateException("Missing required property: allowManagedMcpServersOnly");
            if (allowManagedHooksOnly == null) throw new IllegalStateException("Missing required property: allowManagedHooksOnly");
            if (managedForceEnabledPluginKeys == null) throw new IllegalStateException("Missing required property: managedForceEnabledPluginKeys");
            return new CustomizationPolicy(lockedSurfaces, allowManagedMcpServersOnly, allowManagedHooksOnly, managedForceEnabledPluginKeys);
        }
    }
}
