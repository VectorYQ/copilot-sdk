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
 * Update availability without installation or checkout mutation. An error means availability is unknown.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionPluginsMarketplacesCheckUpdateResult.$NullableDeserializer.class)
public record SessionPluginsMarketplacesCheckUpdateResult(
    /** True only when the probe establishes an available update. */
    @JsonProperty("updateAvailable") Boolean updateAvailable,
    /** Installed plugin version, when known. */
    @JsonProperty("installedVersion") String installedVersion,
    /** Cached catalog version, when known. */
    @JsonProperty("latestVersion") String latestVersion,
    /** True when a marketplace has no cached checkout yet. */
    @JsonProperty("notFetched") Boolean notFetched,
    /** Explanation when availability cannot be established. */
    @JsonProperty("error") String error,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SessionPluginsMarketplacesCheckUpdateResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Boolean updateAvailable;
        private String installedVersion;
        private String latestVersion;
        private Boolean notFetched;
        private String error;

        /**
         * Sets the {@code updateAvailable} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder updateAvailable(Boolean value) {
            this.updateAvailable = value;
            return this;
        }

        /**
         * Sets the {@code installedVersion} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder installedVersion(String value) {
            this.installedVersion = WireJson.trackNull(this.$explicitNulls, "installedVersion", value);
            return this;
        }

        /**
         * Sets the {@code latestVersion} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder latestVersion(String value) {
            this.latestVersion = WireJson.trackNull(this.$explicitNulls, "latestVersion", value);
            return this;
        }

        /**
         * Sets the {@code notFetched} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder notFetched(Boolean value) {
            this.notFetched = WireJson.trackNull(this.$explicitNulls, "notFetched", value);
            return this;
        }

        /**
         * Sets the {@code error} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder error(String value) {
            this.error = WireJson.trackNull(this.$explicitNulls, "error", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionPluginsMarketplacesCheckUpdateResult build() {
            return new SessionPluginsMarketplacesCheckUpdateResult(WireJson.required(updateAvailable, "updateAvailable"), installedVersion, latestVersion, notFetched, error,
                    WireJson.explicitNulls($explicitNulls::contains, "installedVersion", "latestVersion", "notFetched", "error"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, installedVersion == null ? "installedVersion" : null, latestVersion == null ? "latestVersion" : null, notFetched == null ? "notFetched" : null,
                error == null ? "error" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionPluginsMarketplacesCheckUpdateResult> {
        @Override
        public SessionPluginsMarketplacesCheckUpdateResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionPluginsMarketplacesCheckUpdateResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "installedVersion", "latestVersion", "notFetched", "error");
            return new SessionPluginsMarketplacesCheckUpdateResult(WireJson.readProperty(context, tree, "updateAvailable", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "installedVersion", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "latestVersion", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "notFetched", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "error", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}
