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
 * One host dependency of the command sandbox.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SandboxRequirement(
    /** Stable identifier. Known values: `bubblewrap`, `slirp4netns`, `util_linux`, `iproute2`, `iptables`, `iptables_backend`, `nf_conntrack`, `dev_net_tun`, `namespaces` and `shell_tools`. Later runtimes can add identifiers. */
    @JsonProperty("id") String id,
    /** Human-readable name. */
    @JsonProperty("label") String label,
    /** The kind of dependency. */
    @JsonProperty("kind") SandboxRequirementKind kind,
    /** Whether the requirement is met. */
    @JsonProperty("status") SandboxRequirementStatus status,
    /** What the sandbox needs, such as `≥ 0.5.0` or `read/write`. */
    @JsonProperty("expected") String expected,
    /** What the host has, such as an installed version. Absent when missing or unknown. */
    @JsonProperty("actual") String actual,
    /** How to fix it when it is not met. */
    @JsonProperty("fix") SandboxRequirementFix fix,
    /** Package that provides it on this host's package manager, when known. */
    @JsonProperty("package") String package_,
    /** What is wrong and, for a manual fix, what to change. */
    @JsonProperty("detail") String detail,
    /** Command that makes the manual change `detail` describes, such as loading a kernel module or setting a sysctl. Present only when `fix` is `manual`, the runtime knows the command, and this user can become root on the kernel it changes; never in a container. */
    @JsonProperty("fixCommand") SandboxFixCommand fixCommand
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SandboxRequirement {}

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
        private String label;
        private SandboxRequirementKind kind;
        private SandboxRequirementStatus status;
        private String expected;
        private String actual;
        private SandboxRequirementFix fix;
        private String package_;
        private String detail;
        private SandboxFixCommand fixCommand;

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
         * Sets the {@code label} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder label(String value) {
            this.label = value;
            return this;
        }

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder kind(SandboxRequirementKind value) {
            this.kind = value;
            return this;
        }

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder status(SandboxRequirementStatus value) {
            this.status = value;
            return this;
        }

        /**
         * Sets the {@code expected} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder expected(String value) {
            this.expected = value;
            return this;
        }

        /**
         * Sets the {@code actual} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder actual(String value) {
            this.actual = value;
            return this;
        }

        /**
         * Sets the {@code fix} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder fix(SandboxRequirementFix value) {
            this.fix = value;
            return this;
        }

        /**
         * Sets the {@code package} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder package_(String value) {
            this.package_ = value;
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
         * Sets the {@code fixCommand} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder fixCommand(SandboxFixCommand value) {
            this.fixCommand = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxRequirement build() {
            if (id == null) throw new IllegalStateException("Missing required property: id");
            if (label == null) throw new IllegalStateException("Missing required property: label");
            if (kind == null) throw new IllegalStateException("Missing required property: kind");
            if (status == null) throw new IllegalStateException("Missing required property: status");
            if (fix == null) throw new IllegalStateException("Missing required property: fix");
            return new SandboxRequirement(id, label, kind, status, expected, actual, fix, package_, detail, fixCommand);
        }
    }
}
