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

/**
 * Optional workspace settings for a plugin catalog or bulk update through the original caller's runtime. Omission retains the server's configuration.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = PluginsMarketplacesListParams.$NullableDeserializer.class)
public record PluginsMarketplacesListParams(
    /** Working directory whose repository settings and plugin sources apply to this invocation. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** Effective user and repository settings for this invocation. Runtime-owned managed restrictions still apply. */
    @JsonProperty("configOverride") Object configOverride,
    /** Managed settings supplied by the host for canonical plugin policy evaluation. This value does not select a credential owner. */
    @JsonProperty("managedSettings") Object managedSettings,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public PluginsMarketplacesListParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private final java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
        private String workingDirectory;
        private Object configOverride;
        private Object managedSettings;

        /**
         * Sets the {@code workingDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder workingDirectory(String value) {
            this.workingDirectory = value;
            return this;
        }

        /**
         * Sets the {@code configOverride} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder configOverride(Object value) {
            this.configOverride = WireJson.trackNull(this.$explicitNulls, "configOverride", value);
            return this;
        }

        /**
         * Sets the {@code managedSettings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder managedSettings(Object value) {
            this.managedSettings = WireJson.trackNull(this.$explicitNulls, "managedSettings", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public PluginsMarketplacesListParams build() {
            return new PluginsMarketplacesListParams(workingDirectory, configOverride, managedSettings, WireJson.explicitNulls($explicitNulls::contains, "configOverride", "managedSettings"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, configOverride == null ? "configOverride" : null, managedSettings == null ? "managedSettings" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<PluginsMarketplacesListParams> {
        @Override
        public PluginsMarketplacesListParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, PluginsMarketplacesListParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "configOverride", "managedSettings");
            return new PluginsMarketplacesListParams(WireJson.readProperty(context, tree, "workingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "configOverride", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "managedSettings", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}
