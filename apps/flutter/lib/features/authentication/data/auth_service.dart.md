# File companion: auth_service.dart

**Exact source:** [apps/flutter/lib/features/authentication/data/auth_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/authentication/data/auth_service.dart)

**Git blob:** `5a19f9258740cd44437b47f201f0fedb6acbfb73` · 29564 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled source-bound design clarification (NotRun)

Pinned source: [apps/flutter/lib/features/authentication/data/auth_service.dart:40](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/apps/flutter/lib/features/authentication/data/auth_service.dart#L40).

Observed source: Pinned service owns client orchestration of authentication requests, not issuance of independent authority.

Required boundary: Owner outcomes must remain authoritative; unavailable or refused service result leaves UI unqualified with no partial session or secret-bearing diagnostic.

**File-specific proposed acceptance (NotRun):** Synthetic sign-in response has owner unavailable status. UI reports unavailable, does not claim authenticated session, no actual credentials or network, NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`apps/flutter/lib/features/authentication/data/auth_service.dart`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/authentication/data/auth_service.dart). Start at the pinned review anchor **class SecondFactorEnrolment**, line 28; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

## Invariants

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

## Integration

```text
scoped command, original key and immutable request
   ↓
apps/flutter/lib/features/authentication/data/auth_service.dart
   ↓
effect owner or authorized recovery reader
```

## Scalability

No semantic limit is imposed on the number of valid operations or size of recoverable history by this design. Existing limits remain visible compatibility behavior; meter in-flight attempts and recovery reads explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Keep stable retry identity; return a typed conflict on divergent input and Unknown on incomplete evidence.

## Serialization

Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

## Testing

Verify crash before commit, lost reply after commit, and equivalent replay without duplicate effect. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0097 · apps/flutter/lib/features/authentication/data/auth_service.dart

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/authentication/data/auth_service.dart) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/authentication/data/auth_service.dart.md)

Source Git blob: 5a19f9258740cd44437b47f201f0fedb6acbfb73. Companion SHA-256: b2b78b26bf8b62161c7f33f060105f94666ed39ba74d68fdb14f016c9134906d.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/pubspec.yaml): application/module review. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [class SecondFactorEnrolment, L28](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/authentication/data/auth_service.dart#L28)
- [class AuthService, L40](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/authentication/data/auth_service.dart#L40)

#### Implementation boundary

**Preserve:** Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
