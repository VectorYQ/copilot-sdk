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
 * What came of a `suggest` request: a suggestion's `id`, or why there is none. The suggestion is also in `next_action_prediction.changed`.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SessionNextActionPredictionSuggestResult(
    /** The suggestion's `id`: the open suggestion that already fits, or the one a prediction made. Absent exactly when `reason` is set. */
    @JsonProperty("suggestionId") String suggestionId,
    /** Why there is no suggestion, set exactly when `suggestionId` is absent: `disabled` (suggestions are off), `ineligible` (none can be made now), `declined` (the prediction offered nothing that still fits), `failed` or `cancelled` (newer context replaced it). */
    @JsonProperty("reason") String reason
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SessionNextActionPredictionSuggestResult {}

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
        private String suggestionId;
        private String reason;

        /**
         * Sets the {@code suggestionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder suggestionId(String value) {
            this.suggestionId = value;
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
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionNextActionPredictionSuggestResult build() {
            return new SessionNextActionPredictionSuggestResult(suggestionId, reason);
        }
    }
}
