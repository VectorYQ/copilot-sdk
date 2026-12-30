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
 * Managed Azure ML registration changes under a connection-owned family lease.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = AzureMlRegistrationParams.$NullableDeserializer.class)
public record AzureMlRegistrationParams(
    /** Registry associated with the acquired family lease. */
    @JsonProperty("registry") AzureMlRegistry registry,
    /** Exact model family associated with the lease. */
    @JsonProperty("name") String name,
    /** Lease retained through transfer, registration, activation, and compensation. */
    @JsonProperty("leaseId") String leaseId,
    /** Scoped registration change to perform. */
    @JsonProperty("operation") AzureMlRegistrationOperation operation,
    /** Provider and model entries for an upsert. */
    @JsonProperty("entries") ModelProviderSaveConfigurationRequest entries,
    /** Exact prior rows returned by a successful upsert, required for restoration. */
    @JsonProperty("before") Object before,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public AzureMlRegistrationParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private AzureMlRegistry registry;
        private String name;
        private String leaseId;
        private AzureMlRegistrationOperation operation;
        private ModelProviderSaveConfigurationRequest entries;
        private Object before;

        /**
         * Sets the {@code registry} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder registry(AzureMlRegistry value) {
            this.registry = value;
            return this;
        }

        /**
         * Sets the {@code name} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder name(String value) {
            this.name = value;
            return this;
        }

        /**
         * Sets the {@code leaseId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder leaseId(String value) {
            this.leaseId = value;
            return this;
        }

        /**
         * Sets the {@code operation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder operation(AzureMlRegistrationOperation value) {
            this.operation = value;
            return this;
        }

        /**
         * Sets the {@code entries} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder entries(ModelProviderSaveConfigurationRequest value) {
            this.entries = value;
            return this;
        }

        /**
         * Sets the {@code before} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder before(Object value) {
            this.before = WireJson.trackNull(this.$explicitNulls, "before", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AzureMlRegistrationParams build() {
            return new AzureMlRegistrationParams(WireJson.required(registry, "registry"), WireJson.required(name, "name"), WireJson.required(leaseId, "leaseId"),
                    WireJson.required(operation, "operation"), entries, before, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, before == null ? "before" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<AzureMlRegistrationParams> {
        @Override
        public AzureMlRegistrationParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, AzureMlRegistrationParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "before");
            return new AzureMlRegistrationParams(WireJson.readProperty(context, tree, "registry", new com.fasterxml.jackson.core.type.TypeReference<AzureMlRegistry>() {}), WireJson.readProperty(context, tree, "name", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "leaseId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "operation", new com.fasterxml.jackson.core.type.TypeReference<AzureMlRegistrationOperation>() {}), WireJson.readProperty(context, tree, "entries", new com.fasterxml.jackson.core.type.TypeReference<ModelProviderSaveConfigurationRequest>() {}), WireJson.readProperty(context, tree, "before", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}
