/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.fasterxml.jackson.annotation.JsonTypeInfo;

/**
 * The reference pins a remote MCP server. Present only to callers that require catalog-reference-mcp-installation. Continue with mcp.prepareInstall, passing the plan handle, one of its transport choices and the pinned source, then mcp.applyInstall.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonTypeInfo(use = JsonTypeInfo.Id.NONE)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public record CatalogReferenceInstallationOutcomeMcpInstallPlanned(
    /** Prepared MCP install plan, in the same shape mcp.planInstall returns. */
    @JsonProperty("plan") McpInstallPlan plan,
    /** Pinned server description the plan was reviewed from. Pass it unchanged as the source of mcp.prepareInstall. */
    @JsonProperty("source") McpServerCardReference source,
    /** Reference planning outcome discriminator naming the planned kind. */
    @JsonProperty("kind") String kind
) implements CatalogReferenceInstallationOutcome {
    /**
     * Creates this variant positionally and normalizes its discriminator.
     * Use {@link #builder()} for named construction.
     */
    public CatalogReferenceInstallationOutcomeMcpInstallPlanned {
        kind = "mcp-install-planned";
    }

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
        private McpInstallPlan plan;
        private McpServerCardReference source;

        /**
         * Sets the {@code plan} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder plan(McpInstallPlan value) {
            this.plan = value;
            return this;
        }

        /**
         * Sets the {@code source} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder source(McpServerCardReference value) {
            this.source = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CatalogReferenceInstallationOutcomeMcpInstallPlanned build() {
            if (plan == null) throw new IllegalStateException("Missing required property: plan");
            if (source == null) throw new IllegalStateException("Missing required property: source");
            return new CatalogReferenceInstallationOutcomeMcpInstallPlanned(plan, source, "mcp-install-planned");
        }
    }
}
