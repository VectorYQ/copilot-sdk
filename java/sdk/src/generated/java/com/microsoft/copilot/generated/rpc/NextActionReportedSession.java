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
import java.util.List;

/**
 * A session the client lists that the runtime doesn't run.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record NextActionReportedSession(
    /** The client's ID for it. */
    @JsonProperty("id") String id,
    /** Its title. */
    @JsonProperty("title") String title,
    /** When it was last active, in milliseconds since the Unix epoch. */
    @JsonProperty("updatedAt") Double updatedAt,
    /** Its repository, as `owner/name`. */
    @JsonProperty("repository") String repository,
    /** Its branch. */
    @JsonProperty("branch") String branch,
    /** Its first turn and its latest ones, oldest first. */
    @JsonProperty("turns") List<NextActionReportedTurn> turns
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public NextActionReportedSession {}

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
        private String id;
        private String title;
        private Double updatedAt;
        private String repository;
        private String branch;
        private List<NextActionReportedTurn> turns;

        /**
         * Sets the {@code id} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder id(String value) {
            this.id = value;
            return this;
        }

        /**
         * Sets the {@code title} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder title(String value) {
            this.title = value;
            return this;
        }

        /**
         * Sets the {@code updatedAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder updatedAt(Double value) {
            this.updatedAt = value;
            return this;
        }

        /**
         * Sets the {@code repository} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder repository(String value) {
            this.repository = value;
            return this;
        }

        /**
         * Sets the {@code branch} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder branch(String value) {
            this.branch = value;
            return this;
        }

        /**
         * Sets the {@code turns} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder turns(List<NextActionReportedTurn> value) {
            this.turns = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public NextActionReportedSession build() {
            if (id == null) throw new IllegalStateException("Missing required property: id");
            if (title == null) throw new IllegalStateException("Missing required property: title");
            if (updatedAt == null) throw new IllegalStateException("Missing required property: updatedAt");
            if (turns == null) throw new IllegalStateException("Missing required property: turns");
            return new NextActionReportedSession(id, title, updatedAt, repository, branch, turns);
        }
    }
}
