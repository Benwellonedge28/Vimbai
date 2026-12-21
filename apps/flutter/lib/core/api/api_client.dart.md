# File companion: api_client.dart

**Exact source:** [apps/flutter/lib/core/api/api_client.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/api_client.dart)

**Git blob:** `c345d7e6c6c7ea179dbc002543876f238ff67b25` · 6237 bytes · mode `100644`

**Profile and scope:** Flutter client transport. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Provides typed offline mapping and bounded request timeouts.

**Per-file requirement:** Retain compatibility outcome but distinguish lost response after uncertain mutation from known no admission in the protected client; mutation retry keeps original operation ID and payload.

**Acceptance (NotRun):** On read timeout show typed unavailability; on mutation timeout after possible commit, requery original operation and never claim a second new effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Preserve finite attempt budgets and the existing distinction between transport retries on safe reads and no automatic write replay after uncertain delivery.

## Proposed acceptance (NotRun)

Use a fake transport where one read times out and the next returns a response; verify exactly two read attempts. A POST timing out after fake receipt is attempted once and cannot produce a fabricated business outcome.
