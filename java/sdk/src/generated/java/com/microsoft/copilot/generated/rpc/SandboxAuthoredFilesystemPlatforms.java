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
 * Verbatim authored OS branches under userPolicy.filesystem.platforms.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SandboxAuthoredFilesystemPlatforms(
    /** Authored Windows filesystem path overrides, if present. */
    @JsonProperty("windows") SandboxAuthoredFilesystemPlatform windows,
    /** Authored Linux filesystem path overrides, if present. */
    @JsonProperty("linux") SandboxAuthoredFilesystemPlatform linux,
    /** Authored macOS filesystem path overrides, if present. */
    @JsonProperty("macos") SandboxAuthoredFilesystemPlatform macos
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SandboxAuthoredFilesystemPlatforms {}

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
        private SandboxAuthoredFilesystemPlatform windows;
        private SandboxAuthoredFilesystemPlatform linux;
        private SandboxAuthoredFilesystemPlatform macos;

        /**
         * Sets the {@code windows} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder windows(SandboxAuthoredFilesystemPlatform value) {
            this.windows = value;
            return this;
        }

        /**
         * Sets the {@code linux} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder linux(SandboxAuthoredFilesystemPlatform value) {
            this.linux = value;
            return this;
        }

        /**
         * Sets the {@code macos} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder macos(SandboxAuthoredFilesystemPlatform value) {
            this.macos = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxAuthoredFilesystemPlatforms build() {
            return new SandboxAuthoredFilesystemPlatforms(windows, linux, macos);
        }
    }
}
