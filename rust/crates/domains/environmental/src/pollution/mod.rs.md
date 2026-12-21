# Ownership

This file owns the pollution module facade and re-export boundary for pollutant release and contamination evidence, with exact master anchor `ENVIRONMENTAL-DESIGN.md:1487`, `rust/crates/domains/environmental/src/pollution/mod.rs`. Direct contract children: `contamination_extent.rs`, `contamination_severity.rs`, `contamination_site.rs`, `exceedance.rs`, `exposure_reference.rs`, `historical_pollution.rs`, `pollutant.rs`, `pollutant_concentration.rs`, `pollutant_load.rs`, `pollutant_threshold.rs`, `pollution_control.rs`, `pollution_event.rs`, `pollution_prevention.rs`, `pollution_release.rs`, `pollution_source.rs`, `pollution_transfer.rs`, `remediation_requirement.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Pollutant identity, medium, measured concentration vs load, sampling interval and evidence status are distinct; threshold is versioned reference.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
scoped pollutant observations and incident records
    ↓
pollution facade (named child contracts)
    ↓
pollution inventory and remediation assessment
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on pollution record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-6502 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that concentration result cannot be treated as total pollutant mass; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
