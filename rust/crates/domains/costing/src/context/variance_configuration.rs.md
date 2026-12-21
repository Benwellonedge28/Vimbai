<!-- Historical standards pin for price variance; planned design only, no implementation claimed. -->

# Ownership

This file owns versioned sign convention and standard selection.

# Does not own

This file does not own revising standard retroactively or posting.

# Invariants

The approved historical configured price standard stays stable when a later standard is introduced.

# Integration

~~~text
Standard owner and approved cost dimensions
   ↓
Historical standards pin for price variance
   ↓
Cost variance comparisons
~~~

# Scalability

Join revisions using scoped historical lookup.

# Determinism

Pin exact quantity and period cut with sign convention.

# Resource safety

Reject missing standard rather than infer current value.

# Errors

StandardUnverified, CurrencyMismatch.

# Serialization

Emit standard version and adverse/favourable result independently from numeric money.

# Testing

**Proposed; NotRun.** Seven units at USD12 actual vs USD10 standard give USD14 adverse; next period change leaves this unchanged.
