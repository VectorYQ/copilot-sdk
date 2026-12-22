/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: session-events.schema.json

package com.microsoft.copilot.generated;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.microsoft.copilot.CopilotExperimental;

/**
 * Experimental. What this tool call reported to the session's sandbox decision stream, counted when each decision was handed to the emitter. A missing count means zero. Carries no command, path, resource or identifier.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record ToolExecutionCompleteSandboxEnforcement(
    /** Sandbox decisions this call produced, whether or not their delivery then succeeded. A consumer that received fewer `sandbox.decision` events for this call lost the difference. Zero when the call reported nothing, which includes tools that have no sandbox enforcement point. */
    @JsonProperty("decisionCount") Long decisionCount,
    /** Processes started under an enforcing sandbox. */
    @JsonProperty("engagedCount") Long engagedCount,
    /** Sandboxed processes started in record-and-allow mode, which keeps the network policy but does not enforce the filesystem policy. */
    @JsonProperty("permissiveCount") Long permissiveCount,
    /** Processes started with no sandbox governing them. */
    @JsonProperty("inactiveCount") Long inactiveCount,
    /** Sandboxed launches that failed before the process started. */
    @JsonProperty("failedCount") Long failedCount,
    /** Accesses an enforcement point refused. */
    @JsonProperty("deniedCount") Long deniedCount,
    /** Whether the runtime saw every sandboxed process this call started finish and checked its result for sandbox denials. False when the call returned while a sandboxed process kept running in the background, or ended before its result was checked, so a denial was not reported. Absent when the call started no sandboxed process. */
    @JsonProperty("outcomeObserved") Boolean outcomeObserved
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public ToolExecutionCompleteSandboxEnforcement {}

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
        private Long decisionCount;
        private Long engagedCount;
        private Long permissiveCount;
        private Long inactiveCount;
        private Long failedCount;
        private Long deniedCount;
        private Boolean outcomeObserved;

        /**
         * Sets the {@code decisionCount} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder decisionCount(Long value) {
            this.decisionCount = value;
            return this;
        }

        /**
         * Sets the {@code engagedCount} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder engagedCount(Long value) {
            this.engagedCount = value;
            return this;
        }

        /**
         * Sets the {@code permissiveCount} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder permissiveCount(Long value) {
            this.permissiveCount = value;
            return this;
        }

        /**
         * Sets the {@code inactiveCount} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder inactiveCount(Long value) {
            this.inactiveCount = value;
            return this;
        }

        /**
         * Sets the {@code failedCount} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder failedCount(Long value) {
            this.failedCount = value;
            return this;
        }

        /**
         * Sets the {@code deniedCount} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder deniedCount(Long value) {
            this.deniedCount = value;
            return this;
        }

        /**
         * Sets the {@code outcomeObserved} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder outcomeObserved(Boolean value) {
            this.outcomeObserved = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ToolExecutionCompleteSandboxEnforcement build() {
            if (decisionCount == null) throw new IllegalStateException("Missing required property: decisionCount");
            return new ToolExecutionCompleteSandboxEnforcement(decisionCount, engagedCount, permissiveCount, inactiveCount, failedCount, deniedCount, outcomeObserved);
        }
    }
}
