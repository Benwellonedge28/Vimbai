# Job cost and exact settlement arithmetic

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What a job leaves over. `vimbai_service_costing` uses it when a cost is added to a saved job.

| Rule | Where it is tested |
| --- | --- |
| The contract less what it cost, and the part of the contract that is | `the_contract_less_what_it_cost` |
| A contract below 1 has its own margin | `a_small_contract_has_its_own_margin` |
| Without a contract value the margin is null | `without_a_contract_there_is_no_margin` |

Adding a cost to a job that is not saved had no address, and is only in `rust/crates/domains/costing/src/job_costing.rs` now.

Pinned source: [rust/crates/calculations/cost_accounting/src/job_costing.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/job_costing.rs). Git blob `feacf11e009cc1b13e17f484e06e9bb10bd36eb0`.

**Observed at the pin.** add_cost clones and updates selected component; rollup delegates to settle which derives exact Money profit and zero-contract margin fallback.

**Implementation and preservation contract.** Keep legacy wrappers versus exact path distinct, no persisted job or journal effect.

**Acceptance and floor.** 1000+500+300+200=2000, contract5000 profit3000; zero contract and high precision fractions.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Job costing compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of job costing. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/job_costing.rs`, line 10. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. add_cost clones and updates selected component; rollup delegates to settle which derives exact Money profit and zero-contract margin fallback. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Job costing compatibility and qualified results
   ↓
Scoped job costing compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: 1000+500+300+200=2000, contract5000 profit3000; zero contract and high precision fractions. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
