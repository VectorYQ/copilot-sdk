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
 * API methods for the {@code cafeMetrics} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class ServerCafeMetricsApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerCafeMetricsApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Starts anonymous CAFE metrics for this process. The runtime selects the endpoint from COPILOT_CAFE_METRICS_URL or this connection's original auth owner. Offline and unsupported platforms refuse startup. Release eligibility must resolve before samples are sent. Requires the private trusted CLI host capability.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CafeMetricsStartResult> start(CafeMetricsStartParams params) {
        return caller.invoke("cafeMetrics.start", params, CafeMetricsStartResult.class);
    }

    /**
     * Resolves release eligibility once from the immutable release lookup shared with auto-update. Requires the private trusted CLI host capability.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<CafeMetricsResolveAdmissionResult> resolveAdmission(CafeMetricsResolveAdmissionParams params) {
        return caller.invoke("cafeMetrics.resolveAdmission", params, CafeMetricsResolveAdmissionResult.class);
    }

    /**
     * Records only the first interactive CLI readiness observation in this process. Invalid durations produce no sample. Requires the private trusted CLI host capability.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> recordCliReady(CafeMetricsRecordCliReadyParams params) {
        return caller.invoke("cafeMetrics.recordCliReady", params, Void.class);
    }

    /**
     * Records one terminal resume result. Does nothing before startup. Requires the private trusted CLI host capability.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> recordResumeResult(CafeMetricsRecordResumeResultParams params) {
        return caller.invoke("cafeMetrics.recordResumeResult", params, Void.class);
    }

    /**
     * Stops recording and drains within one 1.5-second deadline. flushOnly sends at most one batch without stopping recording. Requires the private trusted CLI host capability.
     * <p>
     * Invokes the method with no params, applying the runtime defaults.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> shutdown() {
        return shutdown(null);
    }

    /**
     * Stops recording and drains within one 1.5-second deadline. flushOnly sends at most one batch without stopping recording. Requires the private trusted CLI host capability.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> shutdown(CafeMetricsShutdownParams params) {
        return caller.invoke("cafeMetrics.shutdown", params == null ? java.util.Map.of() : params, Void.class);
    }

}

/**
 * Embedded package identity.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum CafeMetricsEmbeddedPackageIdentity {
    /** The {@code dev} variant. */
    DEV("dev"),
    /** The {@code release} variant. */
    RELEASE("release");

    private final String value;
    CafeMetricsEmbeddedPackageIdentity(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static CafeMetricsEmbeddedPackageIdentity fromValue(String value) {
        return WireJson.enumValue(values(), CafeMetricsEmbeddedPackageIdentity::getValue, value, "CafeMetricsEmbeddedPackageIdentity");
    }
}

/**
 * Initial requested CLI launch intent, not the eventual selection.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum CafeMetricsLaunchScenario {
    /** The {@code fresh} variant. */
    FRESH("fresh"),
    /** The {@code resume} variant. */
    RESUME("resume"),
    /** The {@code picker} variant. */
    PICKER("picker"),
    /** The {@code remote} variant. */
    REMOTE("remote"),
    /** The {@code restart} variant. */
    RESTART("restart"),
    /** The {@code unknown} variant. */
    UNKNOWN("unknown");

    private final String value;
    CafeMetricsLaunchScenario(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static CafeMetricsLaunchScenario fromValue(String value) {
        return WireJson.enumValue(values(), CafeMetricsLaunchScenario::getValue, value, "CafeMetricsLaunchScenario");
    }
}

/**
 * Existing initial interactive CLI readiness observation.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record CafeMetricsRecordCliReadyParams(
    /** Existing startup_duration_ms, without rounding or a new clock. Absent when unavailable. */
    @JsonProperty("durationMs") Double durationMs,
    /** Intent captured before the first interactive mount. */
    @JsonProperty("launchScenario") CafeMetricsLaunchScenario launchScenario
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
        private Double durationMs;
        private CafeMetricsLaunchScenario launchScenario;

        /**
         * Sets the {@code durationMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder durationMs(Double value) {
            this.durationMs = value;
            return this;
        }

        /**
         * Sets the {@code launchScenario} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder launchScenario(CafeMetricsLaunchScenario value) {
            this.launchScenario = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CafeMetricsRecordCliReadyParams build() {
            return new CafeMetricsRecordCliReadyParams(durationMs, WireJson.required(launchScenario, "launchScenario"));
        }
    }
}

/**
 * Terminal result of one resume attempt.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record CafeMetricsRecordResumeResultParams(
    /** Last phase reached. */
    @JsonProperty("stage") CafeMetricsResumeStage stage,
    /** Terminal outcome. */
    @JsonProperty("outcome") CafeMetricsResumeOutcome outcome,
    /** Bounded result classification. */
    @JsonProperty("reason") CafeMetricsResumeReason reason,
    /** Whether an event-log recovery projection was used. */
    @JsonProperty("recovered") Boolean recovered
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
        private CafeMetricsResumeStage stage;
        private CafeMetricsResumeOutcome outcome;
        private CafeMetricsResumeReason reason;
        private Boolean recovered;

        /**
         * Sets the {@code stage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder stage(CafeMetricsResumeStage value) {
            this.stage = value;
            return this;
        }

        /**
         * Sets the {@code outcome} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder outcome(CafeMetricsResumeOutcome value) {
            this.outcome = value;
            return this;
        }

        /**
         * Sets the {@code reason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder reason(CafeMetricsResumeReason value) {
            this.reason = value;
            return this;
        }

        /**
         * Sets the {@code recovered} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder recovered(Boolean value) {
            this.recovered = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CafeMetricsRecordResumeResultParams build() {
            return new CafeMetricsRecordResumeResultParams(WireJson.required(stage, "stage"), WireJson.required(outcome, "outcome"), WireJson.required(reason, "reason"),
                    WireJson.required(recovered, "recovered"));
        }
    }
}

/**
 * Release metadata without credentials or links.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record CafeMetricsRelease(
    /** Raw release tag. */
    @JsonProperty("tagName") String tagName,
    /** Whether this is a prerelease. */
    @JsonProperty("prerelease") Boolean prerelease,
    /** Whether this is a draft. */
    @JsonProperty("draft") Boolean draft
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
        private String tagName;
        private Boolean prerelease;
        private Boolean draft;

        /**
         * Sets the {@code tagName} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder tagName(String value) {
            this.tagName = value;
            return this;
        }

        /**
         * Sets the {@code prerelease} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder prerelease(Boolean value) {
            this.prerelease = value;
            return this;
        }

        /**
         * Sets the {@code draft} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder draft(Boolean value) {
            this.draft = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CafeMetricsRelease build() {
            return new CafeMetricsRelease(WireJson.required(tagName, "tagName"), WireJson.required(prerelease, "prerelease"), draft);
        }
    }
}

/**
 * Immutable release lookup result.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.EXISTING_PROPERTY, property = "kind", visible = true)
@JsonSubTypes({
    @JsonSubTypes.Type(value = CafeMetricsResolveAdmissionParamsSuccess.class, name = "success"),
    @JsonSubTypes.Type(value = CafeMetricsResolveAdmissionParamsFailed.class, name = "failed")
})
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
abstract class CafeMetricsResolveAdmissionParams {

    /**
     * Returns the discriminator value for this variant.
     *
     * @return the kind discriminator
     */
    public abstract String getKind();
}

/**
 * Variant {@code failed} of {@link CafeMetricsResolveAdmissionParams}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class CafeMetricsResolveAdmissionParamsFailed extends CafeMetricsResolveAdmissionParams {

    @JsonProperty("kind")
    private final String kind = "failed";

    @Override
    public String getKind() { return kind; }

    /** Finite non-negative lookup duration in milliseconds. */
    @JsonProperty("lookupDurationMs")
    private Double lookupDurationMs;

    public Double getLookupDurationMs() { return lookupDurationMs; }
    public void setLookupDurationMs(Double lookupDurationMs) { this.lookupDurationMs = lookupDurationMs; }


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
        private Double lookupDurationMs;

        /**
         * Sets the {@code lookupDurationMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder lookupDurationMs(Double value) {
            this.lookupDurationMs = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CafeMetricsResolveAdmissionParamsFailed build() {
            CafeMetricsResolveAdmissionParamsFailed instance = new CafeMetricsResolveAdmissionParamsFailed();
            instance.setLookupDurationMs(WireJson.required(lookupDurationMs, "lookupDurationMs"));
            return instance;
        }
    }
}

/**
 * Variant {@code success} of {@link CafeMetricsResolveAdmissionParams}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class CafeMetricsResolveAdmissionParamsSuccess extends CafeMetricsResolveAdmissionParams {

    @JsonProperty("kind")
    private final String kind = "success";

    @Override
    public String getKind() { return kind; }

    /** Finite non-negative lookup duration in milliseconds. */
    @JsonProperty("lookupDurationMs")
    private Double lookupDurationMs;

    /** Release metadata from the lookup shared with auto-update. */
    @JsonProperty("releases")
    private List<CafeMetricsRelease> releases;

    public Double getLookupDurationMs() { return lookupDurationMs; }
    public void setLookupDurationMs(Double lookupDurationMs) { this.lookupDurationMs = lookupDurationMs; }

    public List<CafeMetricsRelease> getReleases() { return releases; }
    public void setReleases(List<CafeMetricsRelease> releases) { this.releases = releases; }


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
        private Double lookupDurationMs;
        private List<CafeMetricsRelease> releases;

        /**
         * Sets the {@code lookupDurationMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder lookupDurationMs(Double value) {
            this.lookupDurationMs = value;
            return this;
        }

        /**
         * Sets the {@code releases} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder releases(List<CafeMetricsRelease> value) {
            this.releases = value;
            return this;
        }

        /**
         * Builds a variant after checking required property presence.
         * @return a new variant
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CafeMetricsResolveAdmissionParamsSuccess build() {
            CafeMetricsResolveAdmissionParamsSuccess instance = new CafeMetricsResolveAdmissionParamsSuccess();
            instance.setLookupDurationMs(WireJson.required(lookupDurationMs, "lookupDurationMs"));
            instance.setReleases(WireJson.required(releases, "releases"));
            return instance;
        }
    }
}

/**
 * Admission result.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@JsonTypeInfo(use = JsonTypeInfo.Id.NAME, include = JsonTypeInfo.As.EXISTING_PROPERTY, property = "kind", visible = true)
@JsonSubTypes({
    @JsonSubTypes.Type(value = CafeMetricsResolveAdmissionResultApplied.class, name = "applied"),
    @JsonSubTypes.Type(value = CafeMetricsResolveAdmissionResultNotStarted.class, name = "not-started"),
    @JsonSubTypes.Type(value = CafeMetricsResolveAdmissionResultAlreadyResolved.class, name = "already-resolved"),
    @JsonSubTypes.Type(value = CafeMetricsResolveAdmissionResultShutdown.class, name = "shutdown")
})
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
abstract class CafeMetricsResolveAdmissionResult {

    /**
     * Returns the discriminator value for this variant.
     *
     * @return the kind discriminator
     */
    public abstract String getKind();
}

/**
 * Variant {@code already-resolved} of {@link CafeMetricsResolveAdmissionResult}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class CafeMetricsResolveAdmissionResultAlreadyResolved extends CafeMetricsResolveAdmissionResult {

    @JsonProperty("kind")
    private final String kind = "already-resolved";

    @Override
    public String getKind() { return kind; }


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
        public CafeMetricsResolveAdmissionResultAlreadyResolved build() {
            CafeMetricsResolveAdmissionResultAlreadyResolved instance = new CafeMetricsResolveAdmissionResultAlreadyResolved();
            return instance;
        }
    }
}

/**
 * Variant {@code applied} of {@link CafeMetricsResolveAdmissionResult}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class CafeMetricsResolveAdmissionResultApplied extends CafeMetricsResolveAdmissionResult {

    @JsonProperty("kind")
    private final String kind = "applied";

    @Override
    public String getKind() { return kind; }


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
        public CafeMetricsResolveAdmissionResultApplied build() {
            CafeMetricsResolveAdmissionResultApplied instance = new CafeMetricsResolveAdmissionResultApplied();
            return instance;
        }
    }
}

/**
 * Variant {@code not-started} of {@link CafeMetricsResolveAdmissionResult}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class CafeMetricsResolveAdmissionResultNotStarted extends CafeMetricsResolveAdmissionResult {

    @JsonProperty("kind")
    private final String kind = "not-started";

    @Override
    public String getKind() { return kind; }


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
        public CafeMetricsResolveAdmissionResultNotStarted build() {
            CafeMetricsResolveAdmissionResultNotStarted instance = new CafeMetricsResolveAdmissionResultNotStarted();
            return instance;
        }
    }
}

/**
 * Variant {@code shutdown} of {@link CafeMetricsResolveAdmissionResult}.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@JsonIgnoreProperties(ignoreUnknown = true)
@JsonInclude(JsonInclude.Include.NON_NULL)
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class CafeMetricsResolveAdmissionResultShutdown extends CafeMetricsResolveAdmissionResult {

    @JsonProperty("kind")
    private final String kind = "shutdown";

    @Override
    public String getKind() { return kind; }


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
        public CafeMetricsResolveAdmissionResultShutdown build() {
            CafeMetricsResolveAdmissionResultShutdown instance = new CafeMetricsResolveAdmissionResultShutdown();
            return instance;
        }
    }
}

/**
 * Terminal resume outcome.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum CafeMetricsResumeOutcome {
    /** The {@code success} variant. */
    SUCCESS("success"),
    /** The {@code recovered} variant. */
    RECOVERED("recovered"),
    /** The {@code failed} variant. */
    FAILED("failed"),
    /** The {@code not_found} variant. */
    NOT_FOUND("not_found");

    private final String value;
    CafeMetricsResumeOutcome(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static CafeMetricsResumeOutcome fromValue(String value) {
        return WireJson.enumValue(values(), CafeMetricsResumeOutcome::getValue, value, "CafeMetricsResumeOutcome");
    }
}

/**
 * Bounded resume reason, without error text.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum CafeMetricsResumeReason {
    /** The {@code none} variant. */
    NONE("none"),
    /** The {@code log_recovered} variant. */
    LOG_RECOVERED("log_recovered"),
    /** The {@code log_corrupt} variant. */
    LOG_CORRUPT("log_corrupt"),
    /** The {@code legacy_format} variant. */
    LEGACY_FORMAT("legacy_format"),
    /** The {@code recovery_io} variant. */
    RECOVERY_IO("recovery_io"),
    /** The {@code hydration} variant. */
    HYDRATION("hydration"),
    /** The {@code construction} variant. */
    CONSTRUCTION("construction"),
    /** The {@code queue} variant. */
    QUEUE("queue"),
    /** The {@code not_found} variant. */
    NOT_FOUND("not_found");

    private final String value;
    CafeMetricsResumeReason(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static CafeMetricsResumeReason fromValue(String value) {
        return WireJson.enumValue(values(), CafeMetricsResumeReason::getValue, value, "CafeMetricsResumeReason");
    }
}

/**
 * Last resume phase.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum CafeMetricsResumeStage {
    /** The {@code event_log} variant. */
    EVENT_LOG("event_log"),
    /** The {@code construction} variant. */
    CONSTRUCTION("construction"),
    /** The {@code queue_restore} variant. */
    QUEUE_RESTORE("queue_restore"),
    /** The {@code complete} variant. */
    COMPLETE("complete");

    private final String value;
    CafeMetricsResumeStage(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static CafeMetricsResumeStage fromValue(String value) {
        return WireJson.enumValue(values(), CafeMetricsResumeStage::getValue, value, "CafeMetricsResumeStage");
    }
}

/**
 * Preliminary flush or final disposal.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record CafeMetricsShutdownParams(
    /** Send at most one batch without stopping recording. Omission means disposal. */
    @JsonProperty("flushOnly") Boolean flushOnly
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
        private Boolean flushOnly;

        /**
         * Sets the {@code flushOnly} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder flushOnly(Boolean value) {
            this.flushOnly = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CafeMetricsShutdownParams build() {
            return new CafeMetricsShutdownParams(flushOnly);
        }
    }
}

/**
 * Versions and provider configuration for CAFE.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record CafeMetricsStartParams(
    /** Effective comparison version and appVersion tag. */
    @JsonProperty("appVersion") String appVersion,
    /** Raw package build version. */
    @JsonProperty("buildVersion") String buildVersion,
    /** Embedded package identity. Omission enables the unbundled development fallback. */
    @JsonProperty("embeddedPackageIdentity") CafeMetricsEmbeddedPackageIdentity embeddedPackageIdentity,
    /** Whether the host uses a custom model provider. */
    @JsonProperty("customProviderConfigured") Boolean customProviderConfigured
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
        private String appVersion;
        private String buildVersion;
        private CafeMetricsEmbeddedPackageIdentity embeddedPackageIdentity;
        private Boolean customProviderConfigured;

        /**
         * Sets the {@code appVersion} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder appVersion(String value) {
            this.appVersion = value;
            return this;
        }

        /**
         * Sets the {@code buildVersion} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder buildVersion(String value) {
            this.buildVersion = value;
            return this;
        }

        /**
         * Sets the {@code embeddedPackageIdentity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder embeddedPackageIdentity(CafeMetricsEmbeddedPackageIdentity value) {
            this.embeddedPackageIdentity = value;
            return this;
        }

        /**
         * Sets the {@code customProviderConfigured} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder customProviderConfigured(Boolean value) {
            this.customProviderConfigured = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CafeMetricsStartParams build() {
            return new CafeMetricsStartParams(WireJson.required(appVersion, "appVersion"), WireJson.required(buildVersion, "buildVersion"), embeddedPackageIdentity,
                    WireJson.required(customProviderConfigured, "customProviderConfigured"));
        }
    }
}

/**
 * Reason startup was refused.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum CafeMetricsStartRefusal {
    /** The {@code offline} variant. */
    OFFLINE("offline"),
    /** The {@code unsupportedPlatform} variant. */
    UNSUPPORTEDPLATFORM("unsupportedPlatform"),
    /** The {@code alreadyStarted} variant. */
    ALREADYSTARTED("alreadyStarted");

    private final String value;
    CafeMetricsStartRefusal(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static CafeMetricsStartRefusal fromValue(String value) {
        return WireJson.enumValue(values(), CafeMetricsStartRefusal::getValue, value, "CafeMetricsStartRefusal");
    }
}

/**
 * CAFE startup result.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record CafeMetricsStartResult(
    /** Whether this call started CAFE. */
    @JsonProperty("started") Boolean started,
    /** Refusal reason, absent on success. */
    @JsonProperty("reason") CafeMetricsStartRefusal reason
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
        private CafeMetricsStartRefusal reason;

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
         * Sets the {@code reason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder reason(CafeMetricsStartRefusal value) {
            this.reason = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public CafeMetricsStartResult build() {
            return new CafeMetricsStartResult(WireJson.required(started, "started"), reason);
        }
    }
}
