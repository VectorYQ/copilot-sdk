/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * Cheap activity flags from one canonical local session.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsListActiveActivity(
    /** Native identity of this session. */
    @JsonProperty("sessionId") String sessionId,
    /** Whether this session's agent turn is active, excluding its queue processor. */
    @JsonProperty("turnControllerActive") Boolean turnControllerActive,
    /** Whether a turn, queue processor, or other resume work is active. */
    @JsonProperty("hasActiveResumeWork") Boolean hasActiveResumeWork
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionsListActiveActivity {}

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
        private String sessionId;
        private Boolean turnControllerActive;
        private Boolean hasActiveResumeWork;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code turnControllerActive} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder turnControllerActive(Boolean value) {
            this.turnControllerActive = value;
            return this;
        }

        /**
         * Sets the {@code hasActiveResumeWork} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hasActiveResumeWork(Boolean value) {
            this.hasActiveResumeWork = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsListActiveActivity build() {
            if (sessionId == null) throw new IllegalStateException("Missing required property: sessionId");
            if (turnControllerActive == null) throw new IllegalStateException("Missing required property: turnControllerActive");
            if (hasActiveResumeWork == null) throw new IllegalStateException("Missing required property: hasActiveResumeWork");
            return new SessionsListActiveActivity(sessionId, turnControllerActive, hasActiveResumeWork);
        }
    }
}
