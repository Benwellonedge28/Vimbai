# Ownership

This file owns the security module surface contract for Npo `security`. The planned target `src/security/mod.rs` appears in the [pinned master](../../NPO-DESIGN.md) at source line 1919.

Exact owning design pin: [rust/crates/domains/npo/NPO-DESIGN.md:1919](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/npo/NPO-DESIGN.md#L1919).

# Does not own

This file does not own Book membership grants, payment processing, Accounting recognition, ledger posting or regulator acceptance. It does not infer funds received from a promise.

# Invariants

Preserve donor restrictions, beneficiaries and original IDs at migration, and use fresh authority for exports. Export, restore and replay cannot create funds or return revoked grants. Expose the mapped local interfaces: `actor_context_binding.rs`, `approval_binding.rs`, `beneficiary_access_binding.rs`, `book_scope_binding.rs`, `confidential_reporting_guard.rs`, `donor_access_binding.rs`, `export_authorisation.rs`, `fund_access_binding.rs`, `grant_access_binding.rs`, `organisation_scope_binding.rs`, `permission_binding.rs`, `restricted_expenditure_guard.rs`, `security_evidence.rs`, `segregation_of_duties.rs`. Merely importing the module performs no persistence, notification or payment.

**File-specific invariant:** Inert owner-local facade preserves opaque supplied context and review references tied to exact NPO resource edition, no access decision. Import changes no financial or authority state. Exact direct Rust planned child contracts: actor_context_binding.rs, organisation_scope_binding.rs, book_scope_binding.rs, permission_binding.rs, approval_binding.rs, donor_access_binding.rs, beneficiary_access_binding.rs, fund_access_binding.rs, grant_access_binding.rs, segregation_of_duties.rs, restricted_expenditure_guard.rs, confidential_reporting_guard.rs, export_authorisation.rs, security_evidence.rs. Direct owner-local child contracts: `actor_context_binding.rs.md`, `approval_binding.rs.md`, `beneficiary_access_binding.rs.md`, `book_scope_binding.rs.md`, `confidential_reporting_guard.rs.md`, `donor_access_binding.rs.md`, `export_authorisation.rs.md`, `fund_access_binding.rs.md`, `grant_access_binding.rs.md`, `organisation_scope_binding.rs.md`, `permission_binding.rs.md`, `restricted_expenditure_guard.rs.md`, `security_evidence.rs.md`, `segregation_of_duties.rs.md`.

# Integration

```text
scoped immutable source and approved recovery evidence
   ↓
security module surface
   ↓
authorized export or recovered reconciliation
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

# Scalability

No semantic limit is imposed on eligible security module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two dummy NPO review records share title but differ source IDs and result coverage. Reader metadata only, no grant.

Original acceptance trace: `rust/crates/domains/npo/NPO-ACCEPTANCE-165.md#n07`. This is design qualification only; execution and owner acceptance remain NotRun.
