# Ownership

This file owns the security module surface contract for Taxation `security`. The planned target `src/security/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 2665.

Exact owning design pin: [rust/crates/domains/taxation/TAXATION-DESIGN.md:2665](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/taxation/TAXATION-DESIGN.md#L2665).

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Sufficiency, presence, integrity and authority are separate. Require current scoped permission and approved revision; prior grant or correct format does not qualify protected disclosure. Incomplete populations or unknown obligations cannot prove full compliance. Expose mapped local interfaces: `adjustment_authorisation.rs`, `assessment_approval_binding.rs`, `authenticated_actor_binding.rs`, `book_scope_binding.rs`, `export_authorisation.rs`, `filing_authorisation.rs`, `legislation_activation_authority.rs`, `organisation_scope_binding.rs`, `rate_configuration_authority.rs`, `return_approval_binding.rs`, `security_evidence.rs`, `segregation_of_duties.rs`, `sensitive_data_binding.rs`, `settlement_authorisation.rs`, `tax_record_access_binding.rs`, `taxpayer_scope_binding.rs`. Importing them does not activate policy or perform an external action.

**File-specific invariant:** Compose ordinary tax synthetic report review, scope, and separately issued authority-document metadata, with no law interpretation, access decision, filing or settlement action. Direct owner-local child contracts: `adjustment_authorisation.rs.md`, `assessment_approval_binding.rs.md`, `authenticated_actor_binding.rs.md`, `book_scope_binding.rs.md`, `export_authorisation.rs.md`, `filing_authorisation.rs.md`, `legislation_activation_authority.rs.md`, `organisation_scope_binding.rs.md`, `rate_configuration_authority.rs.md`, `return_approval_binding.rs.md`, `security_evidence.rs.md`, `segregation_of_duties.rs.md`, `sensitive_data_binding.rs.md`, `settlement_authorisation.rs.md`, `tax_record_access_binding.rs.md`, `taxpayer_scope_binding.rs.md`.

# Integration

```text
current scoped approved policy and original evidence
   ↓
security module surface
   ↓
authorized tax controls and review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible security module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `EvidenceMissing`, `PolicyUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `Scope`, `ActorRef`, `IssuerRef`, `SourceRevision`, `ApprovalRef`, `EvidenceCoverage`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [H](../../TAXATION-ACCEPTANCE-162.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Reader sees reviewed training return, missing filing receipt and withheld source field. Displays separate statuses and permitted metadata only; no effect.

Original acceptance trace: `rust/crates/domains/taxation/TAXATION-ACCEPTANCE-162.md#h`. This is design qualification only; execution and owner acceptance remain NotRun.
