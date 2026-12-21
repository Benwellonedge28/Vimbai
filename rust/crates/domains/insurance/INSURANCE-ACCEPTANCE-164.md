# Ownership

This file owns acceptance for 771 new Insurance file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Insurance is design-only at this pin. [Finance claim handling](../finance/src/insurance_claims.rs) is legacy runtime behavior: zero coverage limit bypasses the cap and a local approved label is not payment. Preserve that response for explicit legacy callers; qualified handling treats explicit zero as zero, missing as unknown and requires independent settlement evidence.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Insurance qualification and recovery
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

I02: repricing does not mutate an issued quote; zero approved coverage and unknown coverage differ.

Pinned owner: `rust/crates/domains/insurance/INSURANCE-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## I01

**NotRun.** An agent for Book A references the same party in Book B; admission refuses the role without creating a policy or disclosing Book B.

## I02

**NotRun.** A quoted USD100 premium remains unchanged after repricing; a mere quote grants no coverage. A bound policy with explicit zero limit covers zero, while an unknown limit blocks decision.

## I03

**NotRun.** Approve USD80 after adjudicating USD100; USD0 is verified received until evidence arrives. A later partial USD30 receipt leaves USD50 unsettled; replaying it leaves USD50.

## I04

**NotRun.** Two conflicting observations straddle the bound parametric threshold. Preserve both and create no payable until the designated evidence owner resolves them.

## I05

**NotRun.** Approve a USD100 gross claim with 30% ceded. Keep gross USD100; assessed recoverable USD30 does not become cash before a matched receipt.

## I06

**NotRun.** Change assumptions after a USD75 estimate. Preserve the original estimate, create a new reviewed edition and make no journal or payment automatically.

## I07

**NotRun.** A report is assembled but approval is withheld: it cannot be published or transmitted; a report totals snapshot cannot prove a Ledger Services receipt.

## I08

**NotRun.** At restart after a claim decision write but before response, recover the existing decision once. Migration retaining counts but changing beneficiary links is blocked.
