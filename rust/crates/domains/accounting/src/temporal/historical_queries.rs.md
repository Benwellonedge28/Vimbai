<!-- Accounting historical queries contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `temporal/historical_queries` Accounting contract for the historical or restated accounting reader. Planned source: `rust/crates/domains/accounting/src/temporal/historical_queries.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Query as-known edition under exact cut with separate restated interpretation. Group qualification: Late facts cannot rewrite the as-known edition.

# Integration

~~~text
recorded cut, effective facts and approved accounting decision
   ↓
Accounting historical queries contract
   ↓
historical or restated accounting reader
~~~

# Scalability

No semantic limit is imposed on eligible scoped `temporal` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry EffectiveDate, KnowledgeCut, RecognitionDate, RecordingCut with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC102-08 (NotRun). Given: An adjustment is recorded March 5 for February 28 economic effect. Expected: February as-known before March remains unchanged; a qualifying later effective view includes the correction with lineage. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped historical queries evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `temporal/historical_queries.rs`. Tested by `the_restatement_is_returned_beside_the_original`.
