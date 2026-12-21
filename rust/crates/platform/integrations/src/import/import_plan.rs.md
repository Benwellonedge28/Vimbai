# Ownership

This file owns source staged transform requirements.

Exact planned placement: [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 1549; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): Planned module named on line 1549 of the pinned master; no implementation at this path.
Proposed qualified behavior: Pin schema, exact mapping and atomicity profile, no premature activation or mutating external owner.

Reconciliation rule: Import plan metadata identifies supported and unsupported source records individually, keeping incomplete batch coverage explicit.

# Integration

```text
authorized scoped connector or event evidence
   ↓
source staged transform requirements
   ↓
qualified consumer or delivery boundary
```

# Scalability

No semantic limit is imposed on eligible observations or deliveries. Bound storage, processing and retransmission explicitly without silent truncation.

# Determinism

Pin stable identity, effective policy, payload type, version and ordering.

# Resource safety

Use Safe Rust, checked bounds, backpressure and active generation fencing.

# Errors

Distinguish invalid, unauthorized, conflict, incomplete and unknown outcome.

# Serialization

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

# Testing

Historical case `ECX10` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1433; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional plan P1 for records A/B with unsupported schema on B; list A candidate and B unresolved, not a complete plan result.

Proposed acceptance IDs ECX10, ECX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/import/import_plan.rs is named in **rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md**, line 1549. No Rust implementation exists at the pinned path.
