<!-- Financial review candidate only; planned design only, no implementation claimed. -->

# Ownership

This file owns link unresolved missing cargo to scoped financial review intent.

# Does not own

This file does not own writing off stock, initiating refund or claiming compensation.

# Invariants

A missing carton opens a case; neither case nor accepted return constitutes refund.

# Integration

~~~text
Loss case and independent eligible review authorization
   ↓
Financial review candidate only
   ↓
Accounting reviewer
~~~

# Scalability

Page original cases without resetting state.

# Determinism

Bind exact loss evidence and distinct return revision.

# Resource safety

No provider mutation from review request.

# Errors

AssessmentPending, ScopeMismatch.

# Serialization

Retain opaque case and review links.

# Testing

**Proposed; NotRun.** Open missing-carton case; no financial effects.
