# engagement.rs

**Contract:** TRUST5-007 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/src/engagement.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Preserve Book-scoped engagement and findings at current boundary; bind mutation revisions and projected opinions to exact checked finding versions.

## Boundary

Audit preserves evidence, reviews and opinions; source owners retain original facts and accounting effects.

## Failure

EngagementRevisionConflict has no overwrite.

## Acceptance fixture TRUST5-007-A1

Two changes race from same revision: one accepted, winner’s finding remains.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Review independence at engagement closure

### Ownership

This file owns closure admission for a pinned engagement and reviewer decision.

### Does not own

This file does not own deciding Book grants, financial posting or Security evidence production.

### Invariants

Legacy move accepts listed completed status. Qualified closure binds the exact frozen finding/evidence revision and eligible independent reviewer. A performer cannot satisfy an independent review via another role label; a changed scope or evidence edition requires fresh eligibility and review. Preserve historical completion label without treating it as qualified closure.

### Integration

~~~text
Engagement evidence cut and independent approved review
   ↓
Review independence at engagement closure
   ↓
Assurance publication and oversight
~~~

### Scalability

Close from complete required procedure and reviewer index, not just listed findings.

### Determinism

Freeze engagement, reviewer/performer role identities, edition and reviews; refresh decision authority at closure.

### Resource safety

Use scoped current eligibility and immutable audit history; do not expose inaccessible evidence to a reviewer.

### Errors

ReviewMissing, ReviewerNotIndependent, EvidenceChanged.

### Serialization

Engagement/cut ID, scope edition, review actor and status, original transition result.

### Testing

**Proposed; NotRun.** Performer cannot sign own procedure. Separate eligible reviewer can approve original edition; changing a finding then invalidates that sign-off for the successor.


## Canonical future module surface reconciliation (NotRun)

Planned companion `rust/crates/domains/audit/src/engagement/mod.rs.md` is reconciled into this existing flat module companion; the pinned active source remains the sole module root. Exact planned child design contracts: `engagement.rs.md`, `engagement_budget.rs.md`, `engagement_definition.rs.md`, `engagement_letter.rs.md`, `engagement_objective.rs.md`, `engagement_period.rs.md`, `engagement_registry.rs.md`, `engagement_scope.rs.md`, `engagement_status.rs.md`, `engagement_team.rs.md`, `engagement_terms.rs.md`, `engagement_type.rs.md`, `engagement_version.rs.md`, `legacy/mod.rs.md`, `lifecycle/mod.rs.md`, `participants/mod.rs.md`. Expose the 16 planned engagement interfaces with immutable prior scope and separately qualified changes. No nested root is created; no implementation or compatibility migration is performed.

### Preserved archived future design (NotRun)

### Ownership

This file owns the engagement module surface contract within Audit `engagement`. Planned target `src/engagement/mod.rs` appears in the [pinned master](../AUDIT-DESIGN.md) at source line 612.

### Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

### Invariants

Pin engagement scope, objective, methods and authority before work starts. A caller-provided status or date cannot substitute for a qualified transition or authoritative recording time; changes preserve prior scope and outputs. Expose only the mapped child interfaces from this root: `engagement.rs`, `engagement_budget.rs`, `engagement_definition.rs`, `engagement_letter.rs`, `engagement_objective.rs`, `engagement_period.rs`, `engagement_registry.rs`, `engagement_scope.rs`, `engagement_status.rs`, `engagement_team.rs`, `engagement_terms.rs`, `engagement_type.rs`, `engagement_version.rs`, `legacy/`, `lifecycle/`, `participants/`. Importing them does not create an engagement or grant authority. Keep the [existing flat root](engagement.rs) active as the only root until a compatibility-tested atomic move. Existing public imports and wire responses must remain available.

### Integration

```text
approved engagement mandate and scoped references
   ↓
engagement module surface
   ↓
approved engagement work programme
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

### Scalability

No semantic limit is imposed on eligible engagement module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

### Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

### Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

### Errors

Return `ScopeMismatch`, `TransitionDenied`, `CriteriaUnavailable`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

### Serialization

Version `EngagementId`, `BookScope`, `Revision`, `CriteriaRef`, `EffectivePeriod`, `ApprovalRef`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

### Testing

Apply [A](../AUDIT-ACCEPTANCE-150.md#a) and check the engagement module surface invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.


### File-specific proposed acceptance (NotRun)

Toy engagement E1 scope revision 1 is approved; unconfirmed revision 2 request arrives. Keep revision 1 authoritative and revision 2 pending without creating another engagement.

Original acceptance trace: `rust/crates/domains/audit/AUDIT-ACCEPTANCE-150.md#a`.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/audit/src/engagement.rs` to the master-planned future façade `rust/crates/domains/audit/src/engagement/mod.rs` (master `rust/crates/domains/audit/AUDIT-DESIGN.md:612`). The current flat module remains the single active implementation. Current source SHA-256: `8f160f6bab55270e3676a6a1f531c4d5fa9d4e78dfbc5d297591b116a6d7e1ec`, predecessor design SHA-256: `c6cbf49e899a35e684b5c3ba57c8643088ecca4d258870e0cf42c25ad357b570`. The current owner contract describes: This file owns closure admission for a pinned engagement and reviewer decision.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 13 of 13 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `engagement.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `STATES` (L27), `AUDIT_TYPES` (L30), `SEVERITIES` (L33), `audit_types` (L68), `create_engagement` (L76), `list_engagements` (L127), `move_engagement` (L152), `add_finding` (L184), `remediate_finding` (L238), `audit_report` (L267).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
engagement flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`engagement.rs.md`](engagement/engagement.rs.md) (SHA-256 `402ade6fd02142a46933188095441bc01ca4d267e6b4eaefe8febebff7bba0a8`).
- [`engagement_definition.rs.md`](engagement/engagement_definition.rs.md) (SHA-256 `ee1fb815d167f17ea14160aaa722a93b902ca45f94b7f46a5d11e99cf3940007`).
- [`engagement_type.rs.md`](engagement/engagement_type.rs.md) (SHA-256 `a26a03017c8b33b2a11f184968fcfb50101e43bc590b4f0351d326e7a438fea2`).
- [`engagement_registry.rs.md`](engagement/engagement_registry.rs.md) (SHA-256 `91449ca00ebac952397202da3004e745b1b00a9463fbead69981cfb35af63daf`).
- [`engagement_version.rs.md`](engagement/engagement_version.rs.md) (SHA-256 `8b05a38b87dcfbce0be59d4a2acde0be6bcfd04c5ad036f5409b1b5b1f345c8e`).
- [`engagement_terms.rs.md`](engagement/engagement_terms.rs.md) (SHA-256 `140e7f1e35bcc25645dea76d0739e3502dedf8912813371065f0e3eb9f4aa247`).
- [`engagement_letter.rs.md`](engagement/engagement_letter.rs.md) (SHA-256 `900cb9afaaa7fcf994b8e4103f1079bd2e4e04b3a3960a338c53dea3c0b772cf`).
- [`engagement_objective.rs.md`](engagement/engagement_objective.rs.md) (SHA-256 `6a5160c019f75360deb387000ebdeebae62dc7064fa9fa489e760a7d98785ba4`).
- [`engagement_scope.rs.md`](engagement/engagement_scope.rs.md) (SHA-256 `bfa43b371875e60b50fc23a2dc61ec630a608671c5d7998f53d0829b7ed01716`).
- [`engagement_period.rs.md`](engagement/engagement_period.rs.md) (SHA-256 `d8213297586e8bcc2d70ae017f62b6244283518f435beccd133936d02856fe4f`).
- [`engagement_budget.rs.md`](engagement/engagement_budget.rs.md) (SHA-256 `9735a4eaff8517ca6ab7376e0f834ef3ecaddcb7f96bb8bb6a153d5cfd251ea5`).
- [`engagement_team.rs.md`](engagement/engagement_team.rs.md) (SHA-256 `3cef8feb80879be24b5abdd4ab22e024c040902f6ef515a3b6da453ca58e8b97`).
- [`engagement_status.rs.md`](engagement/engagement_status.rs.md) (SHA-256 `d3c851c1f99bd12f5afff825c80699e84e1aa8ebd625b3a4988dd12c542f4345`).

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

**Proposed EXT142-FACADE-4406 (NotRun).** Compare the pinned `STATES` declaration at source line 27 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `an_engagement_starts_planned_with_no_findings`, `a_family_that_is_not_one_of_the_four_is_refused`, `a_summary_only_takes_when_the_engagement_is_completed`, `a_state_that_is_not_one_of_the_four_is_refused`, `a_finding_defaults_to_medium_and_is_answered_by_its_id`, `a_finding_is_remediated_by_its_own_id`, `the_report_counts_the_four_severities_but_totals_every_finding`, `the_listing_narrows_by_state_and_family`, `the_families_are_named_by_the_service` No source migration, build, or runtime acceptance was performed.
