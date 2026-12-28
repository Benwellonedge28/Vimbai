# disposal_groups.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Assets held for sale together, and the test of what they would fetch. The rules of the calculation are tested in the file.

| Rule | Where it is tested |
| --- | --- |
| Amounts are read and changed in the money the Book keeps now | No test of its own yet; tested in `rust/crates/platform/books/src/configuration/figures.rs` |

**Batch 059 implementation handoff reconciliation.** Group membership, impairment test and sold projection are not individual custody, posting or cash receipts. See [operation contracts](../../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST8-039 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/disposal_groups.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Group only admitted assets under explicable versioned criteria; keep each exact identity and retain charge/reporting history.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AssetGroupScopeConflict forbids foreign membership. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-039-A1

Asset appears under two groups with incompatible active scopes; conflict recorded rather than double counting. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Disposal-group impairment observation recovery

### Ownership

This file owns Disposal-group impairment observation recovery as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Legacy test records a finding before updating the group summary. Qualified aggregate update must resolve the same operation and avoid creating another finding if the record already exists.

### Integration

~~~text
Assets owner evidence
   ↓
Disposal-group impairment observation recovery
   ↓
Disposal-group impairment observation recovery consumer with a pinned Book scope
~~~

### Scalability

Admit bounded source rows and exact-unit work before processing; keep explicit incomplete coverage

### Determinism

Pin scope, policy version and source ordering; original source IDs survive replay

### Resource safety

Use checked arithmetic and cancellation without partial qualified publication

### Errors

Missing or mismatched evidence yields a typed unresolved state without downstream business effects

### Serialization

Version amount, currency, unit, snapshot and provenance separately from compatibility presentation

### Testing

**Proposed; NotRun.** Carry USD100 and observed illustrative value USD70 yields candidate USD30. Failure between record and summary returns PendingProjection; retry preserves original finding; no derecognition or posting.
