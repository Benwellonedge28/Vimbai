<!-- Missing versus explicit zero-rate evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns linking the approved rate and its effective scope to calculation input.

# Does not own

This file does not own setting tax policy or issuing an assessment.

# Invariants

Missing rate is UnknownRate, not zero; explicitly approved 0 is qualified only in its scope.

# Integration

~~~text
Scoped rule edition and qualified rate
   ↓
Missing versus explicit zero-rate evidence
   ↓
Calculation readiness
~~~

# Scalability

Check exact input references per line.

# Determinism

Pin rate edition and exact fraction.

# Resource safety

Treat unsupported precision as typed refusal.

# Errors

UnknownRate, ScopeMismatch and ApprovedZero differ.

# Serialization

Store rational rate, jurisdiction, effective version and evidence source.

# Testing

**Proposed; NotRun.** USD100 at fixture 0.10 yields USD10 candidate; missing rate unresolved and explicit zero remains valid.
