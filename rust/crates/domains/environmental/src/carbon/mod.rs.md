# Ownership

This file owns the carbon module facade and re-export boundary for carbon stock and flow evidence, with exact master anchor `ENVIRONMENTAL-DESIGN.md:846`, `rust/crates/domains/environmental/src/carbon/mod.rs`. Direct contract children: `additionality.rs`, `avoided_emissions.rs`, `biogenic_carbon.rs`, `carbon_balance.rs`, `carbon_baseline.rs`, `carbon_flow.rs`, `carbon_pool.rs`, `carbon_release.rs`, `carbon_removal.rs`, `carbon_stock.rs`, `fossil_carbon.rs`, `leakage.rs`, `monitoring/mod.rs`, `permanence.rs`, `pools/mod.rs`, `reversal.rs`, `sequestration.rs`, `storage_duration.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Stock, removals, releases, avoided emissions and permanence evidence remain separate; a reduction from baseline does not itself prove physical removal.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
carbon pool observations and removal/release records
    ↓
carbon facade (named child contracts)
    ↓
carbon balance and project evidence
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on carbon record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-5585 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that a claimed removal with no stock or measurement evidence is incomplete; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
