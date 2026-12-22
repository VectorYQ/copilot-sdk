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
 * One step of sandbox verification.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SandboxVerificationCheck(
    /** Known values, in order: `bwrap` (a Bubblewrap sandbox starts), `sandboxFilesystem` (a sandbox writes a read/write path and is refused a read-only and a denied one), `sandboxNetwork` (a sandbox with a private network starts and, when the host reaches the probe URL without a proxy, reaches it too) and `network` (the host reaches the probe URL without the sandbox; reported only when curl is installed, and informational). Later runtimes can add identifiers. */
    @JsonProperty("id") String id,
    /** Whether the check succeeded. */
    @JsonProperty("passed") Boolean passed,
    /** Why the check failed. Present only when `passed` is false. */
    @JsonProperty("detail") String detail
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SandboxVerificationCheck {}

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
        private String id;
        private Boolean passed;
        private String detail;

        /**
         * Sets the {@code id} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder id(String value) {
            this.id = value;
            return this;
        }

        /**
         * Sets the {@code passed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder passed(Boolean value) {
            this.passed = value;
            return this;
        }

        /**
         * Sets the {@code detail} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder detail(String value) {
            this.detail = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxVerificationCheck build() {
            if (id == null) throw new IllegalStateException("Missing required property: id");
            if (passed == null) throw new IllegalStateException("Missing required property: passed");
            return new SandboxVerificationCheck(id, passed, detail);
        }
    }
}
