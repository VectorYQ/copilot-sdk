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
 * The repository lookup and Mission Control eligibility outcome. `repositoryFound` is false when the supplied credential cannot see that repository; `ok` describes the Mission Control request and is meaningful only when the repository was found.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record CloudTasksGetMultiplayerEligibilityResult(
    /** Whether the supplied GitHub credential can resolve the repository. */
    @JsonProperty("repositoryFound") Boolean repositoryFound,
    /** Whether the Mission Control request succeeded. Meaningful only when `repositoryFound` is true. */
    @JsonProperty("ok") Boolean ok,
    /** Whether Mission Control allows multiplayer for the repository. Absent when the request failed. */
    @JsonProperty("eligible") Boolean eligible,
    /** The service-provided eligibility reason, or `repository_required` when the repository is unavailable to this credential. */
    @JsonProperty("reason") String reason,
    /** HTTP status code when the Mission Control request failed. */
    @JsonProperty("statusCode") Long statusCode,
    /** Human-readable explanation when the Mission Control request failed. */
    @JsonProperty("errorMessage") String errorMessage
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    CloudTasksGetMultiplayerEligibilityResult {}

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
        private Boolean repositoryFound;
        private Boolean ok;
        private Boolean eligible;
        private String reason;
        private Long statusCode;
        private String errorMessage;

        /**
         * Sets the {@code repositoryFound} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder repositoryFound(Boolean value) {
            this.repositoryFound = value;
            return this;
        }

        /**
         * Sets the {@code ok} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder ok(Boolean value) {
            this.ok = value;
            return this;
        }

        /**
         * Sets the {@code eligible} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder eligible(Boolean value) {
            this.eligible = value;
            return this;
        }

        /**
         * Sets the {@code reason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder reason(String value) {
            this.reason = value;
            return this;
        }

        /**
         * Sets the {@code statusCode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder statusCode(Long value) {
            this.statusCode = value;
            return this;
        }

        /**
         * Sets the {@code errorMessage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder errorMessage(String value) {
            this.errorMessage = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CloudTasksGetMultiplayerEligibilityResult build() {
            if (repositoryFound == null) throw new IllegalStateException("Missing required property: repositoryFound");
            if (ok == null) throw new IllegalStateException("Missing required property: ok");
            return new CloudTasksGetMultiplayerEligibilityResult(repositoryFound, ok, eligible, reason, statusCode, errorMessage);
        }
    }
}
