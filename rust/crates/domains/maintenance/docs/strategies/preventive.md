# Preventive

**Batch 083 implementation handoff reconciliation.** Use pinned inclusive due thresholds and preserve cycle progress across authorized meter resets. See [operation contracts](../../../../../../review/BATCH-083-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-083-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Component:** maintenance. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L3519), pinned Git blob 1e4c54d4ff1d2001e5e94d5229a35f973030dd7f. [Reconciled master](../../MAINTENANCE-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Version schedule inputs, condition categories, work steps, access and authority, with explicit trigger eligibility.

## Authority and qualified outcomes

Maintenance owns equipment condition, plans and work orders; Assets owns financial register, Costing owns cost and Ledger owns commitment. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Maintenance M1: a synthetic equipment record with independently observed condition and effective configuration. Due schedule occurrence is not executed work; planned preventive proof retained and re-evaluated after profile change. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [MAINTENANCE-DESIGN.md](../../MAINTENANCE-DESIGN.md) line 3519. Pinned maintenance master lists docs/strategies/preventive.md as an owner-local narrative at this exact location; predecessor document is retained and no implementation is claimed.

Required invariant: Use stable trigger threshold and equipment/meter generation, retain old meter lineage, never generate duplicate work when readings or messages repeat.

Proposed acceptance (NotRun): An office copier service notice is repeated with the same original reference; keep one candidate record and no duplicate accepted effect.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns proposed preventive trigger qualification.

#### Does not own

This file does not own adjacent domain decisions or independent ledger commitment.

#### Invariants

Revision 58 source observation at 2187ba166dcc (blob 5b47efc00fe245fd825c3c9b0cf1672404b17272): Preventive strategy has a dedicated design.

Proposed qualified behavior: Use stable trigger threshold and equipment/meter generation, retain old meter lineage, never generate duplicate work when readings or messages repeat.

Revision 52 source observation at 2187ba166dcc (blob 5b47efc00fe245fd825c3c9b0cf1672404b17272): Preventive strategy is separate from corrective/condition strategy.

Proposed readiness behavior: Crossing threshold emits one candidate per occurrence; actual completion and new interval need independent proof.

Revision 22 source observation at 2187ba166dcc (blob 5b47efc00fe245fd825c3c9b0cf1672404b17272): The pinned file is a strategy design, not a deployed scheduler.

Proposed protected behavior: Derive stable candidate identity from asset component, policy version and qualifying threshold occurrence. On meter reset preserve exact prior cumulative measure plus new valid delta, and quarantine invalid regressions. Concurrent trigger evaluation may return the prior candidate but cannot duplicate work orders.

Keep existing compatibility data and distinguish actual observations from proposed effects.

#### Integration

```text
verified scope, exact values and owner evidence
   ↓
asset, maintenance or accounting owner module
   ↓
authorized consumer
```

#### Scalability

No semantic limit is imposed on eligible record counts or amount precision. Bound staged working sets and concurrent operations.

#### Determinism

Use immutable source revisions and deterministic ordering.

#### Resource safety

Use Safe Rust and native concurrency; release allocations and transaction resources on failure.

#### Errors

Distinguish invalid, refused, conflict, incomplete and unknown.

#### Serialization

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry stable scope, exact units/amounts and immutable source/cut revisions. Separate physical, contractual and financial receipts.

Protected representation: Serialize meter unit, generation, reading identity, accepted cumulative quantity and threshold occurrence.

Keep exact Money, scoped IDs and versioned receipt types.

#### Testing

Proposed acceptance IDs ASR02, ASR13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OP07, OP08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs FA17, FA18 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Preserve existing compatibility tests; new readiness cases are NotRun.


---
