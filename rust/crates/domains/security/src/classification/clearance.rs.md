# clearance.rs design contract

**Contract:** TRUST6-058 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/classification/clearance.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Represent held classification under purpose/scope and observed revision; compare under current admission rules without converting lexical order into rank.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ClearanceNotQualified cannot grant effect admission. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-058-A1

Equal display label with different approved scope supplies no cross-scope dominance. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 115 readiness rider: Validate payroll disclosure labels under current register

[Review scope](../../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `bd69ffe46811053485411e6f431c84b9167c4055`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Security classification authority

**Typed input and preconditions:** Pinned validates Clearance against configured registry; inputs classification version and intended payroll output purpose..

**Required result:** Qualification requires registry validation and current action-specific scoped policy; aggregate and employee-detail outputs consume different approved disclosure rules.

**Failure/no-effect boundary:** A constructed clearance never acts as current payroll grant or sharing consent.

**Acceptance cases (NotRun):**

- B115-07-A: Supported label validates, but nonauthorized reviewer still receives no individual payslip.
- B115-07-B: Removed/unknown classification fails typed payroll disclosure rather than falling back to broad visibility.
