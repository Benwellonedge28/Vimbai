# Ownership

This file owns the forests module facade and re-export boundary for forest extent and condition evidence, with exact master anchor `ENVIRONMENTAL-DESIGN.md:1164`, `rust/crates/domains/environmental/src/forests/mod.rs`. Direct contract children: `afforestation.rs`, `biomass.rs`, `carbon_stock_reference.rs`, `deforestation.rs`, `degradation.rs`, `forest_classification.rs`, `forest_condition.rs`, `forest_extent.rs`, `forest_fire.rs`, `forest_growth.rs`, `forest_harvest.rs`, `forest_inventory.rs`, `forest_resource.rs`, `forest_restoration.rs`, `natural_regeneration.rs`, `protected_forest.rs`, `reforestation.rs`, `sustainable_management.rs`, `timber_resource_reference.rs`, `tree_population.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Forest area, biomass quantity and condition are separately typed; mapped extent is not a biomass estimate.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
forest inventory and spatial observations
    ↓
forests facade (named child contracts)
    ↓
forest accounts and conservation evidence
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on forests record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-6091 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that equal forest area with unequal measured biomass remains distinct; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
