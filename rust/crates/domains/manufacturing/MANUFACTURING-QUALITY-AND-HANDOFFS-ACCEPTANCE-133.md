# Ownership

This file owns the Manufacturing Rev133 acceptance fixtures, case qualifications and implementation gates.

# Does not own

This file does not own safety authority, operational control, deployment approval, legal interpretation or posting.

# Invariants

Manufacturing is design-only at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. A receipt must be scoped by emitter, operation, kind, payload revision and processing outcome. No optimistic display status constitutes proof.

# Integration

```text
synthetic commercial operator, network and demand fixtures
   ↓
Manufacturing quality and independent handoffs acceptance suite
   ↓
Manufacturing implementers and owner-port test harness
```

# Scalability

No semantic limit is imposed on valid service or trip history. Exercise multi-page cases with scoped cursor, TTL/expiry and a fixed authorized snapshot.

# Determinism

Pin effective editions, clock, civil timezone and accepted source order; replay duplicates and deliberately reversed client delivery.

# Resource safety

Use safe Rust; inject faults in isolated tests and narrowly scope credentials. Do not use real vehicles, infrastructure or operating credentials.

# Errors

Test authorization, incompatible editions, competing writes and unknown outcomes separately. Read pending original operation before retry.

# Serialization

Keep machine-readable state, source ID, units and effective time in fixtures; check exact replay and retained prior payload compatibility.

# Testing

## Handoff qualification

M133-A: evidence for a cost line does not qualify an unrefreshed aggregate or establish posting.

Pinned owner: `rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

All eight acceptance fixtures are **NotRun**. Pinned Assets, Workflow, Budgeting and Costing test results qualify only their own implementations. Pinned Costing persists a job cost entry before updating the job aggregate. A qualified purchase or cost entry receipt cannot prove that the aggregate was refreshed, a payable was independently recognized or a journal posted.

### M133-A

**Cost line is not aggregate or posting.** Given a qualified cost line, an unrefreshed job total and no posting proof, show a line without qualified total or posted status. Receive qualified aggregate later but keep posted unknown; any separate ledger receipt has to match original operation and exact scope.

### M133-B

**Current independent qualification.** Given expired qualification, valid prior revision and a separate current incompatible scope, reject qualified scheduling/release. After a matching current disposition only its approved administrative scope advances. No physical action or settings follow.

### M133-C

**One administrative lifecycle.** Exercise six Book contexts (Personal, Household, Community, Hustle, Sole Trader, Company). Keep scheduling proposals, observed delay and qualified availability distinct; same scope/state model, no profile-based grants. Lower assessed delay never overrides a held resource.

### M133-D

**Zero versus unknown coverage.** Use compatible authorized aggregate totals with one missing observation and one verified zero. Report zero for its observed portion, incomplete coverage for missing, and don't extrapolate or call waste recycled without the separate owner receipt.

### M133-E

**Restricted metadata only.** Send status and opaque document-version reference through authorized administrative ingestion. Reject recipe contents, constituent/ratio fields, operating settings, test steps and actuation commands; prevent their retention, emission and use in synthetic administrative simulations.

### M133-F

**Durable owner handoff.** Drop reply after one qualified Inventory or Costing effect, reconcile original operation with owner receipt. Rejected mis-scoped version must not publish or retry effects. Equal quantitative totals with different job/line identifiers remain unresolved.

### M133-G

**Completion independent of lot release.** Record reviewed completion of ten ordinary units and independently qualified release of eight. Inventory accepts six; display ten complete, eight released, six in stock and applicable two still held. Missing quality data or external test report must not become released.

### M133-H

**Work time and employment authority.** Given an approved six-hour time record and a later accepted correction to seven, preserve both editions. Export only qualified time/cost references for Payroll; do not derive wages or mutate approved payroll run. Competency state and scheduled roster remain separate.
