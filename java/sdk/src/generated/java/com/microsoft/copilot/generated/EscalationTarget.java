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
import java.util.List;

/**
 * Validated model or Fusion workflow plan that escalation targets.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record EscalationTarget(
    /** Concrete primary model ID for the escalated target. */
    @JsonProperty("modelId") String modelId,
    /** Planned reasoning effort for the escalated target model, when applicable. */
    @JsonProperty("reasoningEffort") String reasoningEffort,
    /** Fusion orchestration pattern planned for escalation (e.g. `cascade` or `solo`), omitted for single-model Auto escalation. */
    @JsonProperty("pattern") String pattern,
    /** Ordered list of planned steps for a Fusion escalation target (describing planned roles, models, and efforts, not a guarantee every step ran), omitted for single-model Auto escalation. */
    @JsonProperty("steps") List<EscalationTargetStep> steps
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public EscalationTarget {}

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
        private String modelId;
        private String reasoningEffort;
        private String pattern;
        private List<EscalationTargetStep> steps;

        /**
         * Sets the {@code modelId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder modelId(String value) {
            this.modelId = value;
            return this;
        }

        /**
         * Sets the {@code reasoningEffort} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder reasoningEffort(String value) {
            this.reasoningEffort = value;
            return this;
        }

        /**
         * Sets the {@code pattern} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder pattern(String value) {
            this.pattern = value;
            return this;
        }

        /**
         * Sets the {@code steps} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder steps(List<EscalationTargetStep> value) {
            this.steps = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public EscalationTarget build() {
            if (modelId == null) throw new IllegalStateException("Missing required property: modelId");
            return new EscalationTarget(modelId, reasoningEffort, pattern, steps);
        }
    }
}
