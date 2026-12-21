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


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/revenue_recognition.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md` line 953; direct owner-local child documentation verified: contract.rs, contract_combination.rs, performance_obligation.rs, transaction_price.rs, variable_consideration.rs, allocation.rs, recognition/mod.rs, contract_balances/mod.rs, modifications.rs, refunds.rs, warranties.rs, principal_agent.rs, posting.rs, disclosures.rs. The migration is blocked until source, consumers and acceptance pass independently.

Revenue-recognition root exposes source agreement edition, documented obligation, supplied treatment classification and independent recognized-effect receipt references. No report or price label qualifies a new journal.

Proposed acceptance (NotRun): Synthetic obligations O1 and O2 have equal prices; O1 has supplied performance evidence and O2 only proposed edition. Reader returns distinct references and coverage grades without posting.

Named existing case: `ACC103-03` (NotRun).

### Ownership

This file owns the `revenue_recognition/mod` Accounting contract for the revenue treatment and Ledger Services. Planned source: `rust/crates/domains/accounting/src/revenue_recognition/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

### Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

### Invariants

Expose controlled recognition from typed contract facts and delegate durable posting.

Group qualification: Recognize only sourced exact earned increment.

### Integration

```text
approved contract and verified performance facts
   ↓
rust/crates/domains/accounting/src/revenue_recognition/mod.rs
   ↓
revenue treatment and Ledger Services
```

Logical roles: ContractEdition, ObligationId, RecognizedDelta, Operation, Receipt. These are contract roles, not existing signatures or data types at this pin.

### Scalability

No semantic limit is imposed on eligible scoped `revenue_recognition` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

### Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

### Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

### Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

### Serialization

Carry ContractEdition, ObligationId, RecognizedDelta, Operation, Receipt with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

### Testing

[ACC103-03 acceptance](../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.
