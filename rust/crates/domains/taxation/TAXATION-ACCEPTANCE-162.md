# Ownership

This file owns acceptance for 1,371 new Taxation file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Existing [tax obligation compliance](src/compliance.rs) preserves a historical filing route that can use the obligation amount when none is supplied; that record must not become externally accepted, paid or posted by default. [Rates](src/rates.rs) and [planning](src/planning.rs) maintain legacy outputs; qualified determinations need approved jurisdiction, receipt and rule editions. Keep legacy APIs active while adding evidence-qualified paths, and treat all example rates as synthetic.

- `rust/crates/domains/taxation/src/accounting/mod.rs.md` (planned; not present at the pinned draft head) overlaps [accounting.rs](src/accounting.rs). Keep the flat module active, introduce qualified child interfaces first and migrate one root atomically only when compatibility is verified.
- `rust/crates/domains/taxation/src/compliance/mod.rs.md` (planned; not present at the pinned draft head) overlaps [compliance.rs](src/compliance.rs). Keep the flat module active, introduce qualified child interfaces first and migrate one root atomically only when compatibility is verified.
- `rust/crates/domains/taxation/src/planning/mod.rs.md` (planned; not present at the pinned draft head) overlaps [planning.rs](src/planning.rs). Keep the flat module active, introduce qualified child interfaces first and migrate one root atomically only when compatibility is verified.
- `rust/crates/domains/taxation/src/rates/mod.rs.md` (planned; not present at the pinned draft head) overlaps [rates.rs](src/rates.rs). Keep the flat module active, introduce qualified child interfaces first and migrate one root atomically only when compatibility is verified.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Taxation qualification and recovery
   ↓
qualified cash evidence and accounting owners
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use only scoped inert test records. No offensive test, legal filing, funds movement, punitive decision, actual data deletion or communication.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

Synthetic rule editions only: distinguish missing from approved zero; remote ACK cannot establish acceptance, settlement or posting.

Pinned owner: `rust/crates/domains/taxation/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## A

**NotRun.** Same taxpayer reference exists across two scopes. Without qualified jurisdiction and effective rule edition, return unresolved context, not a generic rate or legal determination.

## B

**NotRun.** Synthetic tax base USD 100, approved fixture rate 0.10 yields USD 10 candidate; missing rate produces UnknownRate, not 0. An explicitly approved zero rate remains a separate outcome.

## C

**NotRun.** A fixture has an assessed line plus a possible exemption with no evidence. Keep exemption unresolved; qualification requires independently reviewed evidence and never rewrites historical determination.

## D

**NotRun.** Overlapping source claims and two plausible applicable frameworks in a synthetic fixture require supervised review; no automatic selection or claim of accepted treatment.

## E

**NotRun.** A USD 10 return passes schema validation and receives a transport ACK. It remains acknowledged but not accepted, paid or posted without distinct qualified evidence.

## F

**NotRun.** A verified USD 6 payment against USD 10 due is unapplied and does not reduce outstanding yet. Once applied to correct obligation, USD 4 remains. Replaying original application changes nothing.

## G

**NotRun.** A qualified tax calculation USD 10 is assessed and filed, but without Ledger Services receipt it must not appear as Posted. Lookup original scoped operation after a lost reply.

## H

**NotRun.** An organization has no loaded obligation snapshot. Do not report complete compliance from missing data. A revoked employee cannot retrieve names, taxpayer refs or stored amounts.

## J

**NotRun.** Restore one recorded result after a lost ACK with original ID; no duplicate assessment. A taxpayer-swapped pair with equal totals blocks cutover, preserving legacy records.
