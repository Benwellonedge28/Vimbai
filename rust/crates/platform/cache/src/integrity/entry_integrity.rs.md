# Ownership

This file owns the entry integrity contract for Cache `integrity`. The planned target `src/integrity/entry_integrity.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2282.

Exact planned placement: [pinned master](../../CACHE-DESIGN.md) at source line 2282; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. For entry integrity, preserve precise evidence ownership and scope, and sanitize observations. Validation of metadata or a derived hit cannot substitute for a complete owner result.

Reconciliation rule: Entry integrity evidence metadata binds exact cached record identity and source edition to independent observation, not current authoritative record validity.

# Integration

```text
independently qualified semantic records and disclosure policy
   ↓
entry integrity
   ↓
scoped consumers and owner evidence lookup
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible entry integrity work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `AccessRevoked`, `NegativeBasisUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `source_ref`, `policy_edition`, `projection_version`, `commit_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock cached A rev1 verification observed and source current rev2 unknown. Show historical verification, current source validity unresolved.

Apply [C05](../../CACHE-ACCEPTANCE-170.md#c05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
