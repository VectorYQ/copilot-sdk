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
 * Application facts for the runtime-owned process telemetry pipeline.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record HostConfigureTelemetryParams(
    /** Resolved application telemetry policy and attribution. */
    @JsonProperty("options") HostTelemetryOptions options,
    /** Runtime telemetry service configuration serialized by the host. */
    @JsonProperty("hostConfigJson") String hostConfigJson,
    /** Attach native runtime backtraces to N-API errors for the rest of this process. Defaults to false. */
    @JsonProperty("nativeErrorBacktraces") Boolean nativeErrorBacktraces
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    HostConfigureTelemetryParams {}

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
        private HostTelemetryOptions options;
        private String hostConfigJson;
        private Boolean nativeErrorBacktraces;

        /**
         * Sets the {@code options} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder options(HostTelemetryOptions value) {
            this.options = value;
            return this;
        }

        /**
         * Sets the {@code hostConfigJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder hostConfigJson(String value) {
            this.hostConfigJson = value;
            return this;
        }

        /**
         * Sets the {@code nativeErrorBacktraces} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder nativeErrorBacktraces(Boolean value) {
            this.nativeErrorBacktraces = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public HostConfigureTelemetryParams build() {
            if (options == null) throw new IllegalStateException("Missing required property: options");
            if (hostConfigJson == null) throw new IllegalStateException("Missing required property: hostConfigJson");
            return new HostConfigureTelemetryParams(options, hostConfigJson, nativeErrorBacktraces);
        }
    }
}
