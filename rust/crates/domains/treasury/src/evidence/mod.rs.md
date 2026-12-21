<!-- Src Evidence interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `approval_evidence.rs`, `balance_evidence.rs`, `funding_evidence.rs`, `market_data_reference.rs`, `provenance.rs`, `settlement_evidence.rs`, `transfer_evidence.rs`, `treasury_evidence.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 1064.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Reported internal effect, posted Accounting result and independently verified external settlement are separate. Resume using original operation and same scope. Offline/relay ACK remains provisional; never repeat a qualified business effect. Expose declared child interfaces: `approval_evidence.rs`, `balance_evidence.rs`, `funding_evidence.rs`, `market_data_reference.rs`, `provenance.rs`, `settlement_evidence.rs`, `transfer_evidence.rs`, `treasury_evidence.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `approval_evidence.rs`, `balance_evidence.rs`, `funding_evidence.rs`, `market_data_reference.rs`, `provenance.rs`, `settlement_evidence.rs`, `transfer_evidence.rs`, `treasury_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified source facts and original operation evidence
   ↓
Src Evidence interface composition
   ↓
reconciled Treasury views and owner receipts
~~~

# Scalability

No semantic limit is imposed on eligible evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `ReceiptMissing`, `RevisionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SourceReceipt`, `PolicyEdition`, `CommitSequence`, `Status`, `Currency`, `Fence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A recorded internal movement updates a fixture's scoped accounts but its receipt response is lost. Reconcile original operation once; no bank transfer occurred and no second cash record is created. For this module, compare closure over `approval_evidence.rs`, `balance_evidence.rs`, `funding_evidence.rs`, `market_data_reference.rs`, `provenance.rs`, `settlement_evidence.rs`, `transfer_evidence.rs`, `treasury_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
