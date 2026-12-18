# Annual report checklist compatibility

Pinned source: [rust/crates/calculations/reporting/src/annual.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reporting/src/annual.rs). Git blob `39ab84c48f379dfe73038054a694714a259632ae`.

**Observed at the pin.** prepare_annual_report calculates section completion and regulatory/deadline metadata; pending sections control ready state and non-unqualified opinion is only a note.

**Implementation and preservation contract.** Preserve compatibility status but require independent opinion and applicable filing decision before qualifying readiness.

**Acceptance and floor.** All sections completed plus non-unqualified opinion retains note distinct from pending-section case; no file submitted.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Batch 104 readiness rider: Distinguish assembled annual packet from release authorization

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `39ab84c48f379dfe73038054a694714a259632ae`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Reporting assembles; Accounting supplies authorization; external authorities own acknowledgments.

**Typed input and preconditions:** ReportRevision, RequiredSectionSet at policy revision, SectionDigests, DecisionScope and AuditEvidenceRef.

**Required result:** Derive completeness from exact expected IDs and all evidence bound to revision. Audit opinion remains its own typed fact; filing is a separate external outcome.

**Failure/no-effect boundary:** An assembled view, a deadline string or attached opinion cannot grant approval or prove a filing. Keep pinned behavior for compatibility views.

**Acceptance cases (NotRun):**

- B104-04-A: A required note is missing: assembly can produce a draft but the release predicate fails.
- B104-04-B: An opinion bound to previous revision cannot authorize a replacement publication, even if display periods coincide.
