# Ownership

This file owns the proposed `security::fraud_indicator_reference` boundary under Projects. Carry a verified indicator reference without declaring wrongdoing or overriding Security's decision.

Exact repository placement verified against [pinned master](../../PROJECTS-DESIGN.md) line 3076 for `rust/crates/domains/projects/src/security/fraud_indicator_reference.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Carry a verified indicator reference without declaring wrongdoing or overriding Security's decision. The boundary must also enforce bind authority to the reviewed content and scope. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

Reconciliation rule: A reviewed ordinary project invoice anomaly indicator document is evidence pending independent review and does not establish guilt, approve changes or execute reporting.

# Integration

```text
scoped Projects operation and governing decision provider
   ↓
security::fraud_indicator_reference
   ↓
Projects validation and commit port
```

Proposed input: `DecisionContext`; result: `BoundDecision`. Bind to the verified Book/project scope before lookup or applying any side effect. These are contract names, not claims of existing Rust types.

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record action, scope, reviewed_revision, decision_ref; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Apply permission and field filtering before materialization or disclosure, including on errors.

# Errors

Use stable typed outcomes: Denied / DecisionUnavailable. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and action, scope, reviewed_revision, decision_ref. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

File-specific proposed acceptance (NotRun): Project P contains two expense records with duplicate note labels and one externally recorded indicator. Show pending indicator reference only, no allegation or financial adjustment.

Case trace: [p08](../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p08).

Acceptance [P08](../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p08) is **NotRun**. Exercise approval from previous edition on updated input; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.
