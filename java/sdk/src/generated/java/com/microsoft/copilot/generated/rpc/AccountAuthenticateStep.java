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
 * The next action or terminal result of a connection-owned authentication flow.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.EXISTING_PROPERTY, property = "kind", visible = true)
@JsonSubTypes({
    @JsonSubTypes.Type(value = AccountAuthenticateStepOpenUrl.class, name = "open-url"),
    @JsonSubTypes.Type(value = AccountAuthenticateStepDeviceCode.class, name = "device-code"),
    @JsonSubTypes.Type(value = AccountAuthenticateStepPlaintextConsentRequired.class, name = "plaintext-consent-required"),
    @JsonSubTypes.Type(value = AccountAuthenticateStepCompleted.class, name = "completed"),
    @JsonSubTypes.Type(value = AccountAuthenticateStepFailed.class, name = "failed")
})
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public abstract class AccountAuthenticateStep {

    /**
     * Returns the discriminator value for this variant.
     *
     * @return the kind discriminator
     */
    public abstract String getKind();
}
