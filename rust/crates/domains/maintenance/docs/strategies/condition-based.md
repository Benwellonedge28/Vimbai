# Condition Based

**Component:** maintenance. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L3522), pinned Git blob 1e4c54d4ff1d2001e5e94d5229a35f973030dd7f. [Reconciled master](../../MAINTENANCE-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Use calibrated measurement/unit and versioned bounded thresholds, criteria edition and current safety policy.

## Authority and qualified outcomes

Maintenance owns equipment condition, plans and work orders; Assets owns financial register, Costing owns cost and Ledger owns commitment. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Maintenance M1: a synthetic equipment record with independently observed condition and effective configuration. Missing stale sensor evidence does not imply healthy or automatically move equipment into operation. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [MAINTENANCE-DESIGN.md](../../MAINTENANCE-DESIGN.md) line 3522. Pinned maintenance master lists docs/strategies/condition-based.md as an owner-local narrative at this exact location; predecessor document is retained and no implementation is claimed.

Required invariant: Qualify sensor owner, unit, generation and window; refuse stale/unknown observations, no duplicated trigger on repeated report.

Proposed acceptance (NotRun): A copier condition assessment cites prior source revision but current observation absent; preserve historical observation and unresolved current record.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns condition-driven maintenance candidates.

#### Does not own

This file does not own Book permission, journal approval or settlement.

#### Invariants

Revision 58 source observation at 2187ba166dcc (blob d3c08767dbc4c5cf6ef1e216dabe40342f5d708d): Condition-based strategy is distinct in Maintenance.

Proposed qualified behavior: Qualify sensor owner, unit, generation and window; refuse stale/unknown observations, no duplicated trigger on repeated report.

Revision 52 source observation at 2187ba166dcc (blob d3c08767dbc4c5cf6ef1e216dabe40342f5d708d): Condition strategy is separately documented.
Proposed readiness behavior: Admit calibrated observations and uncertainty; stale or withheld measurement cannot declare ready or safe.

#### Integration

```text
authorized operational facts and source evidence
   ↓
condition-driven maintenance candidates
   ↓
qualified operation, costing and accounting owners
```

#### Scalability

No semantic limit is imposed on eligible lots, equipment, jobs or measured outputs. Enforce scoped resource budgets.

#### Determinism

Freeze exact inputs, digest, configuration cut and readiness probe generation.

#### Resource safety

Use bounded work; do not expose privileged telemetry or mutate active state from an unqualified check.

#### Errors

Distinguish refused, failed, NotRun, unqualified and unknown outcome.

#### Serialization

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry stable scope, exact units/amounts and immutable source/cut revisions. Separate physical, contractual and financial receipts.

#### Testing

Proposed acceptance IDs ASR11, ASR13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OP07, OP09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
