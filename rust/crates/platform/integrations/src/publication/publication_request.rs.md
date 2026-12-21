# Ownership

This file owns scoped outbound semantics.

Exact planned location: [pinned master](../../INTEGRATIONS-DESIGN.md) line 1180; design only, not implementation or execution evidence.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): Planned module named on line 1180 of the pinned master; no implementation at this path.
Proposed qualified behavior: Bind exact target identity, purpose, content revision and request hash, no publication from inference or equivalent new artifact.

Reconciliation rule: Publication request record preserves original reference and requested content edition without inferring publication or acceptance.

# Integration

```text
authorized scoped connector or event evidence
   ↓
scoped outbound semantics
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

Historical named case `ECX11` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1434.

File-specific proposed acceptance (NotRun): Synthetic request Q1 has planned edition E2 and no outcome; display requested E2 and publication unknown.

Proposed acceptance IDs ECX11, ECX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/publication/publication_request.rs is named in **rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md**, line 1180. No Rust implementation exists at the pinned path.
