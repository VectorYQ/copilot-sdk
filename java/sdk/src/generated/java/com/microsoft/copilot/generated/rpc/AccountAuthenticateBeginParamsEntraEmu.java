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
 * Authenticate a GitHub Enterprise Managed User linked to an Entra identity.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class AccountAuthenticateBeginParamsEntraEmu extends AccountAuthenticateBeginParams {

    @JsonProperty("kind")
    private final String kind = "entraEmu";

    @Override
    public String getKind() { return kind; }

    /** The saved Entra base account to use. */
    @JsonProperty("baseAccountId")
    private String baseAccountId;

    /** When to prompt; omitted means silent then interactive. */
    @JsonProperty("interaction")
    private AuthenticateInteraction interaction;

    public String getBaseAccountId() { return baseAccountId; }
    public void setBaseAccountId(String baseAccountId) { this.baseAccountId = baseAccountId; }

    public AuthenticateInteraction getInteraction() { return interaction; }
    public void setInteraction(AuthenticateInteraction interaction) { this.interaction = interaction; }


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
        private String baseAccountId;
        private AuthenticateInteraction interaction;

        /**
         * Sets the {@code baseAccountId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder baseAccountId(String value) {
            this.baseAccountId = value;
            return this;
        }

        /**
         * Sets the {@code interaction} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder interaction(AuthenticateInteraction value) {
            this.interaction = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountAuthenticateBeginParamsEntraEmu build() {
            if (baseAccountId == null) throw new IllegalStateException("Missing required property: baseAccountId");
            AccountAuthenticateBeginParamsEntraEmu instance = new AccountAuthenticateBeginParamsEntraEmu();
            instance.setBaseAccountId(baseAccountId);
            instance.setInteraction(interaction);
            return instance;
        }
    }
}
