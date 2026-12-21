# Architecture

**Contract:** TRUST3-AU-01 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4104](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4104). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Route provider evidence through authorization and immutable intake, then engagement workflows to reviewed opinions. Source adapters never own findings or postings.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

DependencyBoundaryViolation if adapter requests ledger mutation.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-01-A1)

Inject adapter that proposes posting; no posting request leaves Audit.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns audit component architecture.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/lib.rs:14` (`pub mod engagement;`): The audit crate exposes engagement logic separately from sampling and compliance modules.

Revision 54 source observation at 2187ba166dcc (blob 53e4541b144b35fbba729d2913581a640d15f987): The document describes Audit architecture in the Audit directory.
Proposed protected behavior: Separate basis intake, evidence ledger, opinion decision and dissemination; use typed immutable records between them and prohibit write ports to source systems.

Reconciliation rule: Maintain independent engagement, sample and review result ownership and prevent a successful lookup in one module being treated as success in the others.

# Integration

```text
authorized scoped source evidence
   ↓
audit component architecture
   ↓
qualified assurance and reporting consumers
```

# Scalability

No semantic limit is imposed on evidence units or historical editions. Charge explicit resource budgets.

# Determinism

Freeze versioned assumptions, scope, units and stable ordering.

# Resource safety

Use bounded Safe Rust and do not hold mutation locks while waiting for other owners.

# Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

# Serialization

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

# Testing

File-specific proposed acceptance (NotRun): Use three mock owner responses with engagement available, sampling unanswered and review pending; combined architecture display shows separate states.

Proposed acceptance IDs ASX03, ASX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]