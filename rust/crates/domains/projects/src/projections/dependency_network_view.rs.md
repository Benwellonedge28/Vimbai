<!-- Dependency Network View; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `projections::dependency_network_view` boundary under Projects. Show edge direction and lag unit, and flag dangling authorized references. The planned target `src/projections/dependency_network_view.rs` is declared in its pinned owner design, line 2804.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Show edge direction and lag unit, and flag dangling authorized references. The boundary must also enforce complete source watermarks and restrictive joins. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
verified Projects revision stream
   ↓
Dependency Network View
   ↓
authorized Projects read client
~~~

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; paginate stable snapshot results through an opaque continuation.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record source_cut, rule_version, coverage; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Apply permission and field filtering before materialization or disclosure, including on errors.

# Errors

Use stable typed outcomes: IncompleteSource / IncompatibleBasis. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and source_cut, rule_version, coverage. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

**Proposed; NotRun.** Original suite case: Replace one progress source with a different scoped ID but keep count and total. Reconciliation blocks activation. Observed 9 and accepted 7 remain separately visible. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Show edge direction and lag unit, and flag dangling authorized references.
