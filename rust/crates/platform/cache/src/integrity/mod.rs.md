# Ownership

This file owns the integrity module surface contract for Cache `integrity`. The planned target `src/integrity/mod.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2281.

Exact owning design pin: [rust/crates/platform/cache/CACHE-DESIGN.md:2281](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/cache/CACHE-DESIGN.md#L2281).

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants.

# Invariants

Cached balance, entitlement and alert resolution never establish owner state. Negative results require an explicit source basis, and search cannot leak protected presence after revocation. Expose the mapped local interfaces: `authenticated_integrity_binding.rs`, `checksum_binding.rs`, `corrupted_entry_quarantine.rs`, `corruption_detection.rs`, `entry_integrity.rs`, `integrity_verification.rs`, `key_integrity.rs`, `metadata_integrity.rs`, `revision_integrity.rs`, `schema_integrity.rs`, `value_integrity.rs`. Importing the module performs no cache population, authoritative write or reference activation.

**File-specific invariant:** Integrity facade declares local scope, key and opaque independent verification-report interfaces. Missing matching result keeps candidate unqualified; importing performs no cryptographic procedure or cache write. Direct owner-local child contracts: `authenticated_integrity_binding.rs.md`, `checksum_binding.rs.md`, `corrupted_entry_quarantine.rs.md`, `corruption_detection.rs.md`, `entry_integrity.rs.md`, `integrity_verification.rs.md`, `key_integrity.rs.md`, `metadata_integrity.rs.md`, `revision_integrity.rs.md`, `schema_integrity.rs.md`, `value_integrity.rs.md`.

# Integration

```text
independently qualified semantic records and disclosure policy
   ↓
integrity module surface
   ↓
scoped consumers and owner evidence lookup
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible integrity module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Toy cache candidate E2 has verification result for E1 only. Facade reports mismatch, existing E1 remains unchanged.

Original acceptance trace: `rust/crates/platform/cache/CACHE-ACCEPTANCE-170.md#c05`. This is design qualification only; execution and owner acceptance remain NotRun.
