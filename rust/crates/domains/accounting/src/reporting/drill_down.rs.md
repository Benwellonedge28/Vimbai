<!-- Reporting Drill Down evidence cut; planned design only, no implementation claimed. -->

# Ownership

This file owns the `reporting/drill_down` Accounting contract for the authorized report composition. Planned source: `rust/crates/domains/accounting/src/reporting/drill_down.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit. The pinned owner design declares `src/reporting/drill_down.rs` at line 761.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

# Invariants

Expose authorized immutable source/effect references and actual coverage without leaking other entities. Group qualification: Insufficient inputs never produce verified published totals.

# Integration

~~~text
qualified ledger facts and versioned policy
   ↓
Reporting Drill Down evidence cut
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

**Proposed; NotRun.** Published total 85 traces to 50 and 35; a later receipt outside original cutoff cannot enter historical drill-down.

## As built, 2027-01-02

Built in `reporting/drill_down.rs`. Tested by `a_published_total_traces_to_its_parts_at_the_cutoff`.
