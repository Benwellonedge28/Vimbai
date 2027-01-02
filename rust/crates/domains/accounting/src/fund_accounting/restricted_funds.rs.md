<!-- Fund Accounting Restricted Funds evidence cut; planned design only, no implementation claimed. -->

# Ownership

This file owns the `fund_accounting/restricted_funds` Accounting contract for the fund and public accounting reader. Planned source: `rust/crates/domains/accounting/src/fund_accounting/restricted_funds.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit. The pinned owner design declares `src/fund_accounting/restricted_funds.rs` at line 1322.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Preserve specific authority, constraints and release evidence through corrections and report revisions. Group qualification: Restricted, approved, received and posted need distinct proof.

# Integration

~~~text
fund owner restrictions and observed movements
   ↓
Fund Accounting Restricted Funds evidence cut
   ↓
fund and public accounting reader
~~~

# Scalability

No semantic limit is imposed on eligible scoped `fund_accounting` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry FundId, RestrictionEdition, ExactPosition, DurableEffect with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** Of an observed 300, restricted 200 and pending classification 20 are distinct; pending is not unrestricted.

## As built, 2027-01-02

Built in `fund_accounting/restricted_funds.rs`. Tested by `a_release_needs_evidence_and_met_constraints`.
