# File companion: ledger_integrity.dart

**Exact source:** [apps/flutter/lib/features/integrity/data/ledger_integrity.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/integrity/data/ledger_integrity.dart)

**Git blob:** `e51dcc87a11bc499850350eab260c33ee3b939a3` · 3329 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`apps/flutter/lib/features/integrity/data/ledger_integrity.dart`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/integrity/data/ledger_integrity.dart). Start at the pinned review anchor **class IntegrityProblem**, line 10; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

# Invariants

Observed pinned source `apps/flutter/lib/features/integrity/data/ledger_integrity.dart:73` (`entriesChecked: (json['entries_checked'] as num?)?.toInt() ?? 0`): The existing parser defaults a missing count to zero and converts numeric count to an integer.

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

Reconciliation rule: The future representation distinguishes verified zero records from missing or malformed coverage; absent count cannot qualify either intact or empty proof.

# Integration

```text
scoped command, original key and immutable request
   ↓
apps/flutter/lib/features/integrity/data/ledger_integrity.dart
   ↓
effect owner or authorized recovery reader
```

# Scalability

No semantic limit is imposed on the number of valid operations or size of recoverable history by this design. Existing limits remain visible compatibility behavior; meter in-flight attempts and recovery reads explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Keep stable retry identity; return a typed conflict on divergent input and Unknown on incomplete evidence.

# Serialization

Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

# Testing

File-specific proposed acceptance (NotRun): Decode a synthetic successful-looking result with absent entries_checked and another with explicit zero; classify the first incomplete and the second empty proof, not interchangeable.

Verify crash before commit, lost reply after commit, and equivalent replay without duplicate effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0159 · apps/flutter/lib/features/integrity/data/ledger_integrity.dart

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/integrity/data/ledger_integrity.dart) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/integrity/data/ledger_integrity.dart.md)

Source Git blob: e51dcc87a11bc499850350eab260c33ee3b939a3. Companion SHA-256: dacdb2c22e25a9e80b93cddd78cb959f33fe48726bd5bd93310e08b8868ec09c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/pubspec.yaml): application/module review. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [class IntegrityProblem, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/integrity/data/ledger_integrity.dart#L10)
- [class LedgerIntegrity, L41](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/integrity/data/ledger_integrity.dart#L41)

### Implementation boundary

**Preserve:** Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Prove the document/receipt belongs to the exact original operation, scope, amount/precision and effect owner. On an applicable write check durable before/after, duplicate and uncertainty under same ID; a successful response does not prove effect.

[Shared Books contract](../../../../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
