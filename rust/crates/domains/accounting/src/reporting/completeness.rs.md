<!-- Reporting Completeness evidence cut; planned design only, no implementation claimed. -->

# Ownership

This file owns the `reporting/completeness` Accounting contract for the authorized report composition. Planned source: `rust/crates/domains/accounting/src/reporting/completeness.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit. The pinned owner design declares `src/reporting/completeness.rs` at line 759.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Identify qualified actual and missing evidence ranges; no figure without stated scope. Group qualification: Insufficient inputs never produce verified published totals.

# Integration

~~~text
qualified ledger facts and versioned policy
   ↓
Reporting Completeness evidence cut
   ↓
authorized report composition
~~~

# Scalability

No semantic limit is imposed on eligible scoped `reporting` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry ReportEdition, ComponentRefs, CurrentCut, ObservedCoverage with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** Revenue 85 and observed expense 10 with missing stock cost leave profit coverage incomplete, not qualified 75.

## As built, 2027-01-02

Built in `reporting/completeness.rs`. Tested by `a_missing_required_entry_is_named`.
