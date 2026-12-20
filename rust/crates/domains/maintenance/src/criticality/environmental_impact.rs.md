<!-- Maintenance environmental impact contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `criticality::environmental_impact` maintenance boundary, with implementation planned at `src/criticality/environmental_impact.rs`.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Link qualified measured or modeled environmental evidence without claiming legal compliance. Use effective-dated context, not presentation names or out-of-date classifications.

# Integration

~~~text
verified site context and governing classification evidence
   ↓
Maintenance environmental impact contract
   ↓
Maintenance scope and prioritisation qualifiers
~~~

# Scalability

No semantic limit is imposed on eligible maintenance objects or evidence. Admit bounded operations, stream/paginate stable results and preserve resumable progress; never equate partial processing with full coverage.

# Determinism

Pin calendar, governing rules, observed source and scope editions. Tie-break using stable IDs or committed sequence rather than arrival or wall-clock timing. Preserve original intent identity on retry.

# Resource safety

Use safe Rust. Bound temporary resources, release admission on cancellation, and retain needed original evidence identifiers. Do not hold a transaction across independent owner calls or expose protected contents in diagnostics.

# Errors

Distinguish UnmappedClassification / ScopeMismatch. Treat absent, rejected and unknown outcomes distinctly; recover indeterminate writes by original identity.

# Serialization

Use versioned typed form with `namespace, resource_id, context_revision, effective_interval`. Preserve exact numeric unit and presence, immutable revision and verification state; reject unsupported controlling values before mutation.

# Testing

**Proposed; NotRun.** A facility position changes after the work assessment and has the same display label. Retain older links for history, revalidate current eligibility and never reassign physical responsibility on name alone. Verify the environmental impact result tracks its own scoped evidence; an unavailable owner result stays unresolved.
