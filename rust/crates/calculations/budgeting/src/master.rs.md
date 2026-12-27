# Master budget and placeholder sheet

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The budgets of a year in one answer. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| Sales, costs and profit from the units and the prices | `master_budget_full` |
| Stock, assets, equity and financing are the caller's; one that was not sent is null and named in `not_sent`. Until 2026-12-26 they were fixed figures | `figures_nobody_sent_are_named_and_not_made_up` |
| Sales, costs and overheads are needed, since 2026-12-27; they were read as zero | `figures_nobody_sent_are_named_and_not_made_up` |

Pinned source: [rust/crates/calculations/budgeting/src/master.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/budgeting/src/master.rs). Git blob `d13b578b8cee4db3d8bda6397d40d94e48edf215`.

**Observed at the pin.** prepare_master_budget derives sales from sold units and cost from production units; balance sheet has fixed placeholders; JSON adapter defaults missing numeric values to zero.

**Implementation and preservation contract.** Retain legacy response with explicitly labelled placeholder evidence, not a calculated or posted balance sheet. Qualified statements need their own source basis.

**Acceptance and floor.** Pinned sales500000 materials126000 labour84000 overhead81500 profit128500; assets1000000 and equity600000 remain legacy placeholders.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Master compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of master. The pinned source anchor is `rust/crates/calculations/budgeting/src/master.rs`, line 10. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. prepare_master_budget derives sales from sold units and cost from production units; balance sheet has fixed placeholders; JSON adapter defaults missing numeric values to zero. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Master compatibility and qualified results
   ↓
Scoped master compatibility harness and independently qualified result reader
~~~

### Scalability

No semantic limit is imposed on valid inputs. Process exact values according to an explicit work budget; surface incomplete scope without hiding rows.

### Determinism

Use versioned input, exact units, deterministic ordering and an explicit legacy-versus-qualified policy. Use the caller-supplied cutoff and preserve exact decimals.

### Resource safety

Use safe Rust and bounded memory. Run only synthetic compatibility fixtures; do not dispatch external orders or modify independently owned records.

### Errors

Keep absent basis, unsupported unit, qualified exact zero and source unavailability distinct; retain the original compatibility outcome.

### Serialization

Keep the existing supported wire shape; qualify scope, owner provenance and exact units independently from the legacy projection.

### Testing

**Proposed; NotRun.** Pin this synthetic compatibility case: Pinned sales500000 materials126000 labour84000 overhead81500 profit128500; assets1000000 and equity600000 remain legacy placeholders. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
