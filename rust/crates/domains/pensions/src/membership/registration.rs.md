<!-- Keep enrollment intake proof separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep enrollment intake proof separate for RegistrationOpId, MembershipEvidenceRef and observed cut.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Same original operation applies once

# Integration

~~~text
Scoped RegistrationOpId, MembershipEvidenceRef and observed cut
   ↓
Keep enrollment intake proof separate
   ↓
Authorized registration review
~~~

# Scalability

Use indexed scoped registration reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior registration and history.

# Serialization

Versioned scope, RegistrationOpId, MembershipEvidenceRef and observed cut, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Lost reply recovers original record instead of new member ID.
