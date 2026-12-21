# Ownership

This file owns versioned verified recipient reference.

Exact owning design pin: [rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md:1598](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L1598).

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): Planned module named on line 1598 of the pinned master; no implementation at this path.
Proposed qualified behavior: Reject stale/unverified routing, keep destination identity separate from past flags or render success.

**File-specific invariant:** Owner-local read/record boundary preserves opaque export target descriptor and supplied review reference tied to exact export/artifact edition, no destination or external operation. Keep original source identities, edition and supplied independent coverage separate from authority, execution or external outcome. No communication or protected data follows a catalogue read.

# Integration

```text
authorized scoped connector or event evidence
   ↓
versioned verified recipient reference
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

Proposed acceptance IDs ECX05, ECX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/export/execution/destination_binding.rs is named in **rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md**, line 1598. No Rust implementation exists at the pinned path.

**File-specific proposed acceptance (NotRun):** Two demo export requests share target nickname but cite different target/edition IDs; reader reports review coverage without routing/export.

Original acceptance trace: `ECX05`. This is design qualification only; execution and owner acceptance remain NotRun.
