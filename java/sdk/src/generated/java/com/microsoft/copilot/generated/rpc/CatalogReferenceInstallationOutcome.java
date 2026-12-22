/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.fasterxml.jackson.annotation.JsonSubTypes;
import com.fasterxml.jackson.annotation.JsonTypeInfo;

/**
 * Planning outcome for a materialisation reference. A plan names its kind, so the caller applies it with that kind's apply method.
 *
 * @since 1.0.0
 */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.EXISTING_PROPERTY, property = "kind", visible = true)
@JsonSubTypes({
    @JsonSubTypes.Type(value = CatalogReferenceInstallationOutcomeSkillInstallPlanned.class, name = "skill-install-planned"),
    @JsonSubTypes.Type(value = CatalogReferenceInstallationOutcomePluginInstallPlanned.class, name = "plugin-install-planned"),
    @JsonSubTypes.Type(value = CatalogReferenceInstallationOutcomeMcpInstallPlanned.class, name = "mcp-install-planned"),
    @JsonSubTypes.Type(value = CatalogReferenceInstallationOutcomeRefused.class, name = "refused")
})
@JsonIgnoreProperties(ignoreUnknown = true)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public sealed interface CatalogReferenceInstallationOutcome permits CatalogReferenceInstallationOutcomeSkillInstallPlanned, CatalogReferenceInstallationOutcomePluginInstallPlanned, CatalogReferenceInstallationOutcomeMcpInstallPlanned, CatalogReferenceInstallationOutcomeRefused {
    /**
     * Returns the discriminator value for this variant.
     *
     * @return the kind discriminator
     */
    @JsonProperty("kind")
    String kind();
}
