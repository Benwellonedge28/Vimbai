# Ownership

This file owns the sustainability module facade and re-export boundary for environmental indicator and reported performance, with exact master anchor `ENVIRONMENTAL-DESIGN.md:2076`, `rust/crates/domains/environmental/src/sustainability/mod.rs`. Direct contract children: `environmental_indicator.rs`, `financial_materiality_reference.rs`, `impact_materiality.rs`, `indicator_comparison.rs`, `indicator_definition.rs`, `indicator_direction.rs`, `indicator_methodology.rs`, `indicator_threshold.rs`, `indicator_value.rs`, `indicator_weight.rs`, `materiality_input.rs`, `sustainability_claim.rs`, `sustainability_evidence.rs`, `sustainability_objective.rs`, `sustainability_performance.rs`, `sustainability_profile.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Metric direction, weight, threshold and target edition explicit; missing observation is unassessed, not zero; no universal lower-is-better rule.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
indicator observations, methodology and scope
    ↓
sustainability facade (named child contracts)
    ↓
sustainability report inputs
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on sustainability record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-6803 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that higher renewable share and lower emissions may both represent improvement; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
