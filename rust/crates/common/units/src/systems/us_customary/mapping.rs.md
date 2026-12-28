# systems/us_customary/mapping.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. See `systems/system_mapping.rs.md`.

# Ownership

This file owns **mapping** for `units/systems/us_customary`. Planned target `src/systems/us_customary/mapping.rs` appears in the [pinned design](../../../UNITS-DESIGN.md) at source line 487; no existing source is replaced.


Exact planned placement: [pinned master](../../../UNITS-DESIGN.md) at source line 487; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Common Money, costing, inventory balances, accounting recognition, posting or standards publication.

# Invariants

Resolve unit definitions through an explicitly selected measurement system and edition. Equal printed names across systems are not unit equivalence. Keep mapping candidates stable under input permutation; absence and equally qualified candidates must be distinguishable.

Reconciliation rule: US customary mapping is selected only from its declared edition, not similar display symbols.

# Integration

```text
versioned unit registry or legacy inputs
   ↓
mapping
   ↓
unit and alias resolvers
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid mapping inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific acceptance (NotRun): A fixture has identical unit labels in two systems; query explicit US record and verify system-specific identity.

Apply [U1](../../../ACCEPTANCE-148.md#u1) once implemented. Assert mapping behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
