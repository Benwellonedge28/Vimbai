# risks.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The average score is exact, as text with two places, and null when no risk is recorded. The tests of this file hold both.

**Contract:** TRUST10-032 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/compliance/src/risks.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Use scoped current control evidence and explicit uncertain severity/likelihood; no unknown-to-low default.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RiskEvidenceInsufficient leaves unresolved. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-032-A1

Missing material control test cannot lower risk grade. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Keep legacy risk-score display separate from routine assurance outcomes

### Ownership

This file owns read-only company risk dashboard presentation and evidence qualification.

### Does not own

This file does not own acting on alarms, punitive decisions, risk acceptance, control closure or external reporting.

### Invariants

Pinned risk dashboard exposes ranked risk summaries and zero-count displays for empty registers. Neither numerical risk score nor manager closure status proves independent retest. Keep historical ranking and recorded mitigation visible while qualified closure requires independently sourced evidence for the exact retested revision.

### Integration

~~~text
BookScope, CompanyId, current RiskCut and owner retest receipts
   ↓
Keep legacy risk-score display separate from routine assurance outcomes
   ↓
Authorized risk dashboard reviewer
~~~

### Scalability

Bound ranking inputs explicitly; report uncovered risk population separately from top ranking.

### Determinism

Freeze source revision and exact severity basis; compare retest against exact affected revision.

### Resource safety

Do not export hidden findings or turn a high-ranked score into an adverse action.

### Errors

EvidenceUnavailable or RetestFailed leaves assurance status open.

### Serialization

Versioned company scope, existing score shape, mitigating observations and separate retest attestation state.

### Testing

**Proposed; NotRun.** Original profile ASX06: recorded remediation does not close a case without independent retest. Rev176 M: preserve dashboard compatibility but keep finding open after manager says complete and the independent retest still fails.


## Canonical future module surface reconciliation (NotRun)

Planned companion `rust/crates/domains/compliance/src/risks/mod.rs.md` is reconciled into this existing flat module companion; the pinned active source remains the sole module root. Exact planned child design contracts: `compliance_risk_reference.rs.md`, `compliance_risk_signal.rs.md`, `control_risk_mapping.rs.md`, `legacy_risk_adapter.rs.md`, `non_compliance_consequence.rs.md`, `obligation_risk_mapping.rs.md`, `regulatory_exposure.rs.md`, `residual_risk_reference.rs.md`, `risk_assessment_reference.rs.md`, `risk_assessment_request.rs.md`, `risk_treatment_reference.rs.md`. Expose 11 planned administrative risk references without conflating a signal with an independently reviewed finding. No nested root is created; no implementation or compatibility migration is performed.

### Preserved archived future design (NotRun)

### Ownership

This file owns the risks module surface contract for Compliance `risks`. The planned target `src/risks/mod.rs` appears in the [pinned master](../COMPLIANCE-DESIGN.md) at source line 1183.

### Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

### Invariants

Administrative defensive evidence only. A signal or screening result is not a finding, alert auto-enforcement, permission, instruction to evade or operational attack. No exploit development or probes, criminal facilitation, weapons or hazardous activity guidance, or automated adverse decisions. Expose mapped local interfaces: `compliance_risk_reference.rs`, `compliance_risk_signal.rs`, `control_risk_mapping.rs`, `legacy_risk_adapter.rs`, `non_compliance_consequence.rs`, `obligation_risk_mapping.rs`, `regulatory_exposure.rs`, `residual_risk_reference.rs`, `risk_assessment_reference.rs`, `risk_assessment_request.rs`, `risk_treatment_reference.rs`. Importing them does not activate policy or perform an external action. Keep the [existing flat module](risks.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified compliance observations and source owner facts
   ↓
risks module surface
   ↓
defensive case documentation and authorized review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

### Scalability

No semantic limit is imposed on eligible risks module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `ReviewPending`, `SourceUnverified`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `Scope`, `RuleEdition`, `OwnerRef`, `ObservationRef`, `ReviewStatus`, `DisclosureClass`, `ResultEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [P](../COMPLIANCE-ACCEPTANCE-162.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


### File-specific proposed acceptance (NotRun)

Toy risk signal S1 has no supplied assessment outcome; keep queue item pending and preserve original pointer, no authority or adverse action recorded.

Original acceptance trace: `rust/crates/domains/compliance/COMPLIANCE-ACCEPTANCE-162.md#p`.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/compliance/src/risks.rs` to the master-planned future façade `rust/crates/domains/compliance/src/risks/mod.rs` (master `rust/crates/domains/compliance/COMPLIANCE-DESIGN.md:1183`). The current flat module remains the single active implementation. Current source SHA-256: `77c7e99120d7f49c1d353607007bdbd7dfb3f0d405fd2a36167a00c68900b7c8`, predecessor design SHA-256: `e599e55843b76a2b4bb23b47c41b7c592b93ea0a6604b14ad67446366043e7a8`. The current owner contract describes: Use scoped current control evidence and explicit uncertain severity/likelihood; no unknown-to-low default.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 11 of 11 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `risks.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `LEVELS` (L28), `CATEGORIES` (L31), `level_of` (L43), `create_risk` (L87), `list_risks` (L149), `update_risk` (L183), `risk_dashboard` (L238), `close_risk` (L292).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
risks flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`compliance_risk_reference.rs.md`](risks/compliance_risk_reference.rs.md) (SHA-256 `62dd273a8dafe49e65de0092c13f1e5546af9b00805e4f884759179b901850e3`).
- [`regulatory_exposure.rs.md`](risks/regulatory_exposure.rs.md) (SHA-256 `a2a86b561c7076f392b8ccc4bbcd492c6423def2ff334ebfe1aceb98e890aed8`).
- [`non_compliance_consequence.rs.md`](risks/non_compliance_consequence.rs.md) (SHA-256 `1f480d48ba02653b3ecfdc6da6be4db0dfef62f581110047fa6bf34b1fe77d39`).
- [`obligation_risk_mapping.rs.md`](risks/obligation_risk_mapping.rs.md) (SHA-256 `715eb657af7f9a7e4543e7f4a035c77819dd35dc279d2d0199a779b3cf2ed770`).
- [`control_risk_mapping.rs.md`](risks/control_risk_mapping.rs.md) (SHA-256 `0a2bc0bb45d00bb7932c468384922fb62547d700f147b059b93dbe5578e0bc97`).
- [`compliance_risk_signal.rs.md`](risks/compliance_risk_signal.rs.md) (SHA-256 `228010f82f9e52f35d38b3b8705806277c705fe875625bcf8d6d7ac68f3623bd`).
- [`risk_assessment_request.rs.md`](risks/risk_assessment_request.rs.md) (SHA-256 `3337526845ba8f8b6096ecb9fdb59dd18f3d7c88547c889802df14fd8e5693b9`).
- [`risk_assessment_reference.rs.md`](risks/risk_assessment_reference.rs.md) (SHA-256 `669a7c481bfcabbed57eeb588473c58eb1f1d314531f3837825f20a4f2b66a9a`).
- [`residual_risk_reference.rs.md`](risks/residual_risk_reference.rs.md) (SHA-256 `a9d97eee84a6e32b7190822bef544883693e37d92ea3f92b0479dc5a3bef08a1`).
- [`risk_treatment_reference.rs.md`](risks/risk_treatment_reference.rs.md) (SHA-256 `3e4f37462494379ecb420230ce010e45757407b093effde26a28a091cb61bd35`).
- [`legacy_risk_adapter.rs.md`](risks/legacy_risk_adapter.rs.md) (SHA-256 `4b2abafb059002c367d7c632e4a7d78f5c5dcc04615852c6831ab9a24ccfe83a`).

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

**Proposed EXT142-FACADE-4991 (NotRun).** Compare the pinned `LEVELS` declaration at source line 28 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `the_level_is_picked_by_the_score_at_the_shipped_boundaries`, `a_risk_scores_likelihood_times_impact_and_starts_identified`, `a_category_that_is_not_one_of_the_eight_is_refused`, `a_reassessment_moves_the_score_and_the_level_with_it`, `a_listing_counts_every_level_even_the_empty_ones`, `a_company_with_no_risks_gets_zeroes_rather_than_nothing`, `the_dashboard_averages_the_scores_and_names_the_five_worst`, `closing_a_risk_keeps_its_score_and_its_mitigation`, `another_books_risk_is_not_mine_to_close` No source migration, build, or runtime acceptance was performed.
