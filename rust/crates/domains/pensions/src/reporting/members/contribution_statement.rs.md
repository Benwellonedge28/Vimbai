<!-- Present due confirmed and unmatched amounts distinctly; planned design only, no implementation claimed. -->

# Ownership

This file owns present due confirmed and unmatched amounts distinctly for MemberCut, DueTotal and ReceiptEvidenceRefs.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Do not count expected deduction as confirmed funds

# Integration

~~~text
Scoped MemberCut, DueTotal and ReceiptEvidenceRefs
   ↓
Present due confirmed and unmatched amounts distinctly
   ↓
Authorized contribution statement review
~~~

# Scalability

Index scoped contribution statement at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original contribution statement state unchanged.

# Serialization

Versioned scope, MemberCut, DueTotal and ReceiptEvidenceRefs, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** 100 due, 80 confirmed, 20 outstanding.
