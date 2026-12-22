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
 * The fixed command that makes one manual host change. The runtime builds it only from its own table.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SandboxFixCommand(
    /** Program and arguments to run without a surrounding shell, in an interactive terminal. Starts with `sudo` unless the runtime runs as root, so any password prompt appears in that terminal. */
    @JsonProperty("argv") List<String> argv,
    /** True when the change weakens a security setting for every program on the machine, such as allowing unprivileged user namespaces. Ask for consent to it separately, and never run it as part of a package install. */
    @JsonProperty("lowersSecurity") Boolean lowersSecurity
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SandboxFixCommand {}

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
        private List<String> argv;
        private Boolean lowersSecurity;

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
         * Sets the {@code lowersSecurity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder lowersSecurity(Boolean value) {
            this.lowersSecurity = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SandboxFixCommand build() {
            if (argv == null) throw new IllegalStateException("Missing required property: argv");
            if (lowersSecurity == null) throw new IllegalStateException("Missing required property: lowersSecurity");
            return new SandboxFixCommand(argv, lowersSecurity);
        }
    }
}
