# Ownership

This file owns condition evaluation for the eligible candidate IDs and their qualifications.

# Does not own

This file does not own branch selection or execution.

# Invariants

An unavailable fact cannot become a match or a definitive false.

# Integration

~~~text
pinned fact provider
   ↓
conditions facade
   ↓
branch selector
~~~

# Scalability

A bounded check returns an explicit incomplete result, not a truncated complete set.

# Determinism

Stable rule IDs and the pinned comparator determine output independent of arrival order.

# Resource safety

Release fact readers before returning and expose no effect handle.

# Errors

EvidenceUnavailable and PredicateUnsupported are distinct from NotMatched.

# Serialization

Version cut, rule_revision, eligible_rule_ids and unresolved_rule_ids.

# Testing

Proposed; NotRun. Replay tied rules A and B with reversed input; both eligible IDs stay stable on a complete cut. Missing a required fact produces an unresolved result.

Provenance: pinned owner source, line 909; original design case `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#K`.
