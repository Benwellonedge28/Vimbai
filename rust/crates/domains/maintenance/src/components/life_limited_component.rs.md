<!-- Maintenance life limited component contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `components::life_limited_component` maintenance boundary, with implementation planned at `src/components/life_limited_component.rs`.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Carry owner-defined usage limit and verified consumed units; do not infer remaining life from absence. Installed or observed state is not approved configuration or return-to-service.

# Integration

~~~text
verified asset, equipment and configuration owners
   ↓
Maintenance life limited component contract
   ↓
Maintenance work eligibility and historical view
~~~

# Scalability

No semantic limit is imposed on eligible maintenance objects or evidence. Admit bounded operations, stream/paginate stable results and preserve resumable progress; never equate partial processing with full coverage.

# Determinism

Pin calendar, governing rules, observed source and scope editions. Tie-break using stable IDs or committed sequence rather than arrival or wall-clock timing. Preserve original intent identity on retry.

# Resource safety

Use safe Rust. Bound temporary resources, release admission on cancellation, and retain needed original evidence identifiers. Do not hold a transaction across independent owner calls or expose protected contents in diagnostics.

# Errors

Distinguish ConfigurationMismatch / VerificationPending. Treat absent, rejected and unknown outcomes distinctly; recover indeterminate writes by original identity.

# Serialization

Use versioned typed form with `object_id, reference_edition, configuration_ref, effect_scope`. Preserve exact numeric unit and presence, immutable revision and verification state; reject unsupported controlling values before mutation.

# Testing

**Proposed; NotRun.** Two configuration baselines have equal slot and component counts but swap verified component IDs. Block qualification until exact installed identity reconciles; do not clear return-to-service. Verify the life limited component result tracks its own scoped evidence; an unavailable owner result stays unresolved.
