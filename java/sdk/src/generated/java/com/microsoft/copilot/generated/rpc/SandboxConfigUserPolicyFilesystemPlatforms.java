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
 * Sparse per-execution-OS filesystem path branches merged after the common lists before policy composition.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SandboxConfigUserPolicyFilesystemPlatforms(
    /** Filesystem rules applied when the execution host is Windows. */
    @JsonProperty("windows") SandboxConfigUserPolicyFilesystemPlatform windows,
    /** Filesystem rules applied when the execution host is Linux (including native WSL runtimes). */
    @JsonProperty("linux") SandboxConfigUserPolicyFilesystemPlatform linux,
    /** Filesystem rules applied when the execution host is macOS. */
    @JsonProperty("macos") SandboxConfigUserPolicyFilesystemPlatform macos
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SandboxConfigUserPolicyFilesystemPlatforms {}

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
        private SandboxConfigUserPolicyFilesystemPlatform windows;
        private SandboxConfigUserPolicyFilesystemPlatform linux;
        private SandboxConfigUserPolicyFilesystemPlatform macos;

        /**
         * Sets the {@code windows} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder windows(SandboxConfigUserPolicyFilesystemPlatform value) {
            this.windows = value;
            return this;
        }

        /**
         * Sets the {@code linux} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder linux(SandboxConfigUserPolicyFilesystemPlatform value) {
            this.linux = value;
            return this;
        }

        /**
         * Sets the {@code macos} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder macos(SandboxConfigUserPolicyFilesystemPlatform value) {
            this.macos = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxConfigUserPolicyFilesystemPlatforms build() {
            return new SandboxConfigUserPolicyFilesystemPlatforms(windows, linux, macos);
        }
    }
}
