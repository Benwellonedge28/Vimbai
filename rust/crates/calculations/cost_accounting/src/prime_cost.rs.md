# Prime cost and direct item categories

Pinned source: [rust/crates/calculations/cost_accounting/src/prime_cost.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/prime_cost.rs). Git blob `c0dd99a0f1d3be843b3b771c0a55d4e460d51ca5`.

**Observed at the pin.** prime_cost sums material labour expense; prime_cost_from_items groups only direct_material, direct_labor and direct_expense.

**Implementation and preservation contract.** Preserve category keys and f64 presentation and guard. No Ledger or Inventory authority.

**Acceptance and floor.** Amounts10/20/5 yield35 and unrelated item excluded; zero unit count case.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Prime cost legacy behavior and qualified evidence

### Ownership

This file owns the prime cost interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/prime_cost.rs`, line 19. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. prime_cost sums material labour expense; prime_cost_from_items groups only direct_material, direct_labor and direct_expense. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Prime cost legacy behavior and qualified evidence
   ↓
Prime cost result reader and synthetic compatibility harness
~~~

### Scalability

No semantic limit is imposed on scoped rows. Return capacity or incomplete state rather than silently truncate.

### Determinism

Freeze input edition, identity, applicable units and deterministic ordering at the owner boundary.

### Resource safety

Use safe Rust and bounded work; preserve prior authoritative records on error, stop or unavailable dependencies.

### Errors

Distinguish missing evidence, incompatible inputs, incomplete coverage and dependency unavailable.

### Serialization

Retain the current wire shape for compatibility; keep qualification and provenance explicit and distinguish missing from verified zero.

### Testing

**Proposed; NotRun.** Amounts10/20/5 yield35 and unrelated item excluded; zero unit count case. Verify legacy compatibility separately and do not report an effect absent owner evidence.
