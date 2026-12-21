# Ownership

This file owns the proposed `compliance::mod` contract within Projects: Expose applicable Projects compliance obligations without issuing legal advice or external approvals.

Exact owning design pin: [rust/crates/domains/projects/PROJECTS-DESIGN.md:1991](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/projects/PROJECTS-DESIGN.md#L1991).

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Expose applicable Projects compliance obligations without issuing legal advice or external approvals. For this family, receipt of an application is not an official approval. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

**File-specific invariant:** Compose ordinary office project administrative requirement-document and independently supplied review references, no legal assessment, rights or external approval action. Direct owner-local child contracts: `compliance_deadline.rs.md`, `compliance_evidence.rs.md`, `compliance_exception.rs.md`, `compliance_requirement_reference.rs.md`, `construction_permit_reference.rs.md`, `environmental_permit_reference.rs.md`, `inspection_requirement_reference.rs.md`, `jurisdiction_reference.rs.md`, `professional_certification_reference.rs.md`, `reconciliation.rs.md`, `regulatory_approval_reference.rs.md`.

# Integration

```text
competent regulatory or compliance authority
   ↓
compliance::mod
   ↓
authorised project evidence review
```

Proposed input: `ComplianceReference`; result: `EvidenceStatus`. Resolve current scoped authority and applicability before mutation, publication or exchange.

# Scalability

No semantic limit is imposed on eligible scoped records. Evaluate applicable editions through scoped lookup and paginate evidence links; processing exhaustion is pending, not implicit approval.

# Determinism

Select matching immutable scoped source editions before calculation, comparison or decision. Use explicit valid-time rules and stable source-ID tie-breaks.

# Resource safety

Use safe Rust. Keep restricted payloads owned by the source; publish the minimum scoped references and avoid exposing private identifiers through errors or telemetry.

# Errors

Use stable typed states including PendingAuthority / OutOfScope. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: jurisdiction, obligation_id, scope, version, official_decision_ref. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

Acceptance [M04](../../PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md#m04) is **NotRun**. Apply the named fixture to this boundary, assert the module-specific rule above, then replay under the same input edition and verify no non-owner effect was created.

**File-specific proposed acceptance (NotRun):** Re-decoration permit document P submitted, no independently supplied approval record. Reader retains submission and approval unknown, no contact or operation.

Original acceptance trace: `rust/crates/domains/projects/PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md#m04`. This is design qualification only; execution and owner acceptance remain NotRun.
