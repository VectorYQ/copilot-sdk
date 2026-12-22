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
 * The fixed command that installs every requirement whose fix is `install`. The runtime builds it only from its own package table.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SandboxInstallPlan(
    /** The host's package manager: `apt`, `dnf`, `yum`, `zypper` or `pacman`. */
    @JsonProperty("packageManager") String packageManager,
    /** Packages the command installs. */
    @JsonProperty("packages") List<String> packages,
    /** Program and arguments to run without a surrounding shell, in an interactive terminal. Starts with `sudo` unless the runtime runs as root, so any password prompt appears in that terminal; the package manager itself runs non-interactively. */
    @JsonProperty("argv") List<String> argv
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SandboxInstallPlan {}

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
        private String packageManager;
        private List<String> packages;
        private List<String> argv;

        /**
         * Sets the {@code packageManager} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder packageManager(String value) {
            this.packageManager = value;
            return this;
        }

        /**
         * Sets the {@code packages} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder packages(List<String> value) {
            this.packages = value;
            return this;
        }

        /**
         * Sets the {@code argv} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder argv(List<String> value) {
            this.argv = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxInstallPlan build() {
            if (packageManager == null) throw new IllegalStateException("Missing required property: packageManager");
            if (packages == null) throw new IllegalStateException("Missing required property: packages");
            if (argv == null) throw new IllegalStateException("Missing required property: argv");
            return new SandboxInstallPlan(packageManager, packages, argv);
        }
    }
}
