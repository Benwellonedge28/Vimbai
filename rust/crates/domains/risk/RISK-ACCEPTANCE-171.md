# Ownership

This file owns acceptance for 629 new Risk file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Risk remains design-only. [Existing Treasury risk computation](../treasury/src/treasury_risk.rs) applies compatibility assumptions where inputs are omitted. Keep legacy behavior explicitly labelled; qualified measurement requires evidence or approved assumptions and must not present a modeled value as verified current exposure.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Risk qualification and recovery
   ↓
authorized risk, asset, register and Accounting consumers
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

R02: keep USD100 and EUR100 separate without approved conversion; an unresolved indicator is not a permanent penalty.

Pinned owner: `rust/crates/domains/risk/RISK-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## R01

**NotRun.** Two Books define different approved limits; identical exposure does not borrow the other Book's thresholds or approvals.

## R02

**NotRun.** USD100 measured exposure and EUR100 exposure have no approved FX basis. Keep both scoped amounts instead of collapsing into 200 or silently assuming a rate.

## R03

**NotRun.** A supplier risk survey is missing responses; keep the assessment incomplete and do not report compliance established.

## R04

**NotRun.** An indicator prompts follow-up, and an operator marks case reviewed. With no owner evidence the treatment stays unresolved and no permanent user penalty is applied.

## R05

**NotRun.** An approved risk report is revoked for a recipient before handoff; no title or payload leaks, and approval remains historically recorded.

## R06

**NotRun.** Equal risk counts with swapped evidence fail cutover. A lost acknowledgement after durable treatment record creation does not produce a second treatment entry.
