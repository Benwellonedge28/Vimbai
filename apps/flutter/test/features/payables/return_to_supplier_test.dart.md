# File companion: return_to_supplier_test.dart

**Exact source:** [apps/flutter/test/features/payables/return_to_supplier_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/payables/return_to_supplier_test.dart)

**Git blob:** `08911c99d0ffb17712fd7a6062aabb462dc0ee14` · 7920 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


# Ownership

This file owns verification fixture and assertions in [`apps/flutter/test/features/payables/return_to_supplier_test.dart`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/return_to_supplier_test.dart). Start at the pinned review anchor **class _FakePayables**, line 15; an anchor is not a verified runtime effect.

# Does not own

This file does not own production behavior, rollout authorization, or a guarantee beyond its exercised fixture.

# Invariants

Revision 62 source observation at 2187ba166dcc (blob 08911c99d0ffb17712fd7a6062aabb462dc0ee14): There is a separate Flutter return-to-supplier test file.

Proposed qualified behavior: Add proposed partial vendor acceptance and repeat outcome checks without equating returning stock to supplier credit/payment.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

Gross return credit includes its tax component; neither credit request nor identical totals prove stock acceptance or allocation.

# Integration

```text
typed financial facts and owner receipts
   ↓
apps/flutter/test/features/payables/return_to_supplier_test.dart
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

Encode scoped order or job identities, exact quantities and units, source versions and independent owner receipts.

Use test-only data and deterministic fixture encoding; do not change production serialization.

# Testing

Pinned fixture at [apps/flutter/test/features/payables/return_to_supplier_test.dart:138](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/apps/flutter/test/features/payables/return_to_supplier_test.dart#L138): The return fixture uses gross credit 1150 and included tax 150, with distinct transmitted fields. (source inspection only).

File-specific proposed acceptance (NotRun): Supply gross 1150 including tax 150 and retain net 1000 for proposed accounting interpretation, without adding tax twice. If return acceptance evidence is absent, leave stock and payable unchanged.

Proposed acceptance IDs PMX04, PMX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

A missing fixture is NotRun or Blocked, never a passing test. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0359 · apps/flutter/test/features/payables/return_to_supplier_test.dart

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/return_to_supplier_test.dart) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/return_to_supplier_test.dart.md)

Source Git blob: 08911c99d0ffb17712fd7a6062aabb462dc0ee14. Companion SHA-256: 809f9b062229ec62c1467f77e0394700b58e78d1e9bfb9428316c4d421b60cdf.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/pubspec.yaml): application/module review. Review type: test. Static source verified; runtime NotRun.

### Review anchors

- [class _FakePayables, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/return_to_supplier_test.dart#L15)
- [class _FakeCurrencies, L34](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/return_to_supplier_test.dart#L34)
- [class _FakeReturns, L44](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/test/features/payables/return_to_supplier_test.dart#L44)

Local test declarations located: 6; not executed by this card.

### Implementation boundary

**Preserve:** Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Freeze the observed or intended assertion, fixture seed, candidate and target profile. Compare both the baseline and changed results; an expected refusal requires a no-effect owner check when applicable.

[Shared Books contract](../../../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
