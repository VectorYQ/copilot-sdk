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
 * Current status of the session's runtime-owned pull request automation controller.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record PrAutoStatusResult(
    /** Whether a pull request automation controller is currently active. */
    @JsonProperty("active") Boolean active,
    /** Current lifecycle state of the controller. */
    @JsonProperty("state") PrAutoState state,
    /** Repository owner for the watched pull request, when configured. */
    @JsonProperty("owner") String owner,
    /** Repository name for the watched pull request, when configured. */
    @JsonProperty("repo") String repo,
    /** Pull request number, when configured. */
    @JsonProperty("number") Long number,
    /** Target goal for the watched pull request, when configured. */
    @JsonProperty("goal") PrAutoGoal goal,
    /** Most recently observed pull request head commit SHA. */
    @JsonProperty("headSha") String headSha,
    /** Current wake transport mode. */
    @JsonProperty("transportMode") PrAutoTransportMode transportMode,
    /** Reason the controller is blocked, when state is blocked. */
    @JsonProperty("blockedReason") String blockedReason,
    /** Concise human-readable status summary. */
    @JsonProperty("summary") String summary,
    /** Configured user prompt or extra instructions for the active controller, when provided. */
    @JsonProperty("instructions") String instructions
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    PrAutoStatusResult {}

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
        private Boolean active;
        private PrAutoState state;
        private String owner;
        private String repo;
        private Long number;
        private PrAutoGoal goal;
        private String headSha;
        private PrAutoTransportMode transportMode;
        private String blockedReason;
        private String summary;
        private String instructions;

        /**
         * Sets the {@code active} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder active(Boolean value) {
            this.active = value;
            return this;
        }

        /**
         * Sets the {@code state} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder state(PrAutoState value) {
            this.state = value;
            return this;
        }

        /**
         * Sets the {@code owner} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder owner(String value) {
            this.owner = value;
            return this;
        }

        /**
         * Sets the {@code repo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder repo(String value) {
            this.repo = value;
            return this;
        }

        /**
         * Sets the {@code number} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder number(Long value) {
            this.number = value;
            return this;
        }

        /**
         * Sets the {@code goal} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder goal(PrAutoGoal value) {
            this.goal = value;
            return this;
        }

        /**
         * Sets the {@code headSha} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder headSha(String value) {
            this.headSha = value;
            return this;
        }

        /**
         * Sets the {@code transportMode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder transportMode(PrAutoTransportMode value) {
            this.transportMode = value;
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
         * Sets the {@code summary} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder summary(String value) {
            this.summary = value;
            return this;
        }

        /**
         * Sets the {@code instructions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder instructions(String value) {
            this.instructions = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public PrAutoStatusResult build() {
            if (active == null) throw new IllegalStateException("Missing required property: active");
            if (state == null) throw new IllegalStateException("Missing required property: state");
            return new PrAutoStatusResult(active, state, owner, repo, number, goal, headSha, transportMode, blockedReason, summary, instructions);
        }
    }
}
