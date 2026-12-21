# Ownership

This file owns the events module surface contract for Taxation `events`. The planned target `src/events/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 2920.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

No duplicate effects. Preserve original return/assessment, taxpayer, jurisdiction, currency and exact source. Offline authority is provisional before current qualification; resolve by original ID after uncertain result. Matching totals are not valid migration if taxpayer identifiers differ. Expose mapped local interfaces: `assessment_amended.rs`, `assessment_created.rs`, `legislation_activated.rs`, `obligation_created.rs`, `obligation_fulfilled.rs`, `publication_binding.rs`, `refund_confirmed.rs`, `settlement_confirmed.rs`, `tax_credit_granted.rs`, `tax_credit_utilised.rs`, `tax_definition_registered.rs`, `tax_determination_revised.rs`, `tax_determined.rs`, `tax_dispute_opened.rs`, `tax_dispute_resolved.rs`, `tax_rate_revised.rs`, `tax_return_accepted.rs`, `tax_return_approved.rs`, `tax_return_prepared.rs`, `tax_return_rejected.rs`, `tax_return_submitted.rs`, `taxable_event_recorded.rs`, `taxation_event.rs`, `taxpayer_registered.rs`. Importing them does not activate policy or perform an external action.

Event facade maps event identifiers and source editions, not execution or authority from notification presence.

# Integration

```text
original scoped operation, policy revision and qualified receipt
   ↓
events module surface
   ↓
recoverable tax observations and cutover
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible events module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MigrationBlocked`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `PackageEdition`, `ReceiptRef`, `Outcome`, `CutoverState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two delivery observations carry the same event ID; the projection counts one event and no mutation evidence.

Apply [J](../../TAXATION-ACCEPTANCE-162.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
