<!-- Payment References module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the payment references module surface contract for Banking `payment_references`. The pinned owner design declares `src/payment_references/mod.rs` at line 1761.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Read and record only evidence; initiation, custody, execution and legally binding orders are out of scope. Distinguish authorization, instruction, clearing, booked, reversal and externally verified settlement. FX needs qualified direction and source; initial amount cannot prove conversion. Expose declared child interfaces: `collection_batch.rs`, `collection_failure.rs`, `collection_matching.rs`, `collection_observation.rs`, `collection_reconciliation.rs`, `collection_reference.rs`, `collection_status.rs`, `end_to_end_reference.rs`, `payment_confirmation.rs`, `payment_evidence.rs`, `payment_instruction_reference.rs`, `payment_reference.rs`, `payment_status_observation.rs`, `remittance_reference.rs`. Import is inert and cannot approve or move money. Verify these unchanged named child design contracts: `collection_batch.rs`, `collection_failure.rs`, `collection_matching.rs`, `collection_observation.rs`, `collection_reconciliation.rs`, `collection_reference.rs`, `collection_status.rs`, `end_to_end_reference.rs`, `payment_confirmation.rs`, `payment_evidence.rs`, `payment_instruction_reference.rs`, `payment_reference.rs`, `payment_status_observation.rs`, `remittance_reference.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
authorized observations from bank/payment sources
   ↓
Payment References module composition
   ↓
settlement evidence and review
~~~

# Scalability

No semantic limit is imposed on eligible payment references module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `QuoteMissing`, `SourceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `SourceRef`, `InstrumentId`, `OperationId`, `Amount`, `Currency`, `Direction`, `ValueDate`, `SettlementRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A bank feed labels USD 100 cleared, but the qualified settlement proof is absent. Count as observed, not settled, not applied and not posted. Exercise `collection_batch.rs`, `collection_failure.rs`, `collection_matching.rs`, `collection_observation.rs`, `collection_reconciliation.rs`, `collection_reference.rs`, `collection_status.rs`, `end_to_end_reference.rs`, `payment_confirmation.rs`, `payment_evidence.rs`, `payment_instruction_reference.rs`, `payment_reference.rs`, `payment_status_observation.rs`, `remittance_reference.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
