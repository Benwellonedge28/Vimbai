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


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`apps/flutter/lib/core/local_db/user_local_data.dart`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/core/local_db/user_local_data.dart). Start at the pinned review anchor **class UserLocalData**, line 5; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

# Invariants

Observed pinned source `apps/flutter/lib/core/local_db/user_local_data.dart:19` (`return user?.id;`): The local user identifier is returned from the cached user record or absent.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

Reconciliation rule: A cached display identity can describe the locally remembered profile but does not prove active membership or current owner authority. Missing cached profile remains absent.

# Integration

```text
provider input or owner evidence
   ↓
apps/flutter/lib/core/local_db/user_local_data.dart
   ↓
qualified view or downstream adapter
```

# Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

# Serialization

Keep versioned provider fields, stable IDs and exact types. A placeholder or transport envelope is not a durable owner receipt.

# Testing

File-specific proposed acceptance (NotRun): Synthetic preference adapter with no cached profile yields absent; a locally cached profile U appears as cached metadata only, without making an owner membership decision.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0058 · apps/flutter/lib/core/local_db/user_local_data.dart

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/core/local_db/user_local_data.dart) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/core/local_db/user_local_data.dart.md)

Source Git blob: 80b4877ac3e324e4e95e27ccadc19483e18fa21c. Companion SHA-256: 106cc062877c8feaf2e1b01b8653c7e7f3a2fe3c161fe0b4ffc79ec085a0a408.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/pubspec.yaml): application/module review. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [class UserLocalData, L5](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/core/local_db/user_local_data.dart#L5)

### Implementation boundary

**Preserve:** Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Verify scoped operation identity and exact values after restart/context switch. A late response has no authority to mutate current Book display; stored and posted facts need distinct evidence.

[Shared Books contract](../../../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
