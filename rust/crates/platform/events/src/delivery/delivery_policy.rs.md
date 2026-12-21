# Ownership

This file owns contractual delivery level and retries.

Exact planned placement: [pinned master](../../PLATFORM-EVENTS-DESIGN.md) at source line 1096; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): Planned module named on line 1096 of the pinned master; no implementation at this path.
Proposed qualified behavior: Choose authenticated supported receipt level, scope, and configured budgets; cannot assert exactly once for arbitrary receiver.


Revision 89: Specify which evidence completes delivery and what can be retried after uncertainty.
Reconciliation rule: A declared delivery-policy descriptor and independently observed transport acceptance do not establish recipient receipt.

# Integration

```text
authorized scoped connector or event evidence
   ↓
contractual delivery level and retries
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

Historical case `ECX06` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1429; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional policy P1 tied to delivery D1 with supplied accepted-transport status and recipient confirmation missing; show both separately and no delivery claim.

Proposed acceptance IDs ECX04, ECX06, ECX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

EV89-04 (NotRun), defined in the [owning master](../../PLATFORM-EVENTS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.


---

**Planned file contract; NotRun.** src/delivery/delivery_policy.rs is named in **rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md**, line 1096. No Rust implementation exists at the pinned path.
