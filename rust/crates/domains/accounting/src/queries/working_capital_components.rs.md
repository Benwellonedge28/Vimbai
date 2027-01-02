<!-- Accounting working capital components contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `queries/working_capital_components` Accounting contract for the authorized report or insight consumer. Planned source: `rust/crates/domains/accounting/src/queries/working_capital_components.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Return classified amounts over one basis with working-capital assumptions explicit and exclude unsupported estimates. Group qualification: Do not present inferred or partial observations as verified totals.

# Integration

~~~text
qualified accounting evidence at a stable cut
   ↓
Accounting working capital components contract
   ↓
authorized report or insight consumer
~~~

# Scalability

No semantic limit is imposed on eligible scoped `queries` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry ActualCoverage, Scope, CurrencyBasis, QueryCut with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC102-13 (NotRun). Given: Revenue is USD 85 and confirmed other expenses USD 10, but cost of goods sold is unknown. Expected: Do not show USD 75 as verified profit. Retain verified component amounts, missing cost and incomplete reporting grade. Proposed acceptance IDs GCX05, GCX06, GCX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun. Proposed acceptance IDs ML04, ML06, ML09, ML12 in PROFILE-ACCEPTANCE.md. These cases are NotRun. Proposed acceptance IDs PF05, PF07, PF11, PF12 in PROFILE-ACCEPTANCE.md. These cases are NotRun. ---. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped working capital components evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `queries/working_capital_components.rs`. Tested by `unsupported_estimates_are_left_out_and_counted`.
