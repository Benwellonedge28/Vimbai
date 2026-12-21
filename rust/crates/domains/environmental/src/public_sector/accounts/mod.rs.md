# Ownership

This file owns the accounts module facade and re-export boundary for regional/national environmental-account inputs, with exact master anchor `ENVIRONMENTAL-DESIGN.md:2241`, `rust/crates/domains/environmental/src/public_sector/accounts/mod.rs`. Direct contract children: `ecosystem_accounts.rs`, `emission_accounts.rs`, `energy_accounts.rs`, `environmental_expenditure.rs`, `environmental_tax_accounts.rs`, `forest_accounts.rs`, `land_accounts.rs`, `material_flow_accounts.rs`, `mineral_accounts.rs`, `water_accounts.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Institutional and spatial boundaries, period and classification release are explicit; interregional transfer must not double count national totals.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
versioned regional observations and boundary definitions
    ↓
accounts facade (named child contracts)
    ↓
national environmental aggregation
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on accounts record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-6560 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that equal cross-region outgoing and incoming references represent one transfer; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
