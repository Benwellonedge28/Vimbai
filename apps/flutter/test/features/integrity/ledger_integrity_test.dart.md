# File companion: ledger_integrity_test.dart

**Exact source:** [apps/flutter/test/features/integrity/ledger_integrity_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/integrity/ledger_integrity_test.dart)

**Git blob:** `53c2be6c68714cc6badc8f1d3e330e76ae71ae28` · 7442 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


---

## Candidate 105: source-anchored implementation readiness

# Ownership

This file owns verification fixture and assertions in [`apps/flutter/test/features/integrity/ledger_integrity_test.dart`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/integrity/ledger_integrity_test.dart). Start at the pinned review anchor **class _Answers**, line 61; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture.

# Invariants

Observed pinned source `apps/flutter/test/features/integrity/ledger_integrity_test.dart:24` (`'entries_checked': 0`): The existing explicit empty fixture includes a zero checked count.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

Reconciliation rule: The test suite must distinguish actual explicit zero coverage and missing coverage, while leaving a successful check tied to the returned scope and count.

# Integration

```text
provider input or owner evidence
   ↓
apps/flutter/test/features/integrity/ledger_integrity_test.dart
   ↓
qualified view or downstream adapter
```

# Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

# Determinism

Canonicalize fixture ordering and clock inputs; concurrent assertions must not depend on scheduling order.

# Resource safety

Bound fixture construction, isolation and expected owner readback; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

# Serialization

Use test-only data and deterministic fixture encoding; do not change production serialization.

# Testing

File-specific proposed acceptance (NotRun): Add synthetic response lacking entries_checked beside explicit zero fixture; assert no intact proof and distinct missing-coverage presentation, and keep existing empty assertion unchanged.

A missing fixture is NotRun or Blocked, never a passing test. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0333 · apps/flutter/test/features/integrity/ledger_integrity_test.dart

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/integrity/ledger_integrity_test.dart) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/integrity/ledger_integrity_test.dart.md)

Source Git blob: 53c2be6c68714cc6badc8f1d3e330e76ae71ae28. Companion SHA-256: 206a0758bea4a180dd995e8a0a742fa98cb23638236d2a757a86bfe2ac473192.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/pubspec.yaml): application/module review. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [class _Answers, L61](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/integrity/ledger_integrity_test.dart#L61)
- [class _Fails, L74](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/integrity/ledger_integrity_test.dart#L74)
- [group, L81](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/integrity/ledger_integrity_test.dart#L81)

Local test declarations located: 13; not executed by this card.

### Implementation boundary

**Preserve:** Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
