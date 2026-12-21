# Ownership

This file owns the intelligence integration module surface contract for Banking `intelligence_integration`. The planned target `src/intelligence_integration/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 2230.

Exact repository placement verified against pinned master line 2230; planned design only, not implementation evidence.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Preserve original legacy states and IDs. No fake balances, unconfirmed completion, or inferred fraud may be promoted from a label. A signal remains non-executing; ambiguous migration is stopped. Expose declared child interfaces: `banking_signal.rs`, `classification_recommendation.rs`, `duplicate_recommendation.rs`, `human_confirmation.rs`, `intelligence_evidence.rs`, `matching_recommendation.rs`, `missing_statement_signal.rs`, `reconciliation_explanation.rs`, `recurring_transaction_signal.rs`, `unexpected_charge_signal.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Recommendation envelopes retain original observation refs; reviewer confirmation is distinct from a verified reconciliation. Direct owner-local children: banking_signal.rs, matching_recommendation.rs, classification_recommendation.rs, duplicate_recommendation.rs, unexpected_charge_signal.rs, recurring_transaction_signal.rs, missing_statement_signal.rs, reconciliation_explanation.rs, human_confirmation.rs, intelligence_evidence.rs.

# Integration

```text
verified scoped historical records or derived signals
   ↓
intelligence integration module surface
   ↓
qualification and operator review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible intelligence integration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `SignalUnverified`, `MappingAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceId`, `LegacyEdition`, `Scope`, `MappingEdition`, `Snapshot`, `Coverage`, `ObservedStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A duplicate-charge suggestion and a separately rendered explanation reference the same statement line but different editions; retain both and do not mark matched.

Apply [J](../../BANKING-ACCEPTANCE-157.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
