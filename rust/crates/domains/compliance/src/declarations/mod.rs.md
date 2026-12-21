# Ownership

This file owns the declarations module surface contract for Compliance `declarations`. The planned target `src/declarations/mod.rs` appears in the [pinned master](../../COMPLIANCE-DESIGN.md) at source line 1838.

# Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

# Invariants

Prepared, reviewed, validated, submitted and accepted are independently evidenced. Empty or partial scope is not complete compliance; signals are not submitted or enforced actions. Do not send actual reports or external communications. Expose mapped local interfaces: `attestation_limitation.rs`, `attestation_scope.rs`, `attestation_signature_reference.rs`, `attestation_verification.rs`, `beneficial_ownership_declaration.rs`, `certification_authority.rs`, `certification_reference.rs`, `certification_renewal.rs`, `certification_requirement.rs`, `certification_scope.rs`, `certification_validity.rs`, `certification_verification.rs`, `compliance_attestation.rs`, `compliance_declaration.rs`, `conflict_of_interest_declaration.rs`, `control_owner_attestation.rs`, `declaration_evidence.rs`, `declaration_review.rs`, `independent_attestation_reference.rs`, `management_attestation.rs`, `regulatory_declaration.rs`, `related_party_declaration.rs`. Importing them does not activate policy or perform an external action.

# Integration

```text
authorized declarations and source-verified snapshots
   ↓
declarations module surface
   ↓
qualified compliance reports and monitored status
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible declarations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CoverageIncomplete`, `SubmissionUnknown`, `AudienceDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeclarationId`, `Scope`, `ObservationCutoff`, `Snapshot`, `RuleEdition`, `ReviewEvidence`, `DeliveryReceipt`, `Coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [R](../../COMPLIANCE-ACCEPTANCE-162.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/compliance/COMPLIANCE-DESIGN.md#L1838) declares this planned module, not an active implementation. Extend [R](../../COMPLIANCE-ACCEPTANCE-162.md#r) using isolated synthetic fixtures only.

A prepared declaration plus transport ACK lacks authoritative acceptance. Keep qualified prepared state and leave acceptance unresolved, with no external report submission.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
