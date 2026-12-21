# Ownership

This file owns the counterparty module surface contract for Treasury `counterparty`. The planned target `src/counterparty/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at pinned source line 656.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Separate mandate, institution, account ownership, exposure and verified authority. No protection, financial approval or banking right follows from a label. All existing Book types and unknown custom scopes use qualified extensions. Expose declared child interfaces: `counterparty_concentration.rs`, `counterparty_exposure.rs`, `counterparty_limit.rs`, `counterparty_monitoring.rs`, `counterparty_reference.rs`, `credit_assessment_reference.rs`, `settlement_exposure.rs`. Import is inert and cannot approve or move money.

Named counterparties must retain scoped owner reference despite equal display names.

# Integration

```text
qualified treasury mandates, owner references and book scope
   ↓
counterparty module surface
   ↓
scoped treasury records and provider review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible counterparty module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MandateMissing`, `ScopeMismatch`, `AccountUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MandateRef`, `Scope`, `InstitutionId`, `AccountRef`, `EffectiveInterval`, `ClassificationEdition`, `SourceOwner`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two equal bank labels in Books A and B yield distinct scoped references; missing B permission context shows unresolved instead of borrowing A evidence.

Original acceptance context: Apply [K](../../TREASURY-ACCEPTANCE-157.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
