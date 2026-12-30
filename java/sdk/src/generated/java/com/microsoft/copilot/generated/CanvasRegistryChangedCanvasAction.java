/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: session-events.schema.json

package com.microsoft.copilot.generated;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.microsoft.copilot.CopilotExperimental;

/**
 * A single action within a canvas declaration, with its name, optional description, and optional input schema.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = CanvasRegistryChangedCanvasAction.$NullableDeserializer.class)
public record CanvasRegistryChangedCanvasAction(
    /** Action name */
    @JsonProperty("name") String name,
    /** Action description */
    @JsonProperty("description") String description,
    /** JSON Schema for action input */
    @JsonProperty("inputSchema") Object inputSchema,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public CanvasRegistryChangedCanvasAction { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String name;
        private String description;
        private Object inputSchema;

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
         * Sets the {@code description} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder description(String value) {
            this.description = value;
            return this;
        }

        /**
         * Sets the {@code inputSchema} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder inputSchema(Object value) {
            this.inputSchema = WireJson.trackNull(this.$explicitNulls, "inputSchema", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CanvasRegistryChangedCanvasAction build() {
            return new CanvasRegistryChangedCanvasAction(WireJson.required(name, "name"), description, inputSchema, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, inputSchema == null ? "inputSchema" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<CanvasRegistryChangedCanvasAction> {
        @Override
        public CanvasRegistryChangedCanvasAction deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, CanvasRegistryChangedCanvasAction.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "inputSchema");
            return new CanvasRegistryChangedCanvasAction(WireJson.readProperty(context, tree, "name", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "description", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "inputSchema", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}
