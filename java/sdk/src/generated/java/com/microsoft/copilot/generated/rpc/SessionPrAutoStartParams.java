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
 * Start or replace the runtime-owned pull request automation controller for the session.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionPrAutoStartParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** GitHub repository owner (organization or user login). */
    @JsonProperty("owner") String owner,
    /** GitHub repository name. */
    @JsonProperty("repo") String repo,
    /** Pull request number. */
    @JsonProperty("number") Long number,
    /** Target goal for the pull request automation loop. */
    @JsonProperty("goal") PrAutoGoal goal,
    /** Optional GitHub host name (defaults to github.com). */
    @JsonProperty("host") String host,
    /** Optional additional user instructions carried into bounded action turns. */
    @JsonProperty("instructions") String instructions
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionPrAutoStartParams {}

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
        private String sessionId;
        private String owner;
        private String repo;
        private Long number;
        private PrAutoGoal goal;
        private String host;
        private String instructions;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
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
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder host(String value) {
            this.host = value;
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
        public SessionPrAutoStartParams build() {
            if (owner == null) throw new IllegalStateException("Missing required property: owner");
            if (repo == null) throw new IllegalStateException("Missing required property: repo");
            if (number == null) throw new IllegalStateException("Missing required property: number");
            if (goal == null) throw new IllegalStateException("Missing required property: goal");
            return new SessionPrAutoStartParams(sessionId, owner, repo, number, goal, host, instructions);
        }
    }
}
