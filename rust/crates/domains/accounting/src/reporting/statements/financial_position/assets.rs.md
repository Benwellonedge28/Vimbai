<!-- Reporting Statements Financial Position Assets evidence cut; planned design only, no implementation claimed. -->

# Ownership

This file owns the `reporting/statements/financial_position/assets` Accounting contract for the statement of financial position builder. Planned source: `rust/crates/domains/accounting/src/reporting/statements/financial_position/assets.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit. The pinned owner design declares `src/reporting/statements/financial_position/assets.rs` at line 768.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Report classified carrying values only where underlying measurement evidence and authorized scope are qualified. Group qualification: Unknown and contingent amounts may not become verified observed zero.

# Integration

~~~text
qualified exact carrying value and owner classifications
   ↓
Reporting Statements Financial Position Assets evidence cut
   ↓
statement of financial position builder
~~~

# Scalability

No semantic limit is imposed on eligible scoped `reporting/statements/financial_position` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry GroupOrBook, Cut, Basis, ExactAmount with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** Equal balances from independent revisions remain distinct; missing third required source leaves position incomplete.

## As built, 2027-01-02

Built in `reporting/statements/financial_position/assets.rs`. Tested by `an_unmeasured_class_leaves_assets_incomplete`.
