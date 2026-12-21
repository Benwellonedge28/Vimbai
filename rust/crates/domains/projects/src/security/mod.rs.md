# Ownership

This file owns the proposed `security::mod` boundary under Projects. Export policy-reference and integrity contracts, not a policy engine or credential store.

Exact owning design pin: [rust/crates/domains/projects/PROJECTS-DESIGN.md:3064](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/projects/PROJECTS-DESIGN.md#L3064).

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Export policy-reference and integrity contracts, not a policy engine or credential store. The boundary must also enforce bind authority to the reviewed content and scope. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

**File-specific invariant:** Compose ordinary office project's administrative scope, review-document and independent owner receipt metadata without security engine, permission or operation. Direct owner-local child contracts: `approval_integrity.rs.md`, `baseline_integrity.rs.md`, `evidence_integrity.rs.md`, `fraud_indicator_reference.rs.md`, `operation_authority.rs.md`, `progress_integrity.rs.md`, `project_access_reference.rs.md`, `replay_protection.rs.md`, `resource_assignment_integrity.rs.md`, `scope_validation.rs.md`, `security_decision_reference.rs.md`, `threat_model.rs.md`, `timesheet_integrity.rs.md`, `verification.rs.md`.

# Integration

```text
scoped Projects operation and governing decision provider
   ↓
security::mod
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

Acceptance [P08](../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p08) is **NotRun**. Exercise approval from previous edition on updated input; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.

**File-specific proposed acceptance (NotRun):** Facade displays approved review reference and unresolved external receipt; no actual project change, authorization or financial action.

Original acceptance trace: `rust/crates/domains/projects/PROJECTS-EXECUTION-ACCEPTANCE-114.md#p08`. This is design qualification only; execution and owner acceptance remain NotRun.
