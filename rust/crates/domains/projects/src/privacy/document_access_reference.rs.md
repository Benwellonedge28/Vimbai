# Ownership

This file owns the proposed `privacy::document_access_reference` boundary under Projects. Check document-level scope for every materialization or export; project read is insufficient.

Exact owning design pin: [rust/crates/domains/projects/PROJECTS-DESIGN.md:3114](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/projects/PROJECTS-DESIGN.md#L3114).

# Does not own

This file does not own platform authentication, access grants, physical stock, settlement, journal posting or an external service’s committed outcome. Projects may link verified owner evidence but must not create a substitute receipt.

# Invariants

Apply this local rule: Check document-level scope for every materialization or export; project read is insufficient. The boundary must also enforce intersect permissions with field and destination policy. Preserve the existing project layout and wire behavior; route qualifying behavior through a separate versioned contract rather than reinterpreting legacy status.

**File-specific invariant:** An ordinary project administrative document-reference visibility record remains separate from overall project membership and actual content; no underlying protected document retrieval.

# Integration

```text
scoped Projects use or disclosure request
   ↓
privacy::document_access_reference
   ↓
authorized evidence or export destination
```

Proposed input: `DisclosureContext`; result: `DisclosureDisposition`. Bind to the verified Book/project scope before lookup or applying any side effect. These are contract names, not claims of existing Rust types.

# Scalability

No semantic limit is imposed on compatible Projects records for this boundary. Bound a single request by admitted work, snapshot and byte budget; persist resumable batch progress and return backpressure instead of dropping accepted work.

# Determinism

Replaying identical typed input at the same authority and source revisions must preserve outcome and identity. Record classification_ref, purpose, field_scope, destination_ref; use injected time and stable scoped ordering rather than task completion order.

# Resource safety

Use safe Rust with scoped resource leases and bounded reads. Apply permission and field filtering before materialization or disclosure, including on errors.

# Errors

Use stable typed outcomes: DisclosureDenied / AuthorityUnavailable. Classify an uncertain write separately from proven no-effect; diagnostics must avoid private payloads.

# Serialization

Carry explicit schema version and classification_ref, purpose, field_scope, destination_ref. Keep optional, missing and invalid inputs distinct; reject unmapped state-changing versions without mutation.

# Testing

Acceptance [P08](../../PROJECTS-EXECUTION-ACCEPTANCE-114.md#p08) is **NotRun**. Exercise denied field nested in otherwise allowed payload; assert this module’s rule above and assert that the non-owner effects stay unchanged. Verify equivalent retry or read replay using the same original binding.

**File-specific proposed acceptance (NotRun):** Synthetic office project membership note and document D with missing separate review evidence. Reader returns scope metadata and D review unknown without document bytes or access grant.

Original acceptance trace: `rust/crates/domains/projects/PROJECTS-EXECUTION-ACCEPTANCE-114.md#p08`. This is design qualification only; execution and owner acceptance remain NotRun.
