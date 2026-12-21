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


## Reconciled source-bound design clarification (NotRun)

Pinned source: [apps/flutter/lib/core/api/session_token.dart:11](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/apps/flutter/lib/core/api/session_token.dart#L11).

Observed source: Pinned source declares a session-token representation; a locally stored value is not by itself proof of current qualified session.

Required boundary: The UI must hold current qualified session status separate from local reference metadata; missing or revoked owner result cannot authorize a protected call. Error reports never expose token contents.

**File-specific proposed acceptance (NotRun):** Toy session reference S is present but owner status revoked. Expected local session unqualified, no protected result and redacted diagnostic, NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`apps/flutter/lib/core/api/session_token.dart`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/core/api/session_token.dart). Start at the pinned review anchor **class SessionToken**, line 11; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob a38854db1cc962ee70b289d8e4b096f723370fca): Shared token holder supplies request credentials.

Proposed readiness behavior: Redact tokens, segregate session generation and ignore old responses after refresh/revocation/scope switch.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

## Integration

```text
provider input or owner evidence
   ↓
apps/flutter/lib/core/api/session_token.dart
   ↓
qualified view or downstream adapter
```

## Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

## Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Keep versioned provider fields, stable IDs and exact types. A placeholder or transport envelope is not a durable owner receipt.

## Testing

Proposed acceptance IDs GW02, GW07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0055 · apps/flutter/lib/core/api/session_token.dart

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/core/api/session_token.dart) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/core/api/session_token.dart.md)

Source Git blob: a38854db1cc962ee70b289d8e4b096f723370fca. Companion SHA-256: f5ddc2e34497b1ec2a33e1a79fdf7521963c75d5a0c1db86d09db588d3986e98.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/pubspec.yaml): application/module review. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [class SessionToken, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/core/api/session_token.dart#L11)

#### Implementation boundary

**Preserve:** Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Verify scoped operation identity and exact values after restart/context switch. A late response has no authority to mutate current Book display; stored and posted facts need distinct evidence.

[Shared Books contract](../../../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
