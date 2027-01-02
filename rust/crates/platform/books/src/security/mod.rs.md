# Ownership

This file owns the security module surface contract for Books `security`. The planned target `src/security/mod.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1490.

Exact owning design pin: [rust/crates/platform/books/BOOKS-DESIGN.md:1490](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/books/BOOKS-DESIGN.md#L1490).

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. Expose only these mapped local interfaces: `access_context.rs`, `authorization_guard.rs`, `container_policy.rs`, `downgrade_protection.rs`, `evidence.rs`, `export_policy.rs`, `import_policy.rs`, `key_access.rs`, `key_revocation.rs`, `key_rotation.rs`, `rollback_protection.rs`, `secure_staging.rs`, `sensitive_metadata.rs`, `tenant_boundary.rs`, `untrusted_container.rs`. Importing the module changes no authority or durable state.

**File-specific invariant:** Books security facade preserves the independently owned access, revocation and policy-edition outcomes; no locally inferred permission or publication. Direct owner-local child contracts: `access_context.rs.md`, `authorization_guard.rs.md`, `container_policy.rs.md`, `downgrade_protection.rs.md`, `evidence.rs.md`, `export_policy.rs.md`, `import_policy.rs.md`, `key_access.rs.md`, `key_revocation.rs.md`, `key_rotation.rs.md`, `rollback_protection.rs.md`, `secure_staging.rs.md`, `sensitive_metadata.rs.md`, `tenant_boundary.rs.md`, `untrusted_container.rs.md`.

# Integration

```text
authorized versioned Book package and approved library interfaces
   ↓
security module surface
   ↓
verified package reader and selected importer
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible security module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [B03](../../BOOKS-ACCEPTANCE-167.md#b03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fixture has historical key reference and unknown current policy result; fail closed without protected output.

Original acceptance trace: `rust/crates/platform/books/BOOKS-ACCEPTANCE-167.md#b03`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-02

Built in `mod.rs`.
