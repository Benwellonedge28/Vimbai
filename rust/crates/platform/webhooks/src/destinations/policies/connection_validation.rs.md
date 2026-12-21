# Ownership

This file owns current destination evidence check.

Exact planned placement: [pinned master](../../../WEBHOOKS-DESIGN.md) at source line 859; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 46e895a9b571d834480ba1b3e19d2498fad9e024): Planned module named on line 859 of the pinned master; no implementation at this path.
Proposed qualified behavior: Require active approved profile at connection time and distinct attempt receipt. Reject unverified local/foreign scope instead of fallback.

Reconciliation rule: A recorded connection-validation status is independently supplied and tied to declared edition; conflicting policy observations remain unresolved.

# Integration

```text
authorized scoped connector or event evidence
   ↓
current destination evidence check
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

Historical case `ECX13` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1436; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional descriptor C1 and competing supplied eligibility statuses A/B; report conflict without contacting any external system.

Proposed acceptance IDs ECX05, ECX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/destinations/policies/connection_validation.rs is named in **rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md**, line 859. No Rust implementation exists at the pinned path.
