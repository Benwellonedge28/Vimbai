# Ownership

This file owns acceptance for 317 new Maintenance file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement.

# Invariants

Maintenance remains design-only at this commit. [Existing Assets register](../assets/src/fixed_assets_register.rs) owns asset records. Keep independent evidence for a maintenance work state, stock changes, review and Accounting receipt. These contracts cover newly mapped persistence, recovery and verification paths, not equipment-control procedures.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Maintenance qualification and recovery
   ↓
qualified restart, review and financial owners
```

Implement scoped types and owner receipts first; then implement verified resume, compatibility projections, separate authority activation and staged cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use synthetic scoped records only. No live provider contacts, unrelated disclosures or modification of authoritative financial data.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

M02: recover original scoped acceptance after lost reply without double application.

Pinned owner: `rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## M01

**NotRun.** Work order closes but inspection fails. Availability remains blocked, and no posting or automatic return to service occurs.

## M02

**NotRun.** A crash follows durable work-order acceptance. Retrieve original result only; migration with an equally numbered but mismatched asset is refused.

## M03

**NotRun.** Offline technician records a draft inspection marked pending. Reconnection without current approval preserves draft and produces no owner release or Ledger Services effect.

## M04

**NotRun.** Run approved synthetic tests with a failed inspection after completed repair; authorized release stays blocked on every configured backend until the exact evidence exists.
