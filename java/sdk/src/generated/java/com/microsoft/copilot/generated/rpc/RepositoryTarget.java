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
 * A repository, identified independently of the forge that hosts it.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
public record RepositoryTarget(
    /** The forge that hosts the repository. */
    @JsonProperty("provider") TargetProvider provider,
    /** Lowercase hostname of the forge, such as `github.com`, a GitHub Enterprise Server host, or `dev.azure.com`, without scheme, port, or path. */
    @JsonProperty("host") String host,
    /** The repository's name on its forge, such as `owner/repo` on GitHub or `org/project/repo` on Azure DevOps; at most 256 characters without control characters or empty path segments. */
    @JsonProperty("fullName") String fullName,
    /** Canonical HTTPS URL of the repository on `host`, without credentials, query, or fragment; at most 2,048 characters. */
    @JsonProperty("url") String url
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    public RepositoryTarget {}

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
        private TargetProvider provider;
        private String host;
        private String fullName;
        private String url;

        /**
         * Sets the {@code provider} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder provider(TargetProvider value) {
            this.provider = value;
            return this;
        }

        /**
         * Sets the {@code host} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder host(String value) {
            this.host = value;
            return this;
        }

        /**
         * Sets the {@code fullName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder fullName(String value) {
            this.fullName = value;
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
        public RepositoryTarget build() {
            if (provider == null) throw new IllegalStateException("Missing required property: provider");
            if (host == null) throw new IllegalStateException("Missing required property: host");
            if (fullName == null) throw new IllegalStateException("Missing required property: fullName");
            return new RepositoryTarget(provider, host, fullName, url);
        }
    }
}
