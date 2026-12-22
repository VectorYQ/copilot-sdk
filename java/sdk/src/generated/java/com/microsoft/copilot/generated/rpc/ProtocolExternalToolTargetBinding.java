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
 * How a caller-implemented tool binds its target to one of the session's host-bound targets.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record ProtocolExternalToolTargetBinding(
    /** The session's host-bound target the tool acts on when its call names none. */
    @JsonProperty("target") ProtocolExternalToolBoundTarget target,
    /** The tool's own input parameters that name a target explicitly. A call
that passes one acts on what it names. Each must be a property of the
tool's input schema. Omit when no argument can name a target. */
    @JsonProperty("arguments") ProtocolExternalToolTargetArguments arguments
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public ProtocolExternalToolTargetBinding {}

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
        private ProtocolExternalToolBoundTarget target;
        private ProtocolExternalToolTargetArguments arguments;

        /**
         * Sets the {@code target} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder target(ProtocolExternalToolBoundTarget value) {
            this.target = value;
            return this;
        }

        /**
         * Sets the {@code arguments} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder arguments(ProtocolExternalToolTargetArguments value) {
            this.arguments = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ProtocolExternalToolTargetBinding build() {
            if (target == null) throw new IllegalStateException("Missing required property: target");
            return new ProtocolExternalToolTargetBinding(target, arguments);
        }
    }
}
