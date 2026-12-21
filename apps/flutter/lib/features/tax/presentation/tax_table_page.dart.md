# File companion: tax_table_page.dart

**Exact source:** [apps/flutter/lib/features/tax/presentation/tax_table_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/tax/presentation/tax_table_page.dart)

**Git blob:** `474bf33f77d1533cc480daff8b08f5913c965fff` · 15242 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`apps/flutter/lib/features/tax/presentation/tax_table_page.dart`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/tax/presentation/tax_table_page.dart). Start at the pinned review anchor **class TaxTablePage**, line 13; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

# Invariants

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

Persisted configuration and sample preview availability are independent stage results; a missing preview cannot establish that configuration save failed or qualify a filing or actual amount.

# Integration

```text
provider input or owner evidence
   ↓
apps/flutter/lib/features/tax/presentation/tax_table_page.dart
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

Pinned source at [apps/flutter/lib/features/tax/presentation/tax_table_page.dart:97](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/apps/flutter/lib/features/tax/presentation/tax_table_page.dart#L97): The current add flow saves supplied metadata, reads the table, then separately requests a sample preview, so preview failure may follow a successful save. (source inspection only).

File-specific proposed acceptance (NotRun): A fake save returns revision R7 and subsequent preview errors. Show the saved revision with preview unavailable, preserve earlier table evidence, and retry only preview for R7 rather than issuing another save.

Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0225 · apps/flutter/lib/features/tax/presentation/tax_table_page.dart

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/tax/presentation/tax_table_page.dart) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/tax/presentation/tax_table_page.dart.md)

Source Git blob: 474bf33f77d1533cc480daff8b08f5913c965fff. Companion SHA-256: e0da18b93049605e715e0e0586e6447d6aedaca2e00f8223c11efa1d832931d5.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/pubspec.yaml): application/module review. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [class TaxTablePage, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/tax/presentation/tax_table_page.dart#L13)
- [class _TaxTablePageState, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/tax/presentation/tax_table_page.dart#L25)
- [class _TaxRow, L262](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/apps/flutter/lib/features/tax/presentation/tax_table_page.dart#L262)

### Implementation boundary

**Preserve:** Keep Book and session scope through late response, reload and restart; UI acknowledgement is not owner effect.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Verify scoped operation identity and exact values after restart/context switch. A late response has no authority to mutate current Book display; stored and posted facts need distinct evidence.

[Shared Books contract](../../../../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
