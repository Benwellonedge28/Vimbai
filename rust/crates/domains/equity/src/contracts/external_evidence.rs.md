<!-- Keep bank evidence separate from paid labels; planned design only, no implementation claimed. -->

# Ownership

This file owns foreign evidence reference and coverage qualification fields.

# Does not own

This file does not own cash execution or universal reconciliation.

# Invariants

Only same issuer and scope payment evidence contributes to verified covered amount

# Integration

~~~text
Banking and observation owner
   ↓
Keep bank evidence separate from paid labels
   ↓
Equity payment status projection
~~~

# Scalability

Index source identity and bounded consumed coverage

# Determinism

Distinguish expectation from observation at stable cut

# Resource safety

Do not count matching USD receipt from another Book

# Errors

EvidenceScopeMismatch

# Serialization

SourceId, ScopeRef, exact Money and recorded cut

# Testing

**Proposed; NotRun.** USD60 authentic covered remains distinct from USD100 legacy paid.
