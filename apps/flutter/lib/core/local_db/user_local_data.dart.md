# File companion: user_local_data.dart

**Exact source:** [apps/flutter/lib/core/local_db/user_local_data.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/core/local_db/user_local_data.dart)

**Git blob:** `80b4877ac3e324e4e95e27ccadc19483e18fa21c` · 2693 bytes · mode `100644`

**Profile and scope:** Flutter local state. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Batch 107 readiness rider: Restore metadata without restoring authority

[Review scope](../../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md). Existing design and scoped repository observations reconciled in this mobile implementation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `80b4877ac3e324e4e95e27ccadc19483e18fa21c`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Client Identity

**Typed input and preconditions:** Scoped profile, protected verifier references, expiry and generation; legacy preference keys are separate.

**Required result:** Opt-in storage migration verifies one complete principal-bound session snapshot; use original expiry and current authentication

**Failure/no-effect boundary:** Do not join different principals across partial migration or revive stale authorization

**Acceptance cases (NotRun):**

- B107-07-A: Cached profile and expired token with no renewal show reauth required
- B107-07-B: Crash between old/new metadata writes does not sign another principal in
