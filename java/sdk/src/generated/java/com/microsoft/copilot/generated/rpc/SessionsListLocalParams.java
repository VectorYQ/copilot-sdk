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
 * Lists persisted local sessions with optional filter and result limit pushdown.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionsListLocalParams(
    /** Maximum number of matching local sessions to return, ordered newest modified time first with ascending session ID tie-breaking. */
    @JsonProperty("limit") Long limit,
    /** Exact working directory filter, compared after lexical path normalization (case-insensitively on Windows). */
    @JsonProperty("cwd") String cwd,
    /** Repository filter (`owner/repo`), matched ASCII case-insensitively. */
    @JsonProperty("repository") String repository,
    /** Whether to include detached sessions. Defaults to `false` when omitted. */
    @JsonProperty("includeDetached") Boolean includeDetached
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    SessionsListLocalParams {}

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
        private Long limit;
        private String cwd;
        private String repository;
        private Boolean includeDetached;

        /**
         * Sets the {@code limit} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder limit(Long value) {
            this.limit = value;
            return this;
        }

        /**
         * Sets the {@code cwd} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder cwd(String value) {
            this.cwd = value;
            return this;
        }

        /**
         * Sets the {@code repository} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder repository(String value) {
            this.repository = value;
            return this;
        }

        /**
         * Sets the {@code includeDetached} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder includeDetached(Boolean value) {
            this.includeDetached = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionsListLocalParams build() {
            return new SessionsListLocalParams(limit, cwd, repository, includeDetached);
        }
    }
}
