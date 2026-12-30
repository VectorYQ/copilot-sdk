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
 * Runtime catalog entry, including installation and inference metadata.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = LocalModelsPrepareResult.$NullableDeserializer.class)
public record LocalModelsPrepareResult(
    /** Catalog identifier, distinct from the inference selection identifier. */
    @JsonProperty("id") String id,
    /** Model display name. */
    @JsonProperty("displayName") String displayName,
    /** Exact registry asset identity. */
    @JsonProperty("azureMl") LocalModelAzureMlIdentity azureMl,
    /** Source and display order. */
    @JsonProperty("source") LocalModelSource source,
    /** Default primary filename. */
    @JsonProperty("fileName") String fileName,
    /** Model publisher display name. */
    @JsonProperty("provider") String provider,
    /** Published license name. */
    @JsonProperty("license") String license,
    /** Registry display label. */
    @JsonProperty("sourceLabel") String sourceLabel,
    /** Published download size, when known. */
    @JsonProperty("approximateBytes") Double approximateBytes,
    /** Published peak installation size, when known. */
    @JsonProperty("peakDiskBytes") Double peakDiskBytes,
    /** Recommended graphics memory, when published. */
    @JsonProperty("approximateVramBytes") Double approximateVramBytes,
    /** Inference runtime name. */
    @JsonProperty("runtime") String runtime,
    /** Whether acquisition installs the inference runtime. */
    @JsonProperty("runtimeProvisioned") Boolean runtimeProvisioned,
    /** Stable BYOK provider name. */
    @JsonProperty("providerName") String providerName,
    /** Provider-qualified selection identifier. */
    @JsonProperty("selectionId") String selectionId,
    /** Catalog lifecycle category. */
    @JsonProperty("lifecycle") String lifecycle,
    /** Published inference options, preserved without mutation. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("serveOptions") Object serveOptions,
    /** Published token limits. */
    @JsonProperty("limits") LocalModelLimits limits,
    /** Whether the model supports tool calls. */
    @JsonProperty("supportsToolCalls") Boolean supportsToolCalls,
    /** Automatic registration metadata, when applicable. */
    @JsonProperty("autoLocal") LocalModelAutoRegistration autoLocal,
    /** Registry metadata, preserved without mutation. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("metadata") Object metadata,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public LocalModelsPrepareResult { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String id;
        private String displayName;
        private LocalModelAzureMlIdentity azureMl;
        private LocalModelSource source;
        private String fileName;
        private String provider;
        private String license;
        private String sourceLabel;
        private Double approximateBytes;
        private Double peakDiskBytes;
        private Double approximateVramBytes;
        private String runtime;
        private Boolean runtimeProvisioned;
        private String providerName;
        private String selectionId;
        private String lifecycle;
        private Object serveOptions;
        private boolean $presence16;
        private LocalModelLimits limits;
        private Boolean supportsToolCalls;
        private LocalModelAutoRegistration autoLocal;
        private Object metadata;
        private boolean $presence20;

        /**
         * Sets the {@code id} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder id(String value) {
            this.id = value;
            return this;
        }

        /**
         * Sets the {@code displayName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder displayName(String value) {
            this.displayName = value;
            return this;
        }

        /**
         * Sets the {@code azureMl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder azureMl(LocalModelAzureMlIdentity value) {
            this.azureMl = value;
            return this;
        }

        /**
         * Sets the {@code source} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder source(LocalModelSource value) {
            this.source = value;
            return this;
        }

        /**
         * Sets the {@code fileName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder fileName(String value) {
            this.fileName = value;
            return this;
        }

        /**
         * Sets the {@code provider} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder provider(String value) {
            this.provider = value;
            return this;
        }

        /**
         * Sets the {@code license} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder license(String value) {
            this.license = value;
            return this;
        }

        /**
         * Sets the {@code sourceLabel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sourceLabel(String value) {
            this.sourceLabel = value;
            return this;
        }

        /**
         * Sets the {@code approximateBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder approximateBytes(Double value) {
            this.approximateBytes = WireJson.trackNull(this.$explicitNulls, "approximateBytes", value);
            return this;
        }

        /**
         * Sets the {@code peakDiskBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder peakDiskBytes(Double value) {
            this.peakDiskBytes = WireJson.trackNull(this.$explicitNulls, "peakDiskBytes", value);
            return this;
        }

        /**
         * Sets the {@code approximateVramBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder approximateVramBytes(Double value) {
            this.approximateVramBytes = WireJson.trackNull(this.$explicitNulls, "approximateVramBytes", value);
            return this;
        }

        /**
         * Sets the {@code runtime} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder runtime(String value) {
            this.runtime = value;
            return this;
        }

        /**
         * Sets the {@code runtimeProvisioned} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder runtimeProvisioned(Boolean value) {
            this.runtimeProvisioned = WireJson.trackNull(this.$explicitNulls, "runtimeProvisioned", value);
            return this;
        }

        /**
         * Sets the {@code providerName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder providerName(String value) {
            this.providerName = value;
            return this;
        }

        /**
         * Sets the {@code selectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder selectionId(String value) {
            this.selectionId = WireJson.trackNull(this.$explicitNulls, "selectionId", value);
            return this;
        }

        /**
         * Sets the {@code lifecycle} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder lifecycle(String value) {
            this.lifecycle = WireJson.trackNull(this.$explicitNulls, "lifecycle", value);
            return this;
        }

        /**
         * Sets the {@code serveOptions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder serveOptions(Object value) {
            this.serveOptions = value;
            this.$presence16 = true;
            return this;
        }

        /**
         * Sets the {@code limits} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder limits(LocalModelLimits value) {
            this.limits = value;
            return this;
        }

        /**
         * Sets the {@code supportsToolCalls} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder supportsToolCalls(Boolean value) {
            this.supportsToolCalls = value;
            return this;
        }

        /**
         * Sets the {@code autoLocal} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder autoLocal(LocalModelAutoRegistration value) {
            this.autoLocal = WireJson.trackNull(this.$explicitNulls, "autoLocal", value);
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
            this.$presence20 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public LocalModelsPrepareResult build() {
            return new LocalModelsPrepareResult(WireJson.required(id, "id"), WireJson.required(displayName, "displayName"), WireJson.required(azureMl, "azureMl"), WireJson.required(source, "source"),
                    WireJson.required(fileName, "fileName"), WireJson.required(provider, "provider"), WireJson.required(license, "license"), WireJson.required(sourceLabel, "sourceLabel"),
                    approximateBytes, peakDiskBytes, approximateVramBytes, WireJson.required(runtime, "runtime"), runtimeProvisioned, WireJson.required(providerName, "providerName"), selectionId,
                    lifecycle, WireJson.required(serveOptions, "serveOptions", $presence16), WireJson.required(limits, "limits"), WireJson.required(supportsToolCalls, "supportsToolCalls"), autoLocal,
                    WireJson.required(metadata, "metadata", $presence20),
                    WireJson.explicitNulls($explicitNulls::contains, "approximateBytes", "peakDiskBytes", "approximateVramBytes", "runtimeProvisioned", "selectionId", "lifecycle", "autoLocal"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, approximateBytes == null ? "approximateBytes" : null, peakDiskBytes == null ? "peakDiskBytes" : null,
                approximateVramBytes == null ? "approximateVramBytes" : null, runtimeProvisioned == null ? "runtimeProvisioned" : null, selectionId == null ? "selectionId" : null,
                lifecycle == null ? "lifecycle" : null, autoLocal == null ? "autoLocal" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<LocalModelsPrepareResult> {
        @Override
        public LocalModelsPrepareResult deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, LocalModelsPrepareResult.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "approximateBytes", "peakDiskBytes", "approximateVramBytes", "runtimeProvisioned", "selectionId", "lifecycle", "autoLocal");
            return new LocalModelsPrepareResult(WireJson.readProperty(context, tree, "id", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "displayName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "azureMl", new com.fasterxml.jackson.core.type.TypeReference<LocalModelAzureMlIdentity>() {}), WireJson.readProperty(context, tree, "source", new com.fasterxml.jackson.core.type.TypeReference<LocalModelSource>() {}), WireJson.readProperty(context, tree, "fileName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "provider", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "license", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "sourceLabel", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "approximateBytes", new com.fasterxml.jackson.core.type.TypeReference<Double>() {}), WireJson.readProperty(context, tree, "peakDiskBytes", new com.fasterxml.jackson.core.type.TypeReference<Double>() {}), WireJson.readProperty(context, tree, "approximateVramBytes", new com.fasterxml.jackson.core.type.TypeReference<Double>() {}), WireJson.readProperty(context, tree, "runtime", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "runtimeProvisioned", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "providerName", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "selectionId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "lifecycle", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "serveOptions", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "limits", new com.fasterxml.jackson.core.type.TypeReference<LocalModelLimits>() {}), WireJson.readProperty(context, tree, "supportsToolCalls", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "autoLocal", new com.fasterxml.jackson.core.type.TypeReference<LocalModelAutoRegistration>() {}), WireJson.readProperty(context, tree, "metadata", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}
