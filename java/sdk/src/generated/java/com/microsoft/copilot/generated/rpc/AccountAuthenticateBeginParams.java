/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonSubTypes;
import com.fasterxml.jackson.annotation.JsonTypeInfo;
import com.microsoft.copilot.CopilotExperimental;

/**
 * Provider and optional identity for a connection-owned authentication flow.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.EXISTING_PROPERTY, property = "kind", visible = true)
@JsonSubTypes({
    @JsonSubTypes.Type(value = AccountAuthenticateBeginParamsGitHub.class, name = "gitHub"),
    @JsonSubTypes.Type(value = AccountAuthenticateBeginParamsGitHubEnterpriseCloud.class, name = "gitHubEnterpriseCloud"),
    @JsonSubTypes.Type(value = AccountAuthenticateBeginParamsEntra.class, name = "entra"),
    @JsonSubTypes.Type(value = AccountAuthenticateBeginParamsEntraEmu.class, name = "entraEmu"),
    @JsonSubTypes.Type(value = AccountAuthenticateBeginParamsMicrosoft365Copilot.class, name = "microsoft365Copilot")
})
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public abstract class AccountAuthenticateBeginParams {

    /**
     * Returns the discriminator value for this variant.
     *
     * @return the kind discriminator
     */
    public abstract String getKind();
}
