# Prioritized zero-based budget model

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Requests for money, paid in order of importance while there is any left. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| What must be paid comes first, and a request that does not fit is passed over | `mandatory_first` |
| The coverage counts requests, not money | `mandatory_first` |

Pinned source: [rust/crates/calculations/budgeting/src/zero_based.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/budgeting/src/zero_based.rs). Git blob `d1868a348a61ce4667c8369cf9d2aba20bd97326`.

**Observed at the pin.** prepare_zero_based_budget ranks mandatory100 and discretionary50, distributes remaining budget and reports item coverage; JSON defaults absent amount zero, mandatory false.

**Implementation and preservation contract.** Keep ranking and empty guard; modeled funded_amount not appropriation or transfer.

**Acceptance and floor.** Pinned B before A, A600, C unfunded, requested2300 and coverage two-thirds; empty requested/coverage zero.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Zero based compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of zero based. The pinned source anchor is `rust/crates/calculations/budgeting/src/zero_based.rs`, line 11. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. prepare_zero_based_budget ranks mandatory100 and discretionary50, distributes remaining budget and reports item coverage; JSON defaults absent amount zero, mandatory false. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Zero based compatibility and qualified results
   ↓
Scoped zero based compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Pinned B before A, A600, C unfunded, requested2300 and coverage two-thirds; empty requested/coverage zero. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
