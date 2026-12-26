# lib.rs design contract

## As built, 2026-12-26

Two modules run today: `benefits` (plans, enrolment and leave) and `payroll_runs`, specified by [its folder page](payroll_runs/mod.rs.md). Everything
below is the earlier design.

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


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/domains/payroll/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/payroll/src/lib.rs). Start at the pinned review anchor **mod benefits**, line 9; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/domains/payroll/src/lib.rs:9` (`pub mod benefits;`): The payroll crate declares a benefits module owning administrative record operations.

Revision 59 source observation at 2187ba166dcc (blob 9e1de0fe3f2805ccdfdae7105df2d64d96fb00b6): The current crate exports benefits and leave via the benefits module.

Proposed qualified behavior: Keep existing facade stable while planned run APIs receive immutable scoped HR evidence, not mutable employee records or executable payment commands.

Revision 19, source observation at 2187ba166dcc (Git blob 9e1de0fe3f2805ccdfdae7105df2d64d96fb00b6): Pinned lib.rs exports benefits; domain ownership of protected runs is a target, not an existing module declaration.

Proposed protected behavior: Expose protected run orchestration only once the run lifecycle and owner ports pass the design gate. Keep benefits functions and type names compatible. Do not implement rates, identity verification, accounting treatment or ledger persistence inside Payroll.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Expose benefit-plan and observed employee-enrolment metadata as separate results; one module export cannot establish all operations executed.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/domains/payroll/src/lib.rs
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Encode versioned worker and employment identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Protected representation: Version target commands separately from legacy payloads; any Book profile that does not have the capability gets an explicit unavailable response.

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Use synthetic plan list result with one record and enrollment lookup NotRun; facade reports both independent states rather than plan implying enrollment.

Proposed acceptance IDs WFX01, WFX02, WFX03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PR03, PR13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1058 · rust/crates/domains/payroll/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/payroll/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/payroll/src/lib.rs.md)

Source Git blob: 9e1de0fe3f2805ccdfdae7105df2d64d96fb00b6. Companion SHA-256: b8d1deb08b4f1ec4be300b1861558b75053502d20327d5c286c27d5cf70a9acb.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/payroll/Cargo.toml): vimbai_service_payroll. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod benefits, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/payroll/src/lib.rs#L9)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
