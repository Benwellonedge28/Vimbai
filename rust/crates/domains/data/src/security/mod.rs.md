# Ownership

This file owns the security module surface contract for Data `security`. The planned target `src/security/mod.rs` appears in the [pinned master](../../DATA-DESIGN.md) at source line 641.

Exact owning design pin: [rust/crates/domains/data/DATA-DESIGN.md:641](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/data/DATA-DESIGN.md#L641).

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation.

# Invariants

No unrestricted sharing, arbitrary actions or new cryptographic primitives. Apply current scoped policy to export, redacting hidden metadata and diagnostic references. Expose the mapped local interfaces: `access_context.rs`, `dataset_access.rs`, `enforcement_receipt.rs`, `export_control.rs`, `field_access.rs`, `key_reference.rs`, `protection_obligations.rs`, `scope_validation.rs`. Loading a module does not activate permissions or change durable state.

**File-specific invariant:** Expose eight defensive data policy metadata interfaces without acting as authorization or cryptographic provider. Direct owner-local child contracts: `access_context.rs.md`, `dataset_access.rs.md`, `enforcement_receipt.rs.md`, `export_control.rs.md`, `field_access.rs.md`, `key_reference.rs.md`, `protection_obligations.rs.md`, `scope_validation.rs.md`.

# Integration

```text
scoped datasets and permitted evidence summaries
   ↓
security module surface
   ↓
authorized export and verification
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible security module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `ProjectionIncomplete`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `projection_revision`, `audience_ref`, `retention_class`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [D04](../../DATA-ACCEPTANCE-176.md#d04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy export request E2 has scope descriptor but no independently supplied qualification; report unqualified without returning contents, labels or protected metadata.

Original acceptance trace: `rust/crates/domains/data/DATA-ACCEPTANCE-176.md#d04`. This is design qualification only; execution and owner acceptance remain NotRun.
