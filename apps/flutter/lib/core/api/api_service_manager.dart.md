# File companion: api_service_manager.dart

**Exact source:** [apps/flutter/lib/core/api/api_service_manager.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/api_service_manager.dart)

**Git blob:** `e966c397fe1c28fc6ec37874b660997a49dee2c6` · 1056 bytes · mode `100644`

**Profile and scope:** Flutter client transport. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Bind services to configured origin

[Review scope](../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e966c397fe1c28fc6ec37874b660997a49dee2c6`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Composition root

**Typed input and preconditions:** Origin, deployment identity and session generation; pinned singleton updateBaseUrl is a no-op.

**Required result:** Opt-in origin change rebuilds entire bundle or requires restart and reauth; keep legacy behavior unchanged

**Failure/no-effect boundary:** Never transfer credentials or outstanding callbacks to a new origin

**Acceptance cases (NotRun):**

- B107-01-A: Unsupported switch leaves original bundle
- B107-01-B: Valid switch discards old-origin callbacks


## Implementation upgrade

Treat the current updateBaseUrl stub as no successful reconfiguration; a future selected base would need explicit provider rebinding before claiming changed routing.

## Proposed acceptance (NotRun)

Call updateBaseUrl with a synthetic base and verify the existing service objects and their configured endpoint selection remain unchanged under the pinned implementation.
