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
import java.util.Map;

/**
 * Variant {@code regional} of {@link ConnectorEndpoints}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ConnectorEndpointsRegional extends ConnectorEndpoints {

    @JsonProperty("kind")
    private final String kind = "regional";

    @Override
    public String getKind() { return kind; }

    /** Canonical upstream MCP HTTPS URLs without userinfo, query, or fragment, keyed by region/provider site code. */
    @JsonProperty("regions")
    private Map<String, String> regions;

    public Map<String, String> getRegions() { return regions; }
    public void setRegions(Map<String, String> regions) { this.regions = regions; }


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
        private Map<String, String> regions;

        /**
         * Sets the {@code regions} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder regions(Map<String, String> value) {
            this.regions = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ConnectorEndpointsRegional build() {
            if (regions == null) throw new IllegalStateException("Missing required property: regions");
            ConnectorEndpointsRegional instance = new ConnectorEndpointsRegional();
            instance.setRegions(regions);
            return instance;
        }
    }
}
