# File companion: foreign_bill_payment_test.dart

**Exact source:** [apps/flutter/test/features/payables/foreign_bill_payment_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/payables/foreign_bill_payment_test.dart)

**Git blob:** `d81453e769e8891c178039d415d0a5e7353c57a3` · 9494 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


# Ownership

This file owns verification fixture and assertions in [`apps/flutter/test/features/payables/foreign_bill_payment_test.dart`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/foreign_bill_payment_test.dart). Start at the pinned review anchor **class _FakeBills**, line 16; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture.

# Invariants

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

A bill's original currency, carrying amount and independently observed allocation must not be merged into the displayed current equivalent; a fake request is not external movement.

# Integration

```text
typed financial facts and owner receipts
   ↓
apps/flutter/test/features/payables/foreign_bill_payment_test.dart
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Canonicalize fixture ordering and clock inputs; concurrent assertions must not depend on scheduling order.

# Resource safety

Bound fixture construction, isolation and expected owner readback; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Use test-only data and deterministic fixture encoding; do not change production serialization.

# Testing

Pinned fixture at [apps/flutter/test/features/payables/foreign_bill_payment_test.dart:117](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/apps/flutter/test/features/payables/foreign_bill_payment_test.dart#L117): The test uses fake cash and bills, preserves USD600 and rate 27 on the observed request, and records separate carrying-basis inputs. (source inspection only).

File-specific proposed acceptance (NotRun): For the synthetic USD600 carrying basis 15300 at rate 25.5, an observed allocation of USD200 at 27 leaves USD400 unapplied to that bill; if allocation owner evidence is absent, retain the previous balance instead of claiming settlement.

A missing fixture is NotRun or Blocked, never a passing test. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0356 · apps/flutter/test/features/payables/foreign_bill_payment_test.dart

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/foreign_bill_payment_test.dart) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/foreign_bill_payment_test.dart.md)

Source Git blob: d81453e769e8891c178039d415d0a5e7353c57a3. Companion SHA-256: 899b3c4526d1ba50371df87d712cdbef1090678b36fc2aee54153be264e5e192.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/pubspec.yaml): application/module review. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [class _FakeBills, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/foreign_bill_payment_test.dart#L16)
- [class _FakeCash, L54](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/foreign_bill_payment_test.dart#L54)
- [class _FakeLedger, L103](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/foreign_bill_payment_test.dart#L103)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
