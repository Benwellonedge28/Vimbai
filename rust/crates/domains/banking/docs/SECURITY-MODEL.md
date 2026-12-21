# Security Model

**Component:** banking. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/BANKING-DESIGN.md#L3329), pinned Git blob 0b4cd0f1f126b32b5287fe4bf876e350994147c8. [Reconciled master](../BANKING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Consume authenticated facts and operation-specific admissibility from existing authorities, binding subject scope, revision and purpose to each protected effect.

## Authority and qualified outcomes

Banking owns provider and statement observation/reconciliation evidence, not funds transfer, custody or proof of financial recognition. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Banking B1: a synthetic account statement scope, exact cutoff and separately qualified owner journal cut. A changed Book or revoked evaluation must leave owner state and protected output unchanged. Do not store credential values in evidence. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/banking/BANKING-DESIGN.md:3329](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L3329).

Observed source: Owner master declares this narrative; existing scope rejects credential values in evidence and distinguishes provider facts from financial recognition.

Required boundary: Separate the synthetic statement review document reference and ledger receipt status, with exact linked record scope. Review metadata cannot establish actual receipt, grant access or authorize operations.

**File-specific proposed acceptance (NotRun):** A reviewed ordinary business statement reference has no corresponding ledger receipt. Reader reports reviewed reference and posting unknown, with no credential material or transaction effect.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns banking protected workflow checks.

## Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

## Invariants

Revision 56 source observation at 2187ba166dcc (blob bb6d3c391db631450c2bb77af20dd8ebb4d4c023): The design defines Banking security distinct from Treasury policy.
Proposed qualified behavior: Verify provider scope before fetch and user disclosure at release; reject silent cross-tenant reuse of linkage or receipt.

## Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
banking protected workflow checks
   ↓
qualified reconciliation and treasury consumers
```

## Scalability

No semantic limit is imposed on qualified accounts, source lines or historical revisions. Apply explicit budgets and never silently truncate.

## Determinism

Pin approved revisions, units, method and stable ordering.

## Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped, cancellable jobs.

## Errors

Distinguish invalid, incomplete, no authority, stale revision and unknown outcome.

## Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

## Testing

Proposed acceptance IDs LQX02, LQX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
