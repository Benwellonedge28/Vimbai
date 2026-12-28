# Caller-scoped centre analysis

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Address `cost-centre-summary-generate`.

| Rule | Where it is tested |
| --- | --- |
| Only the costs of this centre in this period; a kind with another name counts as overhead and is named | `only_this_centre_in_this_period` |

Making and finding a centre only copied fields, and nothing used it. The parts of a business are kept in `rust/crates/domains/accounting/src/departments.rs`.

Pinned source: [rust/crates/calculations/cost_accounting/src/cost_centre.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/cost_centre.rs). Git blob `93b48e5f858f92a00c550d65fb061689cbc0306d`.

**Observed at the pin.** create_cost_centre starts requisitions at zero; find_centre searches supplied records; generate_summary separates direct/indirect/overhead and total can include other admitted categories.

**Implementation and preservation contract.** No global registry or actual cost ownership; retain total-vs-subtotal distinction.

**Acceptance and floor.** Pinned direct100 indirect50 overhead30 total205; unknown centre distinct from existing identifier.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Cost centre compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of cost centre. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/cost_centre.rs`, line 8. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. create_cost_centre starts requisitions at zero; find_centre searches supplied records; generate_summary separates direct/indirect/overhead and total can include other admitted categories. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Cost centre compatibility and qualified results
   ↓
Scoped cost centre compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Pinned direct100 indirect50 overhead30 total205; unknown centre distinct from existing identifier. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
