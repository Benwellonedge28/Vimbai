# fixed_assets_register.rs design contract

**Batch 059 implementation handoff reconciliation.** The legacy disposed label can arise from depreciation or explicit disposal; do not auto-migrate it into qualified retirement. See [operation contracts](../../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST8-041 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/fixed_assets_register.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Assign immutable scoped asset IDs, revisioned status and exact cut; approved purchase/accounts references remain external.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AssetRegisterRevisionConflict prevents stale mutations. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-041-A1

Two updates contend for same revision; all historical views retain prior exact values. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Commissioning is separate from receiving asset

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `412cb17867ac492d0aae6d1ad4b632494d1c0d81`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Assets register with Accounting interpretation

**Typed input and preconditions:** AssetId, receipt/acquisition refs, CostBasisRevision, InServiceDecision and expected revision; pinned stores cost and accumulated depreciation/NBV..

**Required result:** Retain purchase receipt and commissioning independently, opening depreciation only after supported activation evidence.

**Failure/no-effect boundary:** Invoice alone does not commission asset or prove posting.

**Acceptance cases (NotRun):**

- B114-18-A: Eligible approved receipt plus separately evidenced commissioning links once.
- B114-18-B: Conflict on same capitalization identity preserves original basis and schedules.
