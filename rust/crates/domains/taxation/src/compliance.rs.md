# compliance.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| The score is hundredths with two places as text. A company with no obligations recorded has no score; it used to be 100 | `a_company_with_nothing_recorded_has_no_score` |

**Contract:** TRUST8-117 · **Owner lane:** Taxation · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/src/compliance.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Evaluate scoped evidence against explicitly declared edition, distinguish prepared from acknowledged filing, no assumed submission.

## Boundary and compatibility

Taxation owns scoped evidence and configured assessment profile. Calculations supply qualified math and Accounting interprets results. No filing occurs in this design package. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

FilingReceiptUnavailable remains prepared. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-117-A1

A local readiness pass with absent official acknowledgment does not imply filing. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Coverage-qualified compliance summaries

### Ownership

This file owns coverage, status projection and reproducible summary basis.

### Does not own

This file does not own tax filing, judging legal compliance with missing data, or payroll/ledger effects.

### Invariants

Legacy summary returns 100 for no rows. A qualified empty population requires a current register snapshot, exact scoped period and explicit certified denominator of zero; report NoObligations without a percentage. No snapshot, incomplete pages or suppressed rows must not imply compliant. Only qualified status evidence may count in the numerator.

### Integration

~~~text
Scoped obligation register snapshot
   ↓
Coverage-qualified compliance summaries
   ↓
Compliance dashboard and authorized audit
~~~

### Scalability

Use paged coverage counters fixed to one snapshot; incomplete pages stay partial.

### Determinism

Pin denominator source and as-of date; calculate score only with a known nonzero denominator.

### Resource safety

Reject stale links and avoid disclosure of inaccessible obligation counts.

### Errors

CoverageUnknown, PartialCoverage and EmptyQualifiedPopulation are distinct.

### Serialization

Snapshot/revision, scope/period, authorized numerator/denominator and optional score.

### Testing

**Proposed; NotRun.** No snapshot gives CoverageUnknown; a known empty snapshot gives NoObligations; authorized three of four qualified obligations give 75%, not a perfect score when one page is missing.


---

## Candidate 112: planned canonical flat-root migration design

# Ownership

This file owns the compliance module surface contract for Taxation `compliance`. The planned target `src/compliance/mod.rs` appears in the [pinned master](../TAXATION-DESIGN.md) at source line 2124.

Future planned module rust/crates/domains/taxation/src/compliance/mod.rs represented here in existing flat source companion; no parallel root or runtime migration. [Pinned master](../TAXATION-DESIGN.md) line 2124.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Sufficiency, presence, integrity and authority are separate. Require current scoped permission and approved revision; prior grant or correct format does not qualify protected disclosure. Incomplete populations or unknown obligations cannot prove full compliance. Expose mapped local interfaces: `compliance_assessment.rs`, `compliance_requirement.rs`, `integration/`, `monitoring/`, `status/`, `tax_compliance_context.rs`. Importing them does not activate policy or perform an external action. Keep the [existing flat module](compliance.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: The compliance composition facade preserves separately supplied status observations, source references and review cuts without producing legal determinations or runtime actions. Exact direct child designs: `compliance_assessment.rs.md`, `compliance_requirement.rs.md`, `integration/mod.rs.md`, `monitoring/mod.rs.md`, `status/mod.rs.md`, `tax_compliance_context.rs.md`.

# Integration

```text
current scoped approved policy and original evidence
   ↓
compliance module surface
   ↓
authorized tax controls and review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible compliance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeRevoked`, `EvidenceMissing`, `PolicyUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PolicyEdition`, `Scope`, `ActorRef`, `IssuerRef`, `SourceRevision`, `ApprovalRef`, `EvidenceCoverage`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Three synthetic requirements each cite different owner evidence and scope; one missing outcome remains unknown, preserve direct child set and unchanged current flat source and no actual compliance action.

Apply [H](../TAXATION-ACCEPTANCE-162.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/taxation/src/compliance.rs` to the master-planned future façade `rust/crates/domains/taxation/src/compliance/mod.rs` (master `rust/crates/domains/taxation/TAXATION-DESIGN.md:2124`). The current flat module remains the single active implementation. Current source SHA-256: `25a06eddac10cab8151a755df282cde59ad4d265faf399dbccf935fc17c2b36e`, predecessor design SHA-256: `e8bf4559745ba9545956d73ebc4df8b8f3d3d647d5a1b4f62d08a3c884022cda`. The current owner contract describes: Evaluate scoped evidence against explicitly declared edition, distinguish prepared from acknowledged filing, no assumed submission.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 3 of 3 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `compliance.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create_obligation` (L57), `list_obligations` (L85), `file_obligation` (L102), `summary` (L137).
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

- [`tax_compliance_context.rs.md`](compliance/tax_compliance_context.rs.md) (SHA-256 `97607bafcdc48330f12ce25ea048d403f223bf1707f49ddee4f9070b7afc1467`).
- [`compliance_requirement.rs.md`](compliance/compliance_requirement.rs.md) (SHA-256 `0b120dcbf15d03d6b4f43773dddbf105ba8c48684e7d543923660759ec030591`).
- [`compliance_assessment.rs.md`](compliance/compliance_assessment.rs.md) (SHA-256 `60ce840afdd937030be2ebf22172171d8ba34ba010488e7359222860474d8f60`).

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

**Proposed EXT142-FACADE-9413 (NotRun).** Compare the pinned `create_obligation` declaration at source line 57 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `an_obligation_arrives_pending_whatever_the_caller_said`, `an_obligation_without_a_type_or_a_due_date_is_refused`, `the_list_is_ordered_by_due_date_and_filters_on_status`, `filing_without_a_figure_settles_what_was_due`, `filing_a_stated_figure_uses_it`, `another_companys_obligation_answers_as_a_missing_one`, `a_company_with_nothing_due_scores_a_hundred`, `the_upcoming_list_holds_the_next_thirty_days_and_the_overdue_ones`, `a_missing_company_is_refused_rather_than_summarising_everything` No source migration, build, or runtime acceptance was performed.
