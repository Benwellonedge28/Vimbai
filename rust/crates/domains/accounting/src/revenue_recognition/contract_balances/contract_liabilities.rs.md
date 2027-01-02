<!-- Contract Liabilities owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the `revenue_recognition/contract_balances/contract_liabilities` Accounting contract for the authorized statement reader. Planned source: `rust/crates/domains/accounting/src/revenue_recognition/contract_balances/contract_liabilities.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit. The pinned owner design declares `src/revenue_recognition/contract_balances/contract_liabilities.rs` at line 969.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Track consideration received or due before earned performance separately from recognized revenue. Group qualification: Conditional right, unconditional receivable and deferred obligation stay distinct.

# Integration

~~~text
obligation performance and approved rights
   ↓
Contract Liabilities owner evidence
   ↓
authorized statement reader
~~~

# Scalability

No semantic limit is imposed on eligible scoped `revenue_recognition/contract_balances` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry ObligationId, RightGrade, ContractBalance, Receipt with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** Given: USD 1,200 obligation has USD 500 recognized, later completes with USD 700 earned. Posting succeeds and updating the contract is interrupted. Expected: Exactly USD 700 new effect; re-read original operation and repair metadata without another journal. Draft total or obligation price alone is not recognized. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.

## As built, 2027-01-02

Built in `revenue_recognition/contract_balances/contract_liabilities.rs`. Tested by `an_advance_is_a_liability_until_earned`.
