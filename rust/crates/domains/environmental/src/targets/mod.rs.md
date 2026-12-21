# Ownership

This file owns the targets module facade and re-export boundary for environmental target and progress evidence, with exact master anchor `ENVIRONMENTAL-DESIGN.md:2142`, `rust/crates/domains/environmental/src/targets/mod.rs`. Direct contract children: `monitoring/mod.rs`, `target.rs`, `target_baseline.rs`, `target_boundary.rs`, `target_direction.rs`, `target_metric.rs`, `target_milestone.rs`, `target_period.rs`, `target_range.rs`, `target_revision.rs`, `target_type.rs`, `target_value.rs`, `types/mod.rs`. Each child owns its own detailed record semantics; the facade admits only the named child surfaces and does not introduce a second implementation.

# Does not own

This file does not own child-specific measurement algorithms, authoritative reference systems, financial recognition, postings, storage mutation, external legal, security or authority decisions.

# Invariants

- Expose the enumerated direct child contracts with stable typed input/output and source revision references. Unknown child identity is unsupported, not redirected by matching display label.
- Baseline, direction, period, quantity and target revision are explicit; projected outcome is not measured progress.
- Facade imports must not recursively introduce a competing flat module or depend on named consumers. Prior revisions and incomplete results remain explicit.

# Integration

```text
target edition, baseline and scoped observations
    ↓
targets facade (named child contracts)
    ↓
target monitoring and reports
```

Route typed record requests to the owning child contract; preserve record, scope, revision, and each child disposition without inventing completion.

# Scalability

No semantic limit is imposed on targets record inputs. Process independent scoped requests incrementally under bounded resource policy; report partial child coverage explicitly.

# Determinism

Use stable child identity, versioned references and explicit ordering rather than directory traversal or arrival order. Historical results reference exact child contract and input editions.

# Resource safety

Safe Rust only. Keep facade composition lightweight; delegate work and cancellation to the owning child contracts. Missing child evidence is incomplete; no unbounded eager loading or external actions.

# Errors

Unsupported child, invalid scoped reference, incompatible revision, incomplete result and unknown owner outcome are distinct findings; preserve source identity without exposing unrelated data.

# Serialization

Use versioned child and record identities, owner references and result dispositions. Preserve opaque extensions and exact quantities from child contracts without reinterpretation; unknown versions stay unsupported.

# Testing

Proposed fixture E139-6823 (NotRun): traverse the enumerated child contracts and require one exact owning module per child, no duplicate flat module, and complete typed result propagation. Check that a changed target must not overwrite historical progress evaluation; a missing child result yields incomplete. Compare same scoped request with different input order; canonical child result identities remain equivalent. No executable test or source migration is claimed.
