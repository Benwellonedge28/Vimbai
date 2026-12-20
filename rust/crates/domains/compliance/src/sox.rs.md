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
