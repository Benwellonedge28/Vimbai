# Ownership

This file owns source/consumer acknowledgment distinction.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1245; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): Planned module named on line 1245 of the pinned master; no implementation at this path.
Proposed qualified behavior: Advance necessary watermark only for defined level and exact identity; no business processing proof from transport layer.

Reconciliation rule: A historical acknowledgment association retains original event reference separately from independently supplied application outcome.

# Integration

```text
authorized scoped connector or event evidence
   ↓
source/consumer acknowledgment distinction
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

Historical case `ECX04` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1427; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional event E1 with transport acknowledgment and absent domain application result; show both states distinctly.

Proposed acceptance IDs ECX04, ECX06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/streaming/processing/acknowledgement_binding.rs is named in **rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md**, line 1245. No Rust implementation exists at the pinned path.
