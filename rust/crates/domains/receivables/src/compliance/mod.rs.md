# Ownership

This file owns the compliance module surface contract for Receivables `compliance`. The planned target `src/compliance/mod.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 2637.

Exact repository placement verified against [pinned master](../../RECEIVABLES-DESIGN.md) line 2637 for `rust/crates/domains/receivables/src/compliance/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Revalidate authorization and accessible fields at effect and disclosure. A flag, approval, receipt or mandate is scoped to one decision and does not prove fraud, grant access or initiate collection. Retain minimal protected evidence. Expose declared child interfaces: `compliance_evidence.rs`, `consumer_protection_binding.rs`, `credit_regulation_binding.rs`, `debt_collection_requirement.rs`, `debtor_privacy_requirement.rs`, `interest_restriction_binding.rs`, `legal_offset_requirement.rs`, `limitation_period_binding.rs`, `penalty_restriction_binding.rs`, `record_retention_binding.rs`, `statutory_receivable_binding.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: compliance catalogue exposes supplied requirement and review evidence as separate administrative metadata; cannot certify compliance; direct owner interfaces are exactly credit_regulation_binding.rs, debt_collection_requirement.rs, consumer_protection_binding.rs, interest_restriction_binding.rs, penalty_restriction_binding.rs, debtor_privacy_requirement.rs, statutory_receivable_binding.rs, limitation_period_binding.rs, legal_offset_requirement.rs, record_retention_binding.rs, compliance_evidence.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `compliance_evidence.rs.md`, `consumer_protection_binding.rs.md`, `credit_regulation_binding.rs.md`, `debt_collection_requirement.rs.md`, `debtor_privacy_requirement.rs.md`, `interest_restriction_binding.rs.md`, `legal_offset_requirement.rs.md`, `limitation_period_binding.rs.md`, `penalty_restriction_binding.rs.md`, `record_retention_binding.rs.md`, `statutory_receivable_binding.rs.md`.

# Integration

```text
authorized policy and qualified source evidence
   ↓
compliance module surface
   ↓
least-privilege controls and independent review
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible compliance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeDenied`, `EvidenceUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `GrantRef`, `PolicyEdition`, `Purpose`, `CounterpartyScope`, `ApprovalRef`, `SourceEvidence`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture review R1 has a referenced owner assessment and R2 has no assessment; display distinct qualified-reference versus missing status, no external filing.

Case trace: [h](../../RECEIVABLES-ACCEPTANCE-158.md#h).

Apply [H](../../RECEIVABLES-ACCEPTANCE-158.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
