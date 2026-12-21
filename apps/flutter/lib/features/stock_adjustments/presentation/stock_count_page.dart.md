# File companion: stock_count_page.dart

**Exact source:** [apps/flutter/lib/features/stock_adjustments/presentation/stock_count_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/stock_adjustments/presentation/stock_count_page.dart)

**Git blob:** `98e5d9462078bbfa7a5a0ce61388f4957984356c` · 10362 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`apps/flutter/lib/features/stock_adjustments/presentation/stock_count_page.dart`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/stock_adjustments/presentation/stock_count_page.dart). Start at the pinned review anchor **class StockCountPage**, line 17; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

# Invariants

Revision 61 source observation at 2187ba166dcc (blob 98e5d9462078bbfa7a5a0ce61388f4957984356c): A dedicated Stock Count page is present.

Proposed qualified behavior: Do not reveal expected amount to blind role; pin scope across asynchronous responses and use approved signed delta, not absolute overwrite.

Revision 47 source observation at 2187ba166dcc (blob 98e5d9462078bbfa7a5a0ce61388f4957984356c): Dedicated stock count UI is separate from posting.

Proposed protected behavior: Keep blind count separate from approved difference, and rebase delta against intervening moves under version check.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

Preserve count observation and proposed inventory correction separately, tied to the exact item identity and recorded snapshot; UI success is not a verified inventory or financial effect.

# Integration

```text
provider input or owner evidence
   ↓
apps/flutter/lib/features/stock_adjustments/presentation/stock_count_page.dart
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

Encode scoped item/location/owner and source identity, exact units and cut; keep physical, commercial and financial effect classes distinct.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Keep versioned provider fields, stable IDs and exact types. A placeholder or transport envelope is not a durable owner receipt.

# Testing

Pinned source at [apps/flutter/lib/features/stock_adjustments/presentation/stock_count_page.dart:110](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/apps/flutter/lib/features/stock_adjustments/presentation/stock_count_page.dart#L110): The current page sends date, item text, direction, amount and reason and inserts the returned record. (source inspection only).

File-specific proposed acceptance (NotRun): Two stock references share the same label but differ in Book scope. A shortage observation for the first may remain pending, but neither inventory totals nor the other item's record may be changed without matching owner evidence.

Proposed acceptance IDs STX05, STX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OS03, OS04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0216 · apps/flutter/lib/features/stock_adjustments/presentation/stock_count_page.dart

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/stock_adjustments/presentation/stock_count_page.dart) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/stock_adjustments/presentation/stock_count_page.dart.md)

Source Git blob: 98e5d9462078bbfa7a5a0ce61388f4957984356c. Companion SHA-256: d7225fd5c45a5fae25d96e7c44674117d27d0409ab5d6be5cc9c8a228430a7b5.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/pubspec.yaml): application/module review. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [class StockCountPage, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/stock_adjustments/presentation/stock_count_page.dart#L17)
- [class _StockCountPageState, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/stock_adjustments/presentation/stock_count_page.dart#L27)

### Implementation boundary

**Preserve:** Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Check item/unit and authorized layer/currency provenance against exact owner snapshots. Verify whether effect is computation only or qualified movement; no inferred financial posting.

[Shared Books contract](../../../../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
