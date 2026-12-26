# agreement.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Partnership agreements.

| Rule | Where it is tested |
| --- | --- |
| Capital that cannot be read stops a partner being added | Not tested in this file; `amount_on` itself is tested in the database part |

**Contract:** TRUST9-063 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/agreement.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Pin exact scoped agreement version and effective interval plus governing approval. Parsed bytes alone do not authorize use.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PartnershipAgreementUnapproved leaves allocations nonoperative. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-063-A1

Historic ratio may be shown for prior cut but cannot govern a later approved period automatically. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Capital commitments and verified contributions

### Ownership

This file owns partner terms and explanatory capital classifications.

### Does not own

This file does not own payment observation, partner-loan recognition or Book grants.

### Invariants

Legacy add_partner adjusts capital from supplied contribution. A protected agreement projection distinguishes commitment, qualified capital applied, outstanding commitment, and partner lending. Only allowed capital-class evidence for the exact partner and currency reduces outstanding; a loan, excess receipt or pending observation does not. Membership grants remain independent.

### Integration

~~~text
Agreement edition and authorized contribution evidence
   ↓
Capital commitments and verified contributions
   ↓
Capital reporting and Accounting interpretation
~~~

### Scalability

Page scoped applications and commitments independently with a common cutoff.

### Determinism

Freeze partner identity, capacity classification, agreement edition and individual application IDs.

### Resource safety

Use exact Money, scoped evidence reads and immutable correction lineage.

### Errors

CapitalEvidenceMissing, ContributionAlreadyApplied, ClassificationMismatch.

### Serialization

Partner/commitment/application identifiers, exact amount/currency and contribution class.

### Testing

**Proposed; NotRun.** USD 100 committed, USD 60 qualified as capital, USD 20 separately classified loan leaves USD 40 outstanding. Retry preserves the USD 60 applied amount.


## Reconciled future split — documentation only (NotRun)

The pinned active flat source `rust/crates/domains/partnerships/src/agreement.rs` remains the sole current module. A nested `mod.rs` is a future plan only; no parallel module or source relocation is authorized. Preserve existing exports and all predecessor bytes.

Exact owning plan: [rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md:519](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md#L519).

Inert owner-local facade preserves original agreement, clause, document revision and supplied review/effect evidence references independently. Import changes no financial or authority state. Exact direct Rust planned child contracts: agreement_registry.rs, agreement_definition.rs, agreement_reference.rs, agreement_version.rs, agreement_status.rs, agreement_summary.rs, formation/mod.rs, clauses/mod.rs, amendments/mod.rs, interpretation/mod.rs, documents/mod.rs.

Exact direct child contracts: `rust/crates/domains/partnerships/src/agreement/agreement_definition.rs.md`, `rust/crates/domains/partnerships/src/agreement/agreement_reference.rs.md`, `rust/crates/domains/partnerships/src/agreement/agreement_registry.rs.md`, `rust/crates/domains/partnerships/src/agreement/agreement_status.rs.md`, `rust/crates/domains/partnerships/src/agreement/agreement_summary.rs.md`, `rust/crates/domains/partnerships/src/agreement/agreement_version.rs.md`, `rust/crates/domains/partnerships/src/agreement/amendments/mod.rs.md`, `rust/crates/domains/partnerships/src/agreement/clauses/mod.rs.md`, `rust/crates/domains/partnerships/src/agreement/documents/mod.rs.md`, `rust/crates/domains/partnerships/src/agreement/formation/mod.rs.md`, `rust/crates/domains/partnerships/src/agreement/interpretation/mod.rs.md`.

Original acceptance reference: `rust/crates/domains/partnerships/PARTNERSHIPS-ACCEPTANCE-165.md#p01`. Proposed isolated fixture (NotRun): Two mock agreement records have same name but distinct edition IDs and one only proposed status. Reader preserves recorded metadata, no legal decision or adoption.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the agreement module surface contract for Partnerships `agreement`. The planned target `src/agreement/mod.rs` appears in the [pinned master](../PARTNERSHIPS-DESIGN.md) at source line 519.

### Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

### Invariants

Registration, economic interest and permission to act are independent. Amendments must carry effective dates and approval evidence; overlapping terms are escalated. Expose the mapped local interfaces: `agreement_definition.rs`, `agreement_reference.rs`, `agreement_registry.rs`, `agreement_status.rs`, `agreement_summary.rs`, `agreement_version.rs`, `amendments/`, `clauses/`, `documents/`, `formation/`, `interpretation/`. Merely importing the module performs no persistence, notification or payment. Keep the [existing flat module](agreement.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
accepted agreement edition and verified party roles
   ↓
agreement module surface
   ↓
partnership registry and authority review
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

### Scalability

No semantic limit is imposed on eligible agreement module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `AgreementEditionConflict`, `RoleUnverified`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `agreement_id`, `edition`, `effective_interval`, `partner_role`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [P01](../PARTNERSHIPS-ACCEPTANCE-165.md#p01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/partnerships/src/agreement.rs` to the master-planned future façade `rust/crates/domains/partnerships/src/agreement/mod.rs` (master `rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md:519`). The current flat module remains the single active implementation. Current source SHA-256: `336eff3b71d621b07c8cb751985060df2be82cbc82aab80080938b3e487f42b9`, predecessor design SHA-256: `249e116f147ad1ee60ebe415c6baec09f510a14891a99b029fced162a67476a7`. The current owner contract describes: Pin exact scoped agreement version and effective interval plus governing approval. Parsed bytes alone do not authorize use.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 6 of 6 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `agreement.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create_agreement` (L36), `get_agreement` (L62), `list_agreements` (L71), `update_agreement` (L90), `add_partner` (L120), `agreement_summary` (L144).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
agreement flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`agreement_registry.rs.md`](agreement/agreement_registry.rs.md) (SHA-256 `f1ecf3d98c87214cbb9a2ad870dbc9ef4b28604d16f826139eaa2e97e346a343`).
- [`agreement_definition.rs.md`](agreement/agreement_definition.rs.md) (SHA-256 `c13814df955f9dff939f2aef865bd4424f6b147d424db152890fffc0cd0be8c2`).
- [`agreement_reference.rs.md`](agreement/agreement_reference.rs.md) (SHA-256 `5141a1d2f9b67e09e096b6ec432044d518e22ffc6265f41c9f9c5124b588beb5`).
- [`agreement_version.rs.md`](agreement/agreement_version.rs.md) (SHA-256 `7e56b746462f9bb9899d9feae43a775720012dd5c87d83af8a20c3e169abf958`).
- [`agreement_status.rs.md`](agreement/agreement_status.rs.md) (SHA-256 `989e8a63f91cc7384836cf9f024a2f19c3c749ab1704db8913b6c7147da0eed3`).
- [`agreement_summary.rs.md`](agreement/agreement_summary.rs.md) (SHA-256 `fb1064eb53411d55c826c2fa0e4f538c34a958480da2e438edef5e45815ec303`).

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

**Proposed EXT142-FACADE-8826 (NotRun).** Compare the pinned `create_agreement` declaration at source line 36 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `the_capital_is_the_sum_of_the_partners_even_when_the_caller_sends_one`, `adding_a_partner_raises_the_capital_by_that_partner`, `a_change_touches_only_the_fields_the_agreement_already_carries`, `the_listing_filters_by_activity_and_counts_what_it_returns`, `the_summary_totals_the_partners_themselves`, `an_agreement_the_caller_does_not_hold_is_a_miss` No source migration, build, or runtime acceptance was performed.
