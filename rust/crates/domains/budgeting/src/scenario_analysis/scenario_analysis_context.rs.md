<!-- Scenario read authority; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative evidence for scenario read authority.

Exact planned implementation target: `src/scenario_analysis/scenario_analysis_context.rs`, as declared in the pinned owner design (line 1877).

Placement correction: this is a planned Markdown design beside the declared future target, not an implementation file. The existing flat module `scenario_analysis.rs` remains the only active implementation root until a separately approved compatibility-tested atomic migration. No source change or interface activation is asserted here.

# Does not own

This file does not own payment execution, bookkeeping mutation, public acts, or original evidence authority.

# Invariants

resolve policy and context scope before visiting graph/material inputs

# Integration

~~~text
Scoped source owner evidence and approved governing revision
   ↓
Scenario read authority
   ↓
Authorized Budgeting administrative readers
~~~

# Scalability

Page matching scoped evidence against fixed cut; report incomplete reads.

# Determinism

Pin source identity, dimensions, effective cut and applicable policy edition.

# Resource safety

Keep prior evidence immutable on conflict or cancellation with no inferred external effect.

# Errors

WrongScope, BasisMismatch, EvidenceMissing or Incomplete as applicable.

# Serialization

Versioned scoped identities, exact supplied values and explicit evidence status.

# Testing

**Proposed; NotRun.** Equal numeric result from wrong Book denied, no partial data
