/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import java.util.List;

/**
 * Detected files and resource requirements.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = LocalModelMachineView.$NullableDeserializer.class)
public record LocalModelMachineView(
    /** Detected standalone llama-server executable, if available. */
    @JsonProperty("llamaServerPath") String llamaServerPath,
    /** Models directory under the connection's configuration root. */
    @JsonProperty("modelsDirectory") String modelsDirectory,
    /** Catalog models with their current local state. */
    @JsonProperty("rows") List<LocalModelMachineRow> rows,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public LocalModelMachineView { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String llamaServerPath;
        private String modelsDirectory;
        private List<LocalModelMachineRow> rows;

        /**
         * Sets the {@code llamaServerPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder llamaServerPath(String value) {
            this.llamaServerPath = WireJson.trackNull(this.$explicitNulls, "llamaServerPath", value);
            return this;
        }

        /**
         * Sets the {@code modelsDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder modelsDirectory(String value) {
            this.modelsDirectory = value;
            return this;
        }

        /**
         * Sets the {@code rows} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder rows(List<LocalModelMachineRow> value) {
            this.rows = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public LocalModelMachineView build() {
            return new LocalModelMachineView(llamaServerPath, WireJson.required(modelsDirectory, "modelsDirectory"), WireJson.required(rows, "rows"), $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, llamaServerPath == null ? "llamaServerPath" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<LocalModelMachineView> {
        @Override
        public LocalModelMachineView deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, LocalModelMachineView.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "llamaServerPath");
            return new LocalModelMachineView(WireJson.readProperty(context, tree, "llamaServerPath", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "modelsDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "rows", new com.fasterxml.jackson.core.type.TypeReference<List<LocalModelMachineRow>>() {}), $explicitNulls);
        }
    }
}
