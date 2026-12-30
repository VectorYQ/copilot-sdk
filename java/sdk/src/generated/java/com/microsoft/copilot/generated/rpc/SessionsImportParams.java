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
 * Input for a semantic session import.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = SessionsImportParams.$NullableDeserializer.class)
public record SessionsImportParams(
    /** Complete semantic JSONL input. */
    @JsonProperty("jsonl") String jsonl,
    /** Input file path used to resolve relative attachments. */
    @JsonProperty("inputPath") String inputPath,
    /** Absolute fallback directory supplied by the caller. */
    @JsonProperty("defaultWorkingDirectory") String defaultWorkingDirectory,
    /** Explicit directory override. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** Explicit session name override. */
    @JsonProperty("name") String name,
    /** Validate without creating a session. */
    @JsonProperty("dryRun") Boolean dryRun,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SessionsImportParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String jsonl;
        private String inputPath;
        private String defaultWorkingDirectory;
        private String workingDirectory;
        private String name;
        private Boolean dryRun;

        /**
         * Sets the {@code jsonl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder jsonl(String value) {
            this.jsonl = value;
            return this;
        }

        /**
         * Sets the {@code inputPath} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder inputPath(String value) {
            this.inputPath = value;
            return this;
        }

        /**
         * Sets the {@code defaultWorkingDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder defaultWorkingDirectory(String value) {
            this.defaultWorkingDirectory = value;
            return this;
        }

        /**
         * Sets the {@code workingDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder workingDirectory(String value) {
            this.workingDirectory = WireJson.trackNull(this.$explicitNulls, "workingDirectory", value);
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
            this.name = WireJson.trackNull(this.$explicitNulls, "name", value);
            return this;
        }

        /**
         * Sets the {@code dryRun} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder dryRun(Boolean value) {
            this.dryRun = WireJson.trackNull(this.$explicitNulls, "dryRun", value);
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsImportParams build() {
            return new SessionsImportParams(WireJson.required(jsonl, "jsonl"), WireJson.required(inputPath, "inputPath"), WireJson.required(defaultWorkingDirectory, "defaultWorkingDirectory"),
                    workingDirectory, name, dryRun, WireJson.explicitNulls($explicitNulls::contains, "workingDirectory", "name", "dryRun"));
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        return WireJson.nullProperties($explicitNulls, workingDirectory == null ? "workingDirectory" : null, name == null ? "name" : null, dryRun == null ? "dryRun" : null);
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<SessionsImportParams> {
        @Override
        public SessionsImportParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, SessionsImportParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "workingDirectory", "name", "dryRun");
            return new SessionsImportParams(WireJson.readProperty(context, tree, "jsonl", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "inputPath", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "defaultWorkingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "workingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "name", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "dryRun", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), $explicitNulls);
        }
    }
}
