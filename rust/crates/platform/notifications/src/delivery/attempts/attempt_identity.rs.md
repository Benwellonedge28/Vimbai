# Ownership

This file owns unique per invocation attempt.

Exact planned placement: [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 1298; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob b0a1385ab7061f955e4c91fdcafaa000cda3c3d8): Planned module named on line 1298 of the pinned master; no implementation at this path.
Proposed qualified behavior: Trace original logical intent with separate per-attempt generation; atomic attempt numbers and no cross-channel reroute.

Reconciliation rule: An attempt identity record preserves original request reference and distinct supplied observations; conflicting descriptor revisions remain explicit rather than merged.

# Integration

```text
authorized scoped connector or event evidence
   ↓
unique per invocation attempt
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

Historical case `ECX01` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1424; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read hypothetical attempt A1 on request R1, repeated same observation and a conflicting revision; retain original A1 and conflicting observation separately.

Proposed acceptance IDs ECX01, ECX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/delivery/attempts/attempt_identity.rs is named in **rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md**, line 1298. No Rust implementation exists at the pinned path.
