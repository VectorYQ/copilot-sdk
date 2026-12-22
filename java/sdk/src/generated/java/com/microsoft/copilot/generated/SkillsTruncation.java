/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: session-events.schema.json

package com.microsoft.copilot.generated;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * Prompt-budget truncation summary when active model-invocable skills exceed `SKILL_CHAR_BUDGET`.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record SkillsTruncation(
    /** Active skill prompt character budget (`SKILL_CHAR_BUDGET`, default 15,000) */
    @JsonProperty("charBudget") Long charBudget,
    /** Total UTF-16 character length of all active model-invocable skill entries before truncation */
    @JsonProperty("totalChars") Long totalChars,
    /** Number of active model-invocable skills whose descriptions or entries were redacted to fit the budget */
    @JsonProperty("truncatedCount") Long truncatedCount
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public SkillsTruncation {}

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
        private Long charBudget;
        private Long totalChars;
        private Long truncatedCount;

        /**
         * Sets the {@code charBudget} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder charBudget(Long value) {
            this.charBudget = value;
            return this;
        }

        /**
         * Sets the {@code totalChars} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder totalChars(Long value) {
            this.totalChars = value;
            return this;
        }

        /**
         * Sets the {@code truncatedCount} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder truncatedCount(Long value) {
            this.truncatedCount = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SkillsTruncation build() {
            if (charBudget == null) throw new IllegalStateException("Missing required property: charBudget");
            if (totalChars == null) throw new IllegalStateException("Missing required property: totalChars");
            if (truncatedCount == null) throw new IllegalStateException("Missing required property: truncatedCount");
            return new SkillsTruncation(charBudget, totalChars, truncatedCount);
        }
    }
}
