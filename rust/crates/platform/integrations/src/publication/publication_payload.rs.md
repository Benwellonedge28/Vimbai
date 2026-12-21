# Ownership

This file owns payload minimization and digest.

Exact planned location: [pinned master](../../INTEGRATIONS-DESIGN.md) line 1183; design only, not implementation or execution evidence.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): Planned module named on line 1183 of the pinned master; no implementation at this path.
Proposed qualified behavior: Preserve exact admitted bytes/format and evidence, exclude rejected/unnecessary metadata before final recipient recheck.

Reconciliation rule: Publication payload descriptor retains immutable source edition and content reference without claiming publication.

# Integration

```text
authorized scoped connector or event evidence
   ↓
payload minimization and digest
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

Historical named case `ECX05` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1428.

File-specific proposed acceptance (NotRun): Synthetic candidate P1 uses source revision R1 versus P2 R2; preserve content identities and no delivery result.

Proposed acceptance IDs ECX05, ECX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/publication/publication_payload.rs is named in **rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md**, line 1183. No Rust implementation exists at the pinned path.
