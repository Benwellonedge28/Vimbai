<!-- Project investment; planned design only, no implementation claimed. -->

# Ownership

This file owns Project investment records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Bind ownership interest and governing Project references without duplicating Project authority. Replay the historical cashflow model under same scope with a changed current budget; original vintage remains unchanged.

# Integration

~~~text
Qualified investment identity, relevant dated owner data, existing measurement or scenario evidence
   ↓
Project investment
   ↓
Authorized scoped administrative and advisory evidence consumers
~~~

# Scalability

Stream scoped source records at pinned cut, reporting incomplete coverage explicitly.

# Determinism

Pin exact values, evidence role, source revision, authorized scope, and deterministic key ordering.

# Resource safety

Use Safe Rust, checked resources and cooperative cancellation; scoped reads never authorize external writes.

# Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict, or NotEvaluated.

# Serialization

Version original IDs, exact typed amounts, timestamp roles and outcome qualifiers.

# Testing

**Proposed; NotRun.** **Appraisal and capital stages (NotRun).** Budget owner approves USD1000, contract owner verifies USD600 committed, cash owner confirms USD400 deployed under the same scope. Preserve all three facts distinctly; do not report full deployment or completed benefits. Appraisal compares frozen cashflow/rate editions and labels scenario assertions independently from realized returns. Module-specific expected behavior: Bind ownership interest and governing Project references without duplicating Project authority. Replay the historical cashflow model under same scope with a changed current budget; original vintage remains unchanged.
