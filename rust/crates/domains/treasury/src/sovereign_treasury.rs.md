# sovereign_treasury.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Accounts and debts of a country.

| Rule | Where it is tested |
| --- | --- |
| The totals add up every record | Not tested in this file; the reading itself is tested in the database part |

**Contract:** TRUST9-105 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/sovereign_treasury.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Attach public-fund entity/scope, applicable policy and restrictions without inferring governmental mandates from label.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

SovereignTreasuryScopeMismatch blocks improper netting. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-105-A1

Restricted grant cannot count as unrestricted general fund liquidity. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Identifiable fiscal periods and immutable position editions

### Ownership

This file owns fiscal-position record identity, edition lineage and historical projection.

### Does not own

This file does not own fiscal-calendar authority, actual reserve custody, Accounting recognition or the jurisdiction registry.

### Invariants

Legacy set_fiscal_position and get_fiscal_position use country within the old scope; new history requires scoped sovereign entity, fiscal-calendar identity and exact fiscal period. An authorized amendment creates a new edition linked to its superseded edition, not an overwrite. Baseline legacy rows with missing or unresolvable period remain unqualified; migration must not fabricate earlier overwritten periods from a surviving row. Reconcile each record by entity, fiscal period and source relationship, not matching totals alone.

### Integration

~~~text
Authorized fiscal input and calendar identity
   ↓
Treasury fiscal position edition
   ↓
As-of reporting and reconciliation
~~~

### Scalability

Browse scoped years and position editions with fixed snapshot pagination; changing a reporting cutoff starts a fresh view.

### Determinism

Use the supplied effective period and recorded revision; replay must locate the exact prior edition even if a newer period exists.

### Resource safety

Use safe Rust and exact values; limit provisional views to authorized scope and do not activate migration with unresolved legacy mappings.

### Errors

FiscalPeriodUnknown, EditionConflict and SourceMappingMismatch preserve existing history and leave affected migration unqualified.

### Serialization

Record scoped entity and fiscal calendar IDs, period boundaries, currency-tagged values, source record and edition/correction lineage.

### Testing

**Proposed; NotRun.** Load F1 and F2 for the same entity with equal USD 100 totals; both remain independently retrievable. An F1 amendment leaves as-of-original F1 visible. Swapped period links or unknown legacy fiscal dates block cutover.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/sovereign_treasury.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/treasury/TREASURY-DESIGN.md` line 826; direct owner-local child documentation verified: public_funds/mod.rs, fiscal_operations/mod.rs, public_debt/mod.rs, reserves/mod.rs, intergovernmental/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Sovereign treasury root keeps public fund, fiscal, debt, reserve and intergovernmental observation descriptors distinct by period and scope, not one net amount.

Proposed acceptance (NotRun): A fiscal operation observation and public debt record share label and amount but differ period and original IDs; reading returns typed separate references without settlement or official filing.

Named existing case: `rust/crates/domains/treasury/TREASURY-ACCEPTANCE-157.md#q` (NotRun).

### Ownership

This file owns the sovereign treasury module surface contract for Treasury `sovereign_treasury`. The planned target `src/sovereign_treasury/mod.rs` appears in the [pinned master](../TREASURY-DESIGN.md) at source line 826.

### Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

### Invariants

Preserve fiscal period, restricted fund and counterparty identities. A consolidation adjustment never edits source Books. Treasury does not make statutory appropriations or legal determinations; no remit, borrow or move money. Expose declared child interfaces: `fiscal_operations/`, `intergovernmental/`, `public_debt/`, `public_funds/`, `reserves/`. Import is inert and cannot approve or move money. Keep the [existing flat module](sovereign_treasury.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified public mandates, Accounting and corporate scope evidence
   ↓
sovereign treasury module surface
   ↓
sovereign or consolidated cash evidence
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

### Scalability

No semantic limit is imposed on eligible sovereign treasury module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `FiscalPeriodUnknown`, `CounterpartyUnverified`, `RestrictedFunds`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `CountryOrEntityId`, `FiscalPeriod`, `Scope`, `SnapshotId`, `Currency`, `RestrictionRef`, `PairRef`, `OwnerReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [Q](../TREASURY-ACCEPTANCE-157.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
