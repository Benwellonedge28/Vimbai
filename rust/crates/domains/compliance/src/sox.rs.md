# sox.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The limits of a tenth and a fifth of the sample are compared in whole numbers, so exactly a tenth fails and exactly a fifth is not severe.

**Contract:** TRUST10-033 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/compliance/src/sox.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Where configured, separate control design from independently observed operating effectiveness and pin exact review cut.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

OperatingEffectivenessUnproven blocks verified audit claim. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-033-A1

Approved policy without execution evidence establishes design only. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Zero-sample control result is NotRun

### Ownership

This file owns design-versus-operation verdict and remediation retest linkage.

### Does not own

This file does not own account penalties, external filings or management execution of remedial actions.

### Invariants

Legacy verdict can pass for zero exceptions and zero samples; keep legacy projection. Qualified operation result requires nonempty eligible exercised evidence over the approved period and versioned rule. Management-declared remediated is not independently retested; a not-run or failed retest keeps the deficiency open.

### Integration

~~~text
Approved control design and independently exercised sample
   ↓
Zero-sample control result is NotRun
   ↓
Control owners and audit readers
~~~

### Scalability

Report planned, completed, excluded and unevidenced sample counts independently.

### Determinism

Freeze test scope, method version, tested cut and explicit threshold relation.

### Resource safety

Reject mismatched count denominators, protect sample identities, preserve earlier finding versions.

### Errors

NotRun, EvidenceIncomplete, RetestFailed.

### Serialization

Control/edition, period, planned and exercised counts, exceptions, approved thresholds, optional verdict.

### Testing

**Proposed; NotRun.** Approved design and zero sampled operations is NotRun. A failed independent retest after a management status change keeps the issue open.


## Canonical future module surface reconciliation (NotRun)

Planned companion `rust/crates/domains/compliance/src/sox/mod.rs.md` is reconciled into this existing flat module companion; the pinned active source remains the sole module root. Exact planned child design contracts: `assessment/mod.rs.md`, `internal_control/mod.rs.md`, `it_general_controls/mod.rs.md`, `reporting/mod.rs.md`, `sox_applicability.rs.md`, `sox_profile.rs.md`, `sox_requirement_mapping.rs.md`. Expose seven planned control metadata interfaces; configured design and independently observed operating effectiveness remain distinct. No nested root is created; no implementation or compatibility migration is performed.

### Preserved archived future design (NotRun)

### Ownership

This file owns the sox module surface contract for Compliance `sox`. The planned target `src/sox/mod.rs` appears in the [pinned master](../COMPLIANCE-DESIGN.md) at source line 960.

### Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

### Invariants

Design, present implementation and observed operating effectiveness are separate. Empty/unknown test is not a pass. Use approved method and bounded typed rule evaluation; no arbitrary execution or offensive testing. Audit retains assurance ownership. Expose mapped local interfaces: `assessment/`, `internal_control/`, `it_general_controls/`, `reporting/`, `sox_applicability.rs`, `sox_profile.rs`, `sox_requirement_mapping.rs`. Importing them does not activate policy or perform an external action. Keep the [existing flat module](sox.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved control requirements and qualified observed tests
   ↓
sox module surface
   ↓
reviewable control conclusions
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

### Scalability

No semantic limit is imposed on eligible sox module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `NotRun`, `SampleUnqualified`, `CriteriaUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `ControlId`, `Scope`, `ApprovedMethod`, `ControlRevision`, `PopulationRef`, `SampleCount`, `ObservedEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [L](../COMPLIANCE-ACCEPTANCE-162.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


### File-specific proposed acceptance (NotRun)

Toy control C2 carries configured method and no eligible observed operations; retain NotRun even if configured threshold marked pass.

Original acceptance trace: `rust/crates/domains/compliance/COMPLIANCE-ACCEPTANCE-162.md#l`.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/compliance/src/sox.rs` to the master-planned future façade `rust/crates/domains/compliance/src/sox/mod.rs` (master `rust/crates/domains/compliance/COMPLIANCE-DESIGN.md:960`). The current flat module remains the single active implementation. Current source SHA-256: `3745e3b7388a8d1ac686d58156a3dd1ac1a81fe39329bc7e488403b97ed6e25e`, predecessor design SHA-256: `60fb22ed0654ba9f068af765a3db9bfbb3a323f0ba434b70e514ae49e6f085f9`. The current owner contract describes: Where configured, separate control design from independently observed operating effectiveness and pin exact review cut.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 3 of 3 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `sox.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `verdict` (L93), `severity_for` (L105), `create_control` (L135), `list_controls` (L170), `test_control` (L188), `list_tests` (L239), `create_deficiency` (L250), `list_deficiencies` (L281), `update_deficiency` (L295), `sox_dashboard` (L324), `is_active` (L352).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
sox flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`sox_profile.rs.md`](sox/sox_profile.rs.md) (SHA-256 `aae43148943c5a094f972369895185bc5d2c43c4c6cd76a4ee5e2cc67b17e1b7`).
- [`sox_applicability.rs.md`](sox/sox_applicability.rs.md) (SHA-256 `474bac90145c09ceb3a2504133075d737cf9ae00c30c94708848ae247ddafb69`).
- [`sox_requirement_mapping.rs.md`](sox/sox_requirement_mapping.rs.md) (SHA-256 `28ba5f35ed3041e7798802c2d99397756031fa9b38588a2018920b1c601a77b5`).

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

**Proposed EXT142-FACADE-4992 (NotRun).** Compare the pinned `verdict` declaration at source line 93 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_control_is_active_at_medium_risk_and_keeps_the_reference_it_was_given`, `the_verdict_is_derived_and_a_tenth_exactly_fails`, `a_severity_is_earned_by_how_much_of_the_sample_failed`, `a_failing_test_raises_its_own_deficiency`, `a_passing_test_raises_nothing`, `a_test_needs_a_control_that_exists_and_is_mine`, `a_deficiency_states_one_of_three_severities`, `remediating_stamps_the_date_and_keeps_the_plan_unless_a_new_one_is_stated`, `the_dashboard_counts_a_material_weakness_until_it_is_remediated`, `the_controls_listing_narrows_by_process_and_status` No source migration, build, or runtime acceptance was performed.
