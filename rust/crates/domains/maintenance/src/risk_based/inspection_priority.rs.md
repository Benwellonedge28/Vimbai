<!-- Inspection Priority evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `risk_based::inspection_priority` maintenance boundary, with implementation planned at `src/risk_based/inspection_priority.rs`. The pinned owner design declares `src/risk_based/inspection_priority.rs` at line 1167.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Rank eligible inspections within compatible risk basis with tie-break and declared assumptions. An advisory priority or profile default cannot override governing action-specific policy.

# Integration

~~~text
competent risk and governing policy references
   ↓
Inspection Priority evidence boundary
   ↓
Maintenance scoped eligibility and priority port
~~~

# Scalability

No semantic limit is imposed on eligible maintenance objects or evidence. Admit bounded operations, stream/paginate stable results and preserve resumable progress; never equate partial processing with full coverage.

# Determinism

Pin calendar, governing rules, observed source and scope editions. Tie-break using stable IDs or committed sequence rather than arrival or wall-clock timing. Preserve original intent identity on retry.

# Resource safety

Use safe Rust. Bound temporary resources, release admission on cancellation, and retain needed original evidence identifiers. Do not hold a transaction across independent owner calls or expose protected contents in diagnostics.

# Errors

Distinguish AuthorityUnavailable / BindingUnresolved. Treat absent, rejected and unknown outcomes distinctly; recover indeterminate writes by original identity.

# Serialization

Use versioned typed form with `rule_version, typed_scope, authority_ref, observation_cut`. Preserve exact numeric unit and presence, immutable revision and verification state; reject unsupported controlling values before mutation.

# Testing

**Proposed; NotRun.** **NotRun.** A Hustle Book has no explicit maintenance profile mapping and another Book has valid profile but no action decision. First reports unresolved binding; second remains unauthorized for protected work. Both preserve separately authorized record views. At the inspection priority boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Rank eligible inspections within compatible risk basis with tie-break and declared assumptions. Compare source result, not an inferred write.
