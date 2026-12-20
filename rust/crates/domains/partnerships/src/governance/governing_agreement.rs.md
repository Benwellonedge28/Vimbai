<!-- Resolve governing agreement edition by evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve governing agreement edition by evidence for AgreementId, effective cut and approved accession.

# Does not own

This file does not own grant issuance, payouts, Accounting recognition or Ledger posting.

# Invariants

Latest proposed version cannot replace verified governing terms

# Integration

~~~text
Scoped AgreementId, effective cut and approved accession
   ↓
Resolve governing agreement edition by evidence
   ↓
Authorized governing agreement review
~~~

# Scalability

Page indexed scoped governing agreement records at one immutable evidence cut.

# Determinism

Freeze scoped identifiers and owner-issued editions; distinguish historical and current authority.

# Resource safety

Recheck current actor grant before accessing linked records; disclose only approved data.

# Errors

MissingEvidence or ScopeConflict leaves prior governing agreement unchanged.

# Serialization

Versioned scope, AgreementId, effective cut and approved accession, evidence cutoff and disjoint qualification status.

# Testing

**Proposed; NotRun.** Unapproved July transfer stays pending under earlier active agreement.
