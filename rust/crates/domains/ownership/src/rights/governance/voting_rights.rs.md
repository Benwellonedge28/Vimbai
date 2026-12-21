<!-- Evaluate ordinary voting separately from consent; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped vote eligibility evaluation.

# Does not own

This file does not own reserved consent adjudication or Book access.

# Invariants

A blocked ordinary vote cannot establish denial of independent reserved consent

# Integration

~~~text
Rights bundle and record-date view
   ↓
Evaluate ordinary voting separately from consent
   ↓
Governance capability reader
~~~

# Scalability

Filter only authorized scope and relevant classes

# Determinism

Stable rule revision and precise cut

# Resource safety

No grant mutations or issuance change through read

# Errors

VotingTermsUnconfirmed

# Serialization

RightId, vote type, terms revision and eligibility status

# Testing

**Proposed; NotRun.** Economic-only interest has no ordinary vote yet still shows confirmed reserved consent.
