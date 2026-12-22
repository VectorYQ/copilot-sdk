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
 * Verbatim authored userPolicy.filesystem projection preserving missing keys vs explicit empty arrays.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxAuthoredFilesystem(
    /** Authored shared read/write paths, if the key is present. */
    @JsonProperty("readwritePaths") List<String> readwritePaths,
    /** Authored shared read-only paths, if the key is present. */
    @JsonProperty("readonlyPaths") List<String> readonlyPaths,
    /** Authored shared denied paths, if the key is present. */
    @JsonProperty("deniedPaths") List<String> deniedPaths,
    /** Authored shared enumerate-only paths, if the key is present. */
    @JsonProperty("enumeratePaths") List<String> enumeratePaths,
    /** Authored per-OS filesystem overrides under userPolicy.filesystem.platforms, if present. */
    @JsonProperty("platforms") SandboxAuthoredFilesystemPlatforms platforms
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SandboxAuthoredFilesystem {}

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
        private List<String> readwritePaths;
        private List<String> readonlyPaths;
        private List<String> deniedPaths;
        private List<String> enumeratePaths;
        private SandboxAuthoredFilesystemPlatforms platforms;

        /**
         * Sets the {@code readwritePaths} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder readwritePaths(List<String> value) {
            this.readwritePaths = value;
            return this;
        }

        /**
         * Sets the {@code readonlyPaths} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder readonlyPaths(List<String> value) {
            this.readonlyPaths = value;
            return this;
        }

        /**
         * Sets the {@code deniedPaths} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder deniedPaths(List<String> value) {
            this.deniedPaths = value;
            return this;
        }

        /**
         * Sets the {@code enumeratePaths} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder enumeratePaths(List<String> value) {
            this.enumeratePaths = value;
            return this;
        }

        /**
         * Sets the {@code platforms} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder platforms(SandboxAuthoredFilesystemPlatforms value) {
            this.platforms = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxAuthoredFilesystem build() {
            return new SandboxAuthoredFilesystem(readwritePaths, readonlyPaths, deniedPaths, enumeratePaths, platforms);
        }
    }
}
