<!-- Equal evidence cannot decide; planned design only, no implementation claimed. -->

# Ownership

This file owns Explicit tie group.

# Does not own

This file does not own Ranking policy approval.

# Invariants

Conflicting candidates with indistinguishable qualified evidence remain ambiguous.

# Integration

~~~text
Scored candidates
   ↓
Equal evidence cannot decide
   ↓
Match review
~~~

# Scalability

Bound tie processing.

# Determinism

Stable sorted IDs only for presentation.

# Resource safety

No first-match fallback.

# Errors

AmbiguousMatch.

# Serialization

Candidate IDs and evidence class.

# Testing

**Proposed; NotRun.** USD30 tie never auto-applies.
