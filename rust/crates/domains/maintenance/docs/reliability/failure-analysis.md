# Failure Analysis

**Component:** maintenance. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L3531), pinned Git blob 1e4c54d4ff1d2001e5e94d5229a35f973030dd7f. [Reconciled master](../../MAINTENANCE-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Preserve observed incident facts and hypotheses with condition chronology, method and cause-grade evidence.

## Authority and qualified outcomes

Maintenance owns equipment condition, plans and work orders; Assets owns financial register, Costing owns cost and Ledger owns commitment. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Maintenance M1: a synthetic equipment record with independently observed condition and effective configuration. Distinguish plausible cause from independently established result. No automatic liability, repair or accounting decision. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [MAINTENANCE-DESIGN.md](../../MAINTENANCE-DESIGN.md) line 3531. Pinned maintenance master lists docs/reliability/failure-analysis.md as an owner-local narrative at this exact location; predecessor document is retained and no implementation is claimed.

Required invariant: Keep time/condition, evidence provenance and cause confidence by component revision; no automatic physical disposal on fault classification.

Proposed acceptance (NotRun): Two office printers have externally attested fault records but only one includes confirmed cause reference; keep other cause unknown.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns failure classification evidence.

#### Does not own

This file does not own Book permission, journal approval or settlement.

#### Invariants

Revision 58 source observation at 2187ba166dcc (blob 12e318c18c04fac77333c4cd535ec408bddfb7a5): The design names failure analysis separately.

Proposed qualified behavior: Keep time/condition, evidence provenance and cause confidence by component revision; no automatic physical disposal on fault classification.

Revision 52 source observation at 2187ba166dcc (blob 12e318c18c04fac77333c4cd535ec408bddfb7a5): Failure analysis belongs to reliability docs.
Proposed readiness behavior: Distinguish observed incident, hypothesis and verified cause; do not clear safety state from classifier output.

#### Integration

```text
authorized operational facts and source evidence
   ↓
failure classification evidence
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

Proposed acceptance IDs ASR04, ASR09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OP08, OP09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
