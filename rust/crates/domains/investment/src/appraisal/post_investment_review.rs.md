<!-- Post investment review; planned design only, no implementation claimed. -->

# Ownership

This file owns Post investment review read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Compare original frozen assumptions with independently qualified outcomes and known gaps.

# Integration

~~~text
Qualified owner scope, instrument/position identity and existing observations
   ↓
Post investment review
   ↓
Authorized scoped evidence consumers, advisory planning and independent review
~~~

# Scalability

Read pinned, scoped ranges with stable ordered keys; bound resources, expose partial coverage and retain cut in continuation.

# Determinism

Identify exact original subject, owner, typed Money/units, observation role, effective and recorded cuts, and rule edition.

# Resource safety

Safe Rust only, with checked arithmetic and resource budgets; no credential handling or effects from read paths.

# Errors

ScopeMismatch, EvidenceIncomplete, UnsupportedEdition, or SourceRevisionConflict.

# Serialization

Serialize original scoped IDs, source cut and independent status roles; absence, explicit zero and unknown differ.

# Testing

**Proposed; NotRun.** **Appraisal and capital stages (NotRun).** Budget owner approves USD1000, contract owner verifies USD600 committed, cash owner confirms USD400 deployed under the same scope. Preserve all three facts distinctly; do not report full deployment or completed benefits. Appraisal compares frozen cashflow/rate editions and labels scenario assertions independently from realized returns. Additional module case: Post investment review: Keep USD1000 budget, USD600 committed and USD400 verified deployed as independent inputs. Expected: Compare original frozen assumptions with independently qualified outcomes and known gaps. No independently authoritative financial effect is emitted.
