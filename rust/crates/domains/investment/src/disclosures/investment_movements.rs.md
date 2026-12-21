<!-- Investment movements; planned design only, no implementation claimed. -->

# Ownership

This file owns Investment movements records and qualification only.

# Does not own

This file does not own Transfers, securities orders, regulated decisions, external submissions, authoritative ledger or scope mutations.

# Invariants

Link dated original transactions, valuation-only and corporate action changes distinctly. Withhold access and assert no metadata, sensitive restriction or position count leaks.

# Integration

~~~text
Qualified investment identity, relevant dated owner data, existing measurement or scenario evidence
   ↓
Investment movements
   ↓
Authorized scoped administrative and advisory evidence consumers
~~~

# Scalability

Stream scoped source records at pinned cut, reporting incomplete coverage explicitly.

# Determinism

Pin exact values, evidence role, source revision, authorized scope, and deterministic key ordering.

# Resource safety

Use Safe Rust, checked resources and cooperative cancellation; scoped reads never authorize external writes.

# Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict, or NotEvaluated.

# Serialization

Version original IDs, exact typed amounts, timestamp roles and outcome qualifiers.

# Testing

**Proposed; NotRun.** **Institutional and user views (NotRun).** Community records show USD100 pledged and USD60 independently confirmed received, of which USD40 has confirmed investment allocation. Show USD40 investment and do not promote the unpaid pledge. Restricted holdings remain restricted in every profile; household ownership/custody and endowment policy changes add no member, trading, withdrawal or Book authority. Module-specific expected behavior: Link dated original transactions, valuation-only and corporate action changes distinctly. Withhold access and assert no metadata, sensitive restriction or position count leaks.
