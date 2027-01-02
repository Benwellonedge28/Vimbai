<!-- Accounting presentation currency; planned design only, no implementation claimed. -->

# Ownership

This file owns the `reporting/presentation_currency` Accounting contract for the authorized report composition. Planned source: `rust/crates/domains/accounting/src/reporting/presentation_currency.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no payment, external filing, authority change, or journal execution.

# Invariants

Keep original, functional and presented values with rate provenance and measured cutoff. Group qualification: Insufficient inputs never produce verified published totals.

# Integration

~~~text
qualified ledger facts and versioned policy
   ↓
Accounting presentation currency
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

**Proposed; NotRun.** ACC103-10: Given: Qualified scope shows USD 85 revenue and USD 10 expenses; stock issue cost is unavailable and a render was generated. Expected: Show verified components, but not USD 75 qualified profit; publication and delivery remain separately unproved. Confirm the presentation currency outcome keeps the same scoped evidence reference at the declared cut; unrelated effects remain unchanged.

## As built, 2027-01-02

Built in `reporting/presentation_currency.rs`. Tested by `all_three_values_and_the_rate_are_kept`.
