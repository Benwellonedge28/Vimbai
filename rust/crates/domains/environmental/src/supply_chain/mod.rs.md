# Ownership

This file owns the supply chain module facade and re-export boundary for environmental supply-chain evidence, with exact master anchor `ENVIRONMENTAL-DESIGN.md:1920`, `rust/crates/domains/environmental/src/supply_chain/mod.rs`. Direct contract children: `allocation_method.rs`, `certification_reference.rs`, `chain_of_custody.rs`, `customer_reference.rs`, `data_quality.rs`, `environmental_attribute.rs`, `procurement_impact.rs`, `product_reference.rs`, `reconciliation.rs`, `supplier_biodiversity_impact.rs`, `supplier_emission.rs`, `supplier_material_use.rs`, `supplier_observation.rs`, `supplier_reference.rs`, `supplier_waste.rs`, `supplier_water_use.rs`, `supply_chain_boundary.rs`, `traceability.rs`, `transport_impact.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Supplier identity, reporting boundary, product basis, period and allocation method are explicit; missing supplier data cannot be zero.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
supplier/product activity and attribution references
    ↓
supply chain facade (named child contracts)
    ↓
value-chain assessment
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on supply chain record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-6780 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that supplier reported total cannot be counted once for each product; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
