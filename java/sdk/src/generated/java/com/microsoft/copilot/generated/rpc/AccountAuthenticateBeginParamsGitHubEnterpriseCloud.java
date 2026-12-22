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
 * Authenticate to a GitHub Enterprise Cloud host.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class AccountAuthenticateBeginParamsGitHubEnterpriseCloud extends AccountAuthenticateBeginParams {

    @JsonProperty("kind")
    private final String kind = "gitHubEnterpriseCloud";

    @Override
    public String getKind() { return kind; }

    /** GitHub Enterprise Cloud hostname or URL. */
    @JsonProperty("host")
    private String host;

    /** Authorization method; omitted means web. */
    @JsonProperty("method")
    private AuthenticateMethod method;

    public String getHost() { return host; }
    public void setHost(String host) { this.host = host; }

    public AuthenticateMethod getMethod() { return method; }
    public void setMethod(AuthenticateMethod method) { this.method = method; }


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
        private String host;
        private AuthenticateMethod method;

        /**
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder host(String value) {
            this.host = value;
            return this;
        }

        /**
         * Sets the {@code method} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder method(AuthenticateMethod value) {
            this.method = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountAuthenticateBeginParamsGitHubEnterpriseCloud build() {
            if (host == null) throw new IllegalStateException("Missing required property: host");
            AccountAuthenticateBeginParamsGitHubEnterpriseCloud instance = new AccountAuthenticateBeginParamsGitHubEnterpriseCloud();
            instance.setHost(host);
            instance.setMethod(method);
            return instance;
        }
    }
}
