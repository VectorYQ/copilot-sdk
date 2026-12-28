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
import com.microsoft.copilot.generated.CopilotQuotaSnapshot;
import com.microsoft.copilot.generated.M365QuotaAcquisitionStatus;
import java.util.List;
import java.util.Map;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code capabilities} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class SessionCapabilitiesApi {

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionCapabilitiesApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Reads the session capabilities that this runtime's own session representation currently has, in the `SessionCapabilities` shape. Includes host-owned capabilities, direct capability updates, and attached providers without registering a provider. For a remote session, reports this runtime's local capabilities, not the remote execution host's capabilities. Omits connection-scoped `autoModeRecovery`.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<LocalSessionCapabilities> getLocal() {
        return caller.invoke("session.capabilities.getLocal", java.util.Map.of("sessionId", this.sessionId), LocalSessionCapabilities.class);
    }

}

/**
 * This runtime's current session capabilities, in the `SessionCapabilities` shape.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record LocalSessionCapabilities(
    /** Billing and feature entitlements for the active session. */
    @JsonProperty("entitlements") SessionEntitlements entitlements,
    /** Cached budgets for the same account as the entitlements, keyed by quota identifier. */
    @JsonProperty("snapshots") Map<String, CopilotQuotaSnapshot> snapshots,
    /** Original provider readings for the active account, including observation times. */
    @JsonProperty("providerQuotas") List<ProviderQuotaState> providerQuotas,
    /** UI capabilities of this runtime's session representation. */
    @JsonProperty("ui") LocalSessionUICapabilities ui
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
        private SessionEntitlements entitlements;
        private Map<String, CopilotQuotaSnapshot> snapshots;
        private List<ProviderQuotaState> providerQuotas;
        private LocalSessionUICapabilities ui;

        /**
         * Sets the {@code entitlements} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder entitlements(SessionEntitlements value) {
            this.entitlements = value;
            return this;
        }

        /**
         * Sets the {@code snapshots} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder snapshots(Map<String, CopilotQuotaSnapshot> value) {
            this.snapshots = value;
            return this;
        }

        /**
         * Sets the {@code providerQuotas} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder providerQuotas(List<ProviderQuotaState> value) {
            this.providerQuotas = value;
            return this;
        }

        /**
         * Sets the {@code ui} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder ui(LocalSessionUICapabilities value) {
            this.ui = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public LocalSessionCapabilities build() {
            return new LocalSessionCapabilities(WireJson.required(entitlements, "entitlements"), WireJson.required(snapshots, "snapshots"), providerQuotas, WireJson.required(ui, "ui"));
        }
    }
}

/**
 * UI capabilities of this runtime's session representation, named as in `SessionCapabilities.ui`.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record LocalSessionUICapabilities(
    /** Whether a structured input responder is available. */
    @JsonProperty("elicitation") Boolean elicitation,
    /** Whether an interactive MCP Apps renderer is available. */
    @JsonProperty("mcpApps") Boolean mcpApps,
    /** Whether a canvas renderer is available. */
    @JsonProperty("canvases") Boolean canvases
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
        private Boolean elicitation;
        private Boolean mcpApps;
        private Boolean canvases;

        /**
         * Sets the {@code elicitation} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder elicitation(Boolean value) {
            this.elicitation = value;
            return this;
        }

        /**
         * Sets the {@code mcpApps} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder mcpApps(Boolean value) {
            this.mcpApps = value;
            return this;
        }

        /**
         * Sets the {@code canvases} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder canvases(Boolean value) {
            this.canvases = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public LocalSessionUICapabilities build() {
            return new LocalSessionUICapabilities(WireJson.required(elicitation, "elicitation"), WireJson.required(mcpApps, "mcpApps"), WireJson.required(canvases, "canvases"));
        }
    }
}

/**
 * An authoritative monthly usage reading for the observation's provider, account, and service.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ProviderMonthlyUsage(
    /** Availability of monthly consumption. Missing or unavailable usage must never be interpreted as zero. */
    @JsonProperty("state") ProviderMonthlyUsageState state,
    /** Unit of consumedQuantity; independent of the parent observation's balance unit. */
    @JsonProperty("unit") ProviderQuotaUnit unit,
    /** Identity scope of the reading within its provider and service. */
    @JsonProperty("scope") ProviderMonthlyUsageScope scope,
    /** Nonnegative finite consumption reported by the service, preserving zero and fractions. Present only when state is available; never computed from tokens or balance differences. */
    @JsonProperty("consumedQuantity") Double consumedQuantity,
    /** Service read time in UTC RFC 3339, not a ledger reconciliation watermark or confirmation of the latest inference charge. */
    @JsonProperty("queriedAt") String queriedAt,
    /** Start of the service-reported monthly billing cycle, in UTC RFC 3339. */
    @JsonProperty("cycleStart") String cycleStart,
    /** End of the service-reported monthly billing cycle, in UTC RFC 3339. */
    @JsonProperty("resetOn") String resetOn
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
        private ProviderMonthlyUsageState state;
        private ProviderQuotaUnit unit;
        private ProviderMonthlyUsageScope scope;
        private Double consumedQuantity;
        private String queriedAt;
        private String cycleStart;
        private String resetOn;

        /**
         * Sets the {@code state} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder state(ProviderMonthlyUsageState value) {
            this.state = value;
            return this;
        }

        /**
         * Sets the {@code unit} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder unit(ProviderQuotaUnit value) {
            this.unit = value;
            return this;
        }

        /**
         * Sets the {@code scope} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder scope(ProviderMonthlyUsageScope value) {
            this.scope = value;
            return this;
        }

        /**
         * Sets the {@code consumedQuantity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder consumedQuantity(Double value) {
            this.consumedQuantity = value;
            return this;
        }

        /**
         * Sets the {@code queriedAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder queriedAt(String value) {
            this.queriedAt = value;
            return this;
        }

        /**
         * Sets the {@code cycleStart} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder cycleStart(String value) {
            this.cycleStart = value;
            return this;
        }

        /**
         * Sets the {@code resetOn} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder resetOn(String value) {
            this.resetOn = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ProviderMonthlyUsage build() {
            return new ProviderMonthlyUsage(WireJson.required(state, "state"), WireJson.required(unit, "unit"), WireJson.required(scope, "scope"), consumedQuantity, queriedAt, cycleStart, resetOn);
        }
    }
}

/**
 * Identity scope of a monthly usage reading.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ProviderMonthlyUsageScope {
    /** The {@code user} variant. */
    USER("user"),
    /** The {@code unknown} variant. */
    UNKNOWN("unknown");

    private final String value;
    ProviderMonthlyUsageScope(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ProviderMonthlyUsageScope fromValue(String value) {
        return WireJson.enumValue(values(), ProviderMonthlyUsageScope::getValue, value, "ProviderMonthlyUsageScope");
    }
}

/**
 * Availability of a service's monthly consumption reading.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ProviderMonthlyUsageState {
    /** The {@code available} variant. */
    AVAILABLE("available"),
    /** The {@code no_policy} variant. */
    NO_POLICY("no_policy"),
    /** The {@code unavailable} variant. */
    UNAVAILABLE("unavailable"),
    /** The {@code unknown} variant. */
    UNKNOWN("unknown");

    private final String value;
    ProviderMonthlyUsageState(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ProviderMonthlyUsageState fromValue(String value) {
        return WireJson.enumValue(values(), ProviderMonthlyUsageState::getValue, value, "ProviderMonthlyUsageState");
    }
}

/**
 * Access policy reported by the quota service.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ProviderQuotaAccessState {
    /** The {@code allowed} variant. */
    ALLOWED("allowed"),
    /** The {@code denied} variant. */
    DENIED("denied"),
    /** The {@code not_required} variant. */
    NOT_REQUIRED("not_required"),
    /** The {@code unknown} variant. */
    UNKNOWN("unknown"),
    /** The {@code unavailable} variant. */
    UNAVAILABLE("unavailable");

    private final String value;
    ProviderQuotaAccessState(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ProviderQuotaAccessState fromValue(String value) {
        return WireJson.enumValue(values(), ProviderQuotaAccessState::getValue, value, "ProviderQuotaAccessState");
    }
}

/**
 * Authoritative budget measurements and policy metadata, independent of provider.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record ProviderQuotaBudgetMetadata(
    /** Whether the budget has unlimited entitlement. */
    @JsonProperty("unlimited") Boolean unlimited,
    /** Exact budget entitlement, retaining incumbent fractional-unit compatibility. */
    @JsonProperty("entitlement") Double entitlement,
    /** Exact measured consumption in the budget's unit. */
    @JsonProperty("consumed") Double consumed,
    /** Service-reported remaining percentage for authoritative budget presentation. */
    @JsonProperty("remainingPercentage") Double remainingPercentage,
    /** Whether service policy allows continued usage after exhaustion. */
    @JsonProperty("usageAllowedWhenExhausted") Boolean usageAllowedWhenExhausted,
    /** Usage beyond entitlement, in the budget's unit. */
    @JsonProperty("overage") Double overage,
    /** Whether additional usage is allowed when the budget is exhausted. */
    @JsonProperty("overageAllowedWhenExhausted") Boolean overageAllowedWhenExhausted,
    /** Reset instant in epoch milliseconds when this budget actually defines a window. */
    @JsonProperty("resetAtEpochMs") Double resetAtEpochMs,
    /** Whether the reset instant is an estimate. */
    @JsonProperty("resetEstimated") Boolean resetEstimated,
    /** Whether this budget uses token-based billing. */
    @JsonProperty("tokenBasedBilling") Boolean tokenBasedBilling,
    /** Optional additional-usage budget cap. */
    @JsonProperty("overageLimit") Double overageLimit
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
        private Boolean unlimited;
        private Double entitlement;
        private Double consumed;
        private Double remainingPercentage;
        private Boolean usageAllowedWhenExhausted;
        private Double overage;
        private Boolean overageAllowedWhenExhausted;
        private Double resetAtEpochMs;
        private Boolean resetEstimated;
        private Boolean tokenBasedBilling;
        private Double overageLimit;

        /**
         * Sets the {@code unlimited} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder unlimited(Boolean value) {
            this.unlimited = value;
            return this;
        }

        /**
         * Sets the {@code entitlement} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder entitlement(Double value) {
            this.entitlement = value;
            return this;
        }

        /**
         * Sets the {@code consumed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder consumed(Double value) {
            this.consumed = value;
            return this;
        }

        /**
         * Sets the {@code remainingPercentage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder remainingPercentage(Double value) {
            this.remainingPercentage = value;
            return this;
        }

        /**
         * Sets the {@code usageAllowedWhenExhausted} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder usageAllowedWhenExhausted(Boolean value) {
            this.usageAllowedWhenExhausted = value;
            return this;
        }

        /**
         * Sets the {@code overage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder overage(Double value) {
            this.overage = value;
            return this;
        }

        /**
         * Sets the {@code overageAllowedWhenExhausted} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder overageAllowedWhenExhausted(Boolean value) {
            this.overageAllowedWhenExhausted = value;
            return this;
        }

        /**
         * Sets the {@code resetAtEpochMs} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder resetAtEpochMs(Double value) {
            this.resetAtEpochMs = value;
            return this;
        }

        /**
         * Sets the {@code resetEstimated} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder resetEstimated(Boolean value) {
            this.resetEstimated = value;
            return this;
        }

        /**
         * Sets the {@code tokenBasedBilling} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder tokenBasedBilling(Boolean value) {
            this.tokenBasedBilling = value;
            return this;
        }

        /**
         * Sets the {@code overageLimit} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder overageLimit(Double value) {
            this.overageLimit = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ProviderQuotaBudgetMetadata build() {
            return new ProviderQuotaBudgetMetadata(WireJson.required(unlimited, "unlimited"), WireJson.required(entitlement, "entitlement"), WireJson.required(consumed, "consumed"),
                    WireJson.required(remainingPercentage, "remainingPercentage"), WireJson.required(usageAllowedWhenExhausted, "usageAllowedWhenExhausted"), WireJson.required(overage, "overage"),
                    WireJson.required(overageAllowedWhenExhausted, "overageAllowedWhenExhausted"), resetAtEpochMs, resetEstimated, tokenBasedBilling, overageLimit);
        }
    }
}

/**
 * Capacity is independent of whether a numeric balance was supplied.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ProviderQuotaCapacityState {
    /** The {@code available} variant. */
    AVAILABLE("available"),
    /** The {@code exhausted} variant. */
    EXHAUSTED("exhausted"),
    /** The {@code unlimited} variant. */
    UNLIMITED("unlimited"),
    /** The {@code not_required} variant. */
    NOT_REQUIRED("not_required"),
    /** The {@code not_applicable} variant. */
    NOT_APPLICABLE("not_applicable"),
    /** The {@code unknown} variant. */
    UNKNOWN("unknown"),
    /** The {@code unavailable} variant. */
    UNAVAILABLE("unavailable");

    private final String value;
    ProviderQuotaCapacityState(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ProviderQuotaCapacityState fromValue(String value) {
        return WireJson.enumValue(values(), ProviderQuotaCapacityState::getValue, value, "ProviderQuotaCapacityState");
    }
}

/**
 * Timing and purpose of a provider quota observation.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ProviderQuotaObservationKind {
    /** The {@code account_snapshot} variant. */
    ACCOUNT_SNAPSHOT("account_snapshot"),
    /** The {@code admission_state} variant. */
    ADMISSION_STATE("admission_state");

    private final String value;
    ProviderQuotaObservationKind(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ProviderQuotaObservationKind fromValue(String value) {
        return WireJson.enumValue(values(), ProviderQuotaObservationKind::getValue, value, "ProviderQuotaObservationKind");
    }
}

/**
 * Interpretation permitted for independently reported quantities.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ProviderQuotaQuantityKind {
    /** The {@code authoritative_budget} variant. */
    AUTHORITATIVE_BUDGET("authoritative_budget"),
    /** The {@code advisory_balance} variant. */
    ADVISORY_BALANCE("advisory_balance"),
    /** The {@code none} variant. */
    NONE("none");

    private final String value;
    ProviderQuotaQuantityKind(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ProviderQuotaQuantityKind fromValue(String value) {
        return WireJson.enumValue(values(), ProviderQuotaQuantityKind::getValue, value, "ProviderQuotaQuantityKind");
    }
}

/**
 * An account quota reading. Absence of a quantity is unknown, never zero.
 *
 * @apiNote This type is experimental and may change in a future version.
 *
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = ProviderQuotaState.$NullableDeserializer.class)
record ProviderQuotaState(
    /** Provider/account whose service reported this state. */
    @JsonProperty("provider") ModelProviderRef provider,
    /** Service-owned quota identifier within this provider. */
    @JsonProperty("quotaId") String quotaId,
    /** Unit of entitledQuantity and availableQuantity. */
    @JsonProperty("unit") ProviderQuotaUnit unit,
    /** Whether the service permits access, independently of balance. */
    @JsonProperty("accessState") ProviderQuotaAccessState accessState,
    /** Service capacity state; missing quantities do not imply exhaustion. */
    @JsonProperty("capacityState") ProviderQuotaCapacityState capacityState,
    /** Whether this is a GET account reading or a pre-response admission observation. Observations are never merged across kinds. */
    @JsonProperty("observationKind") ProviderQuotaObservationKind observationKind,
    /** Whether quantities are authoritative budget measurements, advisory balances, or absent. Use meters for the percentage remaining. */
    @JsonProperty("quantityKind") ProviderQuotaQuantityKind quantityKind,
    /** Acquisition outcome. Unavailable/failed readings have no service verdict; access/capacity unavailable are compatibility placeholders only. */
    @JsonProperty("acquisitionStatus") M365QuotaAcquisitionStatus acquisitionStatus,
    /** When the runtime observed this reading, not a charge timestamp or guarantee that consumption has settled. */
    @JsonProperty("observedAt") String observedAt,
    /** HTTP status from acquisition, when available. */
    @JsonProperty("httpStatus") Long httpStatus,
    /** Service error code or client acquisition category, separate from the business-state reason. */
    @JsonProperty("acquisitionError") String acquisitionError,
    /** Optional metadata for an authoritative budget. Advisory balances and admission-only observations do not populate this. */
    @JsonProperty("budgetMetadata") ProviderQuotaBudgetMetadata budgetMetadata,
    /** Service-reported monthly consumption, independent of quota balances and per-call or session cost. Omitted when the service does not report monthly usage. */
    @JsonProperty("monthlyUsage") ProviderMonthlyUsage monthlyUsage,
    /** Key for the backwards-compatible snapshots projection, when the authoritative budget supports that contract. */
    @JsonProperty("compatibilityKey") String compatibilityKey,
    /** Explicit service admission flag, when reported. */
    @JsonProperty("hasQuota") Boolean hasQuota,
    /** Independently reported signed 64-bit entitlement. -1 is an unlimited sentinel, not a capacity-state rewrite; omission and null are preserved. */
    @JsonProperty("entitledQuantity") Long entitledQuantity,
    /** Independently reported signed 64-bit balance. For Microsoft 365, -1 means no applicable cap limits the balance. Zero does not override the service verdict. */
    @JsonProperty("availableQuantity") Long availableQuantity,
    /** Service-reported explanation for the state. */
    @JsonProperty("reason") String reason,
    /** Service-reported quota source. */
    @JsonProperty("source") String source,
    /** Service name owning this reading. */
    @JsonProperty("service") String service,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    ProviderQuotaState { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private ModelProviderRef provider;
        private String quotaId;
        private ProviderQuotaUnit unit;
        private ProviderQuotaAccessState accessState;
        private ProviderQuotaCapacityState capacityState;
        private ProviderQuotaObservationKind observationKind;
        private ProviderQuotaQuantityKind quantityKind;
        private M365QuotaAcquisitionStatus acquisitionStatus;
        private String observedAt;
        private Long httpStatus;
        private String acquisitionError;
        private ProviderQuotaBudgetMetadata budgetMetadata;
        private ProviderMonthlyUsage monthlyUsage;
        private String compatibilityKey;
        private Boolean hasQuota;
        private boolean $presence14;
        private Long entitledQuantity;
        private boolean $presence15;
        private Long availableQuantity;
        private boolean $presence16;
        private String reason;
        private boolean $presence17;
        private String source;
        private boolean $presence18;
        private String service;
        private boolean $presence19;

        /**
         * Sets the {@code provider} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder provider(ModelProviderRef value) {
            this.provider = value;
            return this;
        }

        /**
         * Sets the {@code quotaId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder quotaId(String value) {
            this.quotaId = value;
            return this;
        }

        /**
         * Sets the {@code unit} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder unit(ProviderQuotaUnit value) {
            this.unit = value;
            return this;
        }

        /**
         * Sets the {@code accessState} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder accessState(ProviderQuotaAccessState value) {
            this.accessState = value;
            return this;
        }

        /**
         * Sets the {@code capacityState} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder capacityState(ProviderQuotaCapacityState value) {
            this.capacityState = value;
            return this;
        }

        /**
         * Sets the {@code observationKind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder observationKind(ProviderQuotaObservationKind value) {
            this.observationKind = value;
            return this;
        }

        /**
         * Sets the {@code quantityKind} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder quantityKind(ProviderQuotaQuantityKind value) {
            this.quantityKind = value;
            return this;
        }

        /**
         * Sets the {@code acquisitionStatus} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder acquisitionStatus(M365QuotaAcquisitionStatus value) {
            this.acquisitionStatus = value;
            return this;
        }

        /**
         * Sets the {@code observedAt} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder observedAt(String value) {
            this.observedAt = value;
            return this;
        }

        /**
         * Sets the {@code httpStatus} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder httpStatus(Long value) {
            this.httpStatus = value;
            return this;
        }

        /**
         * Sets the {@code acquisitionError} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder acquisitionError(String value) {
            this.acquisitionError = value;
            return this;
        }

        /**
         * Sets the {@code budgetMetadata} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder budgetMetadata(ProviderQuotaBudgetMetadata value) {
            this.budgetMetadata = value;
            return this;
        }

        /**
         * Sets the {@code monthlyUsage} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder monthlyUsage(ProviderMonthlyUsage value) {
            this.monthlyUsage = value;
            return this;
        }

        /**
         * Sets the {@code compatibilityKey} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder compatibilityKey(String value) {
            this.compatibilityKey = value;
            return this;
        }

        /**
         * Sets the {@code hasQuota} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder hasQuota(Boolean value) {
            this.hasQuota = value;
            this.$presence14 = true;
            return this;
        }

        /**
         * Sets the {@code entitledQuantity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder entitledQuantity(Long value) {
            this.entitledQuantity = value;
            this.$presence15 = true;
            return this;
        }

        /**
         * Sets the {@code availableQuantity} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder availableQuantity(Long value) {
            this.availableQuantity = value;
            this.$presence16 = true;
            return this;
        }

        /**
         * Sets the {@code reason} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder reason(String value) {
            this.reason = value;
            this.$presence17 = true;
            return this;
        }

        /**
         * Sets the {@code source} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder source(String value) {
            this.source = value;
            this.$presence18 = true;
            return this;
        }

        /**
         * Sets the {@code service} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        @com.microsoft.copilot.CopilotExperimental
        public Builder service(String value) {
            this.service = value;
            this.$presence19 = true;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public ProviderQuotaState build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence14 && hasQuota == null) $explicitNulls.add("hasQuota");
            if ($presence15 && entitledQuantity == null) $explicitNulls.add("entitledQuantity");
            if ($presence16 && availableQuantity == null) $explicitNulls.add("availableQuantity");
            if ($presence17 && reason == null) $explicitNulls.add("reason");
            if ($presence18 && source == null) $explicitNulls.add("source");
            if ($presence19 && service == null) $explicitNulls.add("service");
            return new ProviderQuotaState(WireJson.required(provider, "provider"), WireJson.required(quotaId, "quotaId"), WireJson.required(unit, "unit"),
                    WireJson.required(accessState, "accessState"), WireJson.required(capacityState, "capacityState"), observationKind, quantityKind, acquisitionStatus, observedAt, httpStatus,
                    acquisitionError, budgetMetadata, monthlyUsage, compatibilityKey, hasQuota, entitledQuantity, availableQuantity, reason, source, service, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("hasQuota") && hasQuota == null) values.put("hasQuota", null);
        if ($explicitNulls.contains("entitledQuantity") && entitledQuantity == null) values.put("entitledQuantity", null);
        if ($explicitNulls.contains("availableQuantity") && availableQuantity == null) values.put("availableQuantity", null);
        if ($explicitNulls.contains("reason") && reason == null) values.put("reason", null);
        if ($explicitNulls.contains("source") && source == null) values.put("source", null);
        if ($explicitNulls.contains("service") && service == null) values.put("service", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<ProviderQuotaState> {
        @Override
        public ProviderQuotaState deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, ProviderQuotaState.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "hasQuota", "entitledQuantity", "availableQuantity", "reason", "source", "service");
            return new ProviderQuotaState(WireJson.readProperty(context, tree, "provider", new com.fasterxml.jackson.core.type.TypeReference<ModelProviderRef>() {}), WireJson.readProperty(context, tree, "quotaId", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "unit", new com.fasterxml.jackson.core.type.TypeReference<ProviderQuotaUnit>() {}), WireJson.readProperty(context, tree, "accessState", new com.fasterxml.jackson.core.type.TypeReference<ProviderQuotaAccessState>() {}), WireJson.readProperty(context, tree, "capacityState", new com.fasterxml.jackson.core.type.TypeReference<ProviderQuotaCapacityState>() {}), WireJson.readProperty(context, tree, "observationKind", new com.fasterxml.jackson.core.type.TypeReference<ProviderQuotaObservationKind>() {}), WireJson.readProperty(context, tree, "quantityKind", new com.fasterxml.jackson.core.type.TypeReference<ProviderQuotaQuantityKind>() {}), WireJson.readProperty(context, tree, "acquisitionStatus", new com.fasterxml.jackson.core.type.TypeReference<M365QuotaAcquisitionStatus>() {}), WireJson.readProperty(context, tree, "observedAt", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "httpStatus", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "acquisitionError", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "budgetMetadata", new com.fasterxml.jackson.core.type.TypeReference<ProviderQuotaBudgetMetadata>() {}), WireJson.readProperty(context, tree, "monthlyUsage", new com.fasterxml.jackson.core.type.TypeReference<ProviderMonthlyUsage>() {}), WireJson.readProperty(context, tree, "compatibilityKey", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "hasQuota", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "entitledQuantity", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "availableQuantity", new com.fasterxml.jackson.core.type.TypeReference<Long>() {}), WireJson.readProperty(context, tree, "reason", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "source", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "service", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), $explicitNulls);
        }
    }
}

/**
 * Units explicitly reported by a quota provider.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum ProviderQuotaUnit {
    /** The {@code ai_credits} variant. */
    AI_CREDITS("ai_credits"),
    /** The {@code requests} variant. */
    REQUESTS("requests"),
    /** The {@code tokens} variant. */
    TOKENS("tokens"),
    /** The {@code unknown} variant. */
    UNKNOWN("unknown");

    private final String value;
    ProviderQuotaUnit(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static ProviderQuotaUnit fromValue(String value) {
        return WireJson.enumValue(values(), ProviderQuotaUnit::getValue, value, "ProviderQuotaUnit");
    }
}

/**
 * Billing and feature entitlements evaluated for this session's credentials and providers.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SessionEntitlements(
    /** Whether the account uses the free limited Copilot plan. */
    @JsonProperty("isFreeUser") Boolean isFreeUser,
    /** Whether the account uses token-based billing. */
    @JsonProperty("isTbbUser") Boolean isTbbUser,
    /** Resolved Copilot plan tier. */
    @JsonProperty("planTier") SessionQuotaPlanTier planTier,
    /** Whether the account can sign up for Copilot Free. */
    @JsonProperty("canSignupForCopilotFree") Boolean canSignupForCopilotFree,
    /** Whether dynamic workflows are enabled for the active account. */
    @JsonProperty("dynamicWorkflowsEnabled") Boolean dynamicWorkflowsEnabled,
    /** Whether dynamic workflows are visible under the session's feature flags. */
    @JsonProperty("dynamicWorkflowsUiVisible") Boolean dynamicWorkflowsUiVisible,
    /** Upgrade link for a free account. */
    @JsonProperty("upgradeUrl") String upgradeUrl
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
        private Boolean isFreeUser;
        private Boolean isTbbUser;
        private SessionQuotaPlanTier planTier;
        private Boolean canSignupForCopilotFree;
        private Boolean dynamicWorkflowsEnabled;
        private Boolean dynamicWorkflowsUiVisible;
        private String upgradeUrl;

        /**
         * Sets the {@code isFreeUser} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder isFreeUser(Boolean value) {
            this.isFreeUser = value;
            return this;
        }

        /**
         * Sets the {@code isTbbUser} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder isTbbUser(Boolean value) {
            this.isTbbUser = value;
            return this;
        }

        /**
         * Sets the {@code planTier} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder planTier(SessionQuotaPlanTier value) {
            this.planTier = value;
            return this;
        }

        /**
         * Sets the {@code canSignupForCopilotFree} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder canSignupForCopilotFree(Boolean value) {
            this.canSignupForCopilotFree = value;
            return this;
        }

        /**
         * Sets the {@code dynamicWorkflowsEnabled} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder dynamicWorkflowsEnabled(Boolean value) {
            this.dynamicWorkflowsEnabled = value;
            return this;
        }

        /**
         * Sets the {@code dynamicWorkflowsUiVisible} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder dynamicWorkflowsUiVisible(Boolean value) {
            this.dynamicWorkflowsUiVisible = value;
            return this;
        }

        /**
         * Sets the {@code upgradeUrl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder upgradeUrl(String value) {
            this.upgradeUrl = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SessionEntitlements build() {
            return new SessionEntitlements(WireJson.required(isFreeUser, "isFreeUser"), WireJson.required(isTbbUser, "isTbbUser"), WireJson.required(planTier, "planTier"),
                    WireJson.required(canSignupForCopilotFree, "canSignupForCopilotFree"), WireJson.required(dynamicWorkflowsEnabled, "dynamicWorkflowsEnabled"),
                    WireJson.required(dynamicWorkflowsUiVisible, "dynamicWorkflowsUiVisible"), upgradeUrl);
        }
    }
}

/**
 * Copilot plan tier of the session account.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum SessionQuotaPlanTier {
    /** The {@code free} variant. */
    FREE("free"),
    /** The {@code edu} variant. */
    EDU("edu"),
    /** The {@code pro} variant. */
    PRO("pro"),
    /** The {@code pro_plus} variant. */
    PRO_PLUS("pro_plus"),
    /** The {@code business} variant. */
    BUSINESS("business"),
    /** The {@code enterprise} variant. */
    ENTERPRISE("enterprise"),
    /** The {@code access} variant. */
    ACCESS("access"),
    /** The {@code max} variant. */
    MAX("max"),
    /** The {@code unknown} variant. */
    UNKNOWN("unknown");

    private final String value;
    SessionQuotaPlanTier(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static SessionQuotaPlanTier fromValue(String value) {
        return WireJson.enumValue(values(), SessionQuotaPlanTier::getValue, value, "SessionQuotaPlanTier");
    }
}
