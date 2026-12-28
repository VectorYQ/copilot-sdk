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
 * API methods for the {@code account.webReauthorize} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerAccountWebReauthorizeApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerAccountWebReauthorizeApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Starts a browser reauthorization of one saved GitHub.com OAuth account through the original account owner, without creating a session. Returns the authorize URL with the account login as a hint; the runtime rejects a credential for another account before persistence. The calling connection owns the flow; connection teardown cancels it.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AuthLoginBegun> begin(AccountWebReauthorizeBeginParams params) {
        return caller.invoke("account.webReauthorize.begin", params, AuthLoginBegun.class);
    }

    /**
     * Awaits the browser callback and token exchange, or answers a previous plaintext-storage request. Never saves plaintext without a later explicit decision. Rejects another connection's flow, a flow created by account.authenticate, and a changed original account owner.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<AuthLoginStep> advance(AccountWebReauthorizeAdvanceParams params) {
        return caller.invoke("account.webReauthorize.advance", params, AuthLoginStep.class);
    }

    /**
     * Opens the authorize URL for a browser reauthorization flow owned by this connection.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> openBrowser(AccountWebReauthorizeOpenBrowserParams params) {
        return caller.invoke("account.webReauthorize.openBrowser", params, Void.class);
    }

    /**
     * Cancels this connection's browser reauthorization flow, stops its loopback listener, and discards any pending plaintext-storage decision.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> cancel(AccountWebReauthorizeCancelParams params) {
        return caller.invoke("account.webReauthorize.cancel", params, Void.class);
    }

}

/**
 * Advances a browser reauthorization flow. A plaintext decision is accepted only after the runtime requests consent.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AccountWebReauthorizeAdvanceParams(
    /** Identifier returned by webReauthorize.begin. */
    @JsonProperty("flowId") String flowId,
    /** Explicit storage decision after a needs-plaintext-consent result. */
    @JsonProperty("allowPlaintext") Boolean allowPlaintext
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
        private String flowId;
        private Boolean allowPlaintext;

        /**
         * Sets the {@code flowId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder flowId(String value) {
            this.flowId = value;
            return this;
        }

        /**
         * Sets the {@code allowPlaintext} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder allowPlaintext(Boolean value) {
            this.allowPlaintext = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountWebReauthorizeAdvanceParams build() {
            return new AccountWebReauthorizeAdvanceParams(WireJson.required(flowId, "flowId"), allowPlaintext);
        }
    }
}

/**
 * The saved GitHub.com OAuth account to reauthorize through this connection's original account owner.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AccountWebReauthorizeBeginParams(
    /** Opaque credential selector returned by account.getAllUsers. */
    @JsonProperty("selectionId") String selectionId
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
        private String selectionId;

        /**
         * Sets the {@code selectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder selectionId(String value) {
            this.selectionId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountWebReauthorizeBeginParams build() {
            return new AccountWebReauthorizeBeginParams(WireJson.required(selectionId, "selectionId"));
        }
    }
}

/**
 * An opaque browser reauthorization identifier owned by this connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AccountWebReauthorizeCancelParams(
    /** Identifier returned by webReauthorize.begin. */
    @JsonProperty("flowId") String flowId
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
        private String flowId;

        /**
         * Sets the {@code flowId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder flowId(String value) {
            this.flowId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountWebReauthorizeCancelParams build() {
            return new AccountWebReauthorizeCancelParams(WireJson.required(flowId, "flowId"));
        }
    }
}

/**
 * An opaque browser reauthorization identifier owned by this connection.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AccountWebReauthorizeOpenBrowserParams(
    /** Identifier returned by webReauthorize.begin. */
    @JsonProperty("flowId") String flowId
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
        private String flowId;

        /**
         * Sets the {@code flowId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder flowId(String value) {
            this.flowId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AccountWebReauthorizeOpenBrowserParams build() {
            return new AccountWebReauthorizeOpenBrowserParams(WireJson.required(flowId, "flowId"));
        }
    }
}

/**
 * A credential-free account choice after sign-in.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AuthLoginAccount(
    /** Opaque identifier supplied to the next login step to select this account. */
    @JsonProperty("accountId") String accountId,
    /** Host coordinate owned by the selected account's provider. */
    @JsonProperty("host") String host,
    /** Human-readable login for the account choice. */
    @JsonProperty("login") String login,
    /** Provider kind that owns this account choice. */
    @JsonProperty("kind") AccountKind kind
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String accountId;
        private String host;
        private String login;
        private AccountKind kind;

        /**
         * Sets the {@code accountId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder accountId(String value) {
            this.accountId = value;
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
         * Sets the {@code login} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder login(String value) {
            this.login = value;
            return this;
        }

        /**
         * Sets the {@code kind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder kind(AccountKind value) {
            this.kind = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AuthLoginAccount build() {
            return new AuthLoginAccount(WireJson.required(accountId, "accountId"), WireJson.required(host, "host"), WireJson.required(login, "login"), WireJson.required(kind, "kind"));
        }
    }
}

/**
 * A started login flow: its opaque id and first step.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AuthLoginBegun(
    /** Opaque flow id used to advance or cancel this login. */
    @JsonProperty("flowId") String flowId,
    /** The first step of the flow. */
    @JsonProperty("step") AuthLoginStep step
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private String flowId;
        private AuthLoginStep step;

        /**
         * Sets the {@code flowId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder flowId(String value) {
            this.flowId = value;
            return this;
        }

        /**
         * Sets the {@code step} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder step(AuthLoginStep value) {
            this.step = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AuthLoginBegun build() {
            return new AuthLoginBegun(WireJson.required(flowId, "flowId"), WireJson.required(step, "step"));
        }
    }
}

/**
 * Result of an interactive login flow. Pending consent or account selection is not terminal.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record AuthLoginResultDto(
    /** Current disposition of the login, including pending user decisions. */
    @JsonProperty("status") AuthLoginResultStatus status,
    /** Host that was signed in, when completed. */
    @JsonProperty("host") String host,
    /** Login that was signed in, when completed. */
    @JsonProperty("login") String login,
    /** Available accounts when sign-in is awaiting account selection, ordered with Microsoft 365 first. */
    @JsonProperty("accounts") List<AuthLoginAccount> accounts
) {

    /**
     * Returns a named builder as an alternative to the implicit positional constructor.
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
        private AuthLoginResultStatus status;
        private String host;
        private String login;
        private List<AuthLoginAccount> accounts;

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder status(AuthLoginResultStatus value) {
            this.status = value;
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
         * Sets the {@code login} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder login(String value) {
            this.login = value;
            return this;
        }

        /**
         * Sets the {@code accounts} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder accounts(List<AuthLoginAccount> value) {
            this.accounts = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AuthLoginResultDto build() {
            return new AuthLoginResultDto(WireJson.required(status, "status"), host, login, accounts);
        }
    }
}

/**
 * Disposition of a login attempt, including pending user decisions.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum AuthLoginResultStatus {
    /** The {@code completed} variant. */
    COMPLETED("completed"),
    /** The {@code needs-plaintext-consent} variant. */
    NEEDS_PLAINTEXT_CONSENT("needs-plaintext-consent"),
    /** The {@code needs-account-selection} variant. */
    NEEDS_ACCOUNT_SELECTION("needs-account-selection"),
    /** The {@code declined} variant. */
    DECLINED("declined");

    private final String value;
    AuthLoginResultStatus(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static AuthLoginResultStatus fromValue(String value) {
        return WireJson.enumValue(values(), AuthLoginResultStatus::getValue, value, "AuthLoginResultStatus");
    }
}

/**
 * One step in an interactive login flow. The consumer acts on the step and calls advance to proceed. Browser-open is encoded as two distinct steps by design: `open-url` is CONSUMER-driven (the provider surfaces the authorize URL and the consumer opens it — github.com/GHEC web), while `needs-interaction` is PROVIDER-driven (the provider opens the browser or broker UI itself and does not surface a URL — Entra). A device-code flow surfaces its one-time code as `device-code`; the consumer shows the code, may open the verification URI, and calls advance, which resolves once the user has authorized the device.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.EXISTING_PROPERTY, property = "kind", visible = true)
@JsonSubTypes({
    @JsonSubTypes.Type(value = AuthLoginStepOpenUrl.class, name = "open-url"),
    @JsonSubTypes.Type(value = AuthLoginStepInputRequired.class, name = "input-required"),
    @JsonSubTypes.Type(value = AuthLoginStepAwaiting.class, name = "awaiting"),
    @JsonSubTypes.Type(value = AuthLoginStepNeedsInteraction.class, name = "needs-interaction"),
    @JsonSubTypes.Type(value = AuthLoginStepCompleted.class, name = "completed"),
    @JsonSubTypes.Type(value = AuthLoginStepError.class, name = "error"),
    @JsonSubTypes.Type(value = AuthLoginStepDeviceCode.class, name = "device-code")
})
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
abstract class AuthLoginStep {

    /**
     * Returns the discriminator value for this variant.
     *
     * @return the kind discriminator
     */
    public abstract String getKind();
}

/**
 * Variant {@code awaiting} of {@link AuthLoginStep}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AuthLoginStepAwaiting extends AuthLoginStep {

    @JsonProperty("kind")
    private final String kind = "awaiting";

    @Override
    public String getKind() { return kind; }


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

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AuthLoginStepAwaiting build() {
            AuthLoginStepAwaiting instance = new AuthLoginStepAwaiting();
            return instance;
        }
    }
}

/**
 * Variant {@code completed} of {@link AuthLoginStep}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AuthLoginStepCompleted extends AuthLoginStep {

    @JsonProperty("kind")
    private final String kind = "completed";

    @Override
    public String getKind() { return kind; }

    /** Login result. When status is needs-plaintext-consent or needs-account-selection, advance with the user's decision to continue. */
    @JsonProperty("result")
    private AuthLoginResultDto result;

    public AuthLoginResultDto getResult() { return result; }
    public void setResult(AuthLoginResultDto result) { this.result = result; }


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
        private AuthLoginResultDto result;

        /**
         * Sets the {@code result} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder result(AuthLoginResultDto value) {
            this.result = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AuthLoginStepCompleted build() {
            AuthLoginStepCompleted instance = new AuthLoginStepCompleted();
            instance.setResult(WireJson.required(result, "result"));
            return instance;
        }
    }
}

/**
 * Variant {@code device-code} of {@link AuthLoginStep}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AuthLoginStepDeviceCode extends AuthLoginStep {

    @JsonProperty("kind")
    private final String kind = "device-code";

    @Override
    public String getKind() { return kind; }

    /** One-time code the user enters at the verification URI. */
    @JsonProperty("userCode")
    private String userCode;

    /** Page where the user enters the one-time code (consumer-driven browser-open). */
    @JsonProperty("verificationUri")
    private String verificationUri;

    /** Seconds until the one-time code expires, measured from when this step was produced. Consumers can show a countdown or pick their own timeout instead of blocking until the provider rejects the code. */
    @JsonProperty("expiresIn")
    private Long expiresIn;

    /** Minimum seconds between authorization polls required by the provider. The runtime performs the polling itself for the duration of the single `advance` call, so this is informational (for example to drive a progress indicator); repeating `advance` is rejected as already advancing. */
    @JsonProperty("interval")
    private Long interval;

    public String getUserCode() { return userCode; }
    public void setUserCode(String userCode) { this.userCode = userCode; }

    public String getVerificationUri() { return verificationUri; }
    public void setVerificationUri(String verificationUri) { this.verificationUri = verificationUri; }

    public Long getExpiresIn() { return expiresIn; }
    public void setExpiresIn(Long expiresIn) { this.expiresIn = expiresIn; }

    public Long getInterval() { return interval; }
    public void setInterval(Long interval) { this.interval = interval; }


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
        private String userCode;
        private String verificationUri;
        private Long expiresIn;
        private Long interval;

        /**
         * Sets the {@code userCode} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder userCode(String value) {
            this.userCode = value;
            return this;
        }

        /**
         * Sets the {@code verificationUri} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder verificationUri(String value) {
            this.verificationUri = value;
            return this;
        }

        /**
         * Sets the {@code expiresIn} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder expiresIn(Long value) {
            this.expiresIn = value;
            return this;
        }

        /**
         * Sets the {@code interval} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder interval(Long value) {
            this.interval = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AuthLoginStepDeviceCode build() {
            AuthLoginStepDeviceCode instance = new AuthLoginStepDeviceCode();
            instance.setUserCode(WireJson.required(userCode, "userCode"));
            instance.setVerificationUri(WireJson.required(verificationUri, "verificationUri"));
            instance.setExpiresIn(WireJson.required(expiresIn, "expiresIn"));
            instance.setInterval(WireJson.required(interval, "interval"));
            return instance;
        }
    }
}

/**
 * Variant {@code error} of {@link AuthLoginStep}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AuthLoginStepError extends AuthLoginStep {

    @JsonProperty("kind")
    private final String kind = "error";

    @Override
    public String getKind() { return kind; }

    /** Human-readable failure message. */
    @JsonProperty("message")
    private String message;

    public String getMessage() { return message; }
    public void setMessage(String message) { this.message = message; }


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
        private String message;

        /**
         * Sets the {@code message} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder message(String value) {
            this.message = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AuthLoginStepError build() {
            AuthLoginStepError instance = new AuthLoginStepError();
            instance.setMessage(WireJson.required(message, "message"));
            return instance;
        }
    }
}

/**
 * Variant {@code input-required} of {@link AuthLoginStep}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AuthLoginStepInputRequired extends AuthLoginStep {

    @JsonProperty("kind")
    private final String kind = "input-required";

    @Override
    public String getKind() { return kind; }

    /** Prompt for the value the provider needs; the consumer supplies it as advance input (e.g. a GitHub Enterprise Cloud host, *.ghe.com). */
    @JsonProperty("prompt")
    private String prompt;

    public String getPrompt() { return prompt; }
    public void setPrompt(String prompt) { this.prompt = prompt; }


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
        private String prompt;

        /**
         * Sets the {@code prompt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder prompt(String value) {
            this.prompt = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AuthLoginStepInputRequired build() {
            AuthLoginStepInputRequired instance = new AuthLoginStepInputRequired();
            instance.setPrompt(WireJson.required(prompt, "prompt"));
            return instance;
        }
    }
}

/**
 * Variant {@code needs-interaction} of {@link AuthLoginStep}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AuthLoginStepNeedsInteraction extends AuthLoginStep {

    @JsonProperty("kind")
    private final String kind = "needs-interaction";

    @Override
    public String getKind() { return kind; }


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

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AuthLoginStepNeedsInteraction build() {
            AuthLoginStepNeedsInteraction instance = new AuthLoginStepNeedsInteraction();
            return instance;
        }
    }
}

/**
 * Variant {@code open-url} of {@link AuthLoginStep}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class AuthLoginStepOpenUrl extends AuthLoginStep {

    @JsonProperty("kind")
    private final String kind = "open-url";

    @Override
    public String getKind() { return kind; }

    /** Authorize URL the consumer should open in a browser (consumer-driven browser-open). */
    @JsonProperty("url")
    private String url;

    public String getUrl() { return url; }
    public void setUrl(String url) { this.url = url; }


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
        private String url;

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
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public AuthLoginStepOpenUrl build() {
            AuthLoginStepOpenUrl instance = new AuthLoginStepOpenUrl();
            instance.setUrl(WireJson.required(url, "url"));
            return instance;
        }
    }
}
