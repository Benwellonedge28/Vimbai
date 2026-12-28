# revaluation.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Assets of a partnership are valued again.

| Rule | Where it is tested |
| --- | --- |
| An old or new value that cannot be read is refused | Not tested in this file; `amount_on` itself is tested in the database part |

**Contract:** TRUST9-069 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/revaluation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Propose exact difference from eligible asset and qualified valuation editions; Accounting interprets and owner posts.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PartnerValuationBasisChanged blocks stale plan. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-069-A1

100 to 130 yields proposed 30 without ledger write. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Valuation basis is not an ownership transition

### Ownership

This file owns traceable value-difference inputs for a partner change proposal.

### Does not own

This file does not own register mutation, account selection, Recognition or Ledger posting.

### Invariants

Keep legacy generated journal drafts and short references as compatibility display only. A valuation proposal references exact asset revision, observation and target agreement edition, with explicit no-change when old and new values match. Conflicting valuation revisions require a new comparison and approval linkage, not reuse of earlier approval; no valuation changes ownership by itself.

### Integration

~~~text
Asset value evidence and agreement cutoff
   ↓
Valuation basis is not an ownership transition
   ↓
Partnership transition review and Accounting
~~~

### Scalability

Page per asset with scoped revision proof and explicit unresolved lines.

### Determinism

Old and new values, valuation source, basis edition and effective date identify the proposed difference.

### Resource safety

Use exact Money and publish drafts separately from confirmed effects.

### Errors

ValuationBasisChanged, AssetLinkMismatch, TransitionUnapproved.

### Serialization

Asset and valuation revision, currency, exact delta, intended agreement edition and outcome.

### Testing

**Proposed; NotRun.** A July assessment rises USD 30 with approval still missing, then is corrected to USD 25: prior proposal stays historical and neither becomes effective ownership. Equal old and new values yield no qualified journal proposal.


## Reconciled future split — documentation only (NotRun)

The pinned active flat source `rust/crates/domains/partnerships/src/revaluation.rs` remains the sole current module. A nested `mod.rs` is a future plan only; no parallel module or source relocation is authorized. Preserve existing exports and all predecessor bytes.

Exact owning plan: [rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md:1073](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md#L1073).

Inert owner-local facade preserves source valuation-basis/cut descriptor and supplied result-review evidence, not independent valuation or accounting treatment. Import changes no financial or authority state. Exact direct Rust planned child contracts: revaluation_registry.rs, revaluation_request.rs, revaluation_context.rs, revaluation_date.rs, revaluation_snapshot.rs, assets/mod.rs, liabilities/mod.rs, allocation/mod.rs, execution/mod.rs.

Exact direct child contracts: `rust/crates/domains/partnerships/src/revaluation/allocation/mod.rs.md`, `rust/crates/domains/partnerships/src/revaluation/assets/mod.rs.md`, `rust/crates/domains/partnerships/src/revaluation/execution/mod.rs.md`, `rust/crates/domains/partnerships/src/revaluation/liabilities/mod.rs.md`, `rust/crates/domains/partnerships/src/revaluation/revaluation_context.rs.md`, `rust/crates/domains/partnerships/src/revaluation/revaluation_date.rs.md`, `rust/crates/domains/partnerships/src/revaluation/revaluation_registry.rs.md`, `rust/crates/domains/partnerships/src/revaluation/revaluation_request.rs.md`, `rust/crates/domains/partnerships/src/revaluation/revaluation_snapshot.rs.md`.

Original acceptance reference: `rust/crates/domains/partnerships/PARTNERSHIPS-ACCEPTANCE-165.md#p04`. Proposed isolated fixture (NotRun): Two dummy revaluation results share amount but cite different supplied basis and cut IDs, one missing review. Reader preserves reported placeholders and no journal.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the revaluation module surface contract for Partnerships `revaluation`. The planned target `src/revaluation/mod.rs` appears in the [pinned master](../PARTNERSHIPS-DESIGN.md) at source line 1073.

### Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

### Invariants

Receipt or valuation does not confer title; apply only the approved scope at valid time. Prior edition and pending disputes stay visible. Expose the mapped local interfaces: `allocation/`, `assets/`, `execution/`, `liabilities/`, `revaluation_context.rs`, `revaluation_date.rs`, `revaluation_registry.rs`, `revaluation_request.rs`, `revaluation_snapshot.rs`. Merely importing the module performs no persistence, notification or payment. Keep the [existing flat module](revaluation.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved partner event and valuation references
   ↓
revaluation module surface
   ↓
partner registry, Accounting and successor review
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

### Scalability

No semantic limit is imposed on eligible revaluation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `InterestRevisionConflict`, `ValuationUnqualified`, `SuccessionAuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `change_id`, `interest_revision`, `effective_interval`, `valuation_ref`, `affected_partner_set`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [P04](../PARTNERSHIPS-ACCEPTANCE-165.md#p04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/partnerships/src/revaluation.rs` to the master-planned future façade `rust/crates/domains/partnerships/src/revaluation/mod.rs` (master `rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md:1073`). The current flat module remains the single active implementation. Current source SHA-256: `71d9057512834fa8a1e44307785be19a8130164a437b79b996e7d399dc09747c`, predecessor design SHA-256: `c5bfb572cf315b067287ce0632869bfc2582b163e8426f71db2d56d70c48be90`. The current owner contract describes: Propose exact difference from eligible asset and qualified valuation editions; Accounting interprets and owner posts.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 5 of 5 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `revaluation.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `revalue` (L32), `list_revaluations` (L134), `get_revaluation` (L149).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
revaluation flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`revaluation_registry.rs.md`](revaluation/revaluation_registry.rs.md) (SHA-256 `fae8b27ad2e6bb7b4a8f6a8254d98929d426a59341fca0fd3e828f61ebdbd1d6`).
- [`revaluation_request.rs.md`](revaluation/revaluation_request.rs.md) (SHA-256 `64aead83c3c9ca15ed4559789d49f9409f4ca89dffeb32250ec8efd5ee7b81da`).
- [`revaluation_context.rs.md`](revaluation/revaluation_context.rs.md) (SHA-256 `c3537f5c22112fc993bf6210aaaef490869481005c031bf0fe583674b5562b12`).
- [`revaluation_date.rs.md`](revaluation/revaluation_date.rs.md) (SHA-256 `ea032fc867713fa4a02f3df831b60ae2ba647f696c2543d144e1af75860a65ed`).
- [`revaluation_snapshot.rs.md`](revaluation/revaluation_snapshot.rs.md) (SHA-256 `f156f28241661f6ff74005c6451d117b9a9d1b53a23ec5fa1baaa0c85137af42`).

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

**Proposed EXT142-FACADE-8831 (NotRun).** Compare the pinned `revalue` declaration at source line 32 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `ups_and_downs_are_totalled_apart_and_netted_on_the_report`, `an_asset_at_its_old_value_is_reported_as_a_decrease_of_nothing`, `goodwill_raises_a_reserve_only_under_raise_and_raise`, `the_listing_filters_by_partnership`, `a_revaluation_the_caller_does_not_hold_is_an_error_body` No source migration, build, or runtime acceptance was performed.
