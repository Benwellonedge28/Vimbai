<!-- Project independently issued eligibility status; planned design only, no implementation claimed. -->

# Ownership

This file owns Project independently issued eligibility status.

# Does not own

This file does not own Official decisions, financial execution, legal characterization, or external actions.

# Invariants

Local evaluator cannot issue eligibility itself

# Integration

~~~text
Competent owner decision observation
   ↓
Project independently issued eligibility status
   ↓
Trade eligibility read view
~~~

# Scalability

Index or page qualified instrument eligibility by version at the fixed scoped cut

# Determinism

Use exact scoped IDs and stable proof editions for instrument eligibility; replay itself creates no new effect

# Resource safety

Filter instrument eligibility by current scope before exposing metadata; apply configured limits and Safe Rust

# Errors

Missing, stale or mismatched instrument eligibility evidence cannot substantiate a qualified result

# Serialization

Typed Book and instrument eligibility identity, owner ref, revision and explicit status

# Testing

**Proposed; NotRun.** Missing or unqualified decision stays unknown
