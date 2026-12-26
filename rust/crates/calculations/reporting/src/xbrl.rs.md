# XBRL fact envelope

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The figures of a filing in the XBRL form, for the statements and for tax. The values are exact decimals, written as text.

| Rule | Where it is tested |
| --- | --- |
| A value keeps every digit, and one that cannot be read is refused. Before 2026-12-26 a value sent as text was filed as 0 | `a_value_sent_as_text_is_filed_whole_and_an_unreadable_one_is_refused` |
| Five figures have to be there; a missing one is named | `missing_concepts_are_listed_in_the_required_order` |
| A value that was not sent at all is refused. It was filed as 0.00 before | `a_value_sent_as_text_is_filed_whole_and_an_unreadable_one_is_refused` |
| A concept given twice counts once, and the time it was made is the one the caller sent | `a_concept_given_twice_still_counts_once_for_presence`, `generated_at_is_echoed_only_when_supplied` |

Address `xbrl-reporting-generate`. In `tax_reporting` a value cannot be left out.

Pinned source: [rust/crates/calculations/reporting/src/xbrl.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reporting/src/xbrl.rs). Git blob `999902d9ac57aa4c7c71e5481e79cda48c35aea4`.

**Observed at the pin.** generate makes fact list and filing metadata; missing_concepts checks five names only, not balance, signs, duplicates or taxonomy reference; caller supplies stamps.

**Implementation and preservation contract.** Keep envelope contract and never imply instance rendering, validation or submission. Preserve exact list/ordering semantics in existing route.

**Acceptance and floor.** Five required concepts satisfy presence; duplicate or unbalanced information is not verified by that result; generated_at echoed only when supplied.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Batch 104 readiness rider: Qualify facts by context rather than concept name alone

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `999902d9ac57aa4c7c71e5481e79cda48c35aea4`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Reporting owns transport; taxonomy provider and Accounting supply approved mappings and qualified facts.

**Typed input and preconditions:** TaxonomyReleaseId, entity, context period and dimensions, Unit, ConceptId, exact value, precision rule and source lineage.

**Required result:** Treat concept plus complete context plus unit as fact identity. Duplicate identical facts may be coalesced only with lineage; differing values for same key are conflict. Validate required facts against context and taxonomy before publishing.

**Failure/no-effect boundary:** Pinned generate uses as_f64 and missing values can become zero; name presence is not context validity or transport compliance. Refuse to qualify unsupported taxonomy.

**Acceptance cases (NotRun):**

- B104-06-A: Two Revenue facts for one entity in separate valid periods both survive, with source IDs.
- B104-06-B: Two Revenue facts 10 and 11 for same context and unit prevent qualification even if legacy required name check passes.


## Xbrl compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of xbrl. The pinned source anchor is `rust/crates/calculations/reporting/src/xbrl.rs`, line 13. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. generate makes fact list and filing metadata; missing_concepts checks five names only, not balance, signs, duplicates or taxonomy reference; caller supplies stamps. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Xbrl compatibility and qualified results
   ↓
Scoped xbrl compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Five required concepts satisfy presence; duplicate or unbalanced information is not verified by that result; generated_at echoed only when supplied. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
