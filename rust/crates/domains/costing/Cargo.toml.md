# File companion: Cargo.toml

**Exact source:** [rust/crates/domains/costing/Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/Cargo.toml)

**Git blob:** `cca0a84bb4cfc6b047f6d45813a47f7e88d55f9d` · 631 bytes · mode `100644`

**Profile and scope:** Rust manifest. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Exact calculation owner dependency

### Ownership

This file owns the dependency on the existing pure Cost Accounting calculation owner.

### Does not own

This file does not own policy approval, source capture or journal effects.

### Invariants

Tag legacy float results separately; qualify replacement behavior only with complete parity for exact value, unit and definedness.

### Integration

~~~text
scoped costing input and basis edition
   ↓
Costing calculation edge
   ↓
domain cost projections
~~~

### Scalability

Batch stable cases in bounded slices; partial results do not establish parity.

### Determinism

Freeze the calculation dependency, units and rounding convention.

### Resource safety

Refuse incompatible units and unverified approximation without changing legacy response semantics.

### Errors

CalculationParityMismatch; UnitMismatch; UndefinedBasis.

### Serialization

Distinguish exact value, unit, definedness, owner basis and legacy display value.

### Testing

Proposed; NotRun. Check a zero-weight calculation against the exact owner. Its undefined result cannot become a numeric zero or a qualified float-only approximation.

Provenance: pinned owner source, line 12; original design case `rust/crates/domains/costing/COSTING-ACCEPTANCE-149.md#X`.
