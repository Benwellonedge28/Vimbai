# File companion: foreign_bill_test.dart

**Exact source:** [apps/flutter/test/features/payables/foreign_bill_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/payables/foreign_bill_test.dart)

**Git blob:** `bc4f735d08bc6384edacbaf45ee0a2c911369b2f` · 5539 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


# Ownership

This file owns verification fixture and assertions in [`apps/flutter/test/features/payables/foreign_bill_test.dart`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/foreign_bill_test.dart). Start at the pinned review anchor **class _FakeAccount**, line 17; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture.

# Invariants

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

A receiving UI can submit the original invoice record only; preserve the server-issued identity and never synthesize a journal on a missing reply.

# Integration

```text
typed financial facts and owner receipts
   ↓
apps/flutter/test/features/payables/foreign_bill_test.dart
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

Pinned fixture at [apps/flutter/test/features/payables/foreign_bill_test.dart:123](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/apps/flutter/test/features/payables/foreign_bill_test.dart#L123): The fake bill receives USD1000 at 25.5 once, and the watching ledger is empty because the UI builds no journal entry. (source inspection only).

File-specific proposed acceptance (NotRun): Simulate a reply lost after the bill service records CI-1; reconnect and query the original record, expecting one original USD1000 bill and no UI journal write instead of a duplicate.

A missing fixture is NotRun or Blocked, never a passing test. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0357 · apps/flutter/test/features/payables/foreign_bill_test.dart

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/foreign_bill_test.dart) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/foreign_bill_test.dart.md)

Source Git blob: bc4f735d08bc6384edacbaf45ee0a2c911369b2f. Companion SHA-256: cc908aa03a63a5b72dc4a8b373d9e0066c92fe328358629d0b1e7d3a5a88b1db.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/pubspec.yaml): application/module review. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [class _FakeAccount, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/foreign_bill_test.dart#L17)
- [class _FakeCurrencies, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/foreign_bill_test.dart#L27)
- [class _FakeBills, L37](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/foreign_bill_test.dart#L37)

Local test declarations located: 1; not executed by this card.

### Implementation boundary

**Preserve:** Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
