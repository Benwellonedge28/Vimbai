# Ownership

This file owns the materials module facade and re-export boundary for material resource flows, with exact master anchor `ENVIRONMENTAL-DESIGN.md:1432`, `rust/crates/domains/environmental/src/materials/mod.rs`. Direct contract children: `hazardous_content.rs`, `material_balance.rs`, `material_efficiency.rs`, `material_flow.rs`, `material_input.rs`, `material_intensity.rs`, `material_losses.rs`, `material_output.rs`, `material_reference.rs`, `material_stock.rs`, `material_transformation.rs`, `primary_material.rs`, `reconciliation.rs`, `recycled_content.rs`, `renewable_content.rs`, `secondary_material.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Material identity, unit, boundary and period accompany each transfer; losses, recovery and transformed outputs need explicit mapping.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
material input and output observations
    ↓
materials facade (named child contracts)
    ↓
material balance and circularity assessment
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on materials record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-6305 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that mixed materials cannot be totalled without compatible quantities; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
