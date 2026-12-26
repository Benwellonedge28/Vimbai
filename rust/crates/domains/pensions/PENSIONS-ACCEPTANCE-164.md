# Ownership

This file owns acceptance for 1,084 new Pensions file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own payroll withholding, custodied assets, insurance contracts, actuarial algorithms, identity, ledger posting or movement of money.

# Invariants

Pensions is design-only at this pin. Both the equity/payroll calculator and the [group accounting calculator](../../calculations/group_accounting/src/pension.rs) substituted expected return for zero actual return on the legacy path. Since 2026-12-26 there is one calculator, the second; a return of zero counts as zero, and only a return nobody sent is replaced, with `actual_return_missing` saying so. Preserve compatibility for explicit legacy callers; a qualified path requires independent observed-return evidence and does not substitute an estimate for zero.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Pensions qualification and recovery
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

P02: USD100 deducted and USD80 fund-confirmed leave USD20 outstanding; confirmed amount applies to the right member once.

Pinned owner: `rust/crates/domains/pensions/PENSIONS-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## P01

**NotRun.** An employment correction overlaps previously credited service; retain both facts, resolve overlap before award, and never silently double the credited duration.

## P02

**NotRun.** USD100 deducted and USD80 confirmed by fund leaves USD20 outstanding; apply USD80 once to the right member and leave any unallocated money visible.

## P03

**NotRun.** A transfer of USD500 is approved and the receiving scheme acknowledges a request only; neither final acceptance nor settlement may be recorded.

## P04

**NotRun.** USD1,000 opening assets with zero actual and USD25 expected return, no other flows, remain USD1,000 on the qualified actual basis; missing actual does not establish zero.

## P05

**NotRun.** Two programmes both report a six-month interval; preserve each sourced interval and do not credit twelve months without authorized coordination.

## P06

**NotRun.** USD60 approved and USD40 observed leaves USD20 open; posting a journal cannot mark the remainder settled.

## P07

**NotRun.** A beneficiary was authorized at report generation but is revoked before delivery; do not disclose report bytes or metadata, and retain the original review evidence.

## P08

**NotRun.** Record counts agree but two members' balances were swapped; block cutover. A replay after losing a committed reply must return the original allocation without a second change.
