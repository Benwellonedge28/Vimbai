# Ownership

This file owns the authenticated integrity binding contract for Cache `integrity`. The planned target `src/integrity/authenticated_integrity_binding.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2289.

Exact owning design pin: [rust/crates/platform/cache/CACHE-DESIGN.md:2289](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/cache/CACHE-DESIGN.md#L2289).

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. For authenticated integrity binding, preserve precise evidence ownership and scope, and sanitize observations. Validation of metadata or a derived hit cannot substitute for a complete owner result.

**File-specific invariant:** Integrity binding records opaque independent verification-result reference matching candidate entry identity and edition. Unknown or mismatch cannot qualify replacement.

# Integration

```text
independently qualified semantic records and disclosure policy
   ↓
authenticated integrity binding
   ↓
scoped consumers and owner evidence lookup
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible authenticated integrity binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `AccessRevoked`, `NegativeBasisUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `source_ref`, `policy_edition`, `projection_version`, `commit_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C05](../../CACHE-ACCEPTANCE-170.md#c05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Stub integrity report names entry E1 while candidate E2 presented. Refuse mismatch; E1 unchanged.

Original acceptance trace: `rust/crates/platform/cache/CACHE-ACCEPTANCE-170.md#c05`. This is design qualification only; execution and owner acceptance remain NotRun.
