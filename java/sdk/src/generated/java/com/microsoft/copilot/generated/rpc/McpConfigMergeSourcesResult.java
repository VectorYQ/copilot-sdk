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
 * The composed MCP configuration and all omitted-source diagnostics.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpConfigMergeSourcesResult(
    /** The complete merged configuration, including source provenance. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("config") Object config,
    /** Workspace files or entries that did not load. */
    @JsonProperty("workspaceErrors") List<McpConfigSourceDiagnostic> workspaceErrors,
    /** Invalid user entries omitted while valid siblings remained. */
    @JsonProperty("userConfigErrors") List<McpConfigSourceDiagnostic> userConfigErrors,
    /** Plugin MCP config files or server entries omitted as invalid, as the loader's messages; absent when none. */
    @JsonProperty("pluginConfigErrors") List<String> pluginConfigErrors,
    /** Server names discovered through the on-device registry. */
    @JsonProperty("odrServerNames") List<String> odrServerNames,
    /** Registry servers disabled because their MSIX container is unavailable. */
    @JsonProperty("odrMsixDisabledServerNames") List<String> odrMsixDisabledServerNames
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private Object config;
        private boolean $presence0;
        private List<McpConfigSourceDiagnostic> workspaceErrors;
        private List<McpConfigSourceDiagnostic> userConfigErrors;
        private List<String> pluginConfigErrors;
        private List<String> odrServerNames;
        private List<String> odrMsixDisabledServerNames;

        /**
         * Sets the {@code config} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder config(Object value) {
            this.config = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code workspaceErrors} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder workspaceErrors(List<McpConfigSourceDiagnostic> value) {
            this.workspaceErrors = value;
            return this;
        }

        /**
         * Sets the {@code userConfigErrors} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder userConfigErrors(List<McpConfigSourceDiagnostic> value) {
            this.userConfigErrors = value;
            return this;
        }

        /**
         * Sets the {@code pluginConfigErrors} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder pluginConfigErrors(List<String> value) {
            this.pluginConfigErrors = value;
            return this;
        }

        /**
         * Sets the {@code odrServerNames} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder odrServerNames(List<String> value) {
            this.odrServerNames = value;
            return this;
        }

        /**
         * Sets the {@code odrMsixDisabledServerNames} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder odrMsixDisabledServerNames(List<String> value) {
            this.odrMsixDisabledServerNames = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpConfigMergeSourcesResult build() {
            return new McpConfigMergeSourcesResult(WireJson.required(config, "config", $presence0), WireJson.required(workspaceErrors, "workspaceErrors"),
                    WireJson.required(userConfigErrors, "userConfigErrors"), pluginConfigErrors, WireJson.required(odrServerNames, "odrServerNames"),
                    WireJson.required(odrMsixDisabledServerNames, "odrMsixDisabledServerNames"));
        }
    }
}

/**
 * A source file or server entry that the MCP composition omitted.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record McpConfigSourceDiagnostic(
    /** Source file that contains the problem. */
    @JsonProperty("path") String path,
    /** Diagnostic from the existing MCP parser. */
    @JsonProperty("message") String message,
    /** Either malformed, unreadable, or invalid-server. */
    @JsonProperty("reason") String reason
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String path;
        private String message;
        private String reason;

        /**
         * Sets the {@code path} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder path(String value) {
            this.path = value;
            return this;
        }

        /**
         * Sets the {@code message} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder message(String value) {
            this.message = value;
            return this;
        }

        /**
         * Sets the {@code reason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reason(String value) {
            this.reason = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public McpConfigSourceDiagnostic build() {
            return new McpConfigSourceDiagnostic(WireJson.required(path, "path"), WireJson.required(message, "message"), WireJson.required(reason, "reason"));
        }
    }
}
