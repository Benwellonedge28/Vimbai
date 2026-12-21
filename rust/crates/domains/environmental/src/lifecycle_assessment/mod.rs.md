# Ownership

This file owns the lifecycle assessment module facade and re-export boundary for product lifecycle evidence and scoped impact inputs, with exact master anchor `ENVIRONMENTAL-DESIGN.md:1952`, `rust/crates/domains/environmental/src/lifecycle_assessment/mod.rs`. Direct contract children: `assessment.rs`, `assessment_goal.rs`, `assessment_scope.rs`, `cut_off_criteria.rs`, `functional_unit.rs`, `impact/mod.rs`, `interpretation/mod.rs`, `inventory/mod.rs`, `reference_flow.rs`, `stages/mod.rs`, `system_boundary.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Functional unit, system boundary, allocation basis, stage and methodology version are pinned; excluded stages remain disclosed.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
functional unit, product-stage inventory and methodology
    ↓
lifecycle assessment facade (named child contracts)
    ↓
lifecycle assessment and reports
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on lifecycle assessment record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-6282 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that results per item and per kilogram are not silently comparable; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
