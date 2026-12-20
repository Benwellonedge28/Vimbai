<!-- Keep partial and complete identification separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep partial and complete identification separate for SurveyScope and requested data items.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Missing source responses block assurance

# Integration

~~~text
Scoped SurveyScope and requested data items
   ↓
Keep partial and complete identification separate
   ↓
Authorized identification evidence review
~~~

# Scalability

Page indexed identification evidence records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior identification evidence status and immutable history.

# Serialization

Versioned scope, SurveyScope and requested data items, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Partial report incomplete.
