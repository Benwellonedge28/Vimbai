<!-- Src Evidence interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `adjustment_evidence.rs`, `approval_evidence.rs`, `banking_evidence.rs`, `evidence_manifest.rs`, `import_evidence.rs`, `matching_evidence.rs`, `provider_observation_evidence.rs`, `reconciliation_evidence.rs`, `source_reference.rs`, `statement_evidence.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 2475.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A bank adjustment is an evidenced proposal. Accounting owns posting intent and Ledger Services owns durable receipts. Corrections append to history and refer to originals; an accepted local adjustment does not prove posting or settlement. Expose declared child interfaces: `adjustment_evidence.rs`, `approval_evidence.rs`, `banking_evidence.rs`, `evidence_manifest.rs`, `import_evidence.rs`, `matching_evidence.rs`, `provider_observation_evidence.rs`, `reconciliation_evidence.rs`, `source_reference.rs`, `statement_evidence.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `adjustment_evidence.rs`, `approval_evidence.rs`, `banking_evidence.rs`, `evidence_manifest.rs`, `import_evidence.rs`, `matching_evidence.rs`, `provider_observation_evidence.rs`, `reconciliation_evidence.rs`, `source_reference.rs`, `statement_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified external observation and approved correction/reversal basis
   ↓
Src Evidence interface composition
   ↓
Accounting recognition and Ledger Services reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalMissing`, `PostingUnknown`, `AdjustmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AdjustmentId`, `OriginalEntryRef`, `SourceOwner`, `Scope`, `Currency`, `ExactDelta`, `ApprovalRef`, `PostingReceipt`, `ResultStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 5 bank fee is verified; candidate expense has no posted status until qualified receipt. Lose response after posting; lookup by original ID reconciles one receipt rather than a second posting. For this module, compare closure over `adjustment_evidence.rs`, `approval_evidence.rs`, `banking_evidence.rs`, `evidence_manifest.rs`, `import_evidence.rs`, `matching_evidence.rs`, `provider_observation_evidence.rs`, `reconciliation_evidence.rs`, `source_reference.rs`, `statement_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
