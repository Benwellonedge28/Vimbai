# Ownership

This file owns the statistics integration module facade and re-export boundary for environmental evidence handoff to Common Statistics, with exact master anchor `ENVIRONMENTAL-DESIGN.md:2563`, `rust/crates/domains/environmental/src/statistics_integration/mod.rs`. Direct contract children: `aggregation_request.rs`, `confidence_interval_reference.rs`, `outlier_reference.rs`, `population_reference.rs`, `regression_request.rs`, `sample_reference.rs`, `sampling_request.rs`, `spatial_statistics_reference.rs`, `statistical_evidence.rs`, `statistical_request.rs`, `statistical_result_reference.rs`, `time_series_reference.rs`, `trend_request.rs`, `uncertainty_request.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Environmental projects explicit physical evidence and stable references only; Common Statistics owns its interpretation, calculation and authoritative result; no journal posting, settlement, permission, valuation or recognition is inferred.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
qualified Environmental evidence and independently supplied owner references
    ↓
statistics integration facade (named child contracts)
    ↓
Common Statistics request or reconciliation review
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on statistics integration record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-6763 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that same environmental quantity with a missing external result must remain a pending handoff; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
