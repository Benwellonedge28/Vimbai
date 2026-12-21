# Ownership

This file owns the emission factors module facade and re-export boundary for environmental factor eligibility, with exact master anchor `ENVIRONMENTAL-DESIGN.md:798`, `rust/crates/domains/environmental/src/emission_factors/mod.rs`. Direct contract children: `categories/mod.rs`, `factor.rs`, `factor_compatibility.rs`, `factor_geography.rs`, `factor_id.rs`, `factor_override.rs`, `factor_period.rs`, `factor_precedence.rs`, `factor_quality.rs`, `factor_registry.rs`, `factor_selection.rs`, `factor_source.rs`, `factor_uncertainty.rs`, `factor_unit.rs`, `factor_version.rs`, `updates/mod.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Factor source, applicability, numerator and denominator dimensions, region, effective interval and revision must match; no unexplained default.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
versioned factor evidence
    ↓
emission factors facade (named child contracts)
    ↓
emission calculation inputs
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on emission factors record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-5873 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that two equal factors with different applicability intervals are not interchangeable; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
