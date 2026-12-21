# Ownership

This file owns the energy module facade and re-export boundary for physical energy flow, with exact master anchor `ENVIRONMENTAL-DESIGN.md:965`, `rust/crates/domains/environmental/src/energy/mod.rs`. Direct contract children: `energy_balance.rs`, `energy_carrier.rs`, `energy_consumption.rs`, `energy_efficiency.rs`, `energy_export.rs`, `energy_generation.rs`, `energy_intensity.rs`, `energy_losses.rs`, `energy_purchase.rs`, `energy_resource.rs`, `energy_source.rs`, `energy_storage.rs`, `monitoring/mod.rs`, `non_renewable/mod.rs`, `renewable/mod.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Energy carrier, direction, period, boundary, and gross/net basis are required; purchases, generation, storage, losses and exports cannot be conflated.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
meter or generation evidence
    ↓
energy facade (named child contracts)
    ↓
energy balance and reporting
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on energy record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-5928 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that import and export of the same quantity do not cancel evidence identity; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
