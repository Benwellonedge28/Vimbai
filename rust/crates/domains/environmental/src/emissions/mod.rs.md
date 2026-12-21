# Ownership

This file owns the emissions module facade and re-export boundary for greenhouse-gas observation and inventory, with exact master anchor `ENVIRONMENTAL-DESIGN.md:662`, `rust/crates/domains/environmental/src/emissions/mod.rs`. Direct contract children: `calculation/mod.rs`, `emission.rs`, `emission_activity.rs`, `emission_aggregation.rs`, `emission_boundary.rs`, `emission_calculation.rs`, `emission_intensity.rs`, `emission_inventory.rs`, `emission_source.rs`, `emission_uncertainty.rs`, `gases/mod.rs`, `inventory/mod.rs`, `scope_1/mod.rs`, `scope_2/mod.rs`, `scope_3/mod.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Gas identity, activity, method, period and inventory boundary are retained separately; equivalent quantities require a versioned factor, never a generic unit conversion.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
qualified activity or measured gas quantity
    ↓
emissions facade (named child contracts)
    ↓
inventory assembly and reporting
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on emissions record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-5894 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that same source and period reported twice with same event identity contributes once; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
