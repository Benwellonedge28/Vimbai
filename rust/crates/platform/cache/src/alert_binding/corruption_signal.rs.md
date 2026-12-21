# Ownership

This file owns the corruption signal contract for Cache `alert_binding`. The planned target `src/alert_binding/corruption_signal.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2602.

Exact planned placement: [pinned master](../../CACHE-DESIGN.md) at source line 2602; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. For corruption signal, link the alert binding record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

Reconciliation rule: Cache-quality signal metadata retains exact catalogue-entry revision and independently observed qualification status, not a proof that authoritative source data is incorrect.

# Integration

```text
independently qualified semantic records and disclosure policy
   ↓
corruption signal
   ↓
scoped consumers and owner evidence lookup
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible corruption signal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `AccessRevoked`, `NegativeBasisUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `source_ref`, `policy_edition`, `projection_version`, `commit_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock cached entry A rev2 marked unreadable observation while owner source status unknown. Display cache issue and owner validity unknown, no source mutation.

Apply [C05](../../CACHE-ACCEPTANCE-170.md#c05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
