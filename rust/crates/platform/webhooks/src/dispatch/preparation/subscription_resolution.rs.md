# Ownership

This file owns scoped applicable subscription lookup.

Exact owning design pin: [rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md:1029](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md#L1029).

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 46e895a9b571d834480ba1b3e19d2498fad9e024): Planned module named on line 1029 of the pinned master; no implementation at this path.
Proposed qualified behavior: Resolve active approved subscriptions only before preparing payload; missing/disabled consumers not considered as confirmed delivery.

**File-specific invariant:** Owner-local read/record boundary preserves original subscription descriptor reference and supplied resolution-observation metadata separate from actual eligibility or delivery. Distinguish supplied observation, qualified owner outcome and independent coverage; no authority, protected data or effect follows a catalogue/import.

# Integration

```text
authorized scoped connector or event evidence
   ↓
scoped applicable subscription lookup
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

Proposed acceptance IDs ECX05, ECX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/dispatch/preparation/subscription_resolution.rs is named in **rust/crates/platform/webhooks/WEBHOOKS-DESIGN.md**, line 1029. No Rust implementation exists at the pinned path.

**File-specific proposed acceptance (NotRun):** Two mock subscription records share label but differ endpoint editions; resolution pointer only for one. View preserves metadata, no dispatch.

Original acceptance trace: `ECX05`. This is design qualification only; execution and owner acceptance remain NotRun.
