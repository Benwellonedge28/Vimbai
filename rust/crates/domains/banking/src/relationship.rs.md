# relationship.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| An average rating or score is exact, with two places as text, and null when there is nothing to average | the tests of this file, and `rust/apps/api-server/tests/bank_relationship_http.rs` |

**Contract:** TRUST9-043 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/relationship.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Connect scoped provider/account via explicit qualified consent, retaining effective revisions and source ownership.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BankRelationshipConflict prohibits widening scope. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-043-A1

Revoked link stops new ingestion while old qualified records remain independently authorized. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Institution relationship names are display aliases

### Ownership

This file owns scoped Banking relationship and external account link identity.

### Does not own

This file does not own provider account custody or granting access.

### Invariants

Maintain stable relationship identity when bank or account display names change. Qualified provider mapping binds scoped opaque account reference to institution and connection edition; masked text, equal provider labels or active relationship alone cannot link another Book. Rebind only with separate evidence and preserve historical association.

### Integration

~~~text
Banking relationship revision and confirmed external mapping
   ↓
Institution relationship names are display aliases
   ↓
Bank feed lookup and Treasury views
~~~

### Scalability

Index by stable scoped owner keys, and review ambiguous aliases without prefix or fuzzy matching.

### Determinism

Pin relation, Book, connection generation and exact issuer references.

### Resource safety

Return minimal denied outcomes without account labels or existence from foreign scope.

### Errors

RelationshipScopeMismatch, MappingUnverified, AliasAmbiguous.

### Serialization

Scoped relationship, institution and connection IDs, mapping edition and display alias references.

### Testing

**Proposed; NotRun.** Same masked account appears in Books A and B. Rename A's alias; both original identities remain distinct and B cannot learn or select A.


---

## Candidate 110: planned canonical flat-root migration design

# Ownership

This file owns the relationship module surface contract for Banking `relationship`. The planned target `src/relationship/mod.rs` appears in the [pinned master](../BANKING-DESIGN.md) at source line 591.

Future planned module rust/crates/domains/banking/src/relationship/mod.rs represented here in the existing flat source companion; no parallel root or runtime migration. [Pinned master](../BANKING-DESIGN.md) line 591.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Bank account identity is scoped to provider, institution, instrument and Book. Keep aliases, historic account revisions and authorized roles separately; matching labels never join accounts. A relationship, identifier or bank connection does not grant permission to move funds or establish compliance. Expose declared child interfaces: `banking_relationship.rs`, `lifecycle/`, `portfolio/`, `relationship_agreement_reference.rs`, `relationship_contact.rs`, `relationship_definition.rs`, `relationship_history.rs`, `relationship_manager.rs`, `relationship_owner.rs`, `relationship_review.rs`, `relationship_scope.rs`, `relationship_service.rs`, `relationship_status.rs`. Import is inert and cannot approve or move money. Keep the [existing flat module](relationship.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: The existing flat relationship source remains the active root until an independently tested migration. The 13 planned direct child records preserve institution and account identities, lifecycle descriptors and portfolio observations. Exact direct child designs: `banking_relationship.rs.md`, `lifecycle/mod.rs.md`, `portfolio/mod.rs.md`, `relationship_agreement_reference.rs.md`, `relationship_contact.rs.md`, `relationship_definition.rs.md`, `relationship_history.rs.md`, `relationship_manager.rs.md`, `relationship_owner.rs.md`, `relationship_review.rs.md`, `relationship_scope.rs.md`, `relationship_service.rs.md`, `relationship_status.rs.md`.

# Integration

```text
qualified institution and account evidence
   ↓
relationship module surface
   ↓
authorized bank account registry and mapping
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible relationship module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccountAmbiguous`, `ScopeMismatch`, `MappingUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BankId`, `AccountId`, `BookScope`, `ExternalId`, `Revision`, `AccountClass`, `Currency`, `MandateRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture R1 shares display name with R2 but distinct institution identifier; manifest retains all direct children and separate lifecycle/portfolio outcomes with unchanged existing source behavior.

Apply [A](../BANKING-ACCEPTANCE-157.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/banking/src/relationship.rs` to the master-planned future façade `rust/crates/domains/banking/src/relationship/mod.rs` (master `rust/crates/domains/banking/BANKING-DESIGN.md:591`). The current flat module remains the single active implementation. Current source SHA-256: `74316609899d9d1f7d1092ec50fe9857b2259fa8c57f545130b0dabb7317fff3`, predecessor design SHA-256: `d24b13191ac38a67c58ef246cbd03192745922b9120f63e203ed3c127cffa7d5`. The current owner contract describes: Connect scoped provider/account via explicit qualified consent, retaining effective revisions and source ownership.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 11 of 11 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `relationship.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create_relationship` (L75), `list_relationships` (L118), `update_relationship` (L138), `add_quality_metric` (L189), `get_quality_metrics` (L236), `relationship_summary` (L275).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
relationship flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`banking_relationship.rs.md`](relationship/banking_relationship.rs.md) (SHA-256 `f22a560e7a9b51a8f0a00ded9f9f0bf62d93dfaf29fc81e3bd2a88b6aa29b452`).
- [`relationship_definition.rs.md`](relationship/relationship_definition.rs.md) (SHA-256 `63837e52c242e04965cc0ced3a52ac117252b794fea6177de34e9a985c33d1f7`).
- [`relationship_owner.rs.md`](relationship/relationship_owner.rs.md) (SHA-256 `d3214815050d2359ad764a965064d1309f118160e0aa43a67ec56168074052c4`).
- [`relationship_scope.rs.md`](relationship/relationship_scope.rs.md) (SHA-256 `352553996ba2c33e488465330377cedfed8ee3563dfbd66cadaac57847ea9c6f`).
- [`relationship_status.rs.md`](relationship/relationship_status.rs.md) (SHA-256 `9d03173a535131c4acbae9e930960f2ebe931305b8d6ed07d5047975eeb78710`).
- [`relationship_manager.rs.md`](relationship/relationship_manager.rs.md) (SHA-256 `9337a6858da8fba33a8c9cb402e9b438da4c5e1b2595e417c40ed3778ca2a589`).
- [`relationship_contact.rs.md`](relationship/relationship_contact.rs.md) (SHA-256 `78261c9298839c2122225bd62175500447927760c3c5be9a08744044f3623065`).
- [`relationship_service.rs.md`](relationship/relationship_service.rs.md) (SHA-256 `3b9be0adbb2a059ff1ca1f0bd6519c81639a12d3142c1a478f847ab21a240389`).
- [`relationship_agreement_reference.rs.md`](relationship/relationship_agreement_reference.rs.md) (SHA-256 `e632066642e2a07eedd11830e17a6e3cd0932f233775badf602d123f26abd751`).
- [`relationship_review.rs.md`](relationship/relationship_review.rs.md) (SHA-256 `6817d0a5bf1970ba0eb3ce4a9a24d98d0878c3031405f7c0ef33dbf1f3e97963`).
- [`relationship_history.rs.md`](relationship/relationship_history.rs.md) (SHA-256 `64e1f6c65c093c91f61762b94560a4c820a1fb4cdbd2a4af4305ae01e3ce154a`).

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

**Proposed EXT142-FACADE-4669 (NotRun).** Compare the pinned `create_relationship` declaration at source line 75 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_relationship_starts_active_and_middling`, `the_summary_counts_banks_and_services_once_each`, `a_company_with_no_relationships_averages_nothing_rather_than_dividing_by_zero`, `a_relationship_with_no_metrics_averages_nothing`, `the_average_of_a_relationships_metrics_is_taken_oldest_first`, `a_status_the_service_does_not_know_is_refused`, `a_list_of_services_is_read_however_it_was_stored`, `an_update_moves_only_the_rating_status_and_notes`, `a_metric_cannot_be_pinned_to_a_relationship_the_caller_does_not_hold` No source migration, build, or runtime acceptance was performed.
