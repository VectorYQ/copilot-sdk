/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

import assert from "node:assert/strict";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { CopilotClient, RuntimeConnection, type CopilotSession } from "../src/index.js";

// Validate host-supplied policies before creating a session.
export async function validateContentExclusionPolicies(client: CopilotClient) {
    const policiesJson = JSON.stringify([
        {
            rules: [
                {
                    paths: ["secrets/**"],
                    source: { name: "Example", type: "Organization" },
                    futureRuleField: { enabled: true },
                },
            ],
            last_updated_at: "2026-10-05T12:00:00Z",
            scope: "all",
            futurePolicyField: { nullable: null },
        },
    ]);
    const result = await client.rpc.contentExclusion.validatePolicies({ policiesJson });
    console.log("Validated content-exclusion policies:", JSON.stringify(result.policies));
    return result;
}

// This checks session policy, not the disposal state of a legacy Node handle.
export async function excludedContentPaths(session: CopilotSession, paths: string[]) {
    const result = await session.rpc.contentExclusion.checkPaths({ paths });
    const excluded = result.available
        ? result.checks.filter((check) => check.excluded).map((check) => check.path)
        : paths;
    console.log("Content-exclusion policy available:", result.available);
    console.log("Excluded paths:", JSON.stringify(excluded));
    return excluded;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
    const [runtimePath, workingDirectory, baseDirectory] = process.argv.slice(2);
    if (!runtimePath || !workingDirectory || !baseDirectory) {
        throw new Error(
            "Usage: content-exclusion.ts <runtime-path> <working-directory> <settings-directory>"
        );
    }
    await using client = new CopilotClient({
        mode: "empty",
        runtime: RuntimeConnection.forSpawnedStdio({ path: runtimePath, baseDirectory }),
        github: { token: "", useLoggedInUser: false },
    });
    await using session = await client.createSession({
        workingDirectory,
        tools: { availableTools: [] },
        model: "example/example-model",
        github: { capi: { enabled: false } },
        inference: {
            providers: [{ name: "example", type: "openai", baseUrl: "http://127.0.0.1:1" }],
            models: [{ provider: "example", id: "example-model" }],
        },
    });
    const paths = [join(workingDirectory, "file.txt")];
    assert.deepEqual(await excludedContentPaths(session, paths), paths);
}
