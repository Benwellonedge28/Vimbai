<!-- Domains/Projects metrics contract contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `diagnostics::metrics_contract` boundary under Projects. Separate counts of applied operations, attempts and unknown results; cap only diagnostic dimensions operationally.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt; no external dispatch, authorization, device or network action, or financial effect.

# Invariants

Apply this local rule: Separate counts of applied operations, attempts and unknown results; cap only diagnostic dimensions operationally. The boundary must also enforce absence and failed collection remain distinct from zero. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

# Integration

~~~text
typed Projects status and receipts
   ↓
Domains/Projects metrics contract contract
   ↓
authorized observability readers
~~~

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; paginate stable snapshot results through an opaque continuation.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record component, reason_code, source_cut, trace_ref; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Apply permission and field filtering before materialization or disclosure, including on errors.

# Errors

Use stable typed outcomes: ObservationUnavailable / RedactionRequired. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and component, reason_code, source_cut, trace_ref. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

**Proposed; NotRun.** Record two delivery attempts, one authoritative apply and an independent unknown outcome. Metrics expose one apply without counting the unknown as failed or logging its restricted context. Verify the metrics contract result tracks its own scoped evidence; an unavailable owner result stays unresolved.
