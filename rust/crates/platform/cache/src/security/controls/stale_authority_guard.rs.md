# Ownership

This file owns the stale authority guard contract for Cache `security/controls`. The planned target `src/security/controls/stale_authority_guard.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at source line 1780.

Exact owning design pin: [rust/crates/platform/cache/CACHE-DESIGN.md:1780](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/cache/CACHE-DESIGN.md#L1780).

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Separate tenant, Book, projection, effective edition and current permitted scope; key equality alone cannot allow reuse. Do not persist sensitive fields outside approved projection. For stale authority guard, require current scoped policy and audience references. Cached presence, package acquisition and successful validation do not grant disclosure or further use.

**File-specific invariant:** Stale or unresolved authority observations cannot be treated as current qualification for a cache read or mutation. Return withheld or refusal without protected contents.

# Integration

```text
source data and current scope decision
   ↓
stale authority guard
   ↓
authorized cache population and reply
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible stale authority guard work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `AuthorityStale`, `EncodingUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_id`, `normalized_key`, `projection_id`, `authority_revision`, `source_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C02](../../../CACHE-ACCEPTANCE-170.md#c02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fixture request under edition 4 has only old scope qualification for edition 3. Response is withheld with no cached value and no write.

Original acceptance trace: `rust/crates/platform/cache/CACHE-ACCEPTANCE-170.md#c02`. This is design qualification only; execution and owner acceptance remain NotRun.
