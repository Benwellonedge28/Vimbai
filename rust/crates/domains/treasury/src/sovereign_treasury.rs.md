# sovereign_treasury.rs design contract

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
