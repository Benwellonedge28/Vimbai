# File companion: machine_profile_service.dart

**Exact source:** [apps/flutter/lib/core/api/machine_profile_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/api/machine_profile_service.dart)

**Git blob:** `2847f58eb6e8e687160a128950360ec353e5d506` · 1069 bytes · mode `100644`

**Profile and scope:** Flutter client transport. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Scope discovery observations to one runtime

[Review scope](../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2847f58eb6e8e687160a128950360ec353e5d506`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Discovery adapter

**Typed input and preconditions:** Origin, response, session/capability generation; legacy falls back on failures.

**Required result:** Bind verified response to requested origin/generation and freshness; keep fallback on display path

**Failure/no-effect boundary:** Do not broaden eligibility after non-200 or failed parsing

**Acceptance cases (NotRun):**

- B107-04-A: Malformed 200 JSON gives legacy fallback but no evidence
- B107-04-B: Response A after switching to B cannot change B


## Implementation upgrade

Preserve caller compatibility fallback for non-200, malformed or unavailable health responses without representing that fallback as an observation of readiness.

## Proposed acceptance (NotRun)

Return a fake non-200 followed by a valid profile under separate reads and verify fallback versus an explicitly observed profile; neither health read dispatches any owner mutation.
