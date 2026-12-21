# Ownership

This file owns the permission binding contract for Npo `security`. The planned target `src/security/permission_binding.rs` appears in the [pinned master](../../NPO-DESIGN.md) at source line 1923.

Exact owning design pin: [rust/crates/domains/npo/NPO-DESIGN.md:1923](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/npo/NPO-DESIGN.md#L1923).

# Does not own

This file does not own Book membership grants, payment processing, Accounting recognition, ledger posting or regulator acceptance. It does not infer funds received from a promise.

# Invariants

Preserve donor restrictions, beneficiaries and original IDs at migration, and use fresh authority for exports. Export, restore and replay cannot create funds or return revoked grants. For permission binding, pin the security record, scope and business-effective interval. Unknown or conflicting source evidence remains visible and cannot advance a downstream business state.

**File-specific invariant:** File-specific design boundary preserves opaque supplied permission-review and original NPO resource/operation edition pointer, no permission decision. Keep independent original record scope, evidence reference and documentary coverage; a read fixture cannot establish external authority or financial effect.

# Integration

```text
scoped immutable source and approved recovery evidence
   ↓
permission binding
   ↓
authorized export or recovered reconciliation
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible permission binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationLinkMismatch`, `StaleWriter`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_record_id`, `operation_id`, `writer_epoch`, `scope_ref`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [N07](../../NPO-ACCEPTANCE-165.md#n07) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two synthetic NPO review descriptors share title but different source editions; one matching review pointer. Reader preserves both and grants nothing.

Original acceptance trace: `rust/crates/domains/npo/NPO-ACCEPTANCE-165.md#n07`. This is design qualification only; execution and owner acceptance remain NotRun.
