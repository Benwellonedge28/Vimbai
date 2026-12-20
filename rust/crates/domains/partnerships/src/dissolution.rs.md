# dissolution.rs design contract

**Contract:** TRUST9-065 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/partnerships/src/dissolution.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Model sourced liabilities and agreement restrictions at complete frozen cut; no funds distributed by simulation.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DissolutionCoverageIncomplete stops qualified distribution. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-065-A1

Missing creditor balance isn't treated as zero; no transfer execution. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Creditor residual before dissolution distribution

### Ownership

This file owns creditor-level residual coverage and readiness to propose a distribution.

### Does not own

This file does not own routing money, waiving creditor claims, authorization or posting.

### Invariants

Legacy dissolve treats missing paid as owed and emits completed; never read these as qualified evidence. Deduct only confirmed applied amounts or separately authorized scoped waivers; enforce one application per receipt. Unknown creditor coverage or a positive residual under the governing agreement blocks an unrestricted residual proposal. Explicit zero and no evidence remain separate.

### Integration

~~~text
Frozen creditor obligations and qualified payment/waiver evidence
   ↓
Creditor residual before dissolution distribution
   ↓
Dissolution review and authorized reporting
~~~

### Scalability

Stream creditors and payments per scoped basis; uncovered creditor partitions block full coverage even if known creditors are clear.

### Determinism

Freeze creditor revision, Book, currency and original application IDs; preserve a traceable sum per creditor.

### Resource safety

Use exact Money and keep draft allocation free of external effects.

### Errors

UnverifiedPayment, CoverageIncomplete, CreditorResidualOpen.

### Serialization

Creditor and liability IDs; exact incurred, applied, waived and outstanding amounts; evidence status.

### Testing

**Proposed; NotRun.** USD 3,000 owed and no payment evidence leaves USD 3,000 outstanding. Verified application of USD 2,500 leaves USD 500 until separately authorized waiver or application.
