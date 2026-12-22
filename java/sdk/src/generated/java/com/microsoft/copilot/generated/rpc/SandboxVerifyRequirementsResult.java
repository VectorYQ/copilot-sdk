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
import java.util.List;

/**
 * Result of running the sandbox for real to check that its host dependencies work.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SandboxVerifyRequirementsResult(
    /** Whether every check except `network` passed. Whether the host is online says nothing about the sandbox, so `network` never decides readiness. */
    @JsonProperty("passed") Boolean passed,
    /** True when every check passed but this runtime process still reports the sandbox as unsupported, because it probed the host before the fix. Restart the process so sessions can use the sandbox and the unsupported warning stops. A network capability the process refused is re-checked in place and never requires a restart. */
    @JsonProperty("restartRequired") Boolean restartRequired,
    /** The checks that ran, in order. Empty on platforms other than Linux, where `passed` reports host support. */
    @JsonProperty("checks") List<SandboxVerificationCheck> checks
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SandboxVerifyRequirementsResult {}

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
        private Boolean passed;
        private Boolean restartRequired;
        private List<SandboxVerificationCheck> checks;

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
         * Sets the {@code restartRequired} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder restartRequired(Boolean value) {
            this.restartRequired = value;
            return this;
        }

        /**
         * Sets the {@code checks} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder checks(List<SandboxVerificationCheck> value) {
            this.checks = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxVerifyRequirementsResult build() {
            if (passed == null) throw new IllegalStateException("Missing required property: passed");
            if (restartRequired == null) throw new IllegalStateException("Missing required property: restartRequired");
            if (checks == null) throw new IllegalStateException("Missing required property: checks");
            return new SandboxVerifyRequirementsResult(passed, restartRequired, checks);
        }
    }
}
