# Ownership

This file owns explicit external-to-owner references.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1558; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): Planned module named on line 1558 of the pinned master; no implementation at this path.
Proposed qualified behavior: Require scoped native IDs and mapping version (not amount or label). Resolve compatibility outside active authority if mapping is ambiguous.

Reconciliation rule: A candidate import mapping retains exact source-owner reference and proposed target independently of supplied identity/cut qualification, and cannot imply activation.

# Integration

```text
authorized scoped connector or event evidence
   ↓
explicit external-to-owner references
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

Historical case `ECX15` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1438; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional import mapping M1 with arithmetic match but source-owner reference mismatch; show mismatch and unresolved mapping.

Proposed acceptance IDs ECX08, ECX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/import/preparation/mapping_binding.rs is named in **rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md**, line 1558. No Rust implementation exists at the pinned path.
