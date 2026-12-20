<!-- Finish-to-start bound; planned design only, no implementation claimed. -->

# Ownership

This file owns compute successor earliest start from qualified predecessor finish.

# Does not own

This file does not own approving execution start.

# Invariants

A finishes at2 and B needs3; B start is2 with uninterrupted calendar, end5.

# Integration

~~~text
Calendar, relation and predecessor finish proof
   ↓
Finish-to-start bound
   ↓
Schedule planning
~~~

# Scalability

Evaluate ordered dependency segments.

# Determinism

Pin conversion and incremental inputs.

# Resource safety

Unknown predecessor finish blocks eligibility.

# Errors

FinishEvidenceMissing.

# Serialization

Record relation edition and derived exact boundary.

# Testing

**Proposed; NotRun.** Check A2 induces B2→5; deadline4 infeasible.
