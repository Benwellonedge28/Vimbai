# File companion: machine_profile.dart

**Exact source:** [apps/flutter/lib/core/api/machine_profile.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/machine_profile.dart)

**Git blob:** `06ee297ab54b208cba727acacf0659288448614a` · 2595 bytes · mode `100644`

**Profile and scope:** Flutter client transport. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Separate menu fallback from real capabilities

[Review scope](../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `06ee297ab54b208cba727acacf0659288448614a`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Client discovery

**Typed input and preconditions:** Origin, services and profile revision; legacy unknown shapes return full fallback.

**Required result:** Retain navigation fallback; protected action availability is VerifiedAvailable, VerifiedUnavailable or Unknown

**Failure/no-effect boundary:** Unknown does not qualify an action; capability is independent from grant

**Acceptance cases (NotRun):**

- B107-03-A: Malformed health leaves legacy menus and Unknown protected execution
- B107-03-B: Known Core profile qualifies only its declared supported operations


## Implementation upgrade

Keep the compatibility everything-default for incomplete health metadata distinct from verified specific capabilities. The compatibility default does not prove service readiness.

## Proposed acceptance (NotRun)

Decode a versioned core health body listing one service prefix and show refusal for an omitted feature; decoding absent data can yield the existing everything fallback but must not qualify a readiness assertion.
