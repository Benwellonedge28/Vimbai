# assignments.rs design contract

**Contract:** TRUST6-057 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/classification/assignments.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Admit exact subject, scope, classified object, registry version and assigned actor evidence before recording a change under expected revision.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ClassificationAssignmentStale leaves old attribution unchanged. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-057-A1

Concurrent replacement at shared prior revision admits one assignment; losing input does not widen clearance. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 115 readiness rider: Bind detailed payroll disclosure to scoped and current assignment

[Review scope](../../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `654981de1ee3c4c9e8f25eac9d690c90ecf19de8`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Security policy and employee-data custodian

**Typed input and preconditions:** BookId, SubjectId, active assignment and audience policy; pinned assignment checks exact Book and subject..

**Required result:** Only authorized current scope can render detail; release minimum summary by independent purpose and grant. All negative/opaque receipts avoid private values.

**Failure/no-effect boundary:** Copied assignment, matching department label or cached view permits no new disclosure.

**Acceptance cases (NotRun):**

- B115-08-A: Approved same-Book reviewer may see only assigned relevant subset.
- B115-08-B: Reviewer in another Book cannot use same subject identifier to view private payroll rows.
