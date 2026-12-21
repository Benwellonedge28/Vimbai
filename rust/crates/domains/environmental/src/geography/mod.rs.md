# Ownership

This file owns the geography module facade and re-export boundary for environmental spatial reference, with exact master anchor `ENVIRONMENTAL-DESIGN.md:443`, `rust/crates/domains/environmental/src/geography/mod.rs`. Direct contract children: `administrative_area.rs`, `coordinate_reference.rs`, `ecosystem_region.rs`, `facility.rs`, `geospatial_provider.rs`, `location_reference.rs`, `location_uncertainty.rs`, `protected_area.rs`, `region.rs`, `site.rs`, `spatial_aggregation.rs`, `spatial_boundary.rs`, `spatial_observation.rs`, `spatial_overlap.rs`, `watershed.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Coordinate system, geometry version, precision and overlap basis must be explicit; never infer environmental scope from a place name.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
authoritative spatial and site records
    ↓
geography facade (named child contracts)
    ↓
scoped observations and spatial aggregation
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on geography record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-6121 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that equal coordinates in two coordinate systems cannot be silently equated; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
