# sox.rs design contract

**Contract:** TRUST10-033 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/compliance/src/sox.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Where configured, separate control design from independently observed operating effectiveness and pin exact review cut.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

OperatingEffectivenessUnproven blocks verified audit claim. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-033-A1

Approved policy without execution evidence establishes design only. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Zero-sample control result is NotRun

### Ownership

This file owns design-versus-operation verdict and remediation retest linkage.

### Does not own

This file does not own account penalties, external filings or management execution of remedial actions.

### Invariants

Legacy verdict can pass for zero exceptions and zero samples; keep legacy projection. Qualified operation result requires nonempty eligible exercised evidence over the approved period and versioned rule. Management-declared remediated is not independently retested; a not-run or failed retest keeps the deficiency open.

### Integration

~~~text
Approved control design and independently exercised sample
   ↓
Zero-sample control result is NotRun
   ↓
Control owners and audit readers
~~~

### Scalability

Report planned, completed, excluded and unevidenced sample counts independently.

### Determinism

Freeze test scope, method version, tested cut and explicit threshold relation.

### Resource safety

Reject mismatched count denominators, protect sample identities, preserve earlier finding versions.

### Errors

NotRun, EvidenceIncomplete, RetestFailed.

### Serialization

Control/edition, period, planned and exercised counts, exceptions, approved thresholds, optional verdict.

### Testing

**Proposed; NotRun.** Approved design and zero sampled operations is NotRun. A failed independent retest after a management status change keeps the issue open.


## Canonical future module surface reconciliation (NotRun)

Planned companion `rust/crates/domains/compliance/src/sox/mod.rs.md` is reconciled into this existing flat module companion; the pinned active source remains the sole module root. Exact planned child design contracts: `assessment/mod.rs.md`, `internal_control/mod.rs.md`, `it_general_controls/mod.rs.md`, `reporting/mod.rs.md`, `sox_applicability.rs.md`, `sox_profile.rs.md`, `sox_requirement_mapping.rs.md`. Expose seven planned control metadata interfaces; configured design and independently observed operating effectiveness remain distinct. No nested root is created; no implementation or compatibility migration is performed.

### Preserved archived future design (NotRun)

### Ownership

This file owns the sox module surface contract for Compliance `sox`. The planned target `src/sox/mod.rs` appears in the [pinned master](../COMPLIANCE-DESIGN.md) at source line 960.

### Does not own

This file does not own law, regulator action, independent Audit assurance, offensive security activity, financial decisions, Accounting or Ledger effects, or Access Control permissions.

### Invariants

Design, present implementation and observed operating effectiveness are separate. Empty/unknown test is not a pass. Use approved method and bounded typed rule evaluation; no arbitrary execution or offensive testing. Audit retains assurance ownership. Expose mapped local interfaces: `assessment/`, `internal_control/`, `it_general_controls/`, `reporting/`, `sox_applicability.rs`, `sox_profile.rs`, `sox_requirement_mapping.rs`. Importing them does not activate policy or perform an external action. Keep the [existing flat module](sox.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved control requirements and qualified observed tests
   ↓
sox module surface
   ↓
reviewable control conclusions
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

### Scalability

No semantic limit is imposed on eligible sox module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `NotRun`, `SampleUnqualified`, `CriteriaUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `ControlId`, `Scope`, `ApprovedMethod`, `ControlRevision`, `PopulationRef`, `SampleCount`, `ObservedEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [L](../COMPLIANCE-ACCEPTANCE-162.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


### File-specific proposed acceptance (NotRun)

Toy control C2 carries configured method and no eligible observed operations; retain NotRun even if configured threshold marked pass.

Original acceptance trace: `rust/crates/domains/compliance/COMPLIANCE-ACCEPTANCE-162.md#l`.
