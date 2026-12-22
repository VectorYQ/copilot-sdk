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
 * Lifetime, turn, steering, and use-cap caveats enforced natively by the runtime.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record GrantCaveats(
    /** Required RFC 3339 expiry timestamp strictly in the future and at most 24 hours from configure time. */
    @JsonProperty("expiresAt") String expiresAt,
    /** Optional client turn identifier (`clientTurnId`) binding this grant to a single turn; enters a pending-turn state when configured before `session.send` and expires on turn exit. */
    @JsonProperty("turnId") String turnId,
    /** When true (unconditionally enforced for `allow`; defaults to false when omitted for `attest`), invalidates the grant on any pending, in-flight, or admitted user steering or newer root human message after mint/turn-latch. */
    @JsonProperty("invalidateOnSteering") Boolean invalidateOnSteering,
    /** Optional in-memory atomic maximum number of uses (`>= 1`). Slots are reserved at permission check, committed at pre-dispatch receipt redemption for `allow` grants or at permission settlement for `attest` grants (subsequent pre-dispatch failure or cancellation does not refund an `attest` use), and released on denial or pre-settlement abort. */
    @JsonProperty("maxUses") Long maxUses
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public GrantCaveats {}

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
        private String expiresAt;
        private String turnId;
        private Boolean invalidateOnSteering;
        private Long maxUses;

        /**
         * Sets the {@code expiresAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder expiresAt(String value) {
            this.expiresAt = value;
            return this;
        }

        /**
         * Sets the {@code turnId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder turnId(String value) {
            this.turnId = value;
            return this;
        }

        /**
         * Sets the {@code invalidateOnSteering} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder invalidateOnSteering(Boolean value) {
            this.invalidateOnSteering = value;
            return this;
        }

        /**
         * Sets the {@code maxUses} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder maxUses(Long value) {
            this.maxUses = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public GrantCaveats build() {
            if (expiresAt == null) throw new IllegalStateException("Missing required property: expiresAt");
            return new GrantCaveats(expiresAt, turnId, invalidateOnSteering, maxUses);
        }
    }
}
