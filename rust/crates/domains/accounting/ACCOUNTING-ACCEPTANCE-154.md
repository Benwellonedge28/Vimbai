# Ownership

This file owns acceptance for 83 new Accounting file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own budget availability, stock, contract authority, banking settlement, cost attribution formulas, access grants or independent proofs of ledger commitment.

# Invariants

The current [bank reconciliation](src/bank_reconciliation.rs), [cashbook](src/cashbook.rs), [intercompany](src/intercompany.rs) and [expense](src/expenses.rs) paths remain in service. Require scope and independent source/receipt evidence when promoting a legacy result. No source rewrite, no direct second posting and no backend qualification by mere similarity.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Accounting qualification and recovery
   ↓
authorized consumers and independent financial evidence
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with explicit configured budgets and complete contents.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Never carry out live financial transfers, source mutation beyond owned test records, or real regulatory/authority actions.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

N: independently evidence USD80 allocations and retain USD20 unassigned from a USD100 pool.

Pinned owner: `rust/crates/domains/accounting/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## L

**NotRun.** An intent is accepted but posting reply is lost. Lookup by original operation yields the same verified receipt once, or explicitly unresolved; no new intent or duplicate journal is allowed.

## M

**NotRun.** Two USD 30 statement rows share a reference. Do not match the first automatically, and do not treat an unqualified USD 30 observation as applied or posted.

## N

**NotRun.** A USD 100 pool has USD 80 evidenced allocations and USD 20 unassigned. Preserve all amounts and do not recognize a fabricated USD 20 allocation.

## P

**NotRun.** Run a separately configured backend fixture for complete source-to-receipt behavior. A missing database means NotRun; equal totals with mismatched IDs fail.
