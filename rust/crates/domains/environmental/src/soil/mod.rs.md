# Ownership

This file owns the soil module facade and re-export boundary for soil condition and sampling evidence, with exact master anchor `ENVIRONMENTAL-DESIGN.md:1137`, `rust/crates/domains/environmental/src/soil/mod.rs`. Direct contract children: `monitoring.rs`, `nutrient_balance.rs`, `soil_acidity.rs`, `soil_classification.rs`, `soil_compaction.rs`, `soil_condition.rs`, `soil_contamination.rs`, `soil_degradation.rs`, `soil_erosion.rs`, `soil_fertility.rs`, `soil_moisture.rs`, `soil_organic_carbon.rs`, `soil_profile.rs`, `soil_resource.rs`, `soil_restoration.rs`, `soil_salinity.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Sample depth, location, method, period, measurement dimension and uncertainty remain attached; soil concentration is not total stock.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
sample, site and method observations
    ↓
soil facade (named child contracts)
    ↓
soil assessment and restoration evidence
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on soil record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-6744 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that same sample concentration at different depths cannot substitute; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
