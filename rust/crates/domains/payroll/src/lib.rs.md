# lib.rs design contract

**Contract:** TRUST8-082 · **Owner lane:** Payroll · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payroll/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose payroll control and exact approved results to Accounting, never initiate fund transfer.

## Boundary and compatibility

Payroll owns approved outcome facts, not money movement or posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PayrollAuthorityUnavailable leaves calculation provisional. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-082-A1

Qualified calculation without employer acceptance is not approved, posted or paid. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 115 readiness rider: Preserve benefits facade and scope of payroll evidence

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `9e1de0fe3f2805ccdfdae7105df2d64d96fb00b6`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Payroll owns eligibility and inputs; Accounting and Ledger Services qualify settlement

**Typed input and preconditions:** Book, EmployeeRef, Period, exact gross/deduction set and optional receipts; pinned module exposes benefits/enrollment/leave, not payroll execution..

**Required result:** Define separate typed facts ProposedRun, RecognizedLiability, ObservedExternalMovement and Applied; preserve existing facade and no payout capability.

**Failure/no-effect boundary:** Same amount across Books, incomplete deduction evidence and guessed policy cannot qualify. Observation is not application.

**Acceptance cases (NotRun):**

- B115-09-A: USD1000−150=850 calculates net candidate without posting or payout.
- B115-09-B: Qualified liability850 with outside movement850 remains until separately applied; separate Book movement cannot match.
