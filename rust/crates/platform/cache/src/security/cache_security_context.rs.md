# Ownership

This file owns the cache security context contract for Cache `security`. The planned target `src/security/cache_security_context.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 1761.

Exact planned placement: [pinned master](../../CACHE-DESIGN.md) at source line 1761; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Separate tenant, Book, projection, effective edition and current permitted scope; key equality alone cannot allow reuse. Do not persist sensitive fields outside approved projection. For cache security context, require current scoped policy and audience references. Cached presence, package acquisition and successful validation do not grant disclosure or further use.

Reconciliation rule: Cache security context metadata carries exact tenant, source edition and independent access disposition separately from cache hit status.

# Integration

```text
source data and current scope decision
   ↓
cache security context
   ↓
authorized cache population and reply
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible cache security context work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `AuthorityStale`, `EncodingUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_id`, `normalized_key`, `projection_id`, `authority_revision`, `source_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock cache hit exists for B1, requested B2 deny. Display denied without cached value or existence hint for B2.

Apply [C02](../../CACHE-ACCEPTANCE-170.md#c02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
