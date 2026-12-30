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
 * A Team marketplace fallback. Explicit marketplace configuration takes precedence.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record TeamPluginMarketplace(
    /** Validated GitHub repository source for the marketplace. */
    @JsonProperty("source") TeamPluginMarketplaceSource source
) {

    @JsonIgnoreProperties(ignoreUnknown = true)
    @JsonInclude(JsonInclude.Include.NON_NULL)
    @com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = TeamPluginMarketplaceSource.$NullableDeserializer.class)
    public record TeamPluginMarketplaceSource(
        /** Marketplace source discriminator. Currently only github is supported. */
        @JsonProperty("source") String source,
        /** GitHub repository in owner/name form. */
        @JsonProperty("repo") String repo,
        /** Branch or tag the marketplace is read from. Absent means the default branch. */
        @JsonProperty("ref") String ref,
        /** Folder in the repository that holds the marketplace. Absent means the repository root. */
        @JsonProperty("path") String path,
        @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
    ) {

        /**
         * Creates a record positionally.
         * Use {@link #builder()} for named construction.
         */
        public TeamPluginMarketplaceSource { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
            private String source;
            private String repo;
            private String ref;
            private String path;

            /**
             * Sets the {@code source} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder source(String value) {
                this.source = value;
                return this;
            }

            /**
             * Sets the {@code repo} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder repo(String value) {
                this.repo = value;
                return this;
            }

            /**
             * Sets the {@code ref} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder ref(String value) {
                this.ref = WireJson.trackNull(this.$explicitNulls, "ref", value);
                return this;
            }

            /**
             * Sets the {@code path} property.
             * @param value the property value
             * @return this builder
             * @since 2.0.0
             */
            public Builder path(String value) {
                this.path = WireJson.trackNull(this.$explicitNulls, "path", value);
                return this;
            }

            /**
             * Builds a record after checking required property presence.
             * @return a new record
             * @throws IllegalStateException if a required property is missing
             * @since 2.0.0
             */
            public TeamPluginMarketplaceSource build() {
                return new TeamPluginMarketplaceSource(WireJson.required(source, "source"), WireJson.required(repo, "repo"), ref, path,
                        WireJson.explicitNulls($explicitNulls::contains, "ref", "path"));
            }
        }

        @com.fasterxml.jackson.annotation.JsonAnyGetter
        @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
        public java.util.Map<String, Object> $nullableProperties() {
            return WireJson.nullProperties($explicitNulls, ref == null ? "ref" : null, path == null ? "path" : null);
        }

        public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<TeamPluginMarketplaceSource> {
            @Override
            public TeamPluginMarketplaceSource deserialize(com.fasterxml.jackson.core.JsonParser parser,
                    com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
                var tree = WireJson.readObject(parser, context, TeamPluginMarketplaceSource.class);
                var $explicitNulls = WireJson.explicitNulls(tree, "ref", "path");
                return new TeamPluginMarketplaceSource(WireJson.readProperty(context, tree, "source", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "repo", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "ref", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "path", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
            }
        }
    }

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public TeamPluginMarketplace {}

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
        private TeamPluginMarketplaceSource source;

        /**
         * Sets the {@code source} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder source(TeamPluginMarketplaceSource value) {
            this.source = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public TeamPluginMarketplace build() {
            return new TeamPluginMarketplace(WireJson.required(source, "source"));
        }
    }
}
