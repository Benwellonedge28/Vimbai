# changes.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A partner joins, retires or dies. Goodwill moves between the partners' capitals. Before 2026-12-26 a newcomer's goodwill was taken from the goodwill account, and
the entry of a leaver who was paid goodwill had unequal sides. Changes saved before keep the draft they had. `existing_partners` and `remaining_partners` take the
`name` and `share_pct` of each partner.

| Rule | Where it is tested |
| --- | --- |
| A newcomer's goodwill goes to the partners already there, by their shares | `a_newcomers_goodwill_goes_to_the_partners_already_there` |
| A leaver's goodwill comes from the partners who stay; without a list it is one line for all of them | `a_leavers_goodwill_comes_from_the_partners_who_stay` |
| An overdrawn current account is cleared on the other side | `an_overdrawn_current_account_is_cleared_on_the_other_side` |
| Shares that cannot be used are refused | `shares_that_cannot_be_used_are_refused` |
| An admission is saved as one, so the list can find it | `a_newcomers_goodwill_goes_to_the_partners_already_there` |
| Capital, goodwill or a current account that cannot be read is refused | Not tested in this file; `amount_on` itself is tested in the database part |

**Contract:** TRUST9-064 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/changes.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Stage partnership changes against exact predecessor and authorized source and verify durable write before issuing current facts.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PartnershipChangeStale prevents double successor. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-064-A1

Two changes based on same expected revision produce at most one winning version. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Partner-change effectiveness versus settlement

### Ownership

This file owns authorized predecessor/successor and a separately qualified settlement view.

### Does not own

This file does not own valuation approval, finance execution or ledger posting.

### Invariants

Keep legacy settle_change response separate from protected effects: status alone verifies nothing. An approved change binds exact predecessor, successor, required approvals and effective date; a later retirement payment cannot make an unapproved change effective. On the effective view show the selected agreement revision; qualified monetary closure also needs complete scoped application evidence.

### Integration

~~~text
Approved agreement transition and settlement observations
   ↓
Partner-change effectiveness versus settlement
   ↓
Partner register and Accounting intake
~~~

### Scalability

Page by predecessor history and fixed cutoff, without using recent displayed status as source.

### Determinism

Time of approval, effective cutoff, predecessor and original operation identify the outcome independently of query order.

### Resource safety

Use guarded transition writes and append corrections; never overwrite the previous effective agreement.

### Errors

ChangeNotAuthorized, StalePredecessor, SettlementUnverified.

### Serialization

Transition and agreement revision IDs, approval reference, effective date, application receipt references.

### Testing

**Proposed; NotRun.** A payment received July 1 for an unapproved transfer does not change June or July ownership. After proper approval, effective register and monetary closure remain separately evidenced.


## Reconciled future split — documentation only (NotRun)

The pinned active flat source `rust/crates/domains/partnerships/src/changes.rs` remains the sole current module. A nested `mod.rs` is a future plan only; no parallel module or source relocation is authorized. Preserve existing exports and all predecessor bytes.

Exact owning plan: [rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md:927](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md#L927).

Inert owner-local facade preserves original partnership change, agreement edition, supplied review and historical outcome descriptors rather than ownership changes. Import changes no financial or authority state. Exact direct Rust planned child contracts: change_registry.rs, change_reference.rs, change_type.rs, change_status.rs, effective_date.rs, change_plan.rs, admission/mod.rs, retirement/mod.rs, death/mod.rs, withdrawal/mod.rs, other/mod.rs.

Exact direct child contracts: `rust/crates/domains/partnerships/src/changes/admission/mod.rs.md`, `rust/crates/domains/partnerships/src/changes/change_plan.rs.md`, `rust/crates/domains/partnerships/src/changes/change_reference.rs.md`, `rust/crates/domains/partnerships/src/changes/change_registry.rs.md`, `rust/crates/domains/partnerships/src/changes/change_status.rs.md`, `rust/crates/domains/partnerships/src/changes/change_type.rs.md`, `rust/crates/domains/partnerships/src/changes/death/mod.rs.md`, `rust/crates/domains/partnerships/src/changes/effective_date.rs.md`, `rust/crates/domains/partnerships/src/changes/other/mod.rs.md`, `rust/crates/domains/partnerships/src/changes/retirement/mod.rs.md`, `rust/crates/domains/partnerships/src/changes/withdrawal/mod.rs.md`.

Original acceptance reference: `rust/crates/domains/partnerships/PARTNERSHIPS-ACCEPTANCE-165.md#p04`. Proposed isolated fixture (NotRun): Two fictional change requests share title but distinct original case IDs and one missing outcome receipt. Reader lists both without transferring interest.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the changes module surface contract for Partnerships `changes`. The planned target `src/changes/mod.rs` appears in the [pinned master](../PARTNERSHIPS-DESIGN.md) at source line 927.

### Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

### Invariants

Receipt or valuation does not confer title; apply only the approved scope at valid time. Prior edition and pending disputes stay visible. Expose the mapped local interfaces: `admission/`, `change_plan.rs`, `change_reference.rs`, `change_registry.rs`, `change_status.rs`, `change_type.rs`, `death/`, `effective_date.rs`, `other/`, `retirement/`, `withdrawal/`. Merely importing the module performs no persistence, notification or payment. Keep the [existing flat module](changes.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved partner event and valuation references
   ↓
changes module surface
   ↓
partner registry, Accounting and successor review
```

Preserve original scoped source and exact evidence; promised, eligible, approved, observed receipt, applied allocation and independently confirmed posting are distinct.

### Scalability

No semantic limit is imposed on eligible changes module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

This file owns the documentary mapping of the current flat module `rust/crates/domains/partnerships/src/changes.rs` to the master-planned future façade `rust/crates/domains/partnerships/src/changes/mod.rs` (master `rust/crates/domains/partnerships/PARTNERSHIPS-DESIGN.md:927`). The current flat module remains the single active implementation. Current source SHA-256: `d53a7d4011260e8c9685e4978e65047ca82935971e90eb11ebcefd7442f17f9b`, predecessor design SHA-256: `e9459f3f44382e5adad3fe300cc6853b82f95dfa338a548b8d62775eca418338`. The current owner contract describes: Stage partnership changes against exact predecessor and authorized source and verify durable write before issuing current facts.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 6 of 6 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `changes.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `admit` (L37), `retire` (L87), `record_death` (L127), `list_changes` (L157), `settle_change` (L182).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
changes flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`change_registry.rs.md`](changes/change_registry.rs.md) (SHA-256 `288425e9c3b8bc5510692bfde667be012790b6983a6f4ed4b9debe07ff7fc521`).
- [`change_reference.rs.md`](changes/change_reference.rs.md) (SHA-256 `72d12ee30d0802a83a257f8eaa00fbcc2f6ea9e581434845258ddc3d0c914dd4`).
- [`change_type.rs.md`](changes/change_type.rs.md) (SHA-256 `80391124fa17da0d7c917f82ca0568bc94bb85165ef3af36558d6128c55b1416`).
- [`change_status.rs.md`](changes/change_status.rs.md) (SHA-256 `b9550dbf9b7d92d25e36f3dd68f9f3f3cb14c4c5793200403fa0ff8abaaef96d`).
- [`effective_date.rs.md`](changes/effective_date.rs.md) (SHA-256 `026cde83546e3e63d32fc72718b317013902e76546b53653dbcf08aadd1d7828`).
- [`change_plan.rs.md`](changes/change_plan.rs.md) (SHA-256 `6a3a17a16d476c94044fc8992d7fc99796bd9ea985e56c3c550bfd39ebe60f5d`).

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

**Proposed EXT142-FACADE-8827 (NotRun).** Compare the pinned `admit` declaration at source line 37 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_retirement_is_owed_capital_current_account_and_goodwill`, `a_death_is_owed_the_two_balances_and_names_the_executor`, `an_admission_drafts_the_capital_and_the_goodwill_it_was_paid`, `an_admission_without_a_contribution_drafts_only_what_it_was_paid`, `the_listing_filters_by_type_and_by_partnership`, `settling_a_change_the_caller_does_not_hold_is_a_miss` No source migration, build, or runtime acceptance was performed.
