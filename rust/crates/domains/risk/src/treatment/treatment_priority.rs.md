<!-- Evaluate priorities by qualified Book policy only; planned design only, no implementation claimed. -->

# Ownership

This file owns evaluate priorities by qualified book policy only for BookPolicyRev, risk scope and approved threshold.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

No cross-Book priority borrowing

# Integration

~~~text
Scoped BookPolicyRev, risk scope and approved threshold
   ↓
Evaluate priorities by qualified Book policy only
   ↓
Authorized treatment priority review
~~~

# Scalability

Index scoped treatment priority at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original treatment priority state unchanged.

# Serialization

Versioned scope, BookPolicyRev, risk scope and approved threshold, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Identical monitoring evidence yields separate qualified results.
