/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.fasterxml.jackson.annotation.JsonSubTypes;
import com.fasterxml.jackson.annotation.JsonTypeInfo;
import com.microsoft.copilot.CopilotExperimental;
import java.util.List;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code remoteHosts} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerRemoteHostsApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerRemoteHostsApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Executes a closed native relay operation through an outgoing engine owned by this SDK connection. Does not accept arbitrary JSON-RPC methods or copy canonical session state.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<RemoteHostCommandResult> command(RemoteHostsCommandParams params) {
        return caller.invoke("remoteHosts.command", params, RemoteHostCommandResult.class);
    }

    /**
     * Allocates an inert outgoing AHP connection owned by this SDK connection. Direct credential sharing requires explicit permission; credentials never cross this interface.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<RemoteHostCreateResult> create(RemoteHostsCreateParams params) {
        return caller.invoke("remoteHosts.create", params, RemoteHostCreateResult.class);
    }

    /**
     * Connects an owned outgoing AHP engine using its original transport and renewable account credential.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<RemoteHostStateResult> connect(RemoteHostsConnectParams params) {
        return caller.invoke("remoteHosts.connect", params, RemoteHostStateResult.class);
    }

    /**
     * Reconnects the same outgoing AHP engine and restores its admitted subscriptions without changing account identity.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<RemoteHostStateResult> reconnect(RemoteHostsReconnectParams params) {
        return caller.invoke("remoteHosts.reconnect", params, RemoteHostStateResult.class);
    }

    /**
     * Reads the existing outgoing engine snapshot without network access.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<RemoteHostStateResult> getState(RemoteHostsGetStateParams params) {
        return caller.invoke("remoteHosts.getState", params, RemoteHostStateResult.class);
    }

    /**
     * Refreshes the owned remote host's session inventory without attaching to its sessions.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<RemoteHostStateResult> listSessions(RemoteHostsListSessionsParams params) {
        return caller.invoke("remoteHosts.listSessions", params, RemoteHostStateResult.class);
    }

    /**
     * Cancels pending allocation and disposes an outgoing connection. Safe before create completes and after prior disposal.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> dispose(RemoteHostsDisposeParams params) {
        return caller.invoke("remoteHosts.dispose", params, Void.class);
    }

    /**
     * Answers advertised and explicitly requested protected resources with this connection's renewable GitHub credential. Reports independent outcomes.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<RemoteHostAuthenticateResourcesResult> authenticateResources(RemoteHostsAuthenticateResourcesParams params) {
        return caller.invoke("remoteHosts.authenticateResources", params, RemoteHostAuthenticateResourcesResult.class);
    }

    /**
     * Creates a remote session, including native project provisioning when requested, and returns the engine's existing post-creation refresh.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<RemoteHostCreateSessionResult> createSession(RemoteHostsCreateSessionParams params) {
        return caller.invoke("remoteHosts.createSession", params, RemoteHostCreateSessionResult.class);
    }

    /**
     * Deletes a session through its existing outgoing host engine without creating a local session model.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> deleteSession(RemoteHostsDeleteSessionParams params) {
        return caller.invoke("remoteHosts.deleteSession", params, Void.class);
    }

    /**
     * Retains a native refcounted remote session subscription and delivers projected actions to the owning SDK connection.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> subscribeSession(RemoteHostsSubscribeSessionParams params) {
        return caller.invoke("remoteHosts.subscribeSession", params, Void.class);
    }

    /**
     * Releases one native remote session subscription without deleting or stopping the remote session.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> unsubscribeSession(RemoteHostsUnsubscribeSessionParams params) {
        return caller.invoke("remoteHosts.unsubscribeSession", params, Void.class);
    }

}

/**
 * Independent authentication outcomes; one failure does not hide other outcomes.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteHostAuthenticateResourcesResult(
    /** One outcome for every resource answered. */
    @JsonProperty("resources") List<RemoteHostResourceAuthentication> resources
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private List<RemoteHostResourceAuthentication> resources;

        /**
         * Sets the {@code resources} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder resources(List<RemoteHostResourceAuthentication> value) {
            this.resources = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostAuthenticateResourcesResult build() {
            return new RemoteHostAuthenticateResourcesResult(WireJson.required(resources, "resources"));
        }
    }
}

/**
 * A native relay operation, not an arbitrary remote JSON-RPC method.
 *
 * @since 1.0.0
 */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.EXISTING_PROPERTY, property = "type", visible = true)
@JsonSubTypes({
    @JsonSubTypes.Type(value = RemoteHostCommandSelectSession.class, name = "selectSession"),
    @JsonSubTypes.Type(value = RemoteHostCommandClientId.class, name = "clientId"),
    @JsonSubTypes.Type(value = RemoteHostCommandPrepareAttachments.class, name = "prepareAttachments"),
    @JsonSubTypes.Type(value = RemoteHostCommandStartTurn.class, name = "startTurn"),
    @JsonSubTypes.Type(value = RemoteHostCommandCancelTurn.class, name = "cancelTurn"),
    @JsonSubTypes.Type(value = RemoteHostCommandConfirmToolCall.class, name = "confirmToolCall"),
    @JsonSubTypes.Type(value = RemoteHostCommandConfirmToolResult.class, name = "confirmToolResult"),
    @JsonSubTypes.Type(value = RemoteHostCommandCompleteToolCall.class, name = "completeToolCall"),
    @JsonSubTypes.Type(value = RemoteHostCommandSetMode.class, name = "setMode"),
    @JsonSubTypes.Type(value = RemoteHostCommandSetAllowedModels.class, name = "setAllowedModels"),
    @JsonSubTypes.Type(value = RemoteHostCommandGetSessionModels.class, name = "getSessionModels"),
    @JsonSubTypes.Type(value = RemoteHostCommandSetApprovalMode.class, name = "setApprovalMode"),
    @JsonSubTypes.Type(value = RemoteHostCommandSetSessionApproveAll.class, name = "setSessionApproveAll"),
    @JsonSubTypes.Type(value = RemoteHostCommandCompleteExitPlanInput.class, name = "completeExitPlanInput"),
    @JsonSubTypes.Type(value = RemoteHostCommandCompleteUserInput.class, name = "completeUserInput"),
    @JsonSubTypes.Type(value = RemoteHostCommandSetModel.class, name = "setModel"),
    @JsonSubTypes.Type(value = RemoteHostCommandSetDraftText.class, name = "setDraftText"),
    @JsonSubTypes.Type(value = RemoteHostCommandPublishViewState.class, name = "publishViewState"),
    @JsonSubTypes.Type(value = RemoteHostCommandSelectAgent.class, name = "selectAgent"),
    @JsonSubTypes.Type(value = RemoteHostCommandSetPendingMessage.class, name = "setPendingMessage"),
    @JsonSubTypes.Type(value = RemoteHostCommandRemovePendingMessage.class, name = "removePendingMessage"),
    @JsonSubTypes.Type(value = RemoteHostCommandSessionDiff.class, name = "sessionDiff"),
    @JsonSubTypes.Type(value = RemoteHostCommandAnnounceActiveClient.class, name = "announceActiveClient"),
    @JsonSubTypes.Type(value = RemoteHostCommandRemoveActiveClient.class, name = "removeActiveClient"),
    @JsonSubTypes.Type(value = RemoteHostCommandSetTitle.class, name = "setTitle"),
    @JsonSubTypes.Type(value = RemoteHostCommandGetAutopilotObjectiveState.class, name = "getAutopilotObjectiveState"),
    @JsonSubTypes.Type(value = RemoteHostCommandDisableSandboxForSession.class, name = "disableSandboxForSession"),
    @JsonSubTypes.Type(value = RemoteHostCommandGetPlan.class, name = "getPlan"),
    @JsonSubTypes.Type(value = RemoteHostCommandListCheckpoints.class, name = "listCheckpoints"),
    @JsonSubTypes.Type(value = RemoteHostCommandReadCheckpoint.class, name = "readCheckpoint"),
    @JsonSubTypes.Type(value = RemoteHostCommandListWorkspaceFiles.class, name = "listWorkspaceFiles"),
    @JsonSubTypes.Type(value = RemoteHostCommandCompletions.class, name = "completions"),
    @JsonSubTypes.Type(value = RemoteHostCommandBindUserRequestedShell.class, name = "bindUserRequestedShell"),
    @JsonSubTypes.Type(value = RemoteHostCommandAuthorizeMcpResource.class, name = "authorizeMcpResource")
})
@JsonIgnoreProperties(ignoreUnknown = true)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
abstract class RemoteHostCommand {

    /**
     * Returns the discriminator value for this variant.
     *
     * @return the type discriminator
     */
    public abstract String getType();
}

/**
 * Announce this client's presence.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandAnnounceActiveClient extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "announceActiveClient";

    @Override
    public String getType() { return type; }

    /** Optional client display name. */
    @JsonProperty("displayName")
    private String displayName;

    public String getDisplayName() { return displayName; }
    public void setDisplayName(String displayName) { this.displayName = displayName; }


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
        private String displayName;

        /**
         * Sets the {@code displayName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder displayName(String value) {
            this.displayName = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandAnnounceActiveClient build() {
            RemoteHostCommandAnnounceActiveClient instance = new RemoteHostCommandAnnounceActiveClient();
            instance.setDisplayName(displayName);
            return instance;
        }
    }
}

/**
 * Resolve a pending MCP resource approval through the session owner.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandAuthorizeMcpResource extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "authorizeMcpResource";

    @Override
    public String getType() { return type; }

    /** Native session identifier. */
    @JsonProperty("nativeSessionId")
    private String nativeSessionId;

    /** Pending request identifier. */
    @JsonProperty("requestId")
    private String requestId;

    /** Existing resource authorization context. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("context")
    private Object context;

    /** Protected resource URI. */
    @JsonProperty("resource")
    private String resource;

    public String getNativeSessionId() { return nativeSessionId; }
    public void setNativeSessionId(String nativeSessionId) { this.nativeSessionId = nativeSessionId; }

    public String getRequestId() { return requestId; }
    public void setRequestId(String requestId) { this.requestId = requestId; }

    public Object getContext() { return context; }
    public void setContext(Object context) { this.context = context; }

    public String getResource() { return resource; }
    public void setResource(String resource) { this.resource = resource; }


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
        private String nativeSessionId;
        private String requestId;
        private Object context;
        private boolean $presence2;
        private String resource;

        /**
         * Sets the {@code nativeSessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder nativeSessionId(String value) {
            this.nativeSessionId = value;
            return this;
        }

        /**
         * Sets the {@code requestId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder requestId(String value) {
            this.requestId = value;
            return this;
        }

        /**
         * Sets the {@code context} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder context(Object value) {
            this.context = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code resource} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder resource(String value) {
            this.resource = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandAuthorizeMcpResource build() {
            RemoteHostCommandAuthorizeMcpResource instance = new RemoteHostCommandAuthorizeMcpResource();
            instance.setNativeSessionId(WireJson.required(nativeSessionId, "nativeSessionId"));
            instance.setRequestId(WireJson.required(requestId, "requestId"));
            instance.setContext(WireJson.required(context, "context", $presence2));
            instance.setResource(WireJson.required(resource, "resource"));
            return instance;
        }
    }
}

/**
 * Associate local shell routing with the remote session.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandBindUserRequestedShell extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "bindUserRequestedShell";

    @Override
    public String getType() { return type; }

    /** Native session identifier owned by the same runtime. */
    @JsonProperty("nativeSessionId")
    private String nativeSessionId;

    public String getNativeSessionId() { return nativeSessionId; }
    public void setNativeSessionId(String nativeSessionId) { this.nativeSessionId = nativeSessionId; }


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
        private String nativeSessionId;

        /**
         * Sets the {@code nativeSessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder nativeSessionId(String value) {
            this.nativeSessionId = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandBindUserRequestedShell build() {
            RemoteHostCommandBindUserRequestedShell instance = new RemoteHostCommandBindUserRequestedShell();
            instance.setNativeSessionId(WireJson.required(nativeSessionId, "nativeSessionId"));
            return instance;
        }
    }
}

/**
 * Cancel an existing remote turn.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandCancelTurn extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "cancelTurn";

    @Override
    public String getType() { return type; }

    /** Turn identifier. */
    @JsonProperty("turnId")
    private String turnId;

    public String getTurnId() { return turnId; }
    public void setTurnId(String turnId) { this.turnId = turnId; }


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
        private String turnId;

        /**
         * Sets the {@code turnId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder turnId(String value) {
            this.turnId = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandCancelTurn build() {
            RemoteHostCommandCancelTurn instance = new RemoteHostCommandCancelTurn();
            instance.setTurnId(WireJson.required(turnId, "turnId"));
            return instance;
        }
    }
}

/**
 * Read the effective client identity assigned during connection.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandClientId extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "clientId";

    @Override
    public String getType() { return type; }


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

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandClientId build() {
            RemoteHostCommandClientId instance = new RemoteHostCommandClientId();
            return instance;
        }
    }
}

/**
 * Answer a pending plan approval.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandCompleteExitPlanInput extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "completeExitPlanInput";

    @Override
    public String getType() { return type; }

    /** Pending request identifier. */
    @JsonProperty("requestId")
    private String requestId;

    /** Approval decision. */
    @JsonProperty("approved")
    private Boolean approved;

    /** Selected host action. */
    @JsonProperty("selectedAction")
    private String selectedAction;

    /** Optional user feedback. */
    @JsonProperty("feedback")
    private String feedback;

    public String getRequestId() { return requestId; }
    public void setRequestId(String requestId) { this.requestId = requestId; }

    public Boolean getApproved() { return approved; }
    public void setApproved(Boolean approved) { this.approved = approved; }

    public String getSelectedAction() { return selectedAction; }
    public void setSelectedAction(String selectedAction) { this.selectedAction = selectedAction; }

    public String getFeedback() { return feedback; }
    public void setFeedback(String feedback) { this.feedback = feedback; }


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
        private String requestId;
        private Boolean approved;
        private String selectedAction;
        private String feedback;

        /**
         * Sets the {@code requestId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder requestId(String value) {
            this.requestId = value;
            return this;
        }

        /**
         * Sets the {@code approved} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder approved(Boolean value) {
            this.approved = value;
            return this;
        }

        /**
         * Sets the {@code selectedAction} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder selectedAction(String value) {
            this.selectedAction = value;
            return this;
        }

        /**
         * Sets the {@code feedback} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder feedback(String value) {
            this.feedback = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandCompleteExitPlanInput build() {
            RemoteHostCommandCompleteExitPlanInput instance = new RemoteHostCommandCompleteExitPlanInput();
            instance.setRequestId(WireJson.required(requestId, "requestId"));
            instance.setApproved(WireJson.required(approved, "approved"));
            instance.setSelectedAction(selectedAction);
            instance.setFeedback(feedback);
            return instance;
        }
    }
}

/**
 * Complete a tool call on its owning chat.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandCompleteToolCall extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "completeToolCall";

    @Override
    public String getType() { return type; }

    /** Turn identifier. */
    @JsonProperty("turnId")
    private String turnId;

    /** Tool call identifier. */
    @JsonProperty("toolCallId")
    private String toolCallId;

    /** AHP tool result. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("result")
    private Object result;

    public String getTurnId() { return turnId; }
    public void setTurnId(String turnId) { this.turnId = turnId; }

    public String getToolCallId() { return toolCallId; }
    public void setToolCallId(String toolCallId) { this.toolCallId = toolCallId; }

    public Object getResult() { return result; }
    public void setResult(Object result) { this.result = result; }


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
        private String turnId;
        private String toolCallId;
        private Object result;
        private boolean $presence2;

        /**
         * Sets the {@code turnId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder turnId(String value) {
            this.turnId = value;
            return this;
        }

        /**
         * Sets the {@code toolCallId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder toolCallId(String value) {
            this.toolCallId = value;
            return this;
        }

        /**
         * Sets the {@code result} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder result(Object value) {
            this.result = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandCompleteToolCall build() {
            RemoteHostCommandCompleteToolCall instance = new RemoteHostCommandCompleteToolCall();
            instance.setTurnId(WireJson.required(turnId, "turnId"));
            instance.setToolCallId(WireJson.required(toolCallId, "toolCallId"));
            instance.setResult(WireJson.required(result, "result", $presence2));
            return instance;
        }
    }
}

/**
 * Answer an interactive user question.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandCompleteUserInput extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "completeUserInput";

    @Override
    public String getType() { return type; }

    /** Pending request identifier. */
    @JsonProperty("requestId")
    private String requestId;

    /** Whether the answer is text. */
    @JsonProperty("isText")
    private Boolean isText;

    /** User answer. */
    @JsonProperty("answer")
    private String answer;

    /** Whether the answer came from a freeform entry. */
    @JsonProperty("wasFreeform")
    private Boolean wasFreeform;

    /** Whether the user dismissed the question. */
    @JsonProperty("dismissed")
    private Boolean dismissed;

    /** Optional question identifier. */
    @JsonProperty("questionId")
    private String questionId;

    public String getRequestId() { return requestId; }
    public void setRequestId(String requestId) { this.requestId = requestId; }

    public Boolean getIsText() { return isText; }
    public void setIsText(Boolean isText) { this.isText = isText; }

    public String getAnswer() { return answer; }
    public void setAnswer(String answer) { this.answer = answer; }

    public Boolean getWasFreeform() { return wasFreeform; }
    public void setWasFreeform(Boolean wasFreeform) { this.wasFreeform = wasFreeform; }

    public Boolean getDismissed() { return dismissed; }
    public void setDismissed(Boolean dismissed) { this.dismissed = dismissed; }

    public String getQuestionId() { return questionId; }
    public void setQuestionId(String questionId) { this.questionId = questionId; }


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
        private String requestId;
        private Boolean isText;
        private String answer;
        private Boolean wasFreeform;
        private Boolean dismissed;
        private String questionId;

        /**
         * Sets the {@code requestId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder requestId(String value) {
            this.requestId = value;
            return this;
        }

        /**
         * Sets the {@code isText} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder isText(Boolean value) {
            this.isText = value;
            return this;
        }

        /**
         * Sets the {@code answer} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder answer(String value) {
            this.answer = value;
            return this;
        }

        /**
         * Sets the {@code wasFreeform} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder wasFreeform(Boolean value) {
            this.wasFreeform = value;
            return this;
        }

        /**
         * Sets the {@code dismissed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder dismissed(Boolean value) {
            this.dismissed = value;
            return this;
        }

        /**
         * Sets the {@code questionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder questionId(String value) {
            this.questionId = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandCompleteUserInput build() {
            RemoteHostCommandCompleteUserInput instance = new RemoteHostCommandCompleteUserInput();
            instance.setRequestId(WireJson.required(requestId, "requestId"));
            instance.setIsText(WireJson.required(isText, "isText"));
            instance.setAnswer(WireJson.required(answer, "answer"));
            instance.setWasFreeform(WireJson.required(wasFreeform, "wasFreeform"));
            instance.setDismissed(WireJson.required(dismissed, "dismissed"));
            instance.setQuestionId(questionId);
            return instance;
        }
    }
}

/**
 * Request remote composer completions.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandCompletions extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "completions";

    @Override
    public String getType() { return type; }

    /** Composer text. */
    @JsonProperty("text")
    private String text;

    /** Cursor offset in UTF-16 code units. */
    @JsonProperty("offset")
    private Long offset;

    public String getText() { return text; }
    public void setText(String text) { this.text = text; }

    public Long getOffset() { return offset; }
    public void setOffset(Long offset) { this.offset = offset; }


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
        private String text;
        private Long offset;

        /**
         * Sets the {@code text} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder text(String value) {
            this.text = value;
            return this;
        }

        /**
         * Sets the {@code offset} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder offset(Long value) {
            this.offset = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandCompletions build() {
            RemoteHostCommandCompletions instance = new RemoteHostCommandCompletions();
            instance.setText(WireJson.required(text, "text"));
            instance.setOffset(WireJson.required(offset, "offset"));
            return instance;
        }
    }
}

/**
 * Answer a pending tool approval.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandConfirmToolCall extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "confirmToolCall";

    @Override
    public String getType() { return type; }

    /** Turn identifier. */
    @JsonProperty("turnId")
    private String turnId;

    /** Tool call identifier. */
    @JsonProperty("toolCallId")
    private String toolCallId;

    /** Approval decision. */
    @JsonProperty("approved")
    private Boolean approved;

    /** Permission context forwarded to the session owner. */
    @JsonProperty("decisionContext")
    private Object decisionContext;

    /** Host-advertised option identifier. */
    @JsonProperty("selectedOptionId")
    private String selectedOptionId;

    /** User-visible reason. */
    @JsonProperty("reasonMessage")
    private String reasonMessage;

    /** Machine-readable decision reason. */
    @JsonProperty("reason")
    private String reason;

    public String getTurnId() { return turnId; }
    public void setTurnId(String turnId) { this.turnId = turnId; }

    public String getToolCallId() { return toolCallId; }
    public void setToolCallId(String toolCallId) { this.toolCallId = toolCallId; }

    public Boolean getApproved() { return approved; }
    public void setApproved(Boolean approved) { this.approved = approved; }

    public Object getDecisionContext() { return decisionContext; }
    public void setDecisionContext(Object decisionContext) { this.decisionContext = decisionContext; }

    public String getSelectedOptionId() { return selectedOptionId; }
    public void setSelectedOptionId(String selectedOptionId) { this.selectedOptionId = selectedOptionId; }

    public String getReasonMessage() { return reasonMessage; }
    public void setReasonMessage(String reasonMessage) { this.reasonMessage = reasonMessage; }

    public String getReason() { return reason; }
    public void setReason(String reason) { this.reason = reason; }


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
        private String turnId;
        private String toolCallId;
        private Boolean approved;
        private Object decisionContext;
        private String selectedOptionId;
        private String reasonMessage;
        private String reason;

        /**
         * Sets the {@code turnId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder turnId(String value) {
            this.turnId = value;
            return this;
        }

        /**
         * Sets the {@code toolCallId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder toolCallId(String value) {
            this.toolCallId = value;
            return this;
        }

        /**
         * Sets the {@code approved} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder approved(Boolean value) {
            this.approved = value;
            return this;
        }

        /**
         * Sets the {@code decisionContext} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder decisionContext(Object value) {
            this.decisionContext = value;
            return this;
        }

        /**
         * Sets the {@code selectedOptionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder selectedOptionId(String value) {
            this.selectedOptionId = value;
            return this;
        }

        /**
         * Sets the {@code reasonMessage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reasonMessage(String value) {
            this.reasonMessage = value;
            return this;
        }

        /**
         * Sets the {@code reason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder reason(String value) {
            this.reason = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandConfirmToolCall build() {
            RemoteHostCommandConfirmToolCall instance = new RemoteHostCommandConfirmToolCall();
            instance.setTurnId(WireJson.required(turnId, "turnId"));
            instance.setToolCallId(WireJson.required(toolCallId, "toolCallId"));
            instance.setApproved(WireJson.required(approved, "approved"));
            instance.setDecisionContext(decisionContext);
            instance.setSelectedOptionId(selectedOptionId);
            instance.setReasonMessage(reasonMessage);
            instance.setReason(reason);
            return instance;
        }
    }
}

/**
 * Answer approval for a tool result.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandConfirmToolResult extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "confirmToolResult";

    @Override
    public String getType() { return type; }

    /** Turn identifier. */
    @JsonProperty("turnId")
    private String turnId;

    /** Tool call identifier. */
    @JsonProperty("toolCallId")
    private String toolCallId;

    /** Approval decision. */
    @JsonProperty("approved")
    private Boolean approved;

    /** Permission context. */
    @JsonProperty("decisionContext")
    private Object decisionContext;

    public String getTurnId() { return turnId; }
    public void setTurnId(String turnId) { this.turnId = turnId; }

    public String getToolCallId() { return toolCallId; }
    public void setToolCallId(String toolCallId) { this.toolCallId = toolCallId; }

    public Boolean getApproved() { return approved; }
    public void setApproved(Boolean approved) { this.approved = approved; }

    public Object getDecisionContext() { return decisionContext; }
    public void setDecisionContext(Object decisionContext) { this.decisionContext = decisionContext; }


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
        private String turnId;
        private String toolCallId;
        private Boolean approved;
        private Object decisionContext;

        /**
         * Sets the {@code turnId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder turnId(String value) {
            this.turnId = value;
            return this;
        }

        /**
         * Sets the {@code toolCallId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder toolCallId(String value) {
            this.toolCallId = value;
            return this;
        }

        /**
         * Sets the {@code approved} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder approved(Boolean value) {
            this.approved = value;
            return this;
        }

        /**
         * Sets the {@code decisionContext} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder decisionContext(Object value) {
            this.decisionContext = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandConfirmToolResult build() {
            RemoteHostCommandConfirmToolResult instance = new RemoteHostCommandConfirmToolResult();
            instance.setTurnId(WireJson.required(turnId, "turnId"));
            instance.setToolCallId(WireJson.required(toolCallId, "toolCallId"));
            instance.setApproved(WireJson.required(approved, "approved"));
            instance.setDecisionContext(decisionContext);
            return instance;
        }
    }
}

/**
 * Disable the sandbox through its pending owner request.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandDisableSandboxForSession extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "disableSandboxForSession";

    @Override
    public String getType() { return type; }

    /** Pending request identifier. */
    @JsonProperty("requestId")
    private String requestId;

    /** Permission decision context. */
    @JsonProperty("decisionContext")
    private Object decisionContext;

    public String getRequestId() { return requestId; }
    public void setRequestId(String requestId) { this.requestId = requestId; }

    public Object getDecisionContext() { return decisionContext; }
    public void setDecisionContext(Object decisionContext) { this.decisionContext = decisionContext; }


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
        private String requestId;
        private Object decisionContext;

        /**
         * Sets the {@code requestId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder requestId(String value) {
            this.requestId = value;
            return this;
        }

        /**
         * Sets the {@code decisionContext} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder decisionContext(Object value) {
            this.decisionContext = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandDisableSandboxForSession build() {
            RemoteHostCommandDisableSandboxForSession instance = new RemoteHostCommandDisableSandboxForSession();
            instance.setRequestId(WireJson.required(requestId, "requestId"));
            instance.setDecisionContext(decisionContext);
            return instance;
        }
    }
}

/**
 * Read the owner-authoritative Autopilot objective.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandGetAutopilotObjectiveState extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "getAutopilotObjectiveState";

    @Override
    public String getType() { return type; }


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

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandGetAutopilotObjectiveState build() {
            RemoteHostCommandGetAutopilotObjectiveState instance = new RemoteHostCommandGetAutopilotObjectiveState();
            return instance;
        }
    }
}

/**
 * Read the remote plan.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandGetPlan extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "getPlan";

    @Override
    public String getType() { return type; }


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

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandGetPlan build() {
            RemoteHostCommandGetPlan instance = new RemoteHostCommandGetPlan();
            return instance;
        }
    }
}

/**
 * Read models through the remote owner.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandGetSessionModels extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "getSessionModels";

    @Override
    public String getType() { return type; }

    /** Whether to bypass the host model cache. */
    @JsonProperty("skipCache")
    private Boolean skipCache;

    public Boolean getSkipCache() { return skipCache; }
    public void setSkipCache(Boolean skipCache) { this.skipCache = skipCache; }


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
        private Boolean skipCache;

        /**
         * Sets the {@code skipCache} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder skipCache(Boolean value) {
            this.skipCache = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandGetSessionModels build() {
            RemoteHostCommandGetSessionModels instance = new RemoteHostCommandGetSessionModels();
            instance.setSkipCache(WireJson.required(skipCache, "skipCache"));
            return instance;
        }
    }
}

/**
 * List checkpoint titles.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandListCheckpoints extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "listCheckpoints";

    @Override
    public String getType() { return type; }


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

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandListCheckpoints build() {
            RemoteHostCommandListCheckpoints instance = new RemoteHostCommandListCheckpoints();
            return instance;
        }
    }
}

/**
 * List remote workspace files.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandListWorkspaceFiles extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "listWorkspaceFiles";

    @Override
    public String getType() { return type; }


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

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandListWorkspaceFiles build() {
            RemoteHostCommandListWorkspaceFiles instance = new RemoteHostCommandListWorkspaceFiles();
            return instance;
        }
    }
}

/**
 * Prepare local controller attachments before they cross the remote boundary.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandPrepareAttachments extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "prepareAttachments";

    @Override
    public String getType() { return type; }

    /** Existing SDK attachment descriptions. */
    @JsonProperty("attachments")
    private List<Object> attachments;

    public List<Object> getAttachments() { return attachments; }
    public void setAttachments(List<Object> attachments) { this.attachments = attachments; }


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
        private List<Object> attachments;

        /**
         * Sets the {@code attachments} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder attachments(List<Object> value) {
            this.attachments = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandPrepareAttachments build() {
            RemoteHostCommandPrepareAttachments instance = new RemoteHostCommandPrepareAttachments();
            instance.setAttachments(WireJson.required(attachments, "attachments"));
            return instance;
        }
    }
}

/**
 * Publish shared terminal view state.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandPublishViewState extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "publishViewState";

    @Override
    public String getType() { return type; }

    /** Application view projection. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("view")
    private Object view;

    public Object getView() { return view; }
    public void setView(Object view) { this.view = view; }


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
        private Object view;
        private boolean $presence0;

        /**
         * Sets the {@code view} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder view(Object value) {
            this.view = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandPublishViewState build() {
            RemoteHostCommandPublishViewState instance = new RemoteHostCommandPublishViewState();
            instance.setView(WireJson.required(view, "view", $presence0));
            return instance;
        }
    }
}

/**
 * Read one checkpoint.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandReadCheckpoint extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "readCheckpoint";

    @Override
    public String getType() { return type; }

    /** Checkpoint number. */
    @JsonProperty("number")
    private Long number;

    public Long getNumber() { return number; }
    public void setNumber(Long number) { this.number = number; }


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
        private Long number;

        /**
         * Sets the {@code number} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder number(Long value) {
            this.number = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandReadCheckpoint build() {
            RemoteHostCommandReadCheckpoint instance = new RemoteHostCommandReadCheckpoint();
            instance.setNumber(WireJson.required(number, "number"));
            return instance;
        }
    }
}

/**
 * Withdraw this client's presence.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandRemoveActiveClient extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "removeActiveClient";

    @Override
    public String getType() { return type; }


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

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandRemoveActiveClient build() {
            RemoteHostCommandRemoveActiveClient instance = new RemoteHostCommandRemoveActiveClient();
            return instance;
        }
    }
}

/**
 * Remove a queued or steering message.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandRemovePendingMessage extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "removePendingMessage";

    @Override
    public String getType() { return type; }

    /** AHP pending message kind. */
    @JsonProperty("kind")
    private RemoteHostPendingMessageKind kind;

    /** Message identifier. */
    @JsonProperty("id")
    private String id;

    public RemoteHostPendingMessageKind getKind() { return kind; }
    public void setKind(RemoteHostPendingMessageKind kind) { this.kind = kind; }

    public String getId() { return id; }
    public void setId(String id) { this.id = id; }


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
        private RemoteHostPendingMessageKind kind;
        private String id;

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder kind(RemoteHostPendingMessageKind value) {
            this.kind = value;
            return this;
        }

        /**
         * Sets the {@code id} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder id(String value) {
            this.id = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandRemovePendingMessage build() {
            RemoteHostCommandRemovePendingMessage instance = new RemoteHostCommandRemovePendingMessage();
            instance.setKind(WireJson.required(kind, "kind"));
            instance.setId(WireJson.required(id, "id"));
            return instance;
        }
    }
}

/**
 * Result of a closed native relay operation.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteHostCommandResult(
    /** Native operation result; null indicates an absent optional host feature. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("value") Object value
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private Object value;
        private boolean $presence0;

        /**
         * Sets the {@code value} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder value(Object value) {
            this.value = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandResult build() {
            return new RemoteHostCommandResult(WireJson.required(value, "value", $presence0));
        }
    }
}

/**
 * Select a host agent.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandSelectAgent extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "selectAgent";

    @Override
    public String getType() { return type; }

    /** Agent URI; null selects the host default. */
    @JsonProperty("agentUri")
    private String agentUri;

    public String getAgentUri() { return agentUri; }
    public void setAgentUri(String agentUri) { this.agentUri = agentUri; }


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
        private String agentUri;

        /**
         * Sets the {@code agentUri} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder agentUri(String value) {
            this.agentUri = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandSelectAgent build() {
            RemoteHostCommandSelectAgent instance = new RemoteHostCommandSelectAgent();
            instance.setAgentUri(agentUri);
            return instance;
        }
    }
}

/**
 * Select a session from the engine's existing catalog.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandSelectSession extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "selectSession";

    @Override
    public String getType() { return type; }

    /** Optional session identifier; absence selects the engine's default. */
    @JsonProperty("sessionId")
    private String sessionId;

    public String getSessionId() { return sessionId; }
    public void setSessionId(String sessionId) { this.sessionId = sessionId; }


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
        private String sessionId;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandSelectSession build() {
            RemoteHostCommandSelectSession instance = new RemoteHostCommandSelectSession();
            instance.setSessionId(sessionId);
            return instance;
        }
    }
}

/**
 * Read the remote session's changeset.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandSessionDiff extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "sessionDiff";

    @Override
    public String getType() { return type; }

    /** Requested workspace diff mode. */
    @JsonProperty("mode")
    private String mode;

    public String getMode() { return mode; }
    public void setMode(String mode) { this.mode = mode; }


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
        private String mode;

        /**
         * Sets the {@code mode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder mode(String value) {
            this.mode = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandSessionDiff build() {
            RemoteHostCommandSessionDiff instance = new RemoteHostCommandSessionDiff();
            instance.setMode(WireJson.required(mode, "mode"));
            return instance;
        }
    }
}

/**
 * Set permitted model identifiers.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandSetAllowedModels extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "setAllowedModels";

    @Override
    public String getType() { return type; }

    /** Null restores the host's default model policy. */
    @JsonProperty("allowedModels")
    private List<String> allowedModels;

    public List<String> getAllowedModels() { return allowedModels; }
    public void setAllowedModels(List<String> allowedModels) { this.allowedModels = allowedModels; }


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
        private List<String> allowedModels;

        /**
         * Sets the {@code allowedModels} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder allowedModels(List<String> value) {
            this.allowedModels = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandSetAllowedModels build() {
            RemoteHostCommandSetAllowedModels instance = new RemoteHostCommandSetAllowedModels();
            instance.setAllowedModels(allowedModels);
            return instance;
        }
    }
}

/**
 * Change the approval mode.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandSetApprovalMode extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "setApprovalMode";

    @Override
    public String getType() { return type; }

    /** Approval mode identifier. */
    @JsonProperty("mode")
    private String mode;

    public String getMode() { return mode; }
    public void setMode(String mode) { this.mode = mode; }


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
        private String mode;

        /**
         * Sets the {@code mode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder mode(String value) {
            this.mode = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandSetApprovalMode build() {
            RemoteHostCommandSetApprovalMode instance = new RemoteHostCommandSetApprovalMode();
            instance.setMode(WireJson.required(mode, "mode"));
            return instance;
        }
    }
}

/**
 * Publish shared composer text.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandSetDraftText extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "setDraftText";

    @Override
    public String getType() { return type; }

    /** Composer text. */
    @JsonProperty("text")
    private String text;

    public String getText() { return text; }
    public void setText(String text) { this.text = text; }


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
        private String text;

        /**
         * Sets the {@code text} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder text(String value) {
            this.text = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandSetDraftText build() {
            RemoteHostCommandSetDraftText instance = new RemoteHostCommandSetDraftText();
            instance.setText(WireJson.required(text, "text"));
            return instance;
        }
    }
}

/**
 * Change the remote session mode.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandSetMode extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "setMode";

    @Override
    public String getType() { return type; }

    /** Remote mode identifier. */
    @JsonProperty("mode")
    private String mode;

    public String getMode() { return mode; }
    public void setMode(String mode) { this.mode = mode; }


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
        private String mode;

        /**
         * Sets the {@code mode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder mode(String value) {
            this.mode = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandSetMode build() {
            RemoteHostCommandSetMode instance = new RemoteHostCommandSetMode();
            instance.setMode(WireJson.required(mode, "mode"));
            return instance;
        }
    }
}

/**
 * Select an AHP model.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandSetModel extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "setModel";

    @Override
    public String getType() { return type; }

    /** Host-advertised model selection. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("model")
    private Object model;

    public Object getModel() { return model; }
    public void setModel(Object model) { this.model = model; }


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
        private Object model;
        private boolean $presence0;

        /**
         * Sets the {@code model} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder model(Object value) {
            this.model = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandSetModel build() {
            RemoteHostCommandSetModel instance = new RemoteHostCommandSetModel();
            instance.setModel(WireJson.required(model, "model", $presence0));
            return instance;
        }
    }
}

/**
 * Insert or replace a queued or steering message.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandSetPendingMessage extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "setPendingMessage";

    @Override
    public String getType() { return type; }

    /** AHP pending message kind. */
    @JsonProperty("kind")
    private RemoteHostPendingMessageKind kind;

    /** Message identifier. */
    @JsonProperty("id")
    private String id;

    /** Display prompt. */
    @JsonProperty("text")
    private String text;

    /** Optional distinct model prompt. */
    @JsonProperty("modelText")
    private String modelText;

    /** Prepared AHP attachments. */
    @JsonProperty("attachments")
    private List<Object> attachments;

    public RemoteHostPendingMessageKind getKind() { return kind; }
    public void setKind(RemoteHostPendingMessageKind kind) { this.kind = kind; }

    public String getId() { return id; }
    public void setId(String id) { this.id = id; }

    public String getText() { return text; }
    public void setText(String text) { this.text = text; }

    public String getModelText() { return modelText; }
    public void setModelText(String modelText) { this.modelText = modelText; }

    public List<Object> getAttachments() { return attachments; }
    public void setAttachments(List<Object> attachments) { this.attachments = attachments; }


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
        private RemoteHostPendingMessageKind kind;
        private String id;
        private String text;
        private String modelText;
        private List<Object> attachments;

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder kind(RemoteHostPendingMessageKind value) {
            this.kind = value;
            return this;
        }

        /**
         * Sets the {@code id} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder id(String value) {
            this.id = value;
            return this;
        }

        /**
         * Sets the {@code text} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder text(String value) {
            this.text = value;
            return this;
        }

        /**
         * Sets the {@code modelText} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder modelText(String value) {
            this.modelText = value;
            return this;
        }

        /**
         * Sets the {@code attachments} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder attachments(List<Object> value) {
            this.attachments = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandSetPendingMessage build() {
            RemoteHostCommandSetPendingMessage instance = new RemoteHostCommandSetPendingMessage();
            instance.setKind(WireJson.required(kind, "kind"));
            instance.setId(WireJson.required(id, "id"));
            instance.setText(WireJson.required(text, "text"));
            instance.setModelText(modelText);
            instance.setAttachments(attachments);
            return instance;
        }
    }
}

/**
 * Set the remote session's approve-all state.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandSetSessionApproveAll extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "setSessionApproveAll";

    @Override
    public String getType() { return type; }

    /** Whether approve-all is enabled. */
    @JsonProperty("enabled")
    private Boolean enabled;

    public Boolean getEnabled() { return enabled; }
    public void setEnabled(Boolean enabled) { this.enabled = enabled; }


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
        private Boolean enabled;

        /**
         * Sets the {@code enabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder enabled(Boolean value) {
            this.enabled = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandSetSessionApproveAll build() {
            RemoteHostCommandSetSessionApproveAll instance = new RemoteHostCommandSetSessionApproveAll();
            instance.setEnabled(WireJson.required(enabled, "enabled"));
            return instance;
        }
    }
}

/**
 * Change a remote session title.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandSetTitle extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "setTitle";

    @Override
    public String getType() { return type; }

    /** New title. */
    @JsonProperty("title")
    private String title;

    public String getTitle() { return title; }
    public void setTitle(String title) { this.title = title; }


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
        private String title;

        /**
         * Sets the {@code title} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder title(String value) {
            this.title = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandSetTitle build() {
            RemoteHostCommandSetTitle instance = new RemoteHostCommandSetTitle();
            instance.setTitle(WireJson.required(title, "title"));
            return instance;
        }
    }
}

/**
 * Start a remote turn exactly once.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostCommandStartTurn extends RemoteHostCommand {

    @JsonProperty("type")
    private final String type = "startTurn";

    @Override
    public String getType() { return type; }

    /** Display prompt. */
    @JsonProperty("text")
    private String text;

    /** Optional distinct model prompt. */
    @JsonProperty("modelText")
    private String modelText;

    /** Optional caller-selected turn identifier. */
    @JsonProperty("turnId")
    private String turnId;

    /** Prepared AHP attachments. */
    @JsonProperty("attachments")
    private List<Object> attachments;

    public String getText() { return text; }
    public void setText(String text) { this.text = text; }

    public String getModelText() { return modelText; }
    public void setModelText(String modelText) { this.modelText = modelText; }

    public String getTurnId() { return turnId; }
    public void setTurnId(String turnId) { this.turnId = turnId; }

    public List<Object> getAttachments() { return attachments; }
    public void setAttachments(List<Object> attachments) { this.attachments = attachments; }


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
        private String text;
        private String modelText;
        private String turnId;
        private List<Object> attachments;

        /**
         * Sets the {@code text} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder text(String value) {
            this.text = value;
            return this;
        }

        /**
         * Sets the {@code modelText} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder modelText(String value) {
            this.modelText = value;
            return this;
        }

        /**
         * Sets the {@code turnId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder turnId(String value) {
            this.turnId = value;
            return this;
        }

        /**
         * Sets the {@code attachments} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder attachments(List<Object> value) {
            this.attachments = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCommandStartTurn build() {
            RemoteHostCommandStartTurn instance = new RemoteHostCommandStartTurn();
            instance.setText(WireJson.required(text, "text"));
            instance.setModelText(modelText);
            instance.setTurnId(turnId);
            instance.setAttachments(attachments);
            return instance;
        }
    }
}

/**
 * An allocated, inert outgoing connection.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteHostCreateResult(
    /** Application-selected connection UUID. */
    @JsonProperty("hostId") String hostId,
    /** Correlation identifier for existing host event consumers. */
    @JsonProperty("relayId") Long relayId,
    /** Canonical initial engine state. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("state") Object state,
    /** Initial effective client identity. */
    @JsonProperty("clientId") String clientId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String hostId;
        private Long relayId;
        private Object state;
        private boolean $presence2;
        private String clientId;

        /**
         * Sets the {@code hostId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostId(String value) {
            this.hostId = value;
            return this;
        }

        /**
         * Sets the {@code relayId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder relayId(Long value) {
            this.relayId = value;
            return this;
        }

        /**
         * Sets the {@code state} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder state(Object value) {
            this.state = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code clientId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientId(String value) {
            this.clientId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCreateResult build() {
            return new RemoteHostCreateResult(WireJson.required(hostId, "hostId"), WireJson.required(relayId, "relayId"), WireJson.required(state, "state", $presence2),
                    WireJson.required(clientId, "clientId"));
        }
    }
}

/**
 * The created session and the refresh already performed by its owning engine.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteHostCreateSessionResult(
    /** Newly created AHP session URI. */
    @JsonProperty("uri") String uri,
    /** Canonical engine state after creation. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("state") Object state,
    /** Effective client identity after the connection's negotiation. */
    @JsonProperty("clientId") String clientId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String uri;
        private Object state;
        private boolean $presence1;
        private String clientId;

        /**
         * Sets the {@code uri} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder uri(String value) {
            this.uri = value;
            return this;
        }

        /**
         * Sets the {@code state} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder state(Object value) {
            this.state = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code clientId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientId(String value) {
            this.clientId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostCreateSessionResult build() {
            return new RemoteHostCreateSessionResult(WireJson.required(uri, "uri"), WireJson.required(state, "state", $presence1), WireJson.required(clientId, "clientId"));
        }
    }
}

/**
 * AHP message queue selection.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum RemoteHostPendingMessageKind {
    /** The {@code steering} variant. */
    STEERING("steering"),
    /** The {@code queued} variant. */
    QUEUED("queued");

    private final String value;
    RemoteHostPendingMessageKind(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static RemoteHostPendingMessageKind fromValue(String value) {
        return WireJson.enumValue(values(), RemoteHostPendingMessageKind::getValue, value, "RemoteHostPendingMessageKind");
    }
}

/**
 * Authentication outcome for one protected resource.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = RemoteHostResourceAuthentication.$NullableDeserializer.class)
record RemoteHostResourceAuthentication(
    /** Protected resource URI. */
    @JsonProperty("resource") String resource,
    /** Whether the host accepted the credential. */
    @JsonProperty("ok") Boolean ok,
    /** Host failure detail when authentication failed. */
    @JsonProperty("error") String error,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    RemoteHostResourceAuthentication { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String resource;
        private Boolean ok;
        private String error;
        private boolean $presence2;

        /**
         * Sets the {@code resource} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder resource(String value) {
            this.resource = value;
            return this;
        }

        /**
         * Sets the {@code ok} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ok(Boolean value) {
            this.ok = value;
            return this;
        }

        /**
         * Sets the {@code error} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder error(String value) {
            this.error = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostResourceAuthentication build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && error == null) $explicitNulls.add("error");
            return new RemoteHostResourceAuthentication(WireJson.required(resource, "resource"), WireJson.required(ok, "ok"), error, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("error") && error == null) values.put("error", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<RemoteHostResourceAuthentication> {
        @Override
        public RemoteHostResourceAuthentication deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, RemoteHostResourceAuthentication.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "error");
            return new RemoteHostResourceAuthentication(WireJson.readProperty(context, tree, "resource", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "ok", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "error", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * An outgoing connection's canonical engine snapshot.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteHostStateResult(
    /** The runtime engine's revisioned AHP state, not another session model. */
    @JsonInclude(JsonInclude.Include.ALWAYS)
    @JsonProperty("state") Object state,
    /** Effective client identity assigned by the same relay engine. */
    @JsonProperty("clientId") String clientId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private Object state;
        private boolean $presence0;
        private String clientId;

        /**
         * Sets the {@code state} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder state(Object value) {
            this.state = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code clientId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientId(String value) {
            this.clientId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostStateResult build() {
            return new RemoteHostStateResult(WireJson.required(state, "state", $presence0), WireJson.required(clientId, "clientId"));
        }
    }
}

/**
 * Exactly one outgoing AHP transport.
 *
 * @since 1.0.0
 */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.EXISTING_PROPERTY, property = "kind", visible = true)
@JsonSubTypes({
    @JsonSubTypes.Type(value = RemoteHostTransportDirect.class, name = "direct"),
    @JsonSubTypes.Type(value = RemoteHostTransportMissionControl.class, name = "missionControl")
})
@JsonIgnoreProperties(ignoreUnknown = true)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
abstract class RemoteHostTransport {

    /**
     * Returns the discriminator value for this variant.
     *
     * @return the kind discriminator
     */
    public abstract String getKind();
}

/**
 * Connect directly without sharing a GitHub credential unless explicitly allowed.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostTransportDirect extends RemoteHostTransport {

    @JsonProperty("kind")
    private final String kind = "direct";

    @Override
    public String getKind() { return kind; }

    /** Absolute WebSocket endpoint selected by the application. */
    @JsonProperty("url")
    private String url;

    /** Explicit user permission to share the owner's GitHub credential with this endpoint. */
    @JsonProperty("authenticateWithGitHub")
    private Boolean authenticateWithGitHub;

    public String getUrl() { return url; }
    public void setUrl(String url) { this.url = url; }

    public Boolean getAuthenticateWithGitHub() { return authenticateWithGitHub; }
    public void setAuthenticateWithGitHub(Boolean authenticateWithGitHub) { this.authenticateWithGitHub = authenticateWithGitHub; }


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
        private String url;
        private Boolean authenticateWithGitHub;

        /**
         * Sets the {@code url} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder url(String value) {
            this.url = value;
            return this;
        }

        /**
         * Sets the {@code authenticateWithGitHub} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder authenticateWithGitHub(Boolean value) {
            this.authenticateWithGitHub = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostTransportDirect build() {
            RemoteHostTransportDirect instance = new RemoteHostTransportDirect();
            instance.setUrl(WireJson.required(url, "url"));
            instance.setAuthenticateWithGitHub(authenticateWithGitHub);
            return instance;
        }
    }
}

/**
 * Connect through the authenticated account's Mission Control environment.
 *
 * @since 1.0.0
 */
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class RemoteHostTransportMissionControl extends RemoteHostTransport {

    @JsonProperty("kind")
    private final String kind = "missionControl";

    @Override
    public String getKind() { return kind; }

    /** Mission Control service endpoint. */
    @JsonProperty("baseUrl")
    private String baseUrl;

    /** Environment identifier, preserving its original case. */
    @JsonProperty("environmentId")
    private String environmentId;

    public String getBaseUrl() { return baseUrl; }
    public void setBaseUrl(String baseUrl) { this.baseUrl = baseUrl; }

    public String getEnvironmentId() { return environmentId; }
    public void setEnvironmentId(String environmentId) { this.environmentId = environmentId; }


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
        private String baseUrl;
        private String environmentId;

        /**
         * Sets the {@code baseUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder baseUrl(String value) {
            this.baseUrl = value;
            return this;
        }

        /**
         * Sets the {@code environmentId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder environmentId(String value) {
            this.environmentId = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostTransportMissionControl build() {
            RemoteHostTransportMissionControl instance = new RemoteHostTransportMissionControl();
            instance.setBaseUrl(WireJson.required(baseUrl, "baseUrl"));
            instance.setEnvironmentId(WireJson.required(environmentId, "environmentId"));
            return instance;
        }
    }
}

/**
 * Authenticate resources using the connection owner's renewable credential.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteHostsAuthenticateResourcesParams(
    /** Owned outgoing connection UUID. */
    @JsonProperty("hostId") String hostId,
    /** Additional protected resources to answer alongside advertised requirements. */
    @JsonProperty("extraResources") List<String> extraResources
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String hostId;
        private List<String> extraResources;

        /**
         * Sets the {@code hostId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostId(String value) {
            this.hostId = value;
            return this;
        }

        /**
         * Sets the {@code extraResources} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder extraResources(List<String> value) {
            this.extraResources = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostsAuthenticateResourcesParams build() {
            return new RemoteHostsAuthenticateResourcesParams(WireJson.required(hostId, "hostId"), extraResources);
        }
    }
}

/**
 * Execute a closed native operation on an owned remote host.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = RemoteHostsCommandParams.$NullableDeserializer.class)
record RemoteHostsCommandParams(
    /** Owned outgoing connection UUID. */
    @JsonProperty("hostId") String hostId,
    /** AHP session or chat URI; absent only for connection-wide commands. */
    @JsonProperty("sessionUri") String sessionUri,
    /** Native engine command; arbitrary protocol methods are not accepted. */
    @JsonProperty("command") RemoteHostCommand command,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    RemoteHostsCommandParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String hostId;
        private String sessionUri;
        private boolean $presence1;
        private RemoteHostCommand command;

        /**
         * Sets the {@code hostId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostId(String value) {
            this.hostId = value;
            return this;
        }

        /**
         * Sets the {@code sessionUri} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionUri(String value) {
            this.sessionUri = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code command} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder command(RemoteHostCommand value) {
            this.command = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostsCommandParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && sessionUri == null) $explicitNulls.add("sessionUri");
            return new RemoteHostsCommandParams(WireJson.required(hostId, "hostId"), sessionUri, WireJson.required(command, "command"), $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("sessionUri") && sessionUri == null) values.put("sessionUri", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<RemoteHostsCommandParams> {
        @Override
        public RemoteHostsCommandParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, RemoteHostsCommandParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "sessionUri");
            return new RemoteHostsCommandParams(WireJson.readProperty(context, tree, "hostId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "sessionUri", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "command", new com.fasterxml.jackson.core.type.TypeReference<RemoteHostCommand>() {}), $explicitNulls);
        }
    }
}

/**
 * Address an outgoing connection owned by this SDK connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteHostsConnectParams(
    /** Outgoing connection UUID returned by create. */
    @JsonProperty("hostId") String hostId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String hostId;

        /**
         * Sets the {@code hostId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostId(String value) {
            this.hostId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostsConnectParams build() {
            return new RemoteHostsConnectParams(WireJson.required(hostId, "hostId"));
        }
    }
}

/**
 * Allocate an inert outgoing connection under the calling SDK connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = RemoteHostsCreateParams.$NullableDeserializer.class)
record RemoteHostsCreateParams(
    /** Application-generated UUID, also usable to dispose a canceled creation. */
    @JsonProperty("hostId") String hostId,
    /** The single endpoint this connection may contact. */
    @JsonProperty("transport") RemoteHostTransport transport,
    /** Optional stable application client identity for the AHP handshake. */
    @JsonProperty("clientId") String clientId,
    /** Optional file logger owned by this SDK connection, with its filter and flush boundary. */
    @JsonProperty("diagnosticLogId") String diagnosticLogId,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    RemoteHostsCreateParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String hostId;
        private RemoteHostTransport transport;
        private String clientId;
        private boolean $presence2;
        private String diagnosticLogId;
        private boolean $presence3;

        /**
         * Sets the {@code hostId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostId(String value) {
            this.hostId = value;
            return this;
        }

        /**
         * Sets the {@code transport} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder transport(RemoteHostTransport value) {
            this.transport = value;
            return this;
        }

        /**
         * Sets the {@code clientId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder clientId(String value) {
            this.clientId = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Sets the {@code diagnosticLogId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder diagnosticLogId(String value) {
            this.diagnosticLogId = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostsCreateParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence2 && clientId == null) $explicitNulls.add("clientId");
            if ($presence3 && diagnosticLogId == null) $explicitNulls.add("diagnosticLogId");
            return new RemoteHostsCreateParams(WireJson.required(hostId, "hostId"), WireJson.required(transport, "transport"), clientId, diagnosticLogId, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("clientId") && clientId == null) values.put("clientId", null);
        if ($explicitNulls.contains("diagnosticLogId") && diagnosticLogId == null) values.put("diagnosticLogId", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<RemoteHostsCreateParams> {
        @Override
        public RemoteHostsCreateParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, RemoteHostsCreateParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "clientId", "diagnosticLogId");
            return new RemoteHostsCreateParams(WireJson.readProperty(context, tree, "hostId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "transport", new com.fasterxml.jackson.core.type.TypeReference<RemoteHostTransport>() {}), WireJson.readProperty(context, tree, "clientId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "diagnosticLogId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Create a session on the existing remote host.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = RemoteHostsCreateSessionParams.$NullableDeserializer.class)
record RemoteHostsCreateSessionParams(
    /** Owned outgoing connection UUID. */
    @JsonProperty("hostId") String hostId,
    /** Optional initial prompt, sent exactly once by the owning engine. */
    @JsonProperty("text") String text,
    /** Native AHP session options, including model, provider, directory, and project selection. */
    @JsonProperty("options") Object options,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    RemoteHostsCreateSessionParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private String hostId;
        private String text;
        private boolean $presence1;
        private Object options;
        private boolean $presence2;

        /**
         * Sets the {@code hostId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostId(String value) {
            this.hostId = value;
            return this;
        }

        /**
         * Sets the {@code text} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder text(String value) {
            this.text = value;
            this.$presence1 = true;
            return this;
        }

        /**
         * Sets the {@code options} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder options(Object value) {
            this.options = value;
            this.$presence2 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostsCreateSessionParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence1 && text == null) $explicitNulls.add("text");
            if ($presence2 && options == null) $explicitNulls.add("options");
            return new RemoteHostsCreateSessionParams(WireJson.required(hostId, "hostId"), text, options, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("text") && text == null) values.put("text", null);
        if ($explicitNulls.contains("options") && options == null) values.put("options", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<RemoteHostsCreateSessionParams> {
        @Override
        public RemoteHostsCreateSessionParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, RemoteHostsCreateSessionParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "text", "options");
            return new RemoteHostsCreateSessionParams(WireJson.readProperty(context, tree, "hostId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "text", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "options", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), $explicitNulls);
        }
    }
}

/**
 * Operate on a session belonging to an owned outgoing connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteHostsDeleteSessionParams(
    /** Owned outgoing connection UUID. */
    @JsonProperty("hostId") String hostId,
    /** AHP session URI advertised by that connection. */
    @JsonProperty("sessionUri") String sessionUri
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String hostId;
        private String sessionUri;

        /**
         * Sets the {@code hostId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostId(String value) {
            this.hostId = value;
            return this;
        }

        /**
         * Sets the {@code sessionUri} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionUri(String value) {
            this.sessionUri = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostsDeleteSessionParams build() {
            return new RemoteHostsDeleteSessionParams(WireJson.required(hostId, "hostId"), WireJson.required(sessionUri, "sessionUri"));
        }
    }
}

/**
 * Address an outgoing connection owned by this SDK connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteHostsDisposeParams(
    /** Outgoing connection UUID returned by create. */
    @JsonProperty("hostId") String hostId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String hostId;

        /**
         * Sets the {@code hostId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostId(String value) {
            this.hostId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostsDisposeParams build() {
            return new RemoteHostsDisposeParams(WireJson.required(hostId, "hostId"));
        }
    }
}

/**
 * Address an outgoing connection owned by this SDK connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteHostsGetStateParams(
    /** Outgoing connection UUID returned by create. */
    @JsonProperty("hostId") String hostId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String hostId;

        /**
         * Sets the {@code hostId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostId(String value) {
            this.hostId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostsGetStateParams build() {
            return new RemoteHostsGetStateParams(WireJson.required(hostId, "hostId"));
        }
    }
}

/**
 * Address an outgoing connection owned by this SDK connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteHostsListSessionsParams(
    /** Outgoing connection UUID returned by create. */
    @JsonProperty("hostId") String hostId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String hostId;

        /**
         * Sets the {@code hostId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostId(String value) {
            this.hostId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostsListSessionsParams build() {
            return new RemoteHostsListSessionsParams(WireJson.required(hostId, "hostId"));
        }
    }
}

/**
 * Address an outgoing connection owned by this SDK connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteHostsReconnectParams(
    /** Outgoing connection UUID returned by create. */
    @JsonProperty("hostId") String hostId
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String hostId;

        /**
         * Sets the {@code hostId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostId(String value) {
            this.hostId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostsReconnectParams build() {
            return new RemoteHostsReconnectParams(WireJson.required(hostId, "hostId"));
        }
    }
}

/**
 * Operate on a session belonging to an owned outgoing connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteHostsSubscribeSessionParams(
    /** Owned outgoing connection UUID. */
    @JsonProperty("hostId") String hostId,
    /** AHP session URI advertised by that connection. */
    @JsonProperty("sessionUri") String sessionUri
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String hostId;
        private String sessionUri;

        /**
         * Sets the {@code hostId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostId(String value) {
            this.hostId = value;
            return this;
        }

        /**
         * Sets the {@code sessionUri} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionUri(String value) {
            this.sessionUri = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostsSubscribeSessionParams build() {
            return new RemoteHostsSubscribeSessionParams(WireJson.required(hostId, "hostId"), WireJson.required(sessionUri, "sessionUri"));
        }
    }
}

/**
 * Operate on a session belonging to an owned outgoing connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record RemoteHostsUnsubscribeSessionParams(
    /** Owned outgoing connection UUID. */
    @JsonProperty("hostId") String hostId,
    /** AHP session URI advertised by that connection. */
    @JsonProperty("sessionUri") String sessionUri
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String hostId;
        private String sessionUri;

        /**
         * Sets the {@code hostId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder hostId(String value) {
            this.hostId = value;
            return this;
        }

        /**
         * Sets the {@code sessionUri} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder sessionUri(String value) {
            this.sessionUri = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public RemoteHostsUnsubscribeSessionParams build() {
            return new RemoteHostsUnsubscribeSessionParams(WireJson.required(hostId, "hostId"), WireJson.required(sessionUri, "sessionUri"));
        }
    }
}
