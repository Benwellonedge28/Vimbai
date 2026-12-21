# Ownership

This file owns the land module facade and re-export boundary for land condition and area evidence, with exact master anchor `ENVIRONMENTAL-DESIGN.md:1108`, `rust/crates/domains/environmental/src/land/mod.rs`. Direct contract children: `desertification.rs`, `historical_extent.rs`, `land_condition.rs`, `land_conversion.rs`, `land_cover.rs`, `land_degradation.rs`, `land_extent.rs`, `land_occupation.rs`, `land_parcel_reference.rs`, `land_productivity.rs`, `land_resource.rs`, `land_restoration.rs`, `land_transformation.rs`, `land_use.rs`, `land_use_change.rs`, `protected_land.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Geometry revision, land classification and observation interval are explicit; overlapping area measurements may not be naively added.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
spatially scoped land observation
    ↓
land facade (named child contracts)
    ↓
land accounts and restoration inputs
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on land record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-6235 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that two partially overlapping parcels cannot be summed without a declared partition; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
