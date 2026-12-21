<!-- Audit Binding / administrative operation binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the administrative operation binding contract for Cache `audit_binding`. The planned target `src/audit_binding/administrative_operation_binding.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2632.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected action is initiated by this companion.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. For administrative operation binding, link the audit binding record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. Cache values are derived. Stale, inaccessible, missing and verified zero are different outcomes; only the authorized owner can qualify an authoritative result.

# Integration

~~~text
independently qualified semantic records and disclosure policy
   ↓
Audit Binding / administrative operation binding
   ↓
scoped consumers and owner evidence lookup
~~~

# Scalability

No semantic limit is imposed on eligible administrative operation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `AccessRevoked`, `NegativeBasisUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `source_ref`, `policy_edition`, `projection_version`, `commit_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For administrative operation binding, link the audit binding record to its original source edition, scope and cutoff. The latter must retain prior qualified state and cannot grant authority.
