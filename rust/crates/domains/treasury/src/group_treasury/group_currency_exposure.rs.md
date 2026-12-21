<!-- Present group exposure by constituent; planned design only, no implementation claimed. -->

# Ownership

This file owns Group evidence without write effects.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

Member Books preserve their original currency and amount.

# Integration

~~~text
Authorized Book exposures and optional FX view
   ↓
Present group exposure by constituent
   ↓
Authorized advisory and original-record evidence readers
~~~

# Scalability

Page scoped inputs at a pinned cut; separate coverage from returned count.

# Determinism

Pin typed roles, owner revision, scope and input evidence; preserve original history.

# Resource safety

Bound retained inputs and computation by authorized resource budgets; return no qualified result from partial coverage.

# Errors

ScopeMismatch, InvalidEvidence, EvidenceIncomplete or SourceRevisionConflict.

# Serialization

Preserve typed Money, relationships, coverage, and qualifiers without fuzzy name matching.

# Testing

**Proposed; NotRun.** USD100 and EUR100 remain separate; qualified FX 1.20 yields an explicitly converted USD220 view, not actual available cash. Module-specific invariant: Member Books preserve their original currency and amount.
