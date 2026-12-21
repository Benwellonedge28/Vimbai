# Ownership

This file owns the natural capital module facade and re-export boundary for physical environmental asset position and evidence, with exact master anchor `ENVIRONMENTAL-DESIGN.md:1515`, `rust/crates/domains/environmental/src/natural_capital/mod.rs`. Direct contract children: `accounts/mod.rs`, `history/mod.rs`, `measurement/mod.rs`, `natural_capital_classification.rs`, `natural_capital_condition.rs`, `natural_capital_dependency.rs`, `natural_capital_depletion.rs`, `natural_capital_flow.rs`, `natural_capital_impact.rs`, `natural_capital_regeneration.rs`, `natural_capital_resource.rs`, `natural_capital_stock.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Physical stocks, flows and ecological condition remain distinct from monetary estimates; account closure reconciles opening and closing position.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
resource and ecosystem stock/flow observations
    ↓
natural capital facade (named child contracts)
    ↓
physical accounts and valuation request
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on natural capital record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-6409 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that an unchanged physical stock can have different monetary valuation references; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
