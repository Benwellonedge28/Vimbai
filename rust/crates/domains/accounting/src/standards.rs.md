# standards.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Settings sent without a currency keep the one the Book has. Until 2026-12-27 they turned the Book into a dollar Book | `settings_sent_without_a_currency_keep_the_books_own` |
| A word that is no currency is refused | same test |
| A new reporting currency goes through `foreign_currency/functional_currency.rs`: it needs its rate once the Book holds figures | `the_settings_route_does_not_read_old_figures_as_new_money` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |

**Contract:** TRUST7-052 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/standards.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve configured profile and effective edition, preserve exact policies in reports/plans.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AccountingProfileUnavailable cannot substitute another active profile. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-052-A1

Explicitly requested absent edition refuses despite matching report name. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Applicability edition distinct from catalog activation

### Ownership

This file owns selection of approved effective Accounting policy edition for a purpose.

### Does not own

This file does not own creating or interpreting legal requirements beyond the source edition, or posting.

### Invariants

Legacy activate_standard adds a named catalog item to organization configuration. Qualified lookup requires approved edition, entity and effective purpose/date. Catalog presence or matching display label is insufficient. If overlapping active rules lack an explicit authority decision do not choose by input order; restart with approved successor while preserving historical pinned results.

### Integration

~~~text
Configured organization and approved policy edition
   ↓
Applicability edition distinct from catalog activation
   ↓
Recognition rules and reporting
~~~

### Scalability

Resolve bounded effective candidate sets while preventing a partial search claiming unique applicability.

### Determinism

Entity, purpose, approved cut and edition precedence determine results; pin them on each historical decision.

### Resource safety

Retain legacy labels and immutable approvals; do not activate unknown configuration automatically.

### Errors

PendingConfiguration, ApplicabilityConflict, EditionOutOfScope.

### Serialization

Entity/purpose IDs, catalog label, approved edition/interval, decision and result state.

### Testing

**Proposed; NotRun.** Catalog label exists but no eligible approved edition for the organization/date: PendingConfiguration. New activation never backdates an earlier recorded result.


## Candidate 122: future owner-local module boundary (design-only; NotRun)

The live flat source `src/standards.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md` line 446; direct owner-local child documentation verified: registry.rs, framework.rs, applicability.rs, effective_dates.rs, versioning.rs, jurisdiction.rs, transitions.rs, interpretation.rs, requirements.rs, compliance/mod.rs, frameworks/mod.rs, validation/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Standards catalogue facade retains explicit framework ID, edition and supplied requirement evidence metadata. National/SME/public-sector profiles and supplied assessment records remain distinct; no catalogue read adopts law or certifies accounting treatment.

Proposed acceptance (NotRun): Two synthetic framework definitions share title but differ scope and edition IDs, and one assessment has missing evidence reference. Reader keeps independently identified rows and reports missing coverage without selecting a policy or journal.

Named existing case: `rust/crates/domains/accounting/ACCOUNTING-QUALIFICATION-ACCEPTANCE-106.md#acc106-07` (NotRun).

### Ownership

This file owns the planned `src/standards/mod.rs` responsibility in the [Accounting design](../ACCOUNTING-DESIGN.md). Expose standards registry, policy configuration and assessment contracts while preserving current routes and independent rule publication authority.

The Rust file is not present at the pinned baseline.

[Standards implementation at 2187ba1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/standards.rs): configuration replacement deletes the old row before creating its successor; the compliance route defaults omitted validation rows to pass and replaces stored checks for the organization within the queried rows. Those legacy outcomes are not qualified evidence. Preserve compatibility explicitly; the new results must not inherit these defaults.

### Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority.

### Invariants

Validate scoped `FrameworkId, EditionId, PurposeId, AuthorityRef, EffectiveRange` before evaluation. Expose standards registry, policy configuration and assessment contracts while preserving current routes and independent rule publication authority. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

### Integration

```text
Approved framework editions and jurisdiction classifications
   ↓
Accounting standards/mod
   ↓
Selected versioned requirement set
```

Evaluate and record the evidence cut without mutating source facts. Callers must explicitly request assessment or treatment; catalog lookup cannot authorize either.

### Scalability

No semantic limit is imposed on version history, reporting scopes or evidence sets. Stream stable pages under configured work budgets; unfinished evaluation yields a resumable checkpoint and cannot be marked complete.

### Determinism

The same authorized edition, effective scope, evidence cut and canonical inputs must yield identical decisions regardless of insertion or delivery order. Use approved precedence to resolve genuine policy choices; identical sorting scores do not prove priority.

### Resource safety

Use safe Rust and validate before allocating large inputs. Stage replacement results, limit per-page working memory, and publish only with the same expected revision. Cancellation leaves the last approved revision reachable.

### Errors

Distinguish `PendingConfiguration or RuleConflict` from InvalidInput and UnknownOutcome; return a typed code, offending requirement or field, and evidence needed to proceed. A missing result is not Pass. Keep incompatible input and unmet mandatory rules on separate paths.

### Serialization

Version `FrameworkId, EditionId, PurposeId, AuthorityRef, EffectiveRange` with canonical IDs and explicit typed outcomes. Maintain original signed amount/unit, explicit unknown versus zero, and effective dates separately from recorded timestamps. Persist evidence references, not private raw attachments.

### Testing

Run [ACC106-07](../ACCOUNTING-QUALIFICATION-ACCEPTANCE-106.md#acc106-07) and a focused positive/negative fixture for the file rule: Expose standards registry, policy configuration and assessment contracts while preserving current routes and independent rule publication authority. Assert which approved revision and evidence produced the decision and that no unqualified journal or filing occurred. These are proposed tests, not baseline behavior.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/accounting/src/standards.rs` to the master-planned future façade `rust/crates/domains/accounting/src/standards/mod.rs` (master `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md:446`). The current flat module remains the single active implementation. Current source SHA-256: `b6e3d38515663de64f89ece47d9a461fed56dc91da44d369e4ff7ea9918bd47c`, predecessor design SHA-256: `42a3a70449596c0f6e5b526f8a13209a17bdfb4c1d08f95f6f467c6a2683dafa`. The current owner contract describes: Resolve configured profile and effective edition, preserve exact policies in reports/plans.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 12 of 12 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `standards.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `list_standards` (L127), `get_standard` (L148), `compare_standards` (L155), `standard_categories` (L202), `standard_requirements` (L221), `disclosure_requirements` (L226), `measurement_guide` (L244), `configure_organization` (L326), `get_configuration` (L336), `update_configuration` (L345), `activate_standard` (L401), `deactivate_standard` (L419), `account_mappings` (L439), `add_account_mapping` (L453), `create_policy` (L478), `list_policies` (L513), `policy_for_area` (L535), `run_compliance_check` (L557), `compliance_history` (L628), `reporting_currency` (L643).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
standards flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`registry.rs.md`](standards/registry.rs.md) (SHA-256 `4f0343fa56c91bb540947d5ca828a8c8dfe555a145ae49648b40d51646d73deb`).
- [`framework.rs.md`](standards/framework.rs.md) (SHA-256 `19c2ad4d45fc687afed56a7fb3eb4b61bf5ce82a6a0e02752e737f19ab838042`).
- [`applicability.rs.md`](standards/applicability.rs.md) (SHA-256 `4c36123b2efbba6fe01d7e765169da0cafa545c688398b5fed06178a36927fea`).
- [`effective_dates.rs.md`](standards/effective_dates.rs.md) (SHA-256 `b44939389ef5faec5411707fcbf7bc88009423096b1863de1fb0a31f04c97b5e`).
- [`versioning.rs.md`](standards/versioning.rs.md) (SHA-256 `fb220f247de808f08964904dc5db67db420ae2113ada9c2dfeb9ca46e1918fc4`).
- [`jurisdiction.rs.md`](standards/jurisdiction.rs.md) (SHA-256 `98860764795f2e6d9a0963fd6a9370f59825330f91d9d09d24d32f4acaf30968`).
- [`transitions.rs.md`](standards/transitions.rs.md) (SHA-256 `0a2edd43ad9778f871ec5d8186558718f6adfe776e0704b0d1b118a517a4edf3`).
- [`interpretation.rs.md`](standards/interpretation.rs.md) (SHA-256 `2ec8ad05ccd16c3d96fe6de9ef53b066e8e5513a5ee8ede37c2149f0c1cf7d39`).
- [`module-requirements.rs.md`](standards/module-requirements.rs.md) (SHA-256 `8ab4def416d6db27eabe1b68072d2c615d4c88222038be3bfb16800364accfe3`).
- [`mod.rs.md`](standards/compliance/mod.rs.md) (SHA-256 `e6afcad0407c5cfd04320f99dbd40baabd46dd56629833dfc5324a01f511fc1a`).
- [`mod.rs.md`](standards/frameworks/mod.rs.md) (SHA-256 `9bf434dea19fe03c69a3ad519cee4f10df439e7e284e8d5af0b56229c66fcf68`).
- [`mod.rs.md`](standards/validation/mod.rs.md) (SHA-256 `1b695a84bed97e18dd54d4d86374859b4e3ef83eb74d09873624a3b77169045a`).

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

**Proposed EXT142-FACADE-4315 (NotRun).** Compare the pinned `list_standards` declaration at source line 127 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `the_catalogue_keeps_every_standard_it_shipped`, `standards_are_listed_and_narrowed`, `an_unknown_standard_is_refused_but_its_requirements_are_empty`, `the_comparison_finds_what_only_one_standard_holds`, `the_requirements_and_disclosures_come_from_the_catalogue`, `the_measurement_guide_follows_the_standard`, `configuring_an_organization_replaces_its_configuration`, `activating_a_standard_the_organization_already_has_changes_nothing`, `activating_a_new_standard_stores_it_beside_the_others`, `a_compliance_check_passes_every_requirement_until_told_otherwise`, `a_second_check_replaces_the_first_history`, `a_standard_with_no_requirements_records_no_checks`, `a_policy_is_replaced_per_area_and_standard`, `an_account_mapping_takes_its_standard_from_the_path`, `a_policy_for_an_area_that_was_never_written_is_refused` No source migration, build, or runtime acceptance was performed.
