# Credit Facilities

**Component:** treasury. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/TREASURY-DESIGN.md#L1234), pinned Git blob 01d7d8a63e57342b4b0e9811d26d98b80eb267f7. [Reconciled master](../TREASURY-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Bind external facility identifier, limit/revision, dated availability and counterparty evidence; no new credit issuance.

## Authority and qualified outcomes

Treasury observes positions and models alternatives. No custody, deal execution, payment initiation, financial posting or legal determination. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Treasury T1: one exact scoped cash observation and one named dated scenario at the same currency/cut. Available and utilized limit remain separately sourced; absent lender evidence is not an unrestricted usable limit. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [TREASURY-DESIGN.md](../TREASURY-DESIGN.md) line 1234. Credit facilities are separately identified in Treasury documentation.

Required invariant: Record supplied facility limit, utilized and reserved capacity separately at the exact source cutoff; absence of a current lender observation means unknown usable capacity, never cash or authority to draw.

Proposed acceptance (NotRun): Facility A has a reviewed limit USD 100 at time T1 and an observed drawn USD 40; at later T2 lender evidence is absent. Preserve historical observations and report current usable capacity unknown.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns facility headroom and authorization.

#### Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

#### Invariants

Revision 56 source observation at 2187ba166dcc (blob d87457a26407021979e71610cac91bb05a3638b5): The design defines credit facilities as distinct from cash.
Proposed qualified behavior: Serially guard exact limit, drawn and held financial capacity; no automatic funding action, and stale approvals cannot increment available credit.

#### Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
facility headroom and authorization
   ↓
qualified reconciliation and treasury consumers
```

#### Scalability

No semantic limit is imposed on qualified accounts, source lines or historical revisions. Apply explicit budgets and never silently truncate.

#### Determinism

Pin approved revisions, units, method and stable ordering.

#### Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

#### Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

#### Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

#### Testing

Proposed acceptance IDs LQX06, LQX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
