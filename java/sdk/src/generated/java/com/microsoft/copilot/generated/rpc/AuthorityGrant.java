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
 * One typed, caveated, ephemeral authority grant minted out-of-band by the session's owning host.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record AuthorityGrant(
    /** Unique host-issued identifier for this grant within the set (1..=128 ASCII characters matching `[A-Za-z0-9._:-]`). */
    @JsonProperty("grantId") String grantId,
    /** Structured lookup predicate selecting which tool calls this grant covers. */
    @JsonProperty("matcher") Object matcher,
    /** Lifetime, turn, steering, and use-cap caveats enforced natively by the runtime. */
    @JsonProperty("caveats") GrantCaveats caveats,
    /** Whether matching calls skip the judge (`allow`, closed-world host-owned actions only) or supply a verified factual claim to the judge (`attest`). */
    @JsonProperty("effect") Object effect
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public AuthorityGrant {}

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
        private String grantId;
        private Object matcher;
        private GrantCaveats caveats;
        private Object effect;

        /**
         * Sets the {@code grantId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder grantId(String value) {
            this.grantId = value;
            return this;
        }

        /**
         * Sets the {@code matcher} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder matcher(Object value) {
            this.matcher = value;
            return this;
        }

        /**
         * Sets the {@code caveats} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder caveats(GrantCaveats value) {
            this.caveats = value;
            return this;
        }

        /**
         * Sets the {@code effect} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder effect(Object value) {
            this.effect = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AuthorityGrant build() {
            if (grantId == null) throw new IllegalStateException("Missing required property: grantId");
            if (matcher == null) throw new IllegalStateException("Missing required property: matcher");
            if (caveats == null) throw new IllegalStateException("Missing required property: caveats");
            if (effect == null) throw new IllegalStateException("Missing required property: effect");
            return new AuthorityGrant(grantId, matcher, caveats, effect);
        }
    }
}
