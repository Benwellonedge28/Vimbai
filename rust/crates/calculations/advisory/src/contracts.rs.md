# Construction contract advisory

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Building contracts, by IFRS 15. Address `construction-contracts-analyze`.

| Rule | Where it is tested |
| --- | --- |
| Revenue follows the costs, and an expected loss is set aside whole | `revenue_follows_the_costs_and_a_loss_is_set_aside_whole` |
| Without `estimated_total_costs` there is no progress and no profit. It was taken as finished before | `without_an_estimate_there_is_no_progress_and_no_profit` |
| An estimate below what was spent is refused | `an_estimate_below_what_was_spent_is_refused` |

Pinned source: [rust/crates/calculations/advisory/src/contracts.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/advisory/src/contracts.rs). Git blob `7cdf42262de177c0a56c18522090342516c9bec8`.

**Observed at the pin.** analyze_construction_contracts calculates incurred over estimated completion, defaults missing estimate to costs incurred, multiplies value by progress, floors recognized profit and provisions absolute expected loss.

**Implementation and preservation contract.** Keep fallback but do not qualify default 100 percent as independent progress evidence, revenue recognition or journal authority.

**Acceptance and floor.** Positive incurred with omitted versus explicit estimate; loss case gets zero recognized profit and positive loss provision candidate.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Reconciled implementation contract: Contracts calculation evidence contract

### Ownership

This file owns file-scoped calculation evidence at fn analyze_construction_contracts only.

### Does not own

This file does not own authority over approved treatment, posting, settlement, verification of source facts, or live action.

### Invariants

The qualified lane requires approved total cost, eligible actual costs, selected progress method and disclosure of exclusions. Do not interpret an omitted estimate as completion or use a cost forecast as recognized revenue. An expected loss remains a candidate for Accounting review. Source observation: The pinned construction calculator defaults estimated total cost to costs incurred when omitted and exposes revenue to date as an analytical result. The calculation returns evidence, not a journal, payment or approval.

### Integration

~~~text
Typed financial inputs with named scope, units and method revision
   ↓
Contracts calculation evidence contract
   ↓
Owning reader evaluating the result at its declared cut
~~~

### Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

### Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

### Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

### Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

### Serialization

Protected representation: Version exact costs, contract cut, measured completion evidence, denominator and rendering rules. Preserve advisory outputs as non-authoritative. Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

### Testing

**Proposed; NotRun.** PRJ02 (NotRun). Shared acceptance source: Work reported 40% complete with unverified labor or material facts. Expected: Operational progress remains visible; no qualified cost or revenue recognition.. At fn analyze_construction_contracts verify the file-specific rule and preserve the prior result when its inputs are unqualified.
