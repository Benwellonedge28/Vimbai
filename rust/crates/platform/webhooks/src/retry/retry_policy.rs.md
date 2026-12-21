# Ownership

This file owns bounded event retry control.

Exact planned placement: [pinned master](../../WEBHOOKS-DESIGN.md) at source line 1196; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 46e895a9b571d834480ba1b3e19d2498fad9e024): Planned module named on line 1196 of the pinned master; no implementation at this path.
Proposed qualified behavior: Version retryable versus terminal cases, respect scope and transport idempotency, never retry revoked destination absent new authorization.


Revision 89: Declare separate treatment for definite pre-send failure, throttling, permanent refusal and unknown effect; only qualified cases may retry.
Reconciliation rule: A historical retry-policy descriptor retains declared edition and supplied timing metadata independent of observed attempts.

# Integration

```text
authorized scoped connector or event evidence
   ↓
bounded event retry control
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

Historical named case `EV89-09` (NotRun), exact verified owner master line 2951; [owner master](../../WEBHOOKS-DESIGN.md).

File-specific proposed acceptance (NotRun): Read fictional policy P1 revision 3 and previous attempt A1 under revision 2; preserve both editions and no new attempt.

Proposed acceptance IDs ECX02, ECX05, ECX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

EV89-09 (NotRun), defined in the [owning master](../../WEBHOOKS-DESIGN.md). Assert both the qualified transition and no change to the protected effect when verification fails.


---

**Planned file contract; NotRun.** src/retry/retry_policy.rs is named in **rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md**, line 1196. No Rust implementation exists at the pinned path.
