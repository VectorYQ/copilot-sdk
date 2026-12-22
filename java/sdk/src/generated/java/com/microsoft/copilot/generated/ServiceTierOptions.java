/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: session-events.schema.json

package com.microsoft.copilot.generated;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.microsoft.copilot.CopilotExperimental;

/**
 * Service tier preference for the session's model requests. The preference persists across model switches and resume. `flex` applies only to requests whose resolved model advertises it in `supportedServiceTiers`; other requests use the standard tier and the session emits a `service_tier_unsupported` warning when the effective tier changes. Auxiliary requests such as compaction and title generation always use the standard tier.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record ServiceTierOptions(
    /** Requested service tier. `default` turns flex processing off. */
    @JsonProperty("tier") ServiceTier tier,
    /** Maximum time, in seconds, a request may keep retrying while flex capacity is unavailable, measured from the first refusal and including the refused requests as well as the waits between them; it restarts after any other outcome. Defaults to 300 when omitted. Ignored for the standard tier. A flex turn can run far longer than the 60-second default `sendAndWait` timeout; that timeout only stops waiting and does not abort the turn, so pass a longer timeout or listen for `session.idle`. */
    @JsonProperty("timeoutSeconds") Long timeoutSeconds,
    /** Tier to retry a request on when flex capacity stays unavailable past `timeoutSeconds`. Only `default` is accepted. The runtime retries just that request on the standard tier, emits an ephemeral `session.info` with `infoType: "service_tier_fallback"` in root sessions, and continues the run; the preference stays `flex`, so later requests use flex again. When omitted, the request fails with a `capacity` error instead. Ignored for the standard tier. */
    @JsonProperty("fallbackTier") ServiceTier fallbackTier
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public ServiceTierOptions {}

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
        private ServiceTier tier;
        private Long timeoutSeconds;
        private ServiceTier fallbackTier;

        /**
         * Sets the {@code tier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder tier(ServiceTier value) {
            this.tier = value;
            return this;
        }

        /**
         * Sets the {@code timeoutSeconds} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder timeoutSeconds(Long value) {
            this.timeoutSeconds = value;
            return this;
        }

        /**
         * Sets the {@code fallbackTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder fallbackTier(ServiceTier value) {
            this.fallbackTier = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ServiceTierOptions build() {
            if (tier == null) throw new IllegalStateException("Missing required property: tier");
            return new ServiceTierOptions(tier, timeoutSeconds, fallbackTier);
        }
    }
}
