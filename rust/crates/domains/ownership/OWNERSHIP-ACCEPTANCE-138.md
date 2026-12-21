# Ownership

This file owns integrated acceptance for the 471 new Ownership companions pinned at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. These are proposed runtime scenarios, not completed implementation.

# Does not own

This file does not own legal conclusions, authorization policy approval, funds movement, runtime activation or decisions reserved for Equity, Accounting and Ledger.

# Invariants

At the pin, [Equity share_events.rs](../equity/src/share_events.rs) documents over-acceptance and one counted unit per renunciation regardless of quantity. Retain the legacy response meaning at its boundary; the new qualified workflow must enforce exact conserved quantities, proper scope and original operation identity. Ownership has no implemented crate at this pin.

# Integration

```text
Pinned owner contracts, fixtures and legacy outputs
   ↓
Ownership independent acceptance
   ↓
implementation and upgrade gate
```

Implement in phases: identity and register; effective title and rights; scoped command/owner outcome handling; then exact entitlement and graph consumers, migration, and regression. Never activate a migrated writer before matching independently verified owner evidence.

# Scalability

No semantic limit is imposed on legitimate amounts of records or eligible quantities. Measure representative workloads with policy-limited buffers and explicit continuation.

# Determinism

Pin rule edition, effective/recorded time, scopes and exact fixture arithmetic. Persist seeds and compare original and corrected editions separately.

# Resource safety

Use isolated stores and owner fakes based on approved contracts; do not transfer funds or alter external registers in tests.

# Errors

Track NotRun, Blocked, Failed and Passed distinctly. A passing documentation gate does not promote a proposed runtime fixture.

# Serialization

Serialize fixture scope, issuer/class and interest identities, exact units/rational denominators, source edition and owner receipt kind. Missing or unavailable is never zero.

# Testing

## Handoff qualification

D138-B: reject seven against six remaining after renunciation; apply six once and preserve historical basis across a split.

Pinned owner: `rust/crates/domains/ownership/OWNERSHIP-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## D138-A

**Identity and ownership scope (NotRun).** Two unrelated issuers use the same class label and two holders use the same name. Register 100 units in each exact issuer/class with stable IDs. An approval from the other issuer or a Book user role cannot commit a transfer. A same-owner profile change preserves historical IDs and grants no access; test across Personal, Household, Community, Hustle, Sole Trader and Company.

## D138-B

**Exact corporate actions and legacy compatibility (NotRun).** Against an entitlement of ten units, record a qualified renunciation of four. Let two concurrent requests try to accept six and seven units: reject seven even if it arrives first; accept six once. At cutover, retain the legacy API’s documented response but never promote its permitted excessive acceptance or one-per-renunciation result as qualified. A valid 2-for-1 split of ten units yields twenty, with a new declared quantity basis and unchanged historical edition.

## D138-C

**Control, graph and incomplete evidence (NotRun).** Entity A owns 1/2 of B and B owns 1/2 of C on one compatible complete economic path. The candidate economic interest through that path is exactly 1/4 under approved policy, not control. Add a circular or duplicated path without supporting policy: preserve original graph and return unresolved for affected aggregation; never silently exclude the path to produce a certain result.

## D138-D

**Rights and exercise (NotRun).** One interest has economic rights without ordinary vote and an independently confirmed reserved-matter consent right. Do not deny the reserved right based only on ordinary vote policy. In a separate employee grant, trigger award, vest and exercise independently; only confirmed issuance changes outstanding units. A revocation or stale record-date revision prevents new application, not reading historic qualified outcomes.

## D138-E

**Independent custody and succession evidence (NotRun).** For a qualified 60-unit pooled position, owner confirms identifiable interests of 25 and 20; remaining 15 stays unassigned, not distributed equally. A succession authorization affecting 10 units of the first interest creates no Book grant, distribution payment or title change without its own receipts. Independently approved restriction remains tied to qualified inherited units.

## D138-F

**Temporal and offline replay (NotRun).** On device D, record a proposed transfer of eight units on scoped edition 9. Authority is revoked before reconnect; retain draft but do not move title. Separately, inject a lost reply after an authorized transfer commits; same original ID and intent resolves once, altered units conflict. A backdated correction produces a distinct restated view without changing the prior recorded cutoff.

## D138-G

**Register and financial independence (NotRun).** Ten registered shares at USD2 subscription price imply USD20 subscribed basis, not paid. Confirm USD12 received and applied to stated scope. Keep USD8 unpaid and qualify Ledger effect only when matching owned durable receipt is present. An equal USD12 receipt for another issuer or Book does not qualify, and ownership does not initiate payout.

## D138-H

**Migration mismatch and measured scalability (NotRun).** Import same counts and quantities with one legacy class mapped to wrong stable issuer; block activation. Preserve legacy responses and immutable historical source. For projected scale, record seed, dataset and configuration, compare correctness against small reference and vary breadth/depth plus restriction mix before interpreting benchmarks.
