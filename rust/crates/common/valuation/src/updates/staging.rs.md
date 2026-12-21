# Ownership

This file owns the staging contract for Valuation `updates`. The planned target `src/updates/staging.rs` appears in the [pinned master](../../VALUATION-DESIGN.md) at pinned source line 1199.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Offline or replayed valuation is recalculated only under a new explicit basis; preserve exact decimal output and historical provenance, with no authority restored from cache. For staging, bind the updates record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

Stage immutable candidate revisions separately from active revisions with explicit validation state. Staging is not activation or an accepted value output.

# Integration

```text
frozen historical request, edition history and original computation IDs
   ↓
staging
   ↓
read-only replay and review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible staging work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReplayBasisMismatch`, `EditionUnavailable`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `as_of`, `evidence_revision`, `operation_id`, `time_basis`, `cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Stage malformed candidate V2 while V1 is active and verify no active change. An eligible V3 stages under exact ID, still separate from any later independent activation.

Shared acceptance context: Apply [V05](../../VALUATION-ACCEPTANCE-166.md#v05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
