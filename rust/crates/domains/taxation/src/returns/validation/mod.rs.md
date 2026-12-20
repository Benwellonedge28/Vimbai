<!-- Src Returns Validation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `arithmetic_validation_binding.rs`, `ledger_reconciliation_binding.rs`, `required_evidence.rs`, `statutory_validation.rs`. The pinned owner design declares `src/returns/validation/mod.rs` at line 1899.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preparation, validation, submission, authority acknowledgment, acceptance and financial settlement remain independent. Bind any qualified authority response to exact taxpayer, period, jurisdiction and submitted edition. No real submission or external action from a draft. Expose mapped local interfaces: `arithmetic_validation_binding.rs`, `ledger_reconciliation_binding.rs`, `required_evidence.rs`, `statutory_validation.rs`, `validation_receipt.rs`. Importing them does not activate policy or perform an external action. Verify the declared composition of these previously qualified child contracts: `arithmetic_validation_binding.rs`, `ledger_reconciliation_binding.rs`, `required_evidence.rs`, `statutory_validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified tax computation and authorized policy context
   ↓
Src Returns Validation interface composition
   ↓
prepared forms and independently verified authority evidence
~~~

# Scalability

No semantic limit is imposed on eligible returns / validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubmissionUnverified`, `AuthorityAckMissing`, `EditionMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `TaxPeriod`, `ReturnId`, `ReturnEdition`, `SubmissionRef`, `AcknowledgementRef`, `AcceptanceRef`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 10 return passes schema validation and receives a transport ACK. It remains acknowledged but not accepted, paid or posted without distinct qualified evidence. For this module, compare closure over `arithmetic_validation_binding.rs`, `ledger_reconciliation_binding.rs`, `required_evidence.rs`, `statutory_validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
