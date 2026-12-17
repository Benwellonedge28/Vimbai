# benefits_http.rs design contract

**Contract:** TRUST11-009 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/benefits_http.rs). Pinned source sampled (b72dc2899b9972726daf83ab0cc39f5a211f2aef). Source header sampled at pin, fixture requirements proposed below.

## Owned behavior

Pin worker scope and current policy before qualified result.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BenefitsPolicyStale stops altered effect. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST11-009-A1

Eligibility revision changes after preview: no new outcome. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 115 readiness rider: Verify employee records and absence of money effects separately

[Review scope](../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `b72dc2899b9972726daf83ab0cc39f5a211f2aef`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Payroll API qualification suite

**Typed input and preconditions:** Pinned fixture asserts plan state, invalid kind, duplicate enrollment and newest first leave results; synthetic BookScope and operator decision..

**Required result:** Keep legacy outcomes and add independent checks of no new Ledger entries, remittance, or payout in employee management cases.

**Failure/no-effect boundary:** HTTP compatibility and a stored leave row are not payroll or settlement proof.

**Acceptance cases (NotRun):**

- B115-11-A: Duplicate plan assignment returns expected conflict and one enrollment.
- B115-11-B: 3.25-day leave round-trip shows no wage or cash effect.
