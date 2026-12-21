/*---------------------------------------------------------------------------------------------
 *  Copyright (c) Microsoft Corporation. All rights reserved.
 *--------------------------------------------------------------------------------------------*/

import type { CopilotSession } from "../src/index.js";

/** Read the session account's cached discount without a client-side credential comparison or network lookup. */
export async function readAutoDiscount(session: CopilotSession): Promise<number | undefined> {
    const status = await session["internalRpc"].model.getStatus();
    return status.autoModeDiscountResolved && !status.autoModeDiscountLookupFailed
        ? status.autoModeDiscountPercent
        : undefined;
}
