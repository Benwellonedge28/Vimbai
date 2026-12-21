# Ownership

This file owns acceptance for 990 new Partnerships file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

# Invariants

[Legacy dissolution](src/dissolution.rs) defaults absent creditor payment to the amount owed. Preserve the legacy response only as a legacy projection; qualified closing requires separately confirmed payment, explicit waiver or approved reserve. Do not derive postings from projection results.

- `rust/crates/domains/partnerships/src/agreement/mod.rs.md` (planned; not present at the pinned draft head) overlaps [agreement.rs](src/agreement.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.
- `rust/crates/domains/partnerships/src/changes/mod.rs.md` (planned; not present at the pinned draft head) overlaps [changes.rs](src/changes.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.
- `rust/crates/domains/partnerships/src/dissolution/mod.rs.md` (planned; not present at the pinned draft head) overlaps [dissolution.rs](src/dissolution.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.
- `rust/crates/domains/partnerships/src/figures/mod.rs.md` (planned; not present at the pinned draft head) overlaps [figures.rs](src/figures.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.
- `rust/crates/domains/partnerships/src/groups/mod.rs.md` (planned; not present at the pinned draft head) overlaps [groups.rs](src/groups.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.
- `rust/crates/domains/partnerships/src/revaluation/mod.rs.md` (planned; not present at the pinned draft head) overlaps [revaluation.rs](src/revaluation.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Partnerships qualification and recovery
   ↓
qualified domain evidence and Accounting intake
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use synthetic scoped records only. No live disbursements, filings, private member data or external requests.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

USD100 committed with USD60 evidenced leaves USD40 outstanding separately from a partner loan; preserve approved residual-cent allocation on reordered inputs.

Pinned owner: `rust/crates/domains/partnerships/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## P01

**NotRun.** A partner holds 30 percent economic interest but has no current Book grant. The interest remains reportable by an authorized viewer and the partner receives no access.

## P02

**NotRun.** USD100 committed and USD60 received remain USD100 committed, USD60 proven and USD40 outstanding; a separate USD20 partner loan does not increase capital.

## P03

**NotRun.** Allocate USD100.01 at equal approved ratios using recorded cent-residual rule: totals equal USD100.01; changing the partner sort order cannot change recipient of the cent.

## P04

**NotRun.** A valuation supports new terms on July 1 but the proposed transfer lacks approval; the June and July effective partner ledgers retain prior ownership and the proposal remains pending.

## P05

**NotRun.** USD3,000 owed, no payment evidence: keep USD3,000 outstanding and block an unrestricted residual distribution. USD2,500 confirmed alone leaves USD500; a separately authorized waiver confirms any reduction.

## P06

**NotRun.** Three participants pledge USD20 each but only two contributions are verified. Pool shows USD40 confirmed and USD20 outstanding; proposed USD60 payout is blocked.

## P07

**NotRun.** Revoke a recipient after dissolution report generation but before issue. The report is not delivered or exposed by search, and the evidence chain records the denied release.

## P08

**NotRun.** Fail after durable contribution application but before reply. A lookup by original operation returns the same result; changing linked partner during cutover blocks migration despite equal totals.
