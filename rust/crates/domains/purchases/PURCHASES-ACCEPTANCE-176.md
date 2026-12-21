# Ownership

This file owns acceptance for 289 new Purchases file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity.

# Invariants

Purchases remains design-only at this commit. The [Accounting API and logic](../accounting/src/lib.rs) remain in their owning domain. Purchase inspection evidence and a matched invoice support a proposed obligation; accounting recognition and independently confirmed posting are separate.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Purchases qualification and recovery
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

P01: seven accepted units at USD2 support USD14 of a USD20 bill; USD6 remains disputed with no automatic payment.

Pinned owner: `rust/crates/domains/purchases/PURCHASES-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## P01

**NotRun.** Seven of ten units accepted at USD2 each; only USD14 of USD20 supports matching, leaving USD6 disputed and no automatic payment.

## P02

**NotRun.** A lost response after a durable payable causes lookup of original receipt, and the supplier balance is not applied twice.

## P03

**NotRun.** Offline receipt upload succeeds before inspection. Reader sees received-provisional, not stock or liability accepted.

## P04

**NotRun.** Fixture with partial inspection and missing tax basis reports an explicit unresolved amount, not a qualified posted invoice.
