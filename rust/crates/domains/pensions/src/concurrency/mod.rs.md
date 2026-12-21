<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `concurrency_context.rs`, `concurrent_amendment.rs`, `concurrent_enrolment.rs`, `concurrent_transfer.rs`, `concurrent_withdrawal.rs`, `conflict_detection.rs`, `duplicate_benefit.rs`, `duplicate_contribution.rs`, `expected_revision.rs`, `idempotency_contract.rs`, `operation_ordering.rs`, `retry_classification.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 2125.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Restored records are not writer authority. Preserve exact source identity and original operation across retries and cutover. Expose only mapped local interfaces: `concurrency_context.rs`, `concurrent_amendment.rs`, `concurrent_enrolment.rs`, `concurrent_transfer.rs`, `concurrent_withdrawal.rs`, `conflict_detection.rs`, `duplicate_benefit.rs`, `duplicate_contribution.rs`, `expected_revision.rs`, `idempotency_contract.rs`, `operation_ordering.rs`, `retry_classification.rs`. Importing the module does not advance a business state. Keep the previously verified interfaces `concurrency_context.rs`, `concurrent_amendment.rs`, `concurrent_enrolment.rs`, `concurrent_transfer.rs`, `concurrent_withdrawal.rs`, `conflict_detection.rs`, `duplicate_benefit.rs`, `duplicate_contribution.rs`, `expected_revision.rs`, `idempotency_contract.rs`, `operation_ordering.rs`, `retry_classification.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
scoped legacy records with checkpoint and overlay provenance
   ↓
Src Concurrency composition boundary
   ↓
migration, recovery and verification owners
~~~

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceLinkMismatch`, `StaleWriter`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_identity`, `target_identity`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Record counts agree but two members' balances were swapped; block cutover. A replay after losing a committed reply must return the original allocation without a second change. Exercise the composition with the verified neighboring interfaces `concurrency_context.rs`, `concurrent_amendment.rs`, `concurrent_enrolment.rs`, `concurrent_transfer.rs`, `concurrent_withdrawal.rs`, `conflict_detection.rs`, `duplicate_benefit.rs`, `duplicate_contribution.rs`, `expected_revision.rs`, `idempotency_contract.rs`, `operation_ordering.rs`, `retry_classification.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
