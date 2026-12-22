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
 * Silently authenticate Microsoft 365 Copilot with a saved Entra identity.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class AccountAuthenticateBeginParamsMicrosoft365Copilot extends AccountAuthenticateBeginParams {

    @JsonProperty("kind")
    private final String kind = "microsoft365Copilot";

    @Override
    public String getKind() { return kind; }

    /** The saved Entra base account to use. */
    @JsonProperty("baseAccountId")
    private String baseAccountId;

    public String getBaseAccountId() { return baseAccountId; }
    public void setBaseAccountId(String baseAccountId) { this.baseAccountId = baseAccountId; }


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
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountAuthenticateBeginParamsMicrosoft365Copilot build() {
            if (baseAccountId == null) throw new IllegalStateException("Missing required property: baseAccountId");
            AccountAuthenticateBeginParamsMicrosoft365Copilot instance = new AccountAuthenticateBeginParamsMicrosoft365Copilot();
            instance.setBaseAccountId(baseAccountId);
            return instance;
        }
    }
}
