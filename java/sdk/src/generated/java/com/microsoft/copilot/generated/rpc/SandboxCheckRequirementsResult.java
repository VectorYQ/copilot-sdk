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
 * Every host dependency of the command sandbox and how to install the missing ones. Only Linux has installable dependencies; other platforms report no requirements.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SandboxCheckRequirementsResult(
    /** Each requirement, in display order. Empty when `blockedReason` is set and on platforms other than Linux. */
    @JsonProperty("requirements") List<SandboxRequirement> requirements,
    /** Command that installs the requirements whose fix is `install`. Absent when nothing can be installed. */
    @JsonProperty("install") SandboxInstallPlan install,
    /** Why the sandbox cannot run on this host whatever is installed, such as Alpine Linux, or on other platforms the host's unsupported reason. */
    @JsonProperty("blockedReason") String blockedReason
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SandboxCheckRequirementsResult {}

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
        private List<SandboxRequirement> requirements;
        private SandboxInstallPlan install;
        private String blockedReason;

        /**
         * Sets the {@code requirements} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder requirements(List<SandboxRequirement> value) {
            this.requirements = value;
            return this;
        }

        /**
         * Sets the {@code install} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder install(SandboxInstallPlan value) {
            this.install = value;
            return this;
        }

        /**
         * Sets the {@code blockedReason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder blockedReason(String value) {
            this.blockedReason = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxCheckRequirementsResult build() {
            if (requirements == null) throw new IllegalStateException("Missing required property: requirements");
            return new SandboxCheckRequirementsResult(requirements, install, blockedReason);
        }
    }
}
