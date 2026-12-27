# compliance.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The trail of what was done, the check that nobody changed it, and reports about it.

| Rule | Where it is tested |
| --- | --- |
| The report and the check on changed events look at the whole trail, not only the newest 500 events | `the_report_sees_every_event_and_the_next_one_takes_the_next_place` |
| The warning about a person with more than 1,000 events can now appear; it never could while 500 were read | `the_report_sees_every_event_and_the_next_one_takes_the_next_place` |
| A new event takes the place after the newest one. After 500 events they all took place 500; those keep it, and are put in order by time | `the_report_sees_every_event_and_the_next_one_takes_the_next_place` |
| Materiality is worked out from a figure of the company and percentages the auditor chose; what was not sent is null and named. Until 2026-12-27 every company had 500,000 | `the_plan_works_from_the_figures_the_auditor_chose_and_the_prior_years_findings` |
| A rate or a score is exact, as text with two places. With no checks there is no rate | `a_monitored_set_of_checks_answers_its_rate` and `gdpr_scores_a_half_at_worst` |

**Contract:** TRUST5-006 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/src/compliance.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Retain Book-scoped event/version semantics and attach exact authorized frontier to derived lineage/integrity views.

## Boundary

Audit preserves evidence, reviews and opinions; source owners retain original facts and accounting effects.

## Failure

AuditFrontierIncomplete prevents complete continuity claim.

## Acceptance fixture TRUST5-006-A1

Missing event cannot be replaced by another Book event or count as verified history.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Reconciled implementation contract: Qualify version history read coverage

### Ownership

This file owns scoped version history observations and qualification labels for the existing reader.

### Does not own

This file does not own cryptographic primitives, evidence alteration, external opinions or source-record mutation.

### Invariants

Pinned version_history takes a Book-scoped list bounded to 500 before filtering both resource type and ID and sorting by version; its response lacks a completeness claim. Preserve existing view; a qualified candidate requires a documented scoped cutoff, explicitly verified terminal version, and independent completeness proof, not merely returned rows.

### Integration

~~~text
Audit Book scope, resource type, resource ID and original evidence cut
   ↓
Qualify version history read coverage
   ↓
Authorized audit version history reader
~~~

### Scalability

For qualified scans use scoped cursor and enforce explicit evidence budget; never promote capped legacy view.

### Determinism

Keep resource-type filter and source version ordering scoped; same-resource ID doesn't prove same type.

### Resource safety

Exclude unrelated evidence and return no private contents via diagnostics.

### Errors

IncompleteHistory or ScopeMismatch prevents certification without mutating old records.

### Serialization

Versioned resource type, ID, scope, recorded cutoff, returned versions and optional coverage proof.

### Testing

**Proposed; NotRun.** Original profile case ASX13: equal imported history counts with one unmapped opinion basis do not qualify cutover. Rev176 H: page 501 scoped records and show legacy output alone does not prove complete readback or terminal continuity; a known gap remains incomplete.


## Canonical future module surface reconciliation (NotRun)

Planned companion `rust/crates/domains/audit/src/compliance/mod.rs.md` is reconciled into this existing flat module companion; the pinned active source remains the sole module root. Exact planned child design contracts: `assessment/mod.rs.md`, `compliance_assessment.rs.md`, `compliance_context.rs.md`, `compliance_criteria.rs.md`, `compliance_evidence.rs.md`, `compliance_exception.rs.md`, `compliance_gap.rs.md`, `compliance_obligation_reference.rs.md`, `compliance_requirement.rs.md`, `compliance_status.rs.md`, `legacy/mod.rs.md`, `monitoring/mod.rs.md`. Expose the 12 planned compliance assessment interfaces, preserving distinction between configured design and observed operation. No nested root is created; no implementation or compatibility migration is performed.

### Preserved archived future design (NotRun)

### Ownership

This file owns the compliance module surface contract within Audit `compliance`. Planned target `src/compliance/mod.rs` appears in the [pinned master](../AUDIT-DESIGN.md) at source line 1681.

### Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

### Invariants

Separate design, implementation and operating effectiveness; an empty sample, expired control evidence or a rule label cannot prove conformance. Regulatory, Compliance and Security owners retain authoritative rules and permissions. Expose only the mapped child interfaces from this root: `assessment/`, `compliance_assessment.rs`, `compliance_context.rs`, `compliance_criteria.rs`, `compliance_evidence.rs`, `compliance_exception.rs`, `compliance_gap.rs`, `compliance_obligation_reference.rs`, `compliance_requirement.rs`, `compliance_status.rs`, `legacy/`, `monitoring/`. Importing them does not create an engagement or grant authority. Keep the [existing flat root](compliance.rs) active as the only root until a compatibility-tested atomic move. Existing public imports and wire responses must remain available.

### Integration

```text
qualified control requirements and sampled operating records
   ↓
compliance module surface
   ↓
recorded audit assessments
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

### Scalability

No semantic limit is imposed on eligible compliance module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

### Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

### Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

### Errors

Return `RequirementUnknown`, `TestNotRun`, `EvidenceExpired`, `AssessmentIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

### Serialization

Version `ControlId`, `RequirementRef`, `Scope`, `TestRef`, `EvidenceRefs`, `PolicyEdition`, `Conclusion`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

### Testing

Apply [G](../AUDIT-ACCEPTANCE-150.md#g) and check the compliance module surface invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.


### File-specific proposed acceptance (NotRun)

Toy approved control C1 with zero sampled operations; operating effectiveness remains NotRun, not pass. Existing legacy response retained.

Original acceptance trace: `rust/crates/domains/audit/AUDIT-ACCEPTANCE-150.md#g`.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/audit/src/compliance.rs` to the master-planned future façade `rust/crates/domains/audit/src/compliance/mod.rs` (master `rust/crates/domains/audit/AUDIT-DESIGN.md:1681`). The current flat module remains the single active implementation. Current source SHA-256: `a18e554ede352ece76e2763180a5e060bea3293972ff56c7ebefcd1c699feb1b`, predecessor design SHA-256: `728c5853411d6cf8776a0ca76451d03905f584e58fda4ce7dc33412f582daee9`. The current owner contract describes: This file owns scoped version history observations and qualification labels for the existing reader.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 9 of 9 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `compliance.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `AUDIT_EVENT` (L37), `VERSION_SNAPSHOT` (L40), `event_checksum` (L85), `state_checksum` (L90), `create_event` (L137), `list_events` (L183), `get_event` (L219), `create_version` (L229), `version_history` (L272), `lineage` (L291), `verify_chain` (L347), `verify_event` (L376), `plan_audit` (L418), `generate_audit_report` (L502), `analyse_trails` (L557), `monitor_compliance` (L596), `assess_sox` (L642), `assess_gdpr` (L667), `compliance_report` (L710), `analytics` (L802), `search` (L858).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
compliance flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`compliance_assessment.rs.md`](compliance/compliance_assessment.rs.md) (SHA-256 `22b45872751b4db9e0ae7d9623eace2da12e40cf4ffc022321151fa53ed47b7e`).
- [`compliance_context.rs.md`](compliance/compliance_context.rs.md) (SHA-256 `d0eb5fa4ea624448b5925574524de0048b3d80983a6da491cc13e490defe12b7`).
- [`compliance_requirement.rs.md`](compliance/compliance_requirement.rs.md) (SHA-256 `91eeb40a93ddbf54364b4eb24cfb5de35f858b42b8e1263751ac0ec41fad8c46`).
- [`compliance_criteria.rs.md`](compliance/compliance_criteria.rs.md) (SHA-256 `04f62fea8cc08763b99c875ca59f828d0f6c6fb1c13250d89cfa8153aabccec7`).
- [`compliance_obligation_reference.rs.md`](compliance/compliance_obligation_reference.rs.md) (SHA-256 `e00c0077d3c6a4e02958745818da26c2c415955cc301574467e5c75b1ad0db2f`).
- [`compliance_status.rs.md`](compliance/compliance_status.rs.md) (SHA-256 `a99661afd5a506c232319bdde7e71696299614306b613e976b1728fcd6d655fa`).
- [`compliance_evidence.rs.md`](compliance/compliance_evidence.rs.md) (SHA-256 `59a2d40ac7cbf96c62188e5b82417d9096669f443304278dfa1dec98c8f4e725`).
- [`compliance_exception.rs.md`](compliance/compliance_exception.rs.md) (SHA-256 `9a7b8b3dbe5002aa011a76800c1ce440fe38ec29e2044581eda720b8dd39ec6f`).
- [`compliance_gap.rs.md`](compliance/compliance_gap.rs.md) (SHA-256 `85a1cdd88c27fcd7922dc5548422e3f638a960694028be268a759571ca7c7eea`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-4405 (NotRun).** Compare the pinned `AUDIT_EVENT` declaration at source line 37 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `an_event_is_stamped_with_a_checksum_over_its_own_body`, `a_trail_is_appended_in_order_and_verifies_as_a_whole`, `a_tampered_body_no_longer_verifies`, `another_books_events_are_missing_rather_than_read`, `the_listing_narrows_and_pages`, `a_version_is_numbered_after_the_last_for_that_resource_id`, `lineage_follows_a_correlation_and_says_when_there_is_none`, `the_plan_works_from_the_shipped_base_and_the_prior_years_findings`, `the_report_names_its_opinion_and_its_emphasis`, `a_trail_is_analysed_for_its_actors`, `a_monitored_set_of_checks_answers_its_rate`, `sox_counts_untested_controls_as_passing`, `gdpr_scores_a_half_at_worst`, `the_compliance_report_is_derived_from_the_callers_events`, `the_summary_counts_types_resources_and_actors`, `a_search_reads_the_text_it_is_given` No source migration, build, or runtime acceptance was performed.
