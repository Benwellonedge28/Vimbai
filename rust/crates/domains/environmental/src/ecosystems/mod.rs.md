# Ownership

This file owns the ecosystems module facade and re-export boundary for ecosystem extent, function and condition, with exact master anchor `ENVIRONMENTAL-DESIGN.md:1277`, `rust/crates/domains/environmental/src/ecosystems/mod.rs`. Direct contract children: `ecosystem.rs`, `ecosystem_boundary.rs`, `ecosystem_capacity.rs`, `ecosystem_condition.rs`, `ecosystem_connectivity.rs`, `ecosystem_conversion.rs`, `ecosystem_degradation.rs`, `ecosystem_extent.rs`, `ecosystem_function.rs`, `ecosystem_integrity.rs`, `ecosystem_monitoring.rs`, `ecosystem_recovery.rs`, `ecosystem_reference_condition.rs`, `ecosystem_resilience.rs`, `ecosystem_type.rs`, `historical_ecosystem.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Extent, condition, function and resilience are independently typed against a reference condition and boundary; changed taxonomy is not physical change.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
versioned ecosystem classification and observations
    ↓
ecosystems facade (named child contracts)
    ↓
ecosystem accounts and restoration
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on ecosystems record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-5856 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that boundary revision alone cannot be reported as degradation; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
