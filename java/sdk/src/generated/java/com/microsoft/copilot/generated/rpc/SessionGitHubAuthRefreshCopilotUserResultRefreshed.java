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
 * The refresh succeeded for the session's current authentication.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class SessionGitHubAuthRefreshCopilotUserResultRefreshed extends SessionGitHubAuthRefreshCopilotUserResult {

    @JsonProperty("status")
    private final String status = "refreshed";

    @Override
    public String getStatus() { return status; }

    /** Credential-free identity with the fetched Copilot user metadata. */
    @JsonProperty("authInfo")
    private AuthIdentity authInfo;

    public AuthIdentity getAuthInfo() { return authInfo; }
    public void setAuthInfo(AuthIdentity authInfo) { this.authInfo = authInfo; }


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
        private AuthIdentity authInfo;

        /**
         * Sets the {@code authInfo} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder authInfo(AuthIdentity value) {
            this.authInfo = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionGitHubAuthRefreshCopilotUserResultRefreshed build() {
            if (authInfo == null) throw new IllegalStateException("Missing required property: authInfo");
            SessionGitHubAuthRefreshCopilotUserResultRefreshed instance = new SessionGitHubAuthRefreshCopilotUserResultRefreshed();
            instance.setAuthInfo(authInfo);
            return instance;
        }
    }
}
