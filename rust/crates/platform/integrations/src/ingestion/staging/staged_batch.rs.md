# Ownership

This file owns atomic versus partial intake profile.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1142; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): Planned module named on line 1142 of the pinned master; no implementation at this path.
Proposed qualified behavior: Record admitted source coverage and membership. If a profile demands atomic admission don't publish a partially accepted batch.

Reconciliation rule: A staged batch read preserves incompatible source item observations and exact candidate coverage rather than calling partially staged data complete.

# Integration

```text
authorized scoped connector or event evidence
   ↓
atomic versus partial intake profile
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

Historical case `ECX10` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1433; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional staged batch A/B/C with B unsupported; display A/C staged and B unresolved, no complete import claim.

Proposed acceptance IDs ECX03, ECX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/ingestion/staging/staged_batch.rs is named in **rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md**, line 1142. No Rust implementation exists at the pinned path.
