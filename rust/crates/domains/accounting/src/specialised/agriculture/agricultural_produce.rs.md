<!-- Accounting agricultural produce contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/specialised/agriculture/agricultural_produce.rs` responsibility in the Accounting design. Record approved harvest cutoff and measurement and hand off accepted quantities to Inventory; do not recognize the same yield again on handoff. The Rust file is not present at the pinned baseline.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization; no external dispatch, physical control, or financial effect.

# Invariants

Record approved harvest cutoff and measurement and hand off accepted quantities to Inventory; do not recognize the same yield again on handoff. Inputs carry the relevant `FrameworkEdition, ApplicabilityDecision, SourceId, MeasurementRevision, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

# Integration

~~~text
Qualified specialised domain evidence
   ↓
Accounting agricultural produce contract
   ↓
Approved accounting measurement or note
~~~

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

**Proposed; NotRun.** **Specialised / NotRun.** A signed lease with unverified commencement must not produce a commencement posting; a later qualified commencement with USD 500 approved basis produces one intent without asserting settlement. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped agricultural produce evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `specialised/agriculture/agricultural_produce.rs`. Tested by `a_harvest_is_recognised_once`.
