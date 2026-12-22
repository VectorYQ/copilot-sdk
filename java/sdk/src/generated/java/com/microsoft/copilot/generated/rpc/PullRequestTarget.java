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
 * A pull request, identified independently of the forge that hosts it.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record PullRequestTarget(
    /** The repository the pull request belongs to. */
    @JsonProperty("repository") RepositoryTarget repository,
    /** Pull request number, from 1 through 2^53 - 1 so every SDK represents it exactly. */
    @JsonProperty("number") Long number,
    /** Canonical HTTPS URL of the pull request on `repository.host`, without credentials, query, or fragment; at most 2,048 characters. */
    @JsonProperty("url") String url
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public PullRequestTarget {}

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
        private RepositoryTarget repository;
        private Long number;
        private String url;

        /**
         * Sets the {@code repository} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder repository(RepositoryTarget value) {
            this.repository = value;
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
         * Sets the {@code url} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder url(String value) {
            this.url = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public PullRequestTarget build() {
            if (repository == null) throw new IllegalStateException("Missing required property: repository");
            if (number == null) throw new IllegalStateException("Missing required property: number");
            return new PullRequestTarget(repository, number, url);
        }
    }
}
