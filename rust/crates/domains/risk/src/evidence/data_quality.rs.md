<!-- Risk assessment evidence coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns classifying complete, incomplete and conflicting evidence populations.

# Does not own

This file does not own certifying compliance or filling in a supplier survey.

# Invariants

Count approved required responses separately from observed; missing entries stay unassessed rather than false or zero.

# Integration

~~~text
Required evidence manifest and scoped responses
   ↓
Risk assessment evidence coverage
   ↓
Assessment qualification
~~~

# Scalability

Stream stable requirement IDs and bounded mismatch list.

# Determinism

Freeze scope, questions and observation cutoff.

# Resource safety

Restrict raw questionnaire answers to authorized views.

# Errors

EvidenceIncomplete and ContradictoryEvidence differ.

# Serialization

Serialize counts, cutoff, state and permitted missing refs.

# Testing

**Proposed; NotRun.** Partial supplier survey stays incomplete and never reports compliance as established.
