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
 * Whether the user can escalate the current Auto or Fusion turn to a stronger pre-minted model or plan.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record EscalationAvailability(
    /** Whether escalation is available for this turn. */
    @JsonProperty("available") Boolean available,
    /** Validated escalation target that will run when available. */
    @JsonProperty("target") EscalationTarget target,
    /** Machine-readable reason why escalation is unavailable (e.g. `already_at_ceiling`, `non_solo_pattern`, `uncarded_model`, `no_eligible_target`). */
    @JsonProperty("unavailableReason") String unavailableReason
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public EscalationAvailability {}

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
        private Boolean available;
        private EscalationTarget target;
        private String unavailableReason;

        /**
         * Sets the {@code available} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder available(Boolean value) {
            this.available = value;
            return this;
        }

        /**
         * Sets the {@code target} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder target(EscalationTarget value) {
            this.target = value;
            return this;
        }

        /**
         * Sets the {@code unavailableReason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder unavailableReason(String value) {
            this.unavailableReason = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public EscalationAvailability build() {
            if (available == null) throw new IllegalStateException("Missing required property: available");
            return new EscalationAvailability(available, target, unavailableReason);
        }
    }
}
