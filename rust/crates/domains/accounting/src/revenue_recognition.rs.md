# revenue_recognition.rs design contract

**Batch 067 implementation handoff reconciliation.** Retain legacy omitted-amount and allocation semantics; don't call recognition on receipt, application or refund unless separately authorized earned-performance evidence qualifies. See [operation contracts](../../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST7-051 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/revenue_recognition.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind exact obligations, satisfaction, prior receipts and qualified policy; propose eligible delta only.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RecognitionEvidenceIncomplete blocks proposal. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-051-A1

Billing alone without satisfaction cannot authorize revenue recognition. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Recognition against enduring obligation identity

### Ownership

This file owns earned increment qualification and durable evidence for a specific obligation revision.

### Does not own

This file does not own contract acceptance authority or defining a ledger receipt.

### Invariants

Legacy recognise_revenue addresses obligations by list index and posts before updating the contract record. Qualified route uses stable obligation identity with source edition and authorized evidence. Migration maps old index only within the exact old revision. Derive incremental earned amount and repair interrupted projections from the original verified receipt, never by reissuing.

### Integration

~~~text
Qualified contract-obligation change and original posting evidence
   ↓
Recognition against enduring obligation identity
   ↓
Recognized revenue views and close
~~~

### Scalability

Page scoped milestones and amounts including disallowed increments; no schedule-size semantic cap.

### Determinism

Freeze source identity, evidence revision and cumulative earned cut; reordering rows cannot change the target.

### Resource safety

Use exact Money and owner-authorized cap checks; treat partial state as unresolved.

### Errors

ObligationMappingMissing, RecognitionConflict, EffectUnknown.

### Serialization

Contract/obligation/revision, original operation, earned increment and receipt lineage.

### Testing

**Proposed; NotRun.** Post a USD 20 increment for obligation X then lose reply before view update. Reorder contract rows; recovery still updates X once, never the former index's new occupant.
