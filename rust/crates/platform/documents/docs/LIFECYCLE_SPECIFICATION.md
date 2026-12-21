# LIFECYCLE SPECIFICATION

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md), §58. No replacement, code or runtime claim.

## Design boundary

Track draft, ready, issued, superseded and canceled as separate states. Qualified issuance binds current policy, revision and numbering authority. Corrections append linked transitions.

## Acceptance and refusal

Two qualified attempts against one draft cannot both publish. Lost acknowledgment resolves original issued result, not a new number.


## Issued edition survives uncertain delivery and correction

### Ownership

This file owns numbered scoped document issuance and preserved history.

### Does not own

This file does not own transport receipt or assigning a ledger effect.

### Invariants

Bind exact draft, approval and current numbering authority. Lost issue response resolves original owner receipt; no duplicate issue. A preview or transport acknowledgement remains independent. Correction is a linked new edition, never rewrite of issued bytes.

### Integration

~~~text
Approved draft and numbering authority
   ↓
Issued edition survives uncertain delivery and correction
   ↓
Documents registry
~~~

### Scalability

Resolve by exact scoped operation, not recent lists.

### Determinism

Pin draft and authorization editions.

### Resource safety

Conditional issue preserves original and denies stale approval.

### Errors

IssuanceUnknown, ApprovalEditionMismatch, NumberAssigned.

### Serialization

Document/issue and operation IDs, number and separate delivery category.

### Testing

**Proposed; NotRun.** Lose reply issuing A; original number returns. B is a linked correction, not altered A.
