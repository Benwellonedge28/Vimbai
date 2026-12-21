# Consent Model

**Component:** banking. **Status:** Proposed / NotRun.  
**Scope and trace:** [Exact master requirement](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/BANKING-DESIGN.md#L3311), pinned Git blob 0b4cd0f1f126b32b5287fe4bf876e350994147c8. [Reconciled master](../BANKING-DESIGN.md). Proposed logical design, not evidence that this path or provider is already implemented.

## Contract and inputs

Identity and consent authorities qualify purpose, exact resource, allowed egress, effective window and revocation state.

## Authority and qualified outcomes

Banking owns provider and statement observation/reconciliation evidence, not funds transfer, custody or proof of financial recognition. Record the fixed Book/tenant scope, exact revision or source cutoff, and evidence coverage. Applicable success must come from its named owner. Treat unknown, refused and unqualified as distinct and do not manufacture a success from prior snapshots. A compatible write must preserve original scoped intent/digest and resolve unknown via that identity before retry; a read cannot create or confirm an effect.

## Acceptance and stop

Banking B1: a synthetic account statement scope, exact cutoff and separately qualified owner journal cut. Use revoked-scope synthetic control. Earlier approved consent never permits new ingress/disclosure after current fence. Use private synthetic fixtures and independent owner readback rather than a successful UI, mock or transport response alone. Preserve previous selected state whenever prerequisites cannot qualify. Record exact source, tested candidate and named capability profile; design scope does not authorize any runtime action.

## Compatibility boundary

The existing master and owner-authorized contracts determine features; do not remove existing behavior or assert runtime parity from this document. Safe Rust only for prospective implementation. Error or visibility decisions require qualified provider evidence and current scope.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/banking/BANKING-DESIGN.md:3311](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L3311).

Observed source: Owner master explicitly declares consent narrative; existing file limits banking to provider and statement evidence, not funds custody.

Required boundary: An externally supplied statement-purpose consent metadata record retains exact original account scope, document edition and review state; it cannot establish consent for another statement scope or actually obtain bank data.

**File-specific proposed acceptance (NotRun):** Fictional own account statement purpose note C@1 covers statement S1 only. S2 query shows no qualified consent reference and no account data read or transfer.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns scope-bound consent evidence.

## Does not own

This file does not own effects or source facts outside that lane; an observation cannot authorize funds, settle a payment or post a journal.

## Invariants

Revision 56 source observation at 2187ba166dcc (blob fc7048bd47c302689b5fcbe368026066a8de19b9): The design defines a Banking consent model.
Proposed qualified behavior: Attach grant purpose and epoch to fetch and authorized export separately; revoke before publication prevents any visible detail.

## Integration

```text
authorized issuer, obligation or cash position evidence
   ↓
scope-bound consent evidence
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

Proposed acceptance IDs LQX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
