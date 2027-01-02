# Ownership

This file owns the planned `src/specialised/financial_instruments/mod.rs` responsibility in the [Accounting design](../../../ACCOUNTING-DESIGN.md). Compose configured financial-instrument accounting without taking ownership of pricing, custody, settlement or regulatory classification.

The Rust file is not present at the pinned baseline.


Exact planned placement: [pinned master](../../../ACCOUNTING-DESIGN.md) at source line 1402; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Compose configured financial-instrument accounting without taking ownership of pricing, custody, settlement or regulatory classification. Inputs carry the relevant `FrameworkEdition, ApplicabilityDecision, SourceId, MeasurementRevision, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Instrument accounting classification and qualified valuation references remain separate from custody and settlement labels. Explicit child contracts: `classification.rs`, `derecognition.rs`, `disclosures.rs`, `impairment.rs`, `measurement.rs`, `recognition.rs`.

# Integration

```text
Qualified specialised domain evidence
   ↓
Accounting specialised/financial_instruments/mod
   ↓
Approved accounting measurement or note
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Unavailable framework edition or source evidence; inconsistent measurement. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `FrameworkEdition, ApplicabilityDecision, SourceId, MeasurementRevision, Money` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific acceptance (NotRun): Mock instrument I1 shows a custody record and price observation USD50 but no qualified accounting measurement revision; view displays unresolved accounting measurement, no new record.

Run [ACC105-11](../../../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-11) plus a module-specific test for the following rule: Compose configured financial-instrument accounting without taking ownership of pricing, custody, settlement or regulatory classification. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.

## As built, 2027-01-02

Built in `specialised/financial_instruments.rs`. Tested by `a_price_and_a_custody_record_are_not_a_measurement`.
