<!-- Financial / statement cache binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the statement cache binding contract for Cache `financial/accounting`. The planned target `src/financial/accounting/statement_cache_binding.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at source line 1579.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. For statement cache binding, link the financial / accounting record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
independently qualified semantic records and disclosure policy
   ↓
Financial / statement cache binding
   ↓
scoped consumers and owner evidence lookup
~~~

# Scalability

No semantic limit is imposed on eligible statement cache binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnqualified`, `AccessRevoked`, `NegativeBasisUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `source_ref`, `policy_edition`, `projection_version`, `commit_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/financial/accounting/statement_cache_binding.rs, use an isolated fixture for this contract: For statement cache binding, link the financial / accounting record to its original source edition, scope and cutoff. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
