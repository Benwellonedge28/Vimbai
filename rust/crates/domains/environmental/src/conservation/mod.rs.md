# Ownership

This file owns the conservation module facade and re-export boundary for conservation programme and ecological outcome, with exact master anchor `ENVIRONMENTAL-DESIGN.md:1799`, `rust/crates/domains/environmental/src/conservation/mod.rs`. Direct contract children: `community_conservation.rs`, `conservation_activity.rs`, `conservation_agreement.rs`, `conservation_area.rs`, `conservation_baseline.rs`, `conservation_funding_reference.rs`, `conservation_monitoring.rs`, `conservation_objective.rs`, `conservation_outcome.rs`, `conservation_programme.rs`, `habitat_protection.rs`, `indigenous_land_reference.rs`, `protected_area_reference.rs`, `species_protection.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Activity, intended objective, baseline, observed outcome and evidence revision are separate; physical work is not demonstrated species recovery.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
project, site and monitoring evidence
    ↓
conservation facade (named child contracts)
    ↓
conservation assessment
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on conservation record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-5746 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that funded activity without monitoring cannot imply ecological improvement; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
