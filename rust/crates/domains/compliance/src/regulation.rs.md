# regulation.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| The rate is hundredths with two places as text. A company with nothing recorded has no rate; it used to be 100 | `a_company_with_nothing_recorded_has_no_rate` |

**Contract:** TRUST10-031 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/compliance/src/regulation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve approved jurisdiction, edition, interval and applicability independently of display locale.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RegulatoryApplicabilityUnresolved withholds affirmative status. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-031-A1

Two overlapping unresolved editions refuse selection. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Distinguish legacy dashboard display from qualified coverage

### Ownership

This file owns read-only bookkeeping of configured regulatory-record coverage, separate from independent compliance conclusions.

### Does not own

This file does not own defining or enforcing law, regulator submissions, obligations, penalties or accounting effects.

### Invariants

Pinned compliance_dashboard requires company_id and returns 100.0 for no stored regulations. Keep that legacy display in its original version; a qualified reporting view distinguishes unavailable evidence from an independently verified empty population and receipt from actual regulator acceptance. Neither zero row count nor transport acknowledgement proves compliance.

### Integration

~~~text
BookScope, CompanyId and scoped evidence coverage cut
   ↓
Distinguish legacy dashboard display from qualified coverage
   ↓
Authorized compliance dashboard adapter
~~~

### Scalability

Page qualified company rows by stable scope; display missing-source coverage separately.

### Determinism

Keep exact configuration edition and receipt provenance; legacy percent and qualified coverage are independent.

### Resource safety

Before row retrieval check current authorized Book scope and avoid foreign report counts.

### Errors

NoSourceCoverage or AcceptanceUnconfirmed never promoted to pass.

### Serialization

Versioned company, report scope, legacy display metric and explicit coverage/acceptance evidence.

### Testing

**Proposed; NotRun.** Original profile TFX04 has local rendering success without submission receipt: report remains draft or approved locally. Rev176 R contrasts legacy empty 100 with missing coverage, then substitutes transport-only acknowledgement; both qualified conclusions remain unresolved.


## Canonical future module surface reconciliation (NotRun)

Planned companion `rust/crates/domains/compliance/src/regulation/mod.rs.md` is reconciled into this existing flat module companion; the pinned active source remains the sole module root. Exact planned child design contracts: `lifecycle/mod.rs.md`, `queries/mod.rs.md`, `regulation.rs.md`, `regulation_category.rs.md`, `regulation_identity.rs.md`, `regulation_reference.rs.md`, `regulation_registry.rs.md`, `regulation_relationship.rs.md`, `regulation_scope.rs.md`, `regulation_status.rs.md`, `regulation_version.rs.md`, `sources/mod.rs.md`. Expose 12 planned local rule catalogue interfaces without inferring legal applicability from a rule label. No nested root is created; no implementation or compatibility migration is performed.

### Preserved archived future design (NotRun)

### Ownership

This file owns the regulation module surface contract for Compliance `regulation`. The planned target `src/regulation/mod.rs` appears in the [pinned master](../COMPLIANCE-DESIGN.md) at source line 438.

### Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

### Invariants

Policy, applicable obligation, authority and owner interpretation remain distinct. Version source and temporal scope; do not provide actual regulatory or legal conclusions from a profile, label or fixture. Conflict or absent source requires review. Expose mapped local interfaces: `lifecycle/`, `queries/`, `regulation.rs`, `regulation_category.rs`, `regulation_identity.rs`, `regulation_reference.rs`, `regulation_registry.rs`, `regulation_relationship.rs`, `regulation_scope.rs`, `regulation_status.rs`, `regulation_version.rs`, `sources/`. Importing them does not activate policy or perform an external action. Keep the [existing flat module](regulation.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved policy records and qualified institutional scope
   ↓
regulation module surface
   ↓
scoped obligation review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

### Scalability

No semantic limit is imposed on eligible regulation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `ApplicabilityUnknown`, `SourceNotQualified`, `InterpretationConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `AuthorityRef`, `RequirementId`, `FrameworkEdition`, `Scope`, `EffectiveTime`, `InterpretationRef`, `ApplicabilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [K](../COMPLIANCE-ACCEPTANCE-162.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


### File-specific proposed acceptance (NotRun)

Toy two framework editions have same display label and distinct sources; unknown scope of the second leaves applicability pending, no rule activated or legal conclusion.

Original acceptance trace: `rust/crates/domains/compliance/COMPLIANCE-ACCEPTANCE-162.md#k`.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/compliance/src/regulation.rs` to the master-planned future façade `rust/crates/domains/compliance/src/regulation/mod.rs` (master `rust/crates/domains/compliance/COMPLIANCE-DESIGN.md:438`). The current flat module remains the single active implementation. Current source SHA-256: `ea8eb5c5d3cd43dd7d17ac4d8c2fdad37cc3ae348d4b9656a4fa968f11b10994`, predecessor design SHA-256: `982432967e2476bc8b2b9ff9dfd7efb58896c13223b4fa99b322ce5282c1e7ff`. The current owner contract describes: Resolve approved jurisdiction, edition, interval and applicability independently of display locale.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 9 of 9 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `regulation.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `REGULATION` (L24), `STATUSES` (L27), `create_regulation` (L62), `list_regulations` (L118), `update_regulation_status` (L138), `compliance_dashboard` (L178).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
regulation flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`regulation.rs.md`](regulation/regulation.rs.md) (SHA-256 `e9468748b360ecb36356bd34b3cfd4e66fc9c474cb0547c1c82a61a6f3783017`).
- [`regulation_identity.rs.md`](regulation/regulation_identity.rs.md) (SHA-256 `304705ab442aaea790feee8dfb0910c1c76ba0673adbdf0881be719f62e5972c`).
- [`regulation_reference.rs.md`](regulation/regulation_reference.rs.md) (SHA-256 `f60a7f52bab1f66aa749ae0a06a7f7e8e81fb7022fa84a98e987cf89410b9982`).
- [`regulation_registry.rs.md`](regulation/regulation_registry.rs.md) (SHA-256 `1a0bcf0c967273f9eba5d9e70838a664ade6798ccaabcff6c5060c90f6368e44`).
- [`regulation_scope.rs.md`](regulation/regulation_scope.rs.md) (SHA-256 `58db355c125ccb1a51fba3424717c9a90cfe4a64a6a79ab2f43e66470940948b`).
- [`regulation_category.rs.md`](regulation/regulation_category.rs.md) (SHA-256 `519d9430367f7629d440468063dc8a411ad378ddb8eea83259feda4a6bdad232`).
- [`regulation_version.rs.md`](regulation/regulation_version.rs.md) (SHA-256 `f296ff78d98c1ac9e2be2031642520162ebead34cee50889c6a4d11ad1f0dc91`).
- [`regulation_status.rs.md`](regulation/regulation_status.rs.md) (SHA-256 `0217e3cc9969ea5478c93dff457c9676e6a692224be363be5c8a3e156a4c3dfe`).
- [`regulation_relationship.rs.md`](regulation/regulation_relationship.rs.md) (SHA-256 `276b6a816384a1a2714e4773326604c9ef4ea18c4ad335169fe9017172e50d4e`).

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

**Proposed EXT142-FACADE-4989 (NotRun).** Compare the pinned `REGULATION` declaration at source line 24 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_regulation_arrives_pending_with_a_medium_risk`, `a_listing_narrows_by_framework_and_only_shows_this_company`, `a_state_change_takes_a_known_state_and_ignores_an_unknown_one`, `another_books_regulation_is_missing`, `the_dashboard_adds_up_its_frameworks_and_names_what_is_critical`, `a_company_with_nothing_recorded_scores_a_hundred` No source migration, build, or runtime acceptance was performed.
