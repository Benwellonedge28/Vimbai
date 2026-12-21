# Ownership

This file owns native source offset and contiguity.

Exact planned placement: [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 1235; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): Planned module named on line 1235 of the pinned master; no implementation at this path.
Proposed qualified behavior: Represent per-partition ordered source offset, don't infer global ordering or skip gaps after reconnect.

Reconciliation rule: A local stream-offset record identifies the observed contiguous source prefix independently of a missing terminal page and total values.

# Integration

```text
authorized scoped connector or event evidence
   ↓
native source offset and contiguity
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

Historical case `ECX03` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1426; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional stream through pages 1–2, page 3 terminal absent; retain offset and incomplete coverage, not full import.

Proposed acceptance IDs ECX03, ECX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/streaming/stream_offset.rs is named in **rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md**, line 1235. No Rust implementation exists at the pinned path.
