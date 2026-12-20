<!-- Distinguish offer amount from accepted decision; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish offer amount from accepted decision for OfferId, proposed exact amount and source cut.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Offer drafts neither create approvals nor payment proofs

# Integration

~~~text
Scoped OfferId, proposed exact amount and source cut
   ↓
Distinguish offer amount from accepted decision
   ↓
Authorized settlement offer review
~~~

# Scalability

Index scoped settlement offer at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original settlement offer state unchanged.

# Serialization

Versioned scope, OfferId, proposed exact amount and source cut, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD80 offered remains an offer until qualified decision.
