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
import java.util.List;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code model.listWatch} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class SessionModelListWatchApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionModelListWatchApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Opens a model-list watch for the calling connection. The runtime keeps the watch's refresh generation, account ownership, retries, and Copilot Free activation, and refreshes the catalog when the session's credentials, providers, or settings change. Only the connection that opened a watch can use it, and the watch ends when that connection closes. Extensions cannot open a watch.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelListWatchOpenResult> open() {
        return caller.invoke("session.model.listWatch.open", java.util.Map.of("sessionId", this.sessionId), ModelListWatchOpenResult.class);
    }

    /**
     * Sets the provider context and command-line model that select the watch's catalog. A changed provider context or model starts a new generation, so earlier outcomes are not published. An unresolvable provider context rejects the request and leaves the context unchanged.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> updateContext(SessionModelListWatchUpdateContextParams params) {
        return caller.invoke("session.model.listWatch.updateContext", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

    /**
     * Refreshes the watch's catalog and returns the generation and the outcome it committed. With expectedSelectionId, the runtime waits for that account's credentials and retries a catalog that another account listed. Other refreshes retry such a catalog in the background and publish the result through nextOutcome.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelListWatchRefreshResult> refresh(SessionModelListWatchRefreshParams params) {
        return caller.invoke("session.model.listWatch.refresh", RpcMapper.sessionParams(params, this.sessionId), ModelListWatchRefreshResult.class);
    }

    /**
     * Waits for the next outcome that the runtime publishes for the watch's current generation, including refreshes that credential, provider, or settings changes start. Returns no publication when the watch closes.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelListWatchNextOutcomeResult> nextOutcome(SessionModelListWatchNextOutcomeParams params) {
        return caller.invoke("session.model.listWatch.nextOutcome", RpcMapper.sessionParams(params, this.sessionId), ModelListWatchNextOutcomeResult.class);
    }

    /**
     * Starts polling the catalog until the account lists Copilot Free models, for at most three attempts. Statuses arrive through nextActivationStatus. Returns started false when an activation for the watch is already running.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelListWatchStartCopilotFreeActivationResult> startCopilotFreeActivation(SessionModelListWatchStartCopilotFreeActivationParams params) {
        return caller.invoke("session.model.listWatch.startCopilotFreeActivation", RpcMapper.sessionParams(params, this.sessionId), ModelListWatchStartCopilotFreeActivationResult.class);
    }

    /**
     * Waits for the next Copilot Free activation status of the watch. Returns no status when the watch closes.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<ModelListWatchNextActivationStatusResult> nextActivationStatus(SessionModelListWatchNextActivationStatusParams params) {
        return caller.invoke("session.model.listWatch.nextActivationStatus", RpcMapper.sessionParams(params, this.sessionId), ModelListWatchNextActivationStatusResult.class);
    }

    /**
     * Closes the watch, stops its background retries and activation, and releases its pending waits. Rejects a watch that is unknown, closed, or opened by another session or connection.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> close(SessionModelListWatchCloseParams params) {
        return caller.invoke("session.model.listWatch.close", RpcMapper.sessionParams(params, this.sessionId), Void.class);
    }

}

/**
 * The final status of one Copilot Free activation.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelListWatchActivationStatus(
    /** Status kind. */
    @JsonProperty("type") ModelListWatchActivationStatusType type,
    /** Milliseconds since the activation started. */
    @JsonProperty("durationMs") Long durationMs,
    /** Catalog attempts that the activation made. */
    @JsonProperty("attempts") Long attempts,
    /** First listed model on success. */
    @JsonProperty("modelId") String modelId,
    /** Copilot feature settings page on timeout. */
    @JsonProperty("settingsUrl") String settingsUrl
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
        private ModelListWatchActivationStatusType type;
        private Long durationMs;
        private Long attempts;
        private String modelId;
        private String settingsUrl;

        /**
         * Sets the {@code type} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder type(ModelListWatchActivationStatusType value) {
            this.type = value;
            return this;
        }

        /**
         * Sets the {@code durationMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder durationMs(Long value) {
            this.durationMs = value;
            return this;
        }

        /**
         * Sets the {@code attempts} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder attempts(Long value) {
            this.attempts = value;
            return this;
        }

        /**
         * Sets the {@code modelId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder modelId(String value) {
            this.modelId = value;
            return this;
        }

        /**
         * Sets the {@code settingsUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder settingsUrl(String value) {
            this.settingsUrl = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelListWatchActivationStatus build() {
            return new ModelListWatchActivationStatus(WireJson.required(type, "type"), WireJson.required(durationMs, "durationMs"), WireJson.required(attempts, "attempts"), modelId, settingsUrl);
        }
    }
}

/**
 * The kind of a Copilot Free activation status.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ModelListWatchActivationStatusType {
    /** The {@code success} variant. */
    SUCCESS("success"),
    /** The {@code timeout_warning} variant. */
    TIMEOUT_WARNING("timeout_warning");

    private final String value;
    ModelListWatchActivationStatusType(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ModelListWatchActivationStatusType fromValue(String value) {
        return WireJson.enumValue(values(), ModelListWatchActivationStatusType::getValue, value, "ModelListWatchActivationStatusType");
    }
}

/**
 * A failed catalog request, as the runtime presents it.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelListWatchError(
    /** Sanitized message for display. */
    @JsonProperty("message") String message,
    /** Structured provider error, when the runtime recognized one. */
    @JsonProperty("wireErrorJson") String wireErrorJson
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
        private String message;
        private String wireErrorJson;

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
         * Sets the {@code wireErrorJson} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder wireErrorJson(String value) {
            this.wireErrorJson = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelListWatchError build() {
            return new ModelListWatchError(WireJson.required(message, "message"), wireErrorJson);
        }
    }
}

/**
 * The next Copilot Free activation status.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelListWatchNextActivationStatusResult(
    /** Next status. Omitted when the watch closed. */
    @JsonProperty("status") ModelListWatchActivationStatus status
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
        private ModelListWatchActivationStatus status;

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder status(ModelListWatchActivationStatus value) {
            this.status = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelListWatchNextActivationStatusResult build() {
            return new ModelListWatchNextActivationStatusResult(status);
        }
    }
}

/**
 * The next published model-list outcome.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelListWatchNextOutcomeResult(
    /** Next publication. Omitted when the watch closed. */
    @JsonProperty("publication") ModelListWatchPublication publication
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
        private ModelListWatchPublication publication;

        /**
         * Sets the {@code publication} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder publication(ModelListWatchPublication value) {
            this.publication = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelListWatchNextOutcomeResult build() {
            return new ModelListWatchNextOutcomeResult(publication);
        }
    }
}

/**
 * A new model-list watch.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelListWatchOpenResult(
    /** Identifier for later `session.model.listWatch.*` calls from this connection. */
    @JsonProperty("watchId") String watchId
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
        private String watchId;

        /**
         * Sets the {@code watchId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder watchId(String value) {
            this.watchId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelListWatchOpenResult build() {
            return new ModelListWatchOpenResult(WireJson.required(watchId, "watchId"));
        }
    }
}

/**
 * One model-list result for a watch.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ModelListWatchOutcome.$NullableDeserializer.class)
record ModelListWatchOutcome(
    /** Outcome kind. */
    @JsonProperty("type") ModelListWatchOutcomeType type,
    /** Available models, with the same entries as `session.model.list`. Present on success. */
    @JsonProperty("list") List<Object> list,
    /** Cost categories for the full catalog, as `id` and `priceCategory` pairs. */
    @JsonProperty("modelPriceCategories") List<Object> modelPriceCategories,
    /** Quota snapshots keyed by quota type. */
    @JsonProperty("quotaSnapshots") Object quotaSnapshots,
    /** Auto routing metadata for the account. */
    @JsonProperty("auto") Object auto,
    /** Whether dynamic Auto tiers are enabled for the session. */
    @JsonProperty("dynamicAutoTiers") Boolean dynamicAutoTiers,
    /** Login of the account whose credentials listed the catalog. */
    @JsonProperty("resolvedAuthLogin") String resolvedAuthLogin,
    /** True on a list that predates the session's Copilot credentials and has no owner yet. */
    @JsonProperty("awaitingCopilotAuth") Boolean awaitingCopilotAuth,
    /** Failure details. Present on error. */
    @JsonProperty("error") ModelListWatchError error,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ModelListWatchOutcome { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private ModelListWatchOutcomeType type;
        private List<Object> list;
        private List<Object> modelPriceCategories;
        private Object quotaSnapshots;
        private boolean $presence3;
        private Object auto;
        private boolean $presence4;
        private Boolean dynamicAutoTiers;
        private String resolvedAuthLogin;
        private Boolean awaitingCopilotAuth;
        private ModelListWatchError error;

        /**
         * Sets the {@code type} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder type(ModelListWatchOutcomeType value) {
            this.type = value;
            return this;
        }

        /**
         * Sets the {@code list} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder list(List<Object> value) {
            this.list = value;
            return this;
        }

        /**
         * Sets the {@code modelPriceCategories} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder modelPriceCategories(List<Object> value) {
            this.modelPriceCategories = value;
            return this;
        }

        /**
         * Sets the {@code quotaSnapshots} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder quotaSnapshots(Object value) {
            this.quotaSnapshots = value;
            this.$presence3 = true;
            return this;
        }

        /**
         * Sets the {@code auto} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder auto(Object value) {
            this.auto = value;
            this.$presence4 = true;
            return this;
        }

        /**
         * Sets the {@code dynamicAutoTiers} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder dynamicAutoTiers(Boolean value) {
            this.dynamicAutoTiers = value;
            return this;
        }

        /**
         * Sets the {@code resolvedAuthLogin} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder resolvedAuthLogin(String value) {
            this.resolvedAuthLogin = value;
            return this;
        }

        /**
         * Sets the {@code awaitingCopilotAuth} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder awaitingCopilotAuth(Boolean value) {
            this.awaitingCopilotAuth = value;
            return this;
        }

        /**
         * Sets the {@code error} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder error(ModelListWatchError value) {
            this.error = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelListWatchOutcome build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence3 && quotaSnapshots == null) $explicitNulls.add("quotaSnapshots");
            if ($presence4 && auto == null) $explicitNulls.add("auto");
            return new ModelListWatchOutcome(WireJson.required(type, "type"), list, modelPriceCategories, quotaSnapshots, auto, dynamicAutoTiers, resolvedAuthLogin, awaitingCopilotAuth, error,
                    $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("quotaSnapshots") && quotaSnapshots == null) values.put("quotaSnapshots", null);
        if ($explicitNulls.contains("auto") && auto == null) values.put("auto", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ModelListWatchOutcome> {
        @Override
        public ModelListWatchOutcome deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ModelListWatchOutcome.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "quotaSnapshots", "auto");
            return new ModelListWatchOutcome(WireJson.readProperty(context, tree, "type", new com.fasterxml.jackson.core.type.TypeReference<ModelListWatchOutcomeType>() {}), WireJson.readProperty(context, tree, "list", new com.fasterxml.jackson.core.type.TypeReference<List<Object>>() {}), WireJson.readProperty(context, tree, "modelPriceCategories", new com.fasterxml.jackson.core.type.TypeReference<List<Object>>() {}), WireJson.readProperty(context, tree, "quotaSnapshots", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "auto", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "dynamicAutoTiers", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "resolvedAuthLogin", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "awaitingCopilotAuth", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "error", new com.fasterxml.jackson.core.type.TypeReference<ModelListWatchError>() {}), $explicitNulls);
        }
    }
}

/**
 * The kind of a model-list outcome.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ModelListWatchOutcomeType {
    /** The {@code success} variant. */
    SUCCESS("success"),
    /** The {@code noauth} variant. */
    NOAUTH("noauth"),
    /** The {@code error} variant. */
    ERROR("error");

    private final String value;
    ModelListWatchOutcomeType(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ModelListWatchOutcomeType fromValue(String value) {
        return WireJson.enumValue(values(), ModelListWatchOutcomeType::getValue, value, "ModelListWatchOutcomeType");
    }
}

/**
 * A model-list outcome that the runtime published for the watch's current generation.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelListWatchPublication(
    /** Decimal watch generation of the outcome. */
    @JsonProperty("generation") String generation,
    /** Published outcome. */
    @JsonProperty("outcome") ModelListWatchOutcome outcome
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
        private String generation;
        private ModelListWatchOutcome outcome;

        /**
         * Sets the {@code generation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder generation(String value) {
            this.generation = value;
            return this;
        }

        /**
         * Sets the {@code outcome} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder outcome(ModelListWatchOutcome value) {
            this.outcome = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelListWatchPublication build() {
            return new ModelListWatchPublication(WireJson.required(generation, "generation"), WireJson.required(outcome, "outcome"));
        }
    }
}

/**
 * The generation that a refresh started and the outcome it committed.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelListWatchRefreshResult(
    /** Decimal watch generation. A larger generation supersedes a smaller one. */
    @JsonProperty("generation") String generation,
    /** Committed outcome. Omitted when a newer refresh superseded this one or the runtime
ignored a catalog for another account. */
    @JsonProperty("outcome") ModelListWatchOutcome outcome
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
        private String generation;
        private ModelListWatchOutcome outcome;

        /**
         * Sets the {@code generation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder generation(String value) {
            this.generation = value;
            return this;
        }

        /**
         * Sets the {@code outcome} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder outcome(ModelListWatchOutcome value) {
            this.outcome = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelListWatchRefreshResult build() {
            return new ModelListWatchRefreshResult(WireJson.required(generation, "generation"), outcome);
        }
    }
}

/**
 * Whether a Copilot Free activation started.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ModelListWatchStartCopilotFreeActivationResult(
    /** False when an activation for this watch is already running. */
    @JsonProperty("started") Boolean started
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
        private Boolean started;

        /**
         * Sets the {@code started} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder started(Boolean value) {
            this.started = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ModelListWatchStartCopilotFreeActivationResult build() {
            return new ModelListWatchStartCopilotFreeActivationResult(WireJson.required(started, "started"));
        }
    }
}

/**
 * A model-list watch that the calling connection opened on the session.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionModelListWatchCloseParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Identifier that `session.model.listWatch.open` returned to this connection. */
    @JsonProperty("watchId") String watchId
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
        private String sessionId;
        private String watchId;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code watchId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder watchId(String value) {
            this.watchId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionModelListWatchCloseParams build() {
            return new SessionModelListWatchCloseParams(sessionId, WireJson.required(watchId, "watchId"));
        }
    }
}

/**
 * A model-list watch that the calling connection opened on the session.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionModelListWatchNextActivationStatusParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Identifier that `session.model.listWatch.open` returned to this connection. */
    @JsonProperty("watchId") String watchId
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
        private String sessionId;
        private String watchId;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code watchId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder watchId(String value) {
            this.watchId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionModelListWatchNextActivationStatusParams build() {
            return new SessionModelListWatchNextActivationStatusParams(sessionId, WireJson.required(watchId, "watchId"));
        }
    }
}

/**
 * A model-list watch that the calling connection opened on the session.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionModelListWatchNextOutcomeParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Identifier that `session.model.listWatch.open` returned to this connection. */
    @JsonProperty("watchId") String watchId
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
        private String sessionId;
        private String watchId;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code watchId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder watchId(String value) {
            this.watchId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionModelListWatchNextOutcomeParams build() {
            return new SessionModelListWatchNextOutcomeParams(sessionId, WireJson.required(watchId, "watchId"));
        }
    }
}

/**
 * Options for one model-list refresh.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionModelListWatchRefreshParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Identifier that `session.model.listWatch.open` returned to this connection. */
    @JsonProperty("watchId") String watchId,
    /** Bypass the session's model-list cache. */
    @JsonProperty("skipCache") Boolean skipCache,
    /** Opaque account selection that must own the catalog. The runtime waits for that
account's credentials and retries a catalog that belongs to another account. */
    @JsonProperty("expectedSelectionId") String expectedSelectionId,
    /** Keep the last successful catalog when this refresh fails. The default is false. */
    @JsonProperty("preserveExistingOnFailure") Boolean preserveExistingOnFailure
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
        private String sessionId;
        private String watchId;
        private Boolean skipCache;
        private String expectedSelectionId;
        private Boolean preserveExistingOnFailure;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code watchId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder watchId(String value) {
            this.watchId = value;
            return this;
        }

        /**
         * Sets the {@code skipCache} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder skipCache(Boolean value) {
            this.skipCache = value;
            return this;
        }

        /**
         * Sets the {@code expectedSelectionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder expectedSelectionId(String value) {
            this.expectedSelectionId = value;
            return this;
        }

        /**
         * Sets the {@code preserveExistingOnFailure} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder preserveExistingOnFailure(Boolean value) {
            this.preserveExistingOnFailure = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionModelListWatchRefreshParams build() {
            return new SessionModelListWatchRefreshParams(sessionId, WireJson.required(watchId, "watchId"), WireJson.required(skipCache, "skipCache"), expectedSelectionId, preserveExistingOnFailure);
        }
    }
}

/**
 * A model-list watch that the calling connection opened on the session.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionModelListWatchStartCopilotFreeActivationParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Identifier that `session.model.listWatch.open` returned to this connection. */
    @JsonProperty("watchId") String watchId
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
        private String sessionId;
        private String watchId;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code watchId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder watchId(String value) {
            this.watchId = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionModelListWatchStartCopilotFreeActivationParams build() {
            return new SessionModelListWatchStartCopilotFreeActivationParams(sessionId, WireJson.required(watchId, "watchId"));
        }
    }
}

/**
 * Provider and model inputs that select the catalog a watch lists.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionModelListWatchUpdateContextParams(
    /** Target session identifier */
    @JsonProperty("sessionId") String sessionId,
    /** Identifier that `session.model.listWatch.open` returned to this connection. */
    @JsonProperty("watchId") String watchId,
    /** Provider configuration context. The runtime rejects an unresolvable context. */
    @JsonProperty("providerContextId") String providerContextId,
    /** Model named on the command line, used to describe a provider model. */
    @JsonProperty("cliModel") String cliModel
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
        private String sessionId;
        private String watchId;
        private String providerContextId;
        private String cliModel;

        /**
         * Sets the {@code sessionId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder sessionId(String value) {
            this.sessionId = value;
            return this;
        }

        /**
         * Sets the {@code watchId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder watchId(String value) {
            this.watchId = value;
            return this;
        }

        /**
         * Sets the {@code providerContextId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder providerContextId(String value) {
            this.providerContextId = value;
            return this;
        }

        /**
         * Sets the {@code cliModel} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cliModel(String value) {
            this.cliModel = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionModelListWatchUpdateContextParams build() {
            return new SessionModelListWatchUpdateContextParams(sessionId, WireJson.required(watchId, "watchId"), providerContextId, cliModel);
        }
    }
}
