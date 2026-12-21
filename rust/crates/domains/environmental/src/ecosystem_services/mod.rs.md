# Ownership

This file owns the ecosystem services module facade and re-export boundary for ecological service flow evidence, with exact master anchor `ENVIRONMENTAL-DESIGN.md:1596`, `rust/crates/domains/environmental/src/ecosystem_services/mod.rs`. Direct contract children: `assessment/mod.rs`, `cultural/mod.rs`, `ecosystem_service.rs`, `provisioning/mod.rs`, `regulating/mod.rs`, `service_beneficiary.rs`, `service_capacity.rs`, `service_classification.rs`, `service_condition.rs`, `service_dependency.rs`, `service_flow.rs`, `service_provider.rs`, `service_supply.rs`, `service_use.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Service supply, capacity, flow, use and dependency retain distinct measures; beneficiary count is not quantity supplied.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
ecosystem condition and beneficiary observations
    ↓
ecosystem services facade (named child contracts)
    ↓
physical service accounts and valuation inputs
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on ecosystem services record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-5816 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that two beneficiaries consuming shared service must not duplicate supply; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
