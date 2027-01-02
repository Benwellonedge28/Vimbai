<!-- Accounting variable consideration contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `revenue_recognition/variable_consideration` Accounting contract for the revenue treatment and Ledger Services. Planned source: `rust/crates/domains/accounting/src/revenue_recognition/variable_consideration.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Keep estimation basis, constraints and approval version separate from obtained cash or final entitlement. Group qualification: Recognize only sourced exact earned increment.

# Integration

~~~text
approved contract and verified performance facts
   ↓
Accounting variable consideration contract
   ↓
revenue treatment and Ledger Services
~~~

# Scalability

No semantic limit is imposed on eligible scoped `revenue_recognition` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry ContractEdition, ObligationId, RecognizedDelta, Operation, Receipt with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC103-03 (NotRun). Given: USD 1,200 obligation has USD 500 recognized, later completes with USD 700 earned. Posting succeeds and updating the contract is interrupted. Expected: Exactly USD 700 new effect; re-read original operation and repair metadata without another journal. Draft total or obligation price alone is not recognized. Separate synthetic fixture: USD12 estimated bonus with no qualified decision remains projected; later same amount supported by owner evidence changes evidence grade without erasing estimate history.

## As built, 2027-01-02

Built in `revenue_recognition/variable_consideration.rs`. Tested by `the_constraint_caps_the_estimate`.
