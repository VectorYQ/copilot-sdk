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
 * Full replacement snapshot for the session's ephemeral typed authority grants. An empty `grants` array clears all active grants.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record AuthorityGrantsUpdate(
    /** Strictly monotonically increasing host-issued revision, from 1 through 2^53 - 1 so every SDK represents it exactly. */
    @JsonProperty("revision") Long revision,
    /** Full replacement list of active grants (at most 64 grants, at most 16 KiB serialized). Pass an empty array to clear all active grants. */
    @JsonProperty("grants") List<AuthorityGrant> grants
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public AuthorityGrantsUpdate {}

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
        private Long revision;
        private List<AuthorityGrant> grants;

        /**
         * Sets the {@code revision} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder revision(Long value) {
            this.revision = value;
            return this;
        }

        /**
         * Sets the {@code grants} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder grants(List<AuthorityGrant> value) {
            this.grants = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AuthorityGrantsUpdate build() {
            if (revision == null) throw new IllegalStateException("Missing required property: revision");
            if (grants == null) throw new IllegalStateException("Missing required property: grants");
            return new AuthorityGrantsUpdate(revision, grants);
        }
    }
}
