# Ownership

This file owns the security module surface contract for Receivables `security`. The planned target `src/security/mod.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 2383.

Exact owning design pin: [rust/crates/domains/receivables/RECEIVABLES-DESIGN.md:2383](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/receivables/RECEIVABLES-DESIGN.md#L2383).

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Revalidate authorization and accessible fields at effect and disclosure. A flag, approval, receipt or mandate is scoped to one decision and does not prove fraud, grant access or initiate collection. Retain minimal protected evidence. Expose declared child interfaces: `adjustment_authority_binding.rs`, `allocation_authority_binding.rs`, `authenticated_actor_binding.rs`, `book_scope_binding.rs`, `credit_authority_binding.rs`, `debtor_scope_binding.rs`, `export_authorisation.rs`, `impairment_authority_binding.rs`, `organisation_scope_binding.rs`, `receivable_access_binding.rs`, `recovery_authority_binding.rs`, `security_evidence.rs`, `segregation_of_duties.rs`, `sensitive_data_guard.rs`, `write_off_authority_binding.rs`. Import is inert and cannot approve or move money.

**File-specific invariant:** Facade exposes scoped original debtor/item, adjustment/credit/recovery, impairment/write-off and supplied review reference descriptors only as independent metadata; import grants no authority and initiates no action. Exact local direct children: authenticated_actor_binding.rs, organisation_scope_binding.rs, book_scope_binding.rs, debtor_scope_binding.rs, receivable_access_binding.rs, credit_authority_binding.rs, allocation_authority_binding.rs, adjustment_authority_binding.rs, impairment_authority_binding.rs, write_off_authority_binding.rs, recovery_authority_binding.rs, segregation_of_duties.rs, sensitive_data_guard.rs, export_authorisation.rs, security_evidence.rs. Direct owner-local child contracts: `adjustment_authority_binding.rs.md`, `allocation_authority_binding.rs.md`, `authenticated_actor_binding.rs.md`, `book_scope_binding.rs.md`, `credit_authority_binding.rs.md`, `debtor_scope_binding.rs.md`, `export_authorisation.rs.md`, `impairment_authority_binding.rs.md`, `organisation_scope_binding.rs.md`, `receivable_access_binding.rs.md`, `recovery_authority_binding.rs.md`, `security_evidence.rs.md`, `segregation_of_duties.rs.md`, `sensitive_data_guard.rs.md`, `write_off_authority_binding.rs.md`.

# Integration

```text
authorized policy and qualified source evidence
   ↓
security module surface
   ↓
least-privilege controls and independent review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible security module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeDenied`, `EvidenceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `GrantRef`, `PolicyEdition`, `Purpose`, `CounterpartyScope`, `ApprovalRef`, `SourceEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [H](../../RECEIVABLES-ACCEPTANCE-158.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two dummy receivable review descriptions share nominal amount but refer to different record editions, one lacks supplied review pointer; reader preserves both without collection or adjustment.

Original acceptance trace: `rust/crates/domains/receivables/RECEIVABLES-ACCEPTANCE-158.md#h`. This is design qualification only; execution and owner acceptance remain NotRun.
