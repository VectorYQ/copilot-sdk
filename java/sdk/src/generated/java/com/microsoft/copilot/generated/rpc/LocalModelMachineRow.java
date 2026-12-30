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
 * One local model and its current files, progress, and requirements.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = LocalModelMachineRow.$NullableDeserializer.class)
public record LocalModelMachineRow(
    /** Resolved catalog model. */
    @JsonProperty("descriptor") LocalModelDescriptor descriptor,
    /** Effective installation or download state. */
    @JsonProperty("status") LocalModelStatus status,
    /** Partial bytes in the selected version directory. */
    @JsonProperty("stagedBytes") Double stagedBytes,
    /** Bytes in inactive version directories. */
    @JsonProperty("leftoverBytes") Double leftoverBytes,
    /** Disk availability and required space. */
    @JsonProperty("disk") LocalModelDiskRequirement disk,
    /** Graphics memory availability and required space. */
    @JsonProperty("gpu") LocalModelGpuRequirement gpu,
    /** Remaining peak space with the existing safety allowance. */
    @JsonProperty("diskRequiredBytes") Double diskRequiredBytes,
    /** Whether known disk facts permit installation. */
    @JsonProperty("diskMet") Boolean diskMet,
    /** Published recommended graphics memory. */
    @JsonProperty("gpuRequiredBytes") Double gpuRequiredBytes,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public LocalModelMachineRow { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private LocalModelDescriptor descriptor;
        private LocalModelStatus status;
        private Double stagedBytes;
        private Double leftoverBytes;
        private LocalModelDiskRequirement disk;
        private LocalModelGpuRequirement gpu;
        private Double diskRequiredBytes;
        private Boolean diskMet;
        private Double gpuRequiredBytes;

        /**
         * Sets the {@code descriptor} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder descriptor(LocalModelDescriptor value) {
            this.descriptor = value;
            return this;
        }

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder status(LocalModelStatus value) {
            this.status = value;
            return this;
        }

        /**
         * Sets the {@code stagedBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder stagedBytes(Double value) {
            this.stagedBytes = value;
            return this;
        }

        /**
         * Sets the {@code leftoverBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder leftoverBytes(Double value) {
            this.leftoverBytes = value;
            return this;
        }

        /**
         * Sets the {@code disk} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder disk(LocalModelDiskRequirement value) {
            this.disk = value;
            return this;
        }

        /**
         * Sets the {@code gpu} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gpu(LocalModelGpuRequirement value) {
            this.gpu = value;
            return this;
        }

        /**
         * Sets the {@code diskRequiredBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder diskRequiredBytes(Double value) {
            this.diskRequiredBytes = WireJson.trackNull(this.$explicitNulls, "diskRequiredBytes", value);
            return this;
        }

        /**
         * Sets the {@code diskMet} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder diskMet(Boolean value) {
            this.diskMet = value;
            return this;
        }

        /**
         * Sets the {@code gpuRequiredBytes} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder gpuRequiredBytes(Double value) {
            this.gpuRequiredBytes = WireJson.trackNull(this.$explicitNulls, "gpuRequiredBytes", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public LocalModelMachineRow build() {
            return new LocalModelMachineRow(WireJson.required(descriptor, "descriptor"), WireJson.required(status, "status"), WireJson.required(stagedBytes, "stagedBytes"),
                    WireJson.required(leftoverBytes, "leftoverBytes"), WireJson.required(disk, "disk"), WireJson.required(gpu, "gpu"), diskRequiredBytes, WireJson.required(diskMet, "diskMet"),
                    gpuRequiredBytes, WireJson.explicitNulls($explicitNulls::contains, "diskRequiredBytes", "gpuRequiredBytes"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, diskRequiredBytes == null ? "diskRequiredBytes" : null, gpuRequiredBytes == null ? "gpuRequiredBytes" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<LocalModelMachineRow> {
        @Override
        public LocalModelMachineRow deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, LocalModelMachineRow.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "diskRequiredBytes", "gpuRequiredBytes");
            return new LocalModelMachineRow(WireJson.readProperty(context, tree, "descriptor", new com.fasterxml.jackson.core.type.TypeReference<LocalModelDescriptor>() {}), WireJson.readProperty(context, tree, "status", new com.fasterxml.jackson.core.type.TypeReference<LocalModelStatus>() {}), WireJson.readProperty(context, tree, "stagedBytes", new com.fasterxml.jackson.core.type.TypeReference<Double>() {}), WireJson.readProperty(context, tree, "leftoverBytes", new com.fasterxml.jackson.core.type.TypeReference<Double>() {}), WireJson.readProperty(context, tree, "disk", new com.fasterxml.jackson.core.type.TypeReference<LocalModelDiskRequirement>() {}), WireJson.readProperty(context, tree, "gpu", new com.fasterxml.jackson.core.type.TypeReference<LocalModelGpuRequirement>() {}), WireJson.readProperty(context, tree, "diskRequiredBytes", new com.fasterxml.jackson.core.type.TypeReference<Double>() {}), WireJson.readProperty(context, tree, "diskMet", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "gpuRequiredBytes", new com.fasterxml.jackson.core.type.TypeReference<Double>() {}), $explicitNulls);
        }
    }
}
