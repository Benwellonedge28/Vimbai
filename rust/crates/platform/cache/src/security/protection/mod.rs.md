# Ownership

This file owns the security / protection module surface contract for Cache `security/protection`. The planned target `src/security/protection/mod.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at source line 1786.

Exact owning design pin: [rust/crates/platform/cache/CACHE-DESIGN.md:1786](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/cache/CACHE-DESIGN.md#L1786).

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Separate tenant, Book, projection, effective edition and current permitted scope; key equality alone cannot allow reuse. Do not persist sensitive fields outside approved projection. Expose the mapped local interfaces: `encryption_binding.rs`, `integrity_binding.rs`, `key_rotation_binding.rs`, `secret_reference_binding.rs`, `security_evidence.rs`, `signature_binding.rs`. Importing the module performs no cache population, authoritative write or reference activation.

**File-specific invariant:** Protection facade declares local opaque protection and verification result references. Missing matching qualification preserves current cache entry and withholds candidate contents; import performs no crypto or cache mutation. Direct owner-local child contracts: `encryption_binding.rs.md`, `integrity_binding.rs.md`, `key_rotation_binding.rs.md`, `secret_reference_binding.rs.md`, `security_evidence.rs.md`, `signature_binding.rs.md`.

# Integration

```text
source data and current scope decision
   ↓
security / protection module surface
   ↓
authorized cache population and reply
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible security / protection module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Fixture candidate K2 lacks required independent protection result while K1 accepted. K2 unqualified, K1 unchanged.

Original acceptance trace: `rust/crates/platform/cache/CACHE-ACCEPTANCE-170.md#c02`. This is design qualification only; execution and owner acceptance remain NotRun.
