# Ownership

This file owns the security module surface contract for Reporting `security`. The planned target `src/security/mod.rs` appears in the [pinned master](../../REPORTING-DESIGN.md) at source line 2522.

Exact owning design pin: [rust/crates/domains/reporting/REPORTING-DESIGN.md:2522](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/reporting/REPORTING-DESIGN.md#L2522).

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

# Invariants

Reconcile each qualified owner identity and coverage; valid format or byte integrity is not assurance of correctness or authority. Apply current audience rules, protective minimization and opaque denial for sensitive scope. Expose only declared child interfaces: `authenticated_actor_binding.rs`, `book_scope_binding.rs`, `dashboard_access_binding.rs`, `distribution_authority_binding.rs`, `drill_through_access_binding.rs`, `export_authorisation.rs`, `field_level_access_binding.rs`, `organisation_scope_binding.rs`, `publication_authority_binding.rs`, `report_access_binding.rs`, `row_level_access_binding.rs`, `schedule_authority_binding.rs`, `security_decision_binding.rs`, `security_evidence.rs`, `service_identity_binding.rs`, `source_access_binding.rs`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** Compose ordinary report scope, review, publication and delivery references separately, allowing only qualified read-side metadata without dispatch or authority changes. Facade exposes scoped original report/audience, Book and organisation, publication/distribution and supplied review reference descriptors only as independent metadata; import grants no authority and initiates no action. Exact local direct children: authenticated_actor_binding.rs, organisation_scope_binding.rs, book_scope_binding.rs, report_access_binding.rs, source_access_binding.rs, row_level_access_binding.rs, field_level_access_binding.rs, dashboard_access_binding.rs, drill_through_access_binding.rs, publication_authority_binding.rs, distribution_authority_binding.rs, export_authorisation.rs, schedule_authority_binding.rs, service_identity_binding.rs, security_decision_binding.rs, security_evidence.rs. Direct owner-local child contracts: `authenticated_actor_binding.rs.md`, `book_scope_binding.rs.md`, `dashboard_access_binding.rs.md`, `distribution_authority_binding.rs.md`, `drill_through_access_binding.rs.md`, `export_authorisation.rs.md`, `field_level_access_binding.rs.md`, `organisation_scope_binding.rs.md`, `publication_authority_binding.rs.md`, `report_access_binding.rs.md`, `row_level_access_binding.rs.md`, `schedule_authority_binding.rs.md`, `security_decision_binding.rs.md`, `security_evidence.rs.md`, `service_identity_binding.rs.md`, `source_access_binding.rs.md`.

# Integration

```text
qualified source-owner decisions and protected evidence
   ↓
security module surface
   ↓
independent verifier and authorized output readers
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible security module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageMissing`, `VerifiedOwnerMissing`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OwnerRef`, `Revision`, `Scope`, `PolicyEdition`, `GrantedPurpose`, `EvidenceCoverage`, `VerificationOutcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [J](../../REPORTING-ACCEPTANCE-155.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Facade sees reviewed publication note and missing delivery receipt plus withheld detail; return independent statuses and no actual publication or distribution. Additional proposed observation: Two synthetic report review descriptors share title but have distinct artifact and audience references; one lacks supplied review pointer. Keep separate metadata without rendering, delivering or releasing content.

Original acceptance trace: `rust/crates/domains/reporting/REPORTING-ACCEPTANCE-155.md#j`. This is design qualification only; execution and owner acceptance remain NotRun.
