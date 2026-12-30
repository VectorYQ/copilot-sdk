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
 * A marketplace plugin with its installation state in the session's profile.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = PluginMarketplaceSearchEntry.$NullableDeserializer.class)
public record PluginMarketplaceSearchEntry(
    /** Name declared by the marketplace entry. */
    @JsonProperty("name") String name,
    /** Configured marketplace name. */
    @JsonProperty("marketplace") String marketplace,
    /** Plugin source accepted by session.plugins.install. */
    @JsonProperty("installSpec") String installSpec,
    /** Whether this profile has an installation of this plugin from this marketplace. */
    @JsonProperty("installed") Boolean installed,
    /** Runtime activation state for a plugin read directly from its marketplace directory. */
    @JsonProperty("live") PluginMarketplaceLiveState live,
    /** Description declared by the marketplace entry. */
    @JsonProperty("description") String description,
    /** Version declared by the marketplace entry, when present. */
    @JsonProperty("version") String version,
    /** Marketplace source shown for this catalog entry, when available. */
    @JsonProperty("sourceUrl") String sourceUrl,
    /** Plugin-supplied catalog metadata. These fields grant no session or managed-policy authority. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("metadata") Object metadata,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public PluginMarketplaceSearchEntry { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String marketplace;
        private String installSpec;
        private Boolean installed;
        private PluginMarketplaceLiveState live;
        private String description;
        private String version;
        private String sourceUrl;
        private Object metadata;
        private boolean $presence8;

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
         * Sets the {@code marketplace} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder marketplace(String value) {
            this.marketplace = value;
            return this;
        }

        /**
         * Sets the {@code installSpec} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder installSpec(String value) {
            this.installSpec = value;
            return this;
        }

        /**
         * Sets the {@code installed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder installed(Boolean value) {
            this.installed = value;
            return this;
        }

        /**
         * Sets the {@code live} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder live(PluginMarketplaceLiveState value) {
            this.live = WireJson.trackNull(this.$explicitNulls, "live", value);
            return this;
        }

        /**
         * Sets the {@code description} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder description(String value) {
            this.description = WireJson.trackNull(this.$explicitNulls, "description", value);
            return this;
        }

        /**
         * Sets the {@code version} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder version(String value) {
            this.version = WireJson.trackNull(this.$explicitNulls, "version", value);
            return this;
        }

        /**
         * Sets the {@code sourceUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sourceUrl(String value) {
            this.sourceUrl = WireJson.trackNull(this.$explicitNulls, "sourceUrl", value);
            return this;
        }

        /**
         * Sets the {@code metadata} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder metadata(Object value) {
            this.metadata = value;
            this.$presence8 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public PluginMarketplaceSearchEntry build() {
            return new PluginMarketplaceSearchEntry(WireJson.required(name, "name"), WireJson.required(marketplace, "marketplace"), WireJson.required(installSpec, "installSpec"),
                    WireJson.required(installed, "installed"), live, description, version, sourceUrl, WireJson.required(metadata, "metadata", $presence8),
                    WireJson.explicitNulls($explicitNulls::contains, "live", "description", "version", "sourceUrl"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, live == null ? "live" : null, description == null ? "description" : null, version == null ? "version" : null,
                sourceUrl == null ? "sourceUrl" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<PluginMarketplaceSearchEntry> {
        @Override
        public PluginMarketplaceSearchEntry deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, PluginMarketplaceSearchEntry.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "live", "description", "version", "sourceUrl");
            return new PluginMarketplaceSearchEntry(WireJson.readProperty(context, tree, "name", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "marketplace", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "installSpec", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "installed", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "live", new com.fasterxml.jackson.core.type.TypeReference<PluginMarketplaceLiveState>() {}), WireJson.readProperty(context, tree, "description", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "version", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "sourceUrl", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "metadata", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}
