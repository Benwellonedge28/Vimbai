# File companion: realtime_service.dart

**Exact source:** [apps/flutter/lib/core/realtime/realtime_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/realtime/realtime_service.dart)

**Git blob:** `76030fcc8789ae63ad88dac941ba63c8ebe3420a` · 6561 bytes · mode `100644`

**Profile and scope:** Mobile entry/config. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Use realtime frames as invalidations

[Review scope](../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `76030fcc8789ae63ad88dac941ba63c8ebe3420a`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Subscriber, not posting authority

**Typed input and preconditions:** Origin, BookScope, channel generation, event ID; pinned broadcasts parsed frames and reconnects.

**Required result:** Capture Book/generation on subscription and allow only current scoped frame to request an authorized refresh

**Failure/no-effect boundary:** Ignore prior-generation and malformed frames; never write a balance or show posted from a notification

**Acceptance cases (NotRun):**

- B107-09-A: Late B1 frame after B2 selection cannot update B2
- B107-09-B: Socket loss labels last known snapshot stale until confirmed read


## Implementation upgrade

Separate recognized Book event hints from transport control frames and downstream business evidence. A resource change may prompt an authorized refresh, not direct financial changes.

## Proposed acceptance (NotRun)

Feed a control frame plus an eligible synthetic Book resource event. Parser returns no event for the control frame and a resource change for the Book event; neither itself emits a ledger posting or owner receipt.
