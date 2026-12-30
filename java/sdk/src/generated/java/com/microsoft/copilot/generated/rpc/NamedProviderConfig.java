/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import java.util.Map;

/**
 * External SDK input for a named custom model provider. Ingested by the native protocol boundary before host dispatch.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = NamedProviderConfig.$NullableDeserializer.class)
public record NamedProviderConfig(
    /** Unique provider name used to qualify model selection IDs. */
    @JsonProperty("name") String name,
    /** Provider protocol family. */
    @JsonProperty("type") ProviderConfigType type,
    /** Wire API used to communicate with the provider. */
    @JsonProperty("wireApi") ProviderConfigWireApi wireApi,
    /** Transport used to communicate with the provider. */
    @JsonProperty("transport") ProviderConfigTransport transport,
    /** Base URL for provider API requests. */
    @JsonProperty("baseUrl") String baseUrl,
    /** Local model runtime options for a WinML provider whose base URL is its GGUF path. */
    @JsonProperty("localModel") Object localModel,
    /** Static API key used to authenticate provider requests. */
    @JsonProperty("apiKey") String apiKey,
    /** Command run before each request to acquire a fresh API key. Failure
fails the request without static-key or anonymous fallback. Bearer
authentication takes precedence. */
    @JsonProperty("apiKeyCommand") String apiKeyCommand,
    /** Static bearer token used to authenticate provider requests. */
    @JsonProperty("bearerToken") String bearerToken,
    /** Azure authentication configuration for the provider. */
    @JsonProperty("azure") ProviderConfigAzure azure,
    /** Additional HTTP headers included with provider requests. */
    @JsonProperty("headers") Map<String, String> headers,
    /** The product serving the provider's models, reported in telemetry as `model_provider`. Only affects telemetry. */
    @JsonProperty("modelProvider") ProviderConfigModelProvider modelProvider,
    /** Whether the host supplies bearer tokens dynamically. */
    @JsonProperty("hasBearerTokenProvider") Boolean hasBearerTokenProvider,
    /** Controls request recovery for this BYOK provider. Defaults to `true`. See `ProviderConfig.allowRequestRewrites`. */
    @JsonProperty("allowRequestRewrites") Boolean allowRequestRewrites,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public NamedProviderConfig { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private ProviderConfigType type;
        private ProviderConfigWireApi wireApi;
        private ProviderConfigTransport transport;
        private String baseUrl;
        private Object localModel;
        private String apiKey;
        private String apiKeyCommand;
        private String bearerToken;
        private ProviderConfigAzure azure;
        private Map<String, String> headers;
        private ProviderConfigModelProvider modelProvider;
        private Boolean hasBearerTokenProvider;
        private Boolean allowRequestRewrites;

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
        public Builder type(ProviderConfigType value) {
            this.type = value;
            return this;
        }

        /**
         * Sets the {@code wireApi} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder wireApi(ProviderConfigWireApi value) {
            this.wireApi = value;
            return this;
        }

        /**
         * Sets the {@code transport} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder transport(ProviderConfigTransport value) {
            this.transport = value;
            return this;
        }

        /**
         * Sets the {@code baseUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder baseUrl(String value) {
            this.baseUrl = value;
            return this;
        }

        /**
         * Sets the {@code localModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder localModel(Object value) {
            this.localModel = WireJson.trackNull(this.$explicitNulls, "localModel", value);
            return this;
        }

        /**
         * Sets the {@code apiKey} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder apiKey(String value) {
            this.apiKey = value;
            return this;
        }

        /**
         * Sets the {@code apiKeyCommand} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder apiKeyCommand(String value) {
            this.apiKeyCommand = value;
            return this;
        }

        /**
         * Sets the {@code bearerToken} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder bearerToken(String value) {
            this.bearerToken = value;
            return this;
        }

        /**
         * Sets the {@code azure} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder azure(ProviderConfigAzure value) {
            this.azure = value;
            return this;
        }

        /**
         * Sets the {@code headers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder headers(Map<String, String> value) {
            this.headers = value;
            return this;
        }

        /**
         * Sets the {@code modelProvider} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder modelProvider(ProviderConfigModelProvider value) {
            this.modelProvider = value;
            return this;
        }

        /**
         * Sets the {@code hasBearerTokenProvider} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasBearerTokenProvider(Boolean value) {
            this.hasBearerTokenProvider = value;
            return this;
        }

        /**
         * Sets the {@code allowRequestRewrites} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder allowRequestRewrites(Boolean value) {
            this.allowRequestRewrites = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public NamedProviderConfig build() {
            return new NamedProviderConfig(WireJson.required(name, "name"), type, wireApi, transport, WireJson.required(baseUrl, "baseUrl"), localModel, apiKey, apiKeyCommand, bearerToken, azure,
                    headers, modelProvider, hasBearerTokenProvider, allowRequestRewrites, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, localModel == null ? "localModel" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<NamedProviderConfig> {
        @Override
        public NamedProviderConfig deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, NamedProviderConfig.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "localModel");
            return new NamedProviderConfig(WireJson.readProperty(context, tree, "name", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "type", new com.fasterxml.jackson.core.type.TypeReference<ProviderConfigType>() {}), WireJson.readProperty(context, tree, "wireApi", new com.fasterxml.jackson.core.type.TypeReference<ProviderConfigWireApi>() {}), WireJson.readProperty(context, tree, "transport", new com.fasterxml.jackson.core.type.TypeReference<ProviderConfigTransport>() {}), WireJson.readProperty(context, tree, "baseUrl", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "localModel", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "apiKey", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "apiKeyCommand", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "bearerToken", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "azure", new com.fasterxml.jackson.core.type.TypeReference<ProviderConfigAzure>() {}), WireJson.readProperty(context, tree, "headers", new com.fasterxml.jackson.core.type.TypeReference<Map<String, String>>() {}), WireJson.readProperty(context, tree, "modelProvider", new com.fasterxml.jackson.core.type.TypeReference<ProviderConfigModelProvider>() {}), WireJson.readProperty(context, tree, "hasBearerTokenProvider", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "allowRequestRewrites", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}
