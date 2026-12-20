<!-- Taxation disclosure requirement binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the disclosure requirement binding contract for Taxation `accounting/disclosures`. The planned target `src/accounting/disclosures/disclosure_requirement_binding.rs` appears in the pinned master at source line 1747.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only; no external dispatch, physical control, or financial effect.

# Invariants

Taxation determines qualified tax candidates; Accounting owns treatment and Ledger Services owns durable posting receipt. Deferred projection/timing and current liability are distinct. A report or filing acceptance never proves ledger movement. Qualify disclosure requirement binding under current purpose, scope and independent authority; minimize sensitive visible data and never infer consent or fulfillment from a cached status.

# Integration

~~~text
approved Taxation inputs and independently owned accounting evidence
   ↓
Taxation disclosure requirement binding contract
   ↓
qualified financial review and reporting
~~~

# Scalability

No semantic limit is imposed on eligible disclosure requirement binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecognitionUnverified`, `PostingUnknown`, `TemporalBasisMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxFactRef`, `RecognitionPolicy`, `JournalIntent`, `LedgerReceipt`, `Scope`, `ExactAmount`, `Currency`, `TemporalBasis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A qualified tax calculation USD 10 is assessed and filed, but without Ledger Services receipt it must not appear as Posted. Lookup original scoped operation after a lost reply. Separate synthetic fixture: Internal test-only record, with a supplied fictional policy and no legal determination or filing: Keep the numeric values equal but substitute the scoped disclosure requirement binding evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
