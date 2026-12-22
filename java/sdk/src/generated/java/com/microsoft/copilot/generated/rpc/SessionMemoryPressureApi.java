/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

// AUTO-GENERATED FILE - DO NOT EDIT
// Generated from: api.schema.json

package com.microsoft.copilot.generated.rpc;

import com.microsoft.copilot.CopilotExperimental;
import java.util.concurrent.CompletableFuture;

/**
 * API methods for the {@code memoryPressure} namespace.
 *
 * @since 1.0.0
 */
@javax.annotation.processing.Generated("copilot-sdk-codegen")
final class SessionMemoryPressureApi {

    private static final com.fasterxml.jackson.databind.ObjectMapper MAPPER = RpcMapper.INSTANCE;

    private final RpcCaller caller;
    private final String sessionId;

    /** @param caller the RPC transport function */
    SessionMemoryPressureApi(RpcCaller caller, String sessionId) {
        this.caller = caller;
        this.sessionId = sessionId;
    }

    /**
     * Decides whether host memory pressure that the host's own relief did not clear warrants an emergency compaction of this session. Retires delivered idle agents first, then applies the session's compaction eligibility and cooldown and the process-wide gate that admits one emergency compaction at a time. A returned attempt holds the gate until the host reports it with `memoryPressure.finishCompaction`. Requires the trusted in-process CLI host.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<MemoryPressureRespondResult> respond(SessionMemoryPressureRespondParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.memoryPressure.respond", _p, MemoryPressureRespondResult.class);
    }

    /**
     * Records how an emergency compaction attempt from `memoryPressure.respond` ended, releases the process-wide gate, and reports the outcome to telemetry. Requires the trusted in-process CLI host.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<MemoryPressureFinishCompactionResult> finishCompaction(SessionMemoryPressureFinishCompactionParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.memoryPressure.finishCompaction", _p, MemoryPressureFinishCompactionResult.class);
    }

    /**
     * Reports to telemetry a memory-pressure response that the host ended before it called `memoryPressure.respond`. Repeated outcomes are thinned. Requires the trusted in-process CLI host.
     * <p>
     * Note: the {@code sessionId} field in the params record is overridden
     * by the session-scoped wrapper; any value provided is ignored.
     *
     * @apiNote This method is experimental and may change in a future version.
     * @since 1.0.0
     */
    @CopilotExperimental
    CompletableFuture<Void> reportRelief(SessionMemoryPressureReportReliefParams params) {
        com.fasterxml.jackson.databind.node.ObjectNode _p = MAPPER.valueToTree(params);
        _p.put("sessionId", this.sessionId);
        return caller.invoke("session.memoryPressure.reportRelief", _p, Void.class);
    }

}
