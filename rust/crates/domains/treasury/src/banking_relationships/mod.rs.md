# Ownership

This file owns the banking relationships module surface contract for Treasury `banking_relationships`. The planned target `src/banking_relationships/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at pinned source line 645.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Separate mandate, institution, account ownership, exposure and verified authority. No protection, financial approval or banking right follows from a label. All existing Book types and unknown custom scopes use qualified extensions. Expose declared child interfaces: `account_service_reference.rs`, `bank_account_reference.rs`, `bank_concentration.rs`, `banking_fee_inputs.rs`, `banking_relationship.rs`, `banking_service_comparison.rs`, `financial_institution_reference.rs`, `relationship_monitoring.rs`. Import is inert and cannot approve or move money.

A bank relationship record is a scoped observation rather than proof of financing.

# Integration

```text
qualified treasury mandates, owner references and book scope
   ↓
banking relationships module surface
   ↓
scoped treasury records and provider review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible banking relationships module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MandateMissing`, `ScopeMismatch`, `AccountUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MandateRef`, `Scope`, `InstitutionId`, `AccountRef`, `EffectiveInterval`, `ClassificationEdition`, `SourceOwner`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): In same-name banks A/B, preserve exact link in original Book and show lender reference alone does not qualify as approved or funded.

Original acceptance context: Apply [K](../../TREASURY-ACCEPTANCE-157.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
