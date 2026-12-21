<!-- Conflicting OCR totals retain independent evidence spans; planned design only, no implementation claimed. -->

# Ownership

This file owns source edition and region binding for extraction candidates.

# Does not own

This file does not own selecting financial amount, silently correcting, or approving posting.

# Invariants

Bind source page/span, transform and recognition edition and unit. Two incompatible totals remain competing observations: don't average or let confidence shortcut owner review. A correction is a new linked edition.

# Integration

~~~text
Versioned source and captured spans
   ↓
Conflicting OCR totals retain independent evidence spans
   ↓
Review and draft intake
~~~

# Scalability

Page by source position with missing spans explicit.

# Determinism

Pin source, coordinates basis and recognition revision.

# Resource safety

No raw denied snippets or financial dispatch.

# Errors

SpanMissing, RevisionMismatch, CandidateTotalsConflict.

# Serialization

Document/page/region, coordinates and candidate exact amount and status.

# Testing

**Proposed; NotRun.** Distinct regions report 95 and 105, preserve both unresolved and emit no qualified figure.
