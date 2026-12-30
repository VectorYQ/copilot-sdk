/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * MCP server discovered by `mcp.discover`, with config source, optional plugin source, transport type, and enabled state.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = DiscoveredMcpServer.$NullableDeserializer.class)
public record DiscoveredMcpServer(
    /** Server name (config key) */
    @JsonProperty("name") String name,
    /** Server transport type: stdio, http, sse (deprecated), or memory */
    @JsonProperty("type") DiscoveredMcpServerType type,
    /** Configuration source: user, workspace, plugin, or builtin */
    @JsonProperty("source") McpServerSource source,
    /** Plugin name that provided this server, when source is plugin. */
    @JsonProperty("sourcePlugin") String sourcePlugin,
    /** Plugin version that provided this server, when source is plugin. */
    @JsonProperty("sourcePluginVersion") String sourcePluginVersion,
    /** Canonical identity and location of the effective server declaration. */
    @JsonProperty("effectiveSource") McpSourceRef effectiveSource,
    /** Effective serializable configuration, present only when includeConfiguration is true. Authentication remains owned by the runtime; callers must not log secret configuration values. */
    @JsonProperty("configuration") Object configuration,
    /** Whether the server is enabled (not in the disabled list) */
    @JsonProperty("enabled") Boolean enabled,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public DiscoveredMcpServer { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private final java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
        private String name;
        private DiscoveredMcpServerType type;
        private McpServerSource source;
        private String sourcePlugin;
        private String sourcePluginVersion;
        private McpSourceRef effectiveSource;
        private Object configuration;
        private Boolean enabled;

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
         * Sets the {@code type} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder type(DiscoveredMcpServerType value) {
            this.type = value;
            return this;
        }

        /**
         * Sets the {@code source} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder source(McpServerSource value) {
            this.source = value;
            return this;
        }

        /**
         * Sets the {@code sourcePlugin} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sourcePlugin(String value) {
            this.sourcePlugin = value;
            return this;
        }

        /**
         * Sets the {@code sourcePluginVersion} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sourcePluginVersion(String value) {
            this.sourcePluginVersion = value;
            return this;
        }

        /**
         * Sets the {@code effectiveSource} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder effectiveSource(McpSourceRef value) {
            this.effectiveSource = value;
            return this;
        }

        /**
         * Sets the {@code configuration} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder configuration(Object value) {
            this.configuration = WireJson.trackNull(this.$explicitNulls, "configuration", value);
            return this;
        }

        /**
         * Sets the {@code enabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder enabled(Boolean value) {
            this.enabled = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public DiscoveredMcpServer build() {
            return new DiscoveredMcpServer(WireJson.required(name, "name"), type, WireJson.required(source, "source"), sourcePlugin, sourcePluginVersion, effectiveSource, configuration,
                    WireJson.required(enabled, "enabled"), $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, configuration == null ? "configuration" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<DiscoveredMcpServer> {
        @Override
        public DiscoveredMcpServer deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, DiscoveredMcpServer.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "configuration");
            return new DiscoveredMcpServer(WireJson.readProperty(context, tree, "name", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "type", new com.fasterxml.jackson.core.type.TypeReference<DiscoveredMcpServerType>() {}), WireJson.readProperty(context, tree, "source", new com.fasterxml.jackson.core.type.TypeReference<McpServerSource>() {}), WireJson.readProperty(context, tree, "sourcePlugin", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "sourcePluginVersion", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "effectiveSource", new com.fasterxml.jackson.core.type.TypeReference<McpSourceRef>() {}), WireJson.readProperty(context, tree, "configuration", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "enabled", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }

    @Override
    public String toString() {
        return "DiscoveredMcpServer[name=" + name + ", type=" + type + ", source=" + source + ", sourcePlugin=" + sourcePlugin + ", sourcePluginVersion=" + sourcePluginVersion + ", effectiveSource=" + effectiveSource + ", configuration=" + (configuration == null ? null : "<redacted>") + ", enabled=" + enabled + ", $explicitNulls=" + $explicitNulls + "]";
    }
}
