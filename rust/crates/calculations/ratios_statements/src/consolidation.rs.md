# Consolidation, eliminations and goodwill models

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

This path only passes on `vimbai_group_accounting`, where consolidation is described and tested: [consolidation](../../group_accounting/src/consolidation.rs.md) and [its breakdowns](../../group_accounting/src/consolidation_views.rs.md). A second copy with made-up figures was here until 2026-12-26. Nothing used it, and all five of its calculations are in the one place.

Pinned source: [rust/crates/calculations/ratios_statements/src/consolidation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/consolidation.rs). Git blob `c0e7e953d78f6bd68315d05da4b080478d8d5187`.

**Observed at the pin.** Uses fixed parent inputs; weights subsidiary revenue/profit but not assets/liabilities; deducts intercompany sales, average NCI percentage differs from dedicated NCI; fixed goodwill inputs and floor.

**Implementation and preservation contract.** Preserve separate legacy formulas with explicit synthetic assumptions, not authoritative group, acquisition or ledger evidence.

**Acceptance and floor.** Unequal subsidiary shares distinguish average versus individual NCI; ownership changes revenue but not assets; unmatched categories and negative goodwill separate.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Bind ownership and currency to group cut

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `c0e7e953d78f6bd68315d05da4b080478d8d5187`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting approves ownership, eliminations and policy; Calculations validates typed handoff.

**Typed input and preconditions:** GroupScope, SubsidiaryFact set, ownership revision, elimination evidence, SnapshotCut and optional FX revision.

**Required result:** Require matched subject and cut, exact fractions between zero and one inclusive, and explicit functional-to-presentation quote when currencies differ. Produce qualified ordered inputs, not a consolidated journal.

**Failure/no-effect boundary:** Synthetic parent values, missing quote, missing ownership or inconsistent cut return separate failures.

**Acceptance cases (NotRun):**

- B103-12-A: Ownership update after cut leaves previous fraction on the frozen result.
- B103-12-B: Parent USD and subsidiary EUR with the same nominal number still fail if FX evidence is missing.


## Consolidation compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of consolidation. The pinned source anchor is `rust/crates/calculations/ratios_statements/src/consolidation.rs`, line 9. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. Uses fixed parent inputs; weights subsidiary revenue/profit but not assets/liabilities; deducts intercompany sales, average NCI percentage differs from dedicated NCI; fixed goodwill inputs and floor. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Consolidation compatibility and qualified results
   ↓
Scoped consolidation compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Unequal subsidiary shares distinguish average versus individual NCI; ownership changes revenue but not assets; unmatched categories and negative goodwill separate. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
