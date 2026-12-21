# Ownership

This file owns the deferred / measurement module surface contract for Taxation `deferred/measurement`. The planned target `src/deferred/measurement/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 1774.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Taxation determines qualified tax candidates; Accounting owns treatment and Ledger Services owns durable posting receipt. Deferred projection/timing and current liability are distinct. A report or filing acceptance never proves ledger movement. Expose mapped local interfaces: `applicable_future_rate.rs`, `deferred_tax_asset.rs`, `deferred_tax_liability.rs`, `loss_carryforward_binding.rs`, `measurement_revision.rs`, `recognition_exception.rs`, `recoverability_assessment.rs`. Importing them does not activate policy or perform an external action.

Distinguish supplied measurement and reversals by period and source edition; absence of a measurement never becomes zero.

# Integration

```text
approved Taxation inputs and independently owned accounting evidence
   ↓
deferred / measurement module surface
   ↓
qualified financial review and reporting
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible deferred / measurement module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecognitionUnverified`, `PostingUnknown`, `TemporalBasisMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxFactRef`, `RecognitionPolicy`, `JournalIntent`, `LedgerReceipt`, `Scope`, `ExactAmount`, `Currency`, `TemporalBasis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture supplies a measured value for period P1 and no P2 source; P2 status is unavailable while P1 remains unchanged.

Apply [G](../../../TAXATION-ACCEPTANCE-162.md#g) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
