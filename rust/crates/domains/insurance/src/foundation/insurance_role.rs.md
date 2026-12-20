<!-- Insurance role qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns insurance role qualification from PolicyRole, PartyRef and GrantRevision.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Intermediary role does not imply power to bind

# Integration

~~~text
Scoped PolicyRole, PartyRef and GrantRevision
   ↓
Insurance role qualification
   ↓
Policy review
~~~

# Scalability

Page scoped insurance role records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by policy review.

# Errors

UnqualifiedEvidence keeps the original insurance role state unchanged.

# Serialization

Versioned scope, PolicyRole, PartyRef and GrantRevision, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Agent for Book A cannot create policy for Book B.
