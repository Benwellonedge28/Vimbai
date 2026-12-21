<!-- Taxation incremental reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the incremental reconciliation contract for Taxation `continuous/updates`. The planned target `src/continuous/updates/incremental_reconciliation.rs` appears in the pinned master at source line 2385.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only; no external dispatch, physical control, or financial effect.

# Invariants

Taxation determines qualified tax candidates; Accounting owns treatment and Ledger Services owns durable posting receipt. Deferred projection/timing and current liability are distinct. A report or filing acceptance never proves ledger movement. Attach incremental reconciliation to the exact continuous / updates record, retain source edition and distinguish observation, approval and independent evidence.

# Integration

~~~text
approved Taxation inputs and independently owned accounting evidence
   ↓
Taxation incremental reconciliation contract
   ↓
qualified financial review and reporting
~~~

# Scalability

No semantic limit is imposed on eligible incremental reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecognitionUnverified`, `PostingUnknown`, `TemporalBasisMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxFactRef`, `RecognitionPolicy`, `JournalIntent`, `LedgerReceipt`, `Scope`, `ExactAmount`, `Currency`, `TemporalBasis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A qualified tax calculation USD 10 is assessed and filed, but without Ledger Services receipt it must not appear as Posted. Lookup original scoped operation after a lost reply. Separate synthetic fixture: Internal test-only record, with a supplied fictional policy and no legal determination or filing: Replay the same authorised incremental reconciliation input after an interrupted response and retain the original result if complete. A reused operation ID tied to a changed scope/revision must not overwrite the preceding result.
