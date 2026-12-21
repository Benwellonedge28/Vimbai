# Ownership

This file owns the integrity binding contract for Cache `security/protection`. The planned target `src/security/protection/integrity_binding.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at source line 1788.

Exact planned placement: [pinned master](../../../CACHE-DESIGN.md) at source line 1788; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Separate tenant, Book, projection, effective edition and current permitted scope; key equality alone cannot allow reuse. Do not persist sensitive fields outside approved projection. For integrity binding, preserve precise evidence ownership and scope, and sanitize observations. Validation of metadata or a derived hit cannot substitute for a complete owner result.

Reconciliation rule: Integrity evidence reference metadata identifies the exact cache entry revision and independently reported scope-qualified result, not verification internals.

# Integration

```text
source data and current scope decision
   ↓
integrity binding
   ↓
authorized cache population and reply
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible integrity binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `AuthorityStale`, `EncodingUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_id`, `normalized_key`, `projection_id`, `authority_revision`, `source_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock E verifies entry A rev2, current A rev3 unknown. Display prior check and current unqualified status, no source mutation.

Apply [C02](../../../CACHE-ACCEPTANCE-170.md#c02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
