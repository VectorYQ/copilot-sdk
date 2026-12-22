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
 * Forwards the runtime's own `tracing` records to the calling host.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record LoggingRuntimeForwardParams(
    /** The most verbose record level to forward when forwarding starts. */
    @JsonProperty("maxLevel") FileLogLevel maxLevel
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    LoggingRuntimeForwardParams {}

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
        private FileLogLevel maxLevel;

        /**
         * Sets the {@code maxLevel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder maxLevel(FileLogLevel value) {
            this.maxLevel = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public LoggingRuntimeForwardParams build() {
            if (maxLevel == null) throw new IllegalStateException("Missing required property: maxLevel");
            return new LoggingRuntimeForwardParams(maxLevel);
        }
    }
}
