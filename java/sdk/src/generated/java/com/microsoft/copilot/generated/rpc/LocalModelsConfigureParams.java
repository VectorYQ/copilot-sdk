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
 * Host preferences for its connection-owned manager, not authorization claims.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = LocalModelsConfigureParams.$NullableDeserializer.class)
public record LocalModelsConfigureParams(
    /** Attached source session for live registration and selection. Its lifetime does not change. */
    @JsonProperty("sessionId") String sessionId,
    /** Whether the host currently offers local model management. */
    @JsonProperty("enabled") Boolean enabled,
    /** Whether the host currently displays the downloadable catalog. */
    @JsonProperty("catalogEnabled") Boolean catalogEnabled,
    /** Request the internal registry only when runtime-owned staff admission also permits it. */
    @JsonProperty("includeDev") Boolean includeDev,
    /** Suppress internal model facts while the host displays shared content. */
    @JsonProperty("streamerMode") Boolean streamerMode,
    /** Host diagnostic log path, used only in failure guidance. */
    @JsonProperty("diagnosticLogPath") String diagnosticLogPath,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public LocalModelsConfigureParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String sessionId;
        private Boolean enabled;
        private Boolean catalogEnabled;
        private Boolean includeDev;
        private Boolean streamerMode;
        private String diagnosticLogPath;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = WireJson.trackNull(this.$explicitNulls, "sessionId", value);
            return this;
        }

        /**
         * Sets the {@code enabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder enabled(Boolean value) {
            this.enabled = value;
            return this;
        }

        /**
         * Sets the {@code catalogEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder catalogEnabled(Boolean value) {
            this.catalogEnabled = value;
            return this;
        }

        /**
         * Sets the {@code includeDev} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder includeDev(Boolean value) {
            this.includeDev = value;
            return this;
        }

        /**
         * Sets the {@code streamerMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder streamerMode(Boolean value) {
            this.streamerMode = value;
            return this;
        }

        /**
         * Sets the {@code diagnosticLogPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder diagnosticLogPath(String value) {
            this.diagnosticLogPath = WireJson.trackNull(this.$explicitNulls, "diagnosticLogPath", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public LocalModelsConfigureParams build() {
            return new LocalModelsConfigureParams(sessionId, WireJson.required(enabled, "enabled"), WireJson.required(catalogEnabled, "catalogEnabled"), WireJson.required(includeDev, "includeDev"),
                    WireJson.required(streamerMode, "streamerMode"), diagnosticLogPath, WireJson.explicitNulls($explicitNulls::contains, "sessionId", "diagnosticLogPath"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, sessionId == null ? "sessionId" : null, diagnosticLogPath == null ? "diagnosticLogPath" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<LocalModelsConfigureParams> {
        @Override
        public LocalModelsConfigureParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, LocalModelsConfigureParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "sessionId", "diagnosticLogPath");
            return new LocalModelsConfigureParams(WireJson.readProperty(context, tree, "sessionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "enabled", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "catalogEnabled", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "includeDev", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "streamerMode", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "diagnosticLogPath", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}
