# reserves.rs design contract

**Contract:** TRUST8-074 · **Owner lane:** Equity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/reserves.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Classify exact reserve scope and approved effective transfer policy; separate interim plan and confirmed journal facts.

## Boundary and compatibility

Equity owns holding and corporate action facts. It cannot issue tenancy membership, legal permission or financial settlement proofs. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EquityReservePolicyConflict blocks unapproved transfer. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-074-A1

Restricted-to-unrestricted plan without release proof yields no committed-equity effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Reserves

### Ownership

This file owns Reserves evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Read original reserve category, posting evidence and caller scope at the requested cut; approval or a reserve delta alone does not certify payment.

### Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Reserves
   ↓
Authorized evidence, historical review, reconciliation and advisory consumers
~~~

### Scalability

Page by stable scoped original keys and a qualified cutoff; expose incomplete coverage independent of measure.

### Determinism

Keep original identities, evidence roles, owner revisions, exact quantities and effective/recorded scope distinct.

### Resource safety

Safe Rust only; use bounded work and retained evidence; honor cancellation without any inferred business effects.

### Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict, UnsupportedEdition or NotEvaluated.

### Serialization

Serialize versioned source references, scope and exact typed units; unknown, withheld, zero and unusable remain distinguishable.

### Testing

**Proposed; NotRun.** A dividend declaration appears in an approved report, but the posting receipt is unresolved. The report must not label it posted or settled. Additional module case: Replay unchanged reserve_history response at original scoped cut and compare strengthened qualification independently. Keep report generation separate from settlement and accounting evidence. Expected: Read original reserve category, posting evidence and caller scope at the requested cut; approval or a reserve delta alone does not certify payment.


## Candidate 122: future owner-local module boundary (design-only; NotRun)

The live flat source `src/reserves.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/equity/EQUITY-DESIGN.md` line 725; direct owner-local child documentation verified: reserve_definition.rs, registry.rs, reserve_classification.rs, reserve_position.rs, restrictions.rs, general/mod.rs, statutory/mod.rs, redemption/mod.rs, restricted/mod.rs, other_equity_components/mod.rs, movements/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Reserve catalogue distinguishes source classification, movement, restriction and independently recorded balance descriptors; a reserve name or reviewed amount does not evidence available cash.

Proposed acceptance (NotRun): Two mock reserve descriptors carry equal balances but differing original reserve and restriction IDs; view preserves both, and a supplied allocation record without settlement evidence remains unqualified, without payout or journal.

Named existing case: `rust/crates/domains/equity/EQUITY-ACCEPTANCE-171.md#e03` (NotRun).

### Ownership

This file owns the reserves module surface contract for Equity `reserves`. The planned target `src/reserves/mod.rs` appears in the [pinned master](../EQUITY-DESIGN.md) at source line 725.

### Does not own

This file does not own legal rulings, Book grants, payment execution, Accounting recognition, ledger posting or custody.

### Invariants

Declare, allocate, approve, settle and post separately. Approved reserve classification does not prove available cash and computed payout is not a payment instruction. Expose the mapped local interfaces: `general/`, `movements/`, `other_equity_components/`, `redemption/`, `registry.rs`, `reserve_classification.rs`, `reserve_definition.rs`, `reserve_position.rs`, `restricted/`, `restrictions.rs`, `statutory/`. Importing the module commits nothing and changes no authority. Keep the [existing flat module](reserves.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved distribution decision and independent supporting balances
   ↓
reserves module surface
   ↓
classification and settlement reconciliation
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

### Scalability

No semantic limit is imposed on eligible reserves module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `SettlementUnverified`, `ReserveBasisMissing`, `DistributionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `distribution_id`, `approval_edition`, `entitlement_cutoff`, `exact_money`, `settlement_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [E03](../EQUITY-ACCEPTANCE-171.md#e03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/equity/src/reserves.rs` to the master-planned future façade `rust/crates/domains/equity/src/reserves/mod.rs` (master `rust/crates/domains/equity/EQUITY-DESIGN.md:725`). The current flat module remains the single active implementation. Current source SHA-256: `d0e997eaa159900b3abeabe0c18c975f8c5be14a7fab28df45025ebc0925977f`, predecessor design SHA-256: `ec7338c373653ae272db4622253daaea53684d4eeb655945bbd1333b08430ef7`. The current owner contract describes: Classify exact reserve scope and approved effective transfer policy; separate interim plan and confirmed journal facts.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 5 of 5 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `reserves.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `allocation_source_account` (L55), `utilization_destination_account` (L64), `create_reserve` (L87), `allocate_to_reserve` (L131), `utilize_reserve` (L196), `list_reserves` (L265), `get_reserve` (L280), `reserve_history` (L289).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
reserves flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`reserve_definition.rs.md`](reserves/reserve_definition.rs.md) (SHA-256 `cb181a9f9b5188fed984cff42e4aafbf027a7054c308d53acbd3c82b2d2ff61c`).
- [`registry.rs.md`](reserves/registry.rs.md) (SHA-256 `643ccfc177910a569fdfae5fdfe2b0cc32bb031496a2e01cfbfea550aa6c2964`).
- [`reserve_classification.rs.md`](reserves/reserve_classification.rs.md) (SHA-256 `5cb52115b1be70ed47a07d95bee57a97932a7138f54815aa03cef9e1a0d753bb`).
- [`reserve_position.rs.md`](reserves/reserve_position.rs.md) (SHA-256 `356926e574ec1e6c922eb94aa6f907258f2216aa650e486912d97019df6957ad`).
- [`restrictions.rs.md`](reserves/restrictions.rs.md) (SHA-256 `01175963a0c0e5c24ae162fa654c24553030f808107faef1ae57c58b22fa93f0`).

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

**Proposed EXT142-FACADE-7081 (NotRun).** Compare the pinned `allocation_source_account` declaration at source line 55 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_reserve_opens_at_its_initial_balance_with_the_entry_that_created_it`, `an_empty_reserve_opens_with_no_entry_at_all`, `allocating_adds_to_the_balance_and_debits_the_named_source`, `allocating_from_retained_earnings_debits_retained_earnings`, `utilizing_takes_from_the_balance_and_credits_bank_for_capital_purposes`, `any_other_purpose_credits_dividend_payable`, `utilizing_more_than_the_balance_is_refused_and_writes_nothing`, `a_balance_below_the_minimum_is_still_utilizable` No source migration, build, or runtime acceptance was performed.
