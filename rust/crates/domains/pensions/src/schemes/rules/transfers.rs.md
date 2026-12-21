<!-- Qualify applicable scheme terms; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify applicable scheme terms from SendingScheme, ReceivingScheme and TermsRevision.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Freeze both scheme references and mark receipt only acknowledged when evidence says so

# Integration

~~~text
Scoped SendingScheme, ReceivingScheme and TermsRevision
   ↓
Qualify applicable scheme terms
   ↓
Transfer review
~~~

# Scalability

Page scoped transfers records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by transfer review.

# Errors

UnqualifiedEvidence keeps the original transfers state unchanged.

# Serialization

Versioned scope, SendingScheme, ReceivingScheme and TermsRevision, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Acknowledgement passes intake but not final acceptance.
