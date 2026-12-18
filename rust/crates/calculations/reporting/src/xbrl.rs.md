# XBRL fact envelope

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
