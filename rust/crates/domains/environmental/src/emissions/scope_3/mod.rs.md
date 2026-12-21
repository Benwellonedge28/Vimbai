# Ownership

This file owns the scope 3 module facade and re-export boundary for greenhouse-gas observation and inventory, with exact master anchor `ENVIRONMENTAL-DESIGN.md:703`, `rust/crates/domains/environmental/src/emissions/scope_3/mod.rs`. Direct contract children: `business_travel.rs`, `capital_goods.rs`, `downstream_leased_assets.rs`, `downstream_transport.rs`, `employee_commuting.rs`, `end_of_life_products.rs`, `franchises.rs`, `fuel_energy_activities.rs`, `investments.rs`, `operational_waste.rs`, `processing_sold_products.rs`, `purchased_goods_services.rs`, `upstream_leased_assets.rs`, `upstream_transport.rs`, `use_sold_products.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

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
scope 3 facade (named child contracts)
    ↓
inventory assembly and reporting
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on scope 3 record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-5912 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that same source and period reported twice with same event identity contributes once; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
