<!-- Keep policy proposal and qualified present obligation separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep policy proposal and qualified present obligation separate for ProposalRef and explicit evidence.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Reorganization discussion not proof of liability

# Integration

~~~text
Scoped ProposalRef and explicit evidence
   ↓
Keep policy proposal and qualified present obligation separate
   ↓
Authorized restructuring review
~~~

# Scalability

Use scoped restructuring indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous restructuring status.

# Serialization

Versioned scope, ProposalRef and explicit evidence, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Legacy default true remains only compatibility.
