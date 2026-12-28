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
 * API methods for the {@code memories} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
public final class ServerMemoriesApi {

    private final RpcCaller caller;

    /** @param caller the RPC transport function */
    ServerMemoriesApi(RpcCaller caller) {
        this.caller = caller;
    }

    /**
     * Validates and imports semantic memory JSONL through original-owner credentials and scoped runtime sessions. Preserves account policy and conflicts. Dry runs perform no authentication, network calls, or writes.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<MemoriesImportSemanticResult> importSemantic(MemoriesImportSemanticParams params) {
        return caller.invoke("memories.importSemantic", params, MemoriesImportSemanticResult.class);
    }

    /**
     * Validates semantic memory JSONL and stores records under the server's account and repository policy. Dry runs submit no records.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    public CompletableFuture<MemoriesImportResult> import_(MemoriesImportParams params) {
        return caller.invoke("memories.import", params, MemoriesImportResult.class);
    }

}

/**
 * Memory import input. Authentication remains bound to the calling runtime owner.
 *
 * @apiNote This method is experimental and may change in a future version.
 * @since 1.0.0
 */
@CopilotExperimental
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
@com.fasterxml.jackson.databind.annotation.JsonDeserialize(using = MemoriesImportSemanticParams.$NullableDeserializer.class)
record MemoriesImportSemanticParams(
    /** Runtime settings overrides, with the original caller's configuration root. */
    @JsonProperty("settings") Object settings,
    /** Semantic memory JSONL. */
    @JsonProperty("jsonl") String jsonl,
    /** Working directory for temporary, scoped memory sessions. */
    @JsonProperty("workingDirectory") String workingDirectory,
    /** Validate without authentication, network access, or writes. */
    @JsonProperty("dryRun") Boolean dryRun,
    /** Conflict policy, defaulting to error. */
    @JsonProperty("onConflict") SemanticMemoryConflictPolicy onConflict,
    @com.fasterxml.jackson.annotation.JsonIgnore java.util.Set<String> $explicitNulls
) {

    /**
     * Creates a record positionally.
     * Use {@link #builder()} for named construction.
     */
    MemoriesImportSemanticParams { $explicitNulls = $explicitNulls == null ? java.util.Set.of() : java.util.Set.copyOf($explicitNulls); }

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
        private Object settings;
        private boolean $presence0;
        private String jsonl;
        private String workingDirectory;
        private Boolean dryRun;
        private SemanticMemoryConflictPolicy onConflict;

        /**
         * Sets the {@code settings} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder settings(Object value) {
            this.settings = value;
            this.$presence0 = true;
            return this;
        }

        /**
         * Sets the {@code jsonl} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder jsonl(String value) {
            this.jsonl = value;
            return this;
        }

        /**
         * Sets the {@code workingDirectory} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder workingDirectory(String value) {
            this.workingDirectory = value;
            return this;
        }

        /**
         * Sets the {@code dryRun} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder dryRun(Boolean value) {
            this.dryRun = value;
            return this;
        }

        /**
         * Sets the {@code onConflict} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder onConflict(SemanticMemoryConflictPolicy value) {
            this.onConflict = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public MemoriesImportSemanticParams build() {
            java.util.Set<String> $explicitNulls = new java.util.LinkedHashSet<>();
            if ($presence0 && settings == null) $explicitNulls.add("settings");
            return new MemoriesImportSemanticParams(settings, WireJson.required(jsonl, "jsonl"), WireJson.required(workingDirectory, "workingDirectory"), dryRun, onConflict, $explicitNulls);
        }
    }

    @com.fasterxml.jackson.annotation.JsonAnyGetter
    @JsonInclude(value = JsonInclude.Include.ALWAYS, content = JsonInclude.Include.ALWAYS)
    public java.util.Map<String, Object> $nullableProperties() {
        java.util.Map<String, Object> values = new java.util.LinkedHashMap<>();
        if ($explicitNulls.contains("settings") && settings == null) values.put("settings", null);
        return values;
    }

    public static final class $NullableDeserializer extends com.fasterxml.jackson.databind.JsonDeserializer<MemoriesImportSemanticParams> {
        @Override
        public MemoriesImportSemanticParams deserialize(com.fasterxml.jackson.core.JsonParser parser,
                com.fasterxml.jackson.databind.DeserializationContext context) throws java.io.IOException {
            var tree = WireJson.readObject(parser, context, MemoriesImportSemanticParams.class);
            var $explicitNulls = WireJson.explicitNulls(tree, "settings");
            return new MemoriesImportSemanticParams(WireJson.readProperty(context, tree, "settings", new com.fasterxml.jackson.core.type.TypeReference<Object>() {}), WireJson.readProperty(context, tree, "jsonl", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "workingDirectory", new com.fasterxml.jackson.core.type.TypeReference<String>() {}), WireJson.readProperty(context, tree, "dryRun", new com.fasterxml.jackson.core.type.TypeReference<Boolean>() {}), WireJson.readProperty(context, tree, "onConflict", new com.fasterxml.jackson.core.type.TypeReference<SemanticMemoryConflictPolicy>() {}), $explicitNulls);
        }
    }
}

/**
 * Semantic memory import outcome.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record MemoriesImportSemanticResult(
    /** Whether every record succeeded or was skipped. */
    @JsonProperty("ok") Boolean ok,
    /** Stable aggregate result code. */
    @JsonProperty("code") String code,
    /** Human-readable aggregate result. */
    @JsonProperty("message") String message,
    /** Whether the call only validated input. */
    @JsonProperty("dryRun") Boolean dryRun,
    /** Record outcome counts. */
    @JsonProperty("imported") SemanticMemoryImportCounts imported,
    /** Input validation diagnostics. */
    @JsonProperty("diagnostics") List<SemanticImportDiagnostic> diagnostics,
    /** Individual record outcomes, in input order. */
    @JsonProperty("records") List<SemanticMemoryImportItemResult> records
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
        private Boolean ok;
        private String code;
        private String message;
        private Boolean dryRun;
        private SemanticMemoryImportCounts imported;
        private List<SemanticImportDiagnostic> diagnostics;
        private List<SemanticMemoryImportItemResult> records;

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
         * Sets the {@code code} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder code(String value) {
            this.code = value;
            return this;
        }

        /**
         * Sets the {@code message} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder message(String value) {
            this.message = value;
            return this;
        }

        /**
         * Sets the {@code dryRun} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder dryRun(Boolean value) {
            this.dryRun = value;
            return this;
        }

        /**
         * Sets the {@code imported} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder imported(SemanticMemoryImportCounts value) {
            this.imported = value;
            return this;
        }

        /**
         * Sets the {@code diagnostics} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder diagnostics(List<SemanticImportDiagnostic> value) {
            this.diagnostics = value;
            return this;
        }

        /**
         * Sets the {@code records} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder records(List<SemanticMemoryImportItemResult> value) {
            this.records = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public MemoriesImportSemanticResult build() {
            return new MemoriesImportSemanticResult(WireJson.required(ok, "ok"), WireJson.required(code, "code"), WireJson.required(message, "message"), WireJson.required(dryRun, "dryRun"),
                    WireJson.required(imported, "imported"), WireJson.required(diagnostics, "diagnostics"), WireJson.required(records, "records"));
        }
    }
}

/**
 * Conflict handling for a semantic memory import.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum SemanticMemoryConflictPolicy {
    /** The {@code skip} variant. */
    SKIP("skip"),
    /** The {@code error} variant. */
    ERROR("error");

    private final String value;
    SemanticMemoryConflictPolicy(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static SemanticMemoryConflictPolicy fromValue(String value) {
        return WireJson.enumValue(values(), SemanticMemoryConflictPolicy::getValue, value, "SemanticMemoryConflictPolicy");
    }
}

/**
 * Number of submitted memories and their outcomes.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SemanticMemoryImportCounts(
    /** Total validated input records. */
    @JsonProperty("total") Long total,
    /** Successfully stored records. */
    @JsonProperty("imported") Long imported,
    /** Duplicate or conflicting records skipped by policy. */
    @JsonProperty("skipped") Long skipped,
    /** Failed records. */
    @JsonProperty("failed") Long failed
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
        private Long total;
        private Long imported;
        private Long skipped;
        private Long failed;

        /**
         * Sets the {@code total} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder total(Long value) {
            this.total = value;
            return this;
        }

        /**
         * Sets the {@code imported} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder imported(Long value) {
            this.imported = value;
            return this;
        }

        /**
         * Sets the {@code skipped} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder skipped(Long value) {
            this.skipped = value;
            return this;
        }

        /**
         * Sets the {@code failed} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder failed(Long value) {
            this.failed = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SemanticMemoryImportCounts build() {
            return new SemanticMemoryImportCounts(WireJson.required(total, "total"), WireJson.required(imported, "imported"), WireJson.required(skipped, "skipped"),
                    WireJson.required(failed, "failed"));
        }
    }
}

/**
 * One semantic memory record outcome.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonIgnoreProperties(ignoreUnknown = true)
record SemanticMemoryImportItemResult(
    /** One-based input line. */
    @JsonProperty("line") Long line,
    /** External record identifier, when present. */
    @JsonProperty("externalId") String externalId,
    /** Outcome: imported, skipped, failed, or validated. */
    @JsonProperty("status") SemanticMemoryImportItemStatus status,
    /** Stable operation code. */
    @JsonProperty("code") String code,
    /** Human-readable operation result. */
    @JsonProperty("message") String message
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
        private Long line;
        private String externalId;
        private SemanticMemoryImportItemStatus status;
        private String code;
        private String message;

        /**
         * Sets the {@code line} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder line(Long value) {
            this.line = value;
            return this;
        }

        /**
         * Sets the {@code externalId} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder externalId(String value) {
            this.externalId = value;
            return this;
        }

        /**
         * Sets the {@code status} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder status(SemanticMemoryImportItemStatus value) {
            this.status = value;
            return this;
        }

        /**
         * Sets the {@code code} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder code(String value) {
            this.code = value;
            return this;
        }

        /**
         * Sets the {@code message} property.
         * @param value the property value
         * @return this builder
         * @since 2.0.0
         */
        public Builder message(String value) {
            this.message = value;
            return this;
        }

        /**
         * Builds a record after checking required property presence.
         * @return a new record
         * @throws IllegalStateException if a required property is missing
         * @since 2.0.0
         */
        public SemanticMemoryImportItemResult build() {
            return new SemanticMemoryImportItemResult(WireJson.required(line, "line"), externalId, WireJson.required(status, "status"), WireJson.required(code, "code"),
                    WireJson.required(message, "message"));
        }
    }
}

/**
 * Outcome for one validated semantic memory record.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
enum SemanticMemoryImportItemStatus {
    /** The {@code validated} variant. */
    VALIDATED("validated"),
    /** The {@code imported} variant. */
    IMPORTED("imported"),
    /** The {@code skipped} variant. */
    SKIPPED("skipped"),
    /** The {@code failed} variant. */
    FAILED("failed");

    private final String value;
    SemanticMemoryImportItemStatus(String value) { this.value = value; }
    @com.fasterxml.jackson.annotation.JsonValue
    public String getValue() { return value; }
    @com.fasterxml.jackson.annotation.JsonCreator
    public static SemanticMemoryImportItemStatus fromValue(String value) {
        return WireJson.enumValue(values(), SemanticMemoryImportItemStatus::getValue, value, "SemanticMemoryImportItemStatus");
    }
}
