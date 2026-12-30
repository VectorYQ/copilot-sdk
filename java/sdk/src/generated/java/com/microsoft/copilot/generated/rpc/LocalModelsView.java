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
 * Connection-owned local model state.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = LocalModelsView.$NullableDeserializer.class)
public record LocalModelsView(
    /** Whether the host offers local model management. */
    @JsonProperty("enabled") Boolean enabled,
    /** Local files, runtime detection, and resource requirements. */
    @JsonProperty("machine") LocalModelMachineView machine,
    /** Active download progress by catalog identifier. */
    @JsonProperty("downloads") Map<String, LocalModelDownloadProgress> downloads,
    /** Active setup or removal stage by catalog identifier. */
    @JsonProperty("operations") Map<String, LocalModelOperation> operations,
    /** Persistent presentation notices by catalog identifier. */
    @JsonProperty("notices") Map<String, LocalModelNotice> notices,
    /** Whether a catalog refresh is active. */
    @JsonProperty("catalogLoading") Boolean catalogLoading,
    /** Catalog error, when the refresh failed. */
    @JsonProperty("catalogError") String catalogError,
    /** Whether internal registry models must remain hidden. */
    @JsonProperty("hideDevModels") Boolean hideDevModels,
    /** Whether the downloadable catalog must remain hidden. */
    @JsonProperty("hideWinMlModels") Boolean hideWinMlModels,
    /** Inference runtime prerequisite guidance. */
    @JsonProperty("prerequisiteNotice") String prerequisiteNotice,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public LocalModelsView { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Boolean enabled;
        private LocalModelMachineView machine;
        private Map<String, LocalModelDownloadProgress> downloads;
        private Map<String, LocalModelOperation> operations;
        private Map<String, LocalModelNotice> notices;
        private Boolean catalogLoading;
        private String catalogError;
        private Boolean hideDevModels;
        private Boolean hideWinMlModels;
        private String prerequisiteNotice;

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
         * Sets the {@code machine} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder machine(LocalModelMachineView value) {
            this.machine = value;
            return this;
        }

        /**
         * Sets the {@code downloads} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder downloads(Map<String, LocalModelDownloadProgress> value) {
            this.downloads = value;
            return this;
        }

        /**
         * Sets the {@code operations} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder operations(Map<String, LocalModelOperation> value) {
            this.operations = value;
            return this;
        }

        /**
         * Sets the {@code notices} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder notices(Map<String, LocalModelNotice> value) {
            this.notices = value;
            return this;
        }

        /**
         * Sets the {@code catalogLoading} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder catalogLoading(Boolean value) {
            this.catalogLoading = value;
            return this;
        }

        /**
         * Sets the {@code catalogError} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder catalogError(String value) {
            this.catalogError = WireJson.trackNull(this.$explicitNulls, "catalogError", value);
            return this;
        }

        /**
         * Sets the {@code hideDevModels} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hideDevModels(Boolean value) {
            this.hideDevModels = value;
            return this;
        }

        /**
         * Sets the {@code hideWinMlModels} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hideWinMlModels(Boolean value) {
            this.hideWinMlModels = value;
            return this;
        }

        /**
         * Sets the {@code prerequisiteNotice} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder prerequisiteNotice(String value) {
            this.prerequisiteNotice = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public LocalModelsView build() {
            return new LocalModelsView(WireJson.required(enabled, "enabled"), WireJson.required(machine, "machine"), WireJson.required(downloads, "downloads"),
                    WireJson.required(operations, "operations"), WireJson.required(notices, "notices"), WireJson.required(catalogLoading, "catalogLoading"), catalogError,
                    WireJson.required(hideDevModels, "hideDevModels"), WireJson.required(hideWinMlModels, "hideWinMlModels"), WireJson.required(prerequisiteNotice, "prerequisiteNotice"),
                    $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, catalogError == null ? "catalogError" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<LocalModelsView> {
        @Override
        public LocalModelsView deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, LocalModelsView.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "catalogError");
            return new LocalModelsView(WireJson.readProperty(context, tree, "enabled", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "machine", new com.fasterxml.jackson.core.type.TypeReference<LocalModelMachineView>() {}), WireJson.readProperty(context, tree, "downloads", new com.fasterxml.jackson.core.type.TypeReference<Map<String, LocalModelDownloadProgress>>() {}), WireJson.readProperty(context, tree, "operations", new com.fasterxml.jackson.core.type.TypeReference<Map<String, LocalModelOperation>>() {}), WireJson.readProperty(context, tree, "notices", new com.fasterxml.jackson.core.type.TypeReference<Map<String, LocalModelNotice>>() {}), WireJson.readProperty(context, tree, "catalogLoading", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "catalogError", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "hideDevModels", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "hideWinMlModels", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "prerequisiteNotice", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}
