# Ownership

This file owns the continuous / updates module surface contract for Taxation `continuous/updates`. The planned target `src/continuous/updates/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 2379.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Taxation determines qualified tax candidates; Accounting owns treatment and Ledger Services owns durable posting receipt. Deferred projection/timing and current liability are distinct. A report or filing acceptance never proves ledger movement. Expose mapped local interfaces: `assessment_update.rs`, `committed_transaction_binding.rs`, `determination_update.rs`, `incremental_reconciliation.rs`, `obligation_update.rs`, `taxable_event_update.rs`. Importing them does not activate policy or perform an external action.

Each incremental position update is bound to the original committed transaction and applicable reporting snapshot.

# Integration

```text
approved Taxation inputs and independently owned accounting evidence
   ↓
continuous / updates module surface
   ↓
qualified financial review and reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible continuous / updates module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecognitionUnverified`, `PostingUnknown`, `TemporalBasisMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxFactRef`, `RecognitionPolicy`, `JournalIntent`, `LedgerReceipt`, `Scope`, `ExactAmount`, `Currency`, `TemporalBasis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Replaying observation E1 twice leaves one update; a projected determination without committed evidence remains provisional.

Apply [G](../../../TAXATION-ACCEPTANCE-162.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
