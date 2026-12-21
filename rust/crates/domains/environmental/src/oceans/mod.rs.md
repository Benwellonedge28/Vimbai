# Ownership

This file owns the oceans module facade and re-export boundary for marine and coastal environmental evidence, with exact master anchor `ENVIRONMENTAL-DESIGN.md:1195`, `rust/crates/domains/environmental/src/oceans/mod.rs`. Direct contract children: `blue_carbon.rs`, `coastal_erosion.rs`, `coastal_region.rs`, `coral_reef.rs`, `fish_harvest.rs`, `fish_stock.rs`, `fisheries_resource.rs`, `mangrove.rs`, `marine_biodiversity.rs`, `marine_condition.rs`, `marine_ecosystem.rs`, `marine_pollution.rs`, `marine_protected_area.rs`, `marine_region.rs`, `marine_resource.rs`, `marine_restoration.rs`, `ocean_acidification.rs`, `ocean_quality.rs`, `plastic_pollution.rs`, `seagrass.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Marine regions, depth and sampling interval qualify observations; harvest and stock estimates are separate records.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
marine site, sample and harvest evidence
    ↓
oceans facade (named child contracts)
    ↓
marine accounts and assessments
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on oceans record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-6446 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that equal harvest does not establish equal fish stock; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
