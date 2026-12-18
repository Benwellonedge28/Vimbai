# File companion: session_token.dart

**Exact source:** [apps/flutter/lib/core/api/session_token.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/session_token.dart)

**Git blob:** `a38854db1cc962ee70b289d8e4b096f723370fca` · 1268 bytes · mode `100644`

**Profile and scope:** Flutter client transport. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Fence asynchronous session callbacks

[Review scope](../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `a38854db1cc962ee70b289d8e4b096f723370fca`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Client Identity, server remains authority

**Typed input and preconditions:** PrincipalId, Origin, SessionGeneration, token reference; existing holder is one nullable optional override.

**Required result:** Capture authorized generation per request and discard prior generation completions after clearing or replacing subject

**Failure/no-effect boundary:** No credentials in logs or unapproved override; locally held credential not proof of Book access

**Acceptance cases (NotRun):**

- B107-05-A: Read in generation 10 completes after switch to 11 and cannot update 11
- B107-05-B: Renewal within scope does not alter any draft or ledger publication
