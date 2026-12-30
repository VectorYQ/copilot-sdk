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
 * Editable provider settings, without credential values or custom headers.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SavedProviderConfigurationProviderInput.$NullableDeserializer.class)
public record SavedProviderConfigurationProviderInput(
    /** Provider name used to qualify model selection ids. */
    @JsonProperty("name") String name,
    /** Provider protocol family. */
    @JsonProperty("type") SavedProviderConfigurationType type,
    /** OpenAI-compatible wire API. */
    @JsonProperty("wireApi") ProviderConfigWireApi wireApi,
    /** HTTP or WebSocket transport. */
    @JsonProperty("transport") ProviderConfigTransport transport,
    /** Provider endpoint. */
    @JsonProperty("baseUrl") String baseUrl,
    /** Non-secret local model runtime options, such as the WinML device. */
    @JsonProperty("localModel") Object localModel,
    /** Safe Azure connection settings, including API version. */
    @JsonProperty("azure") ProviderConfigAzure azure,
    /** Serving product used for attribution. */
    @JsonProperty("modelProvider") ProviderConfigModelProvider modelProvider,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SavedProviderConfigurationProviderInput { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private SavedProviderConfigurationType type;
        private ProviderConfigWireApi wireApi;
        private ProviderConfigTransport transport;
        private String baseUrl;
        private Object localModel;
        private ProviderConfigAzure azure;
        private ProviderConfigModelProvider modelProvider;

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
        public Builder type(SavedProviderConfigurationType value) {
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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SavedProviderConfigurationProviderInput build() {
            return new SavedProviderConfigurationProviderInput(WireJson.required(name, "name"), type, wireApi, transport, WireJson.required(baseUrl, "baseUrl"), localModel, azure, modelProvider,
                    $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, localModel == null ? "localModel" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SavedProviderConfigurationProviderInput> {
        @Override
        public SavedProviderConfigurationProviderInput deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SavedProviderConfigurationProviderInput.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "localModel");
            return new SavedProviderConfigurationProviderInput(WireJson.readProperty(context, tree, "name", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "type", new com.fasterxml.jackson.core.type.TypeReference<SavedProviderConfigurationType>() {}), WireJson.readProperty(context, tree, "wireApi", new com.fasterxml.jackson.core.type.TypeReference<ProviderConfigWireApi>() {}), WireJson.readProperty(context, tree, "transport", new com.fasterxml.jackson.core.type.TypeReference<ProviderConfigTransport>() {}), WireJson.readProperty(context, tree, "baseUrl", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "localModel", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "azure", new com.fasterxml.jackson.core.type.TypeReference<ProviderConfigAzure>() {}), WireJson.readProperty(context, tree, "modelProvider", new com.fasterxml.jackson.core.type.TypeReference<ProviderConfigModelProvider>() {}), $explicitNulls);
        }
    }
}
