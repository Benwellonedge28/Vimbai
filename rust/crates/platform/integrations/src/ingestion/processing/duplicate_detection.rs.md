# Ownership

This file owns scope-bound duplicate observation.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1150; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): Planned module named on line 1150 of the pinned master; no implementation at this path.
Proposed qualified behavior: Compare issuer namespace, row key, revision and exact digest; equal amounts belong independently across providers and Books.

Reconciliation rule: Duplicate-review metadata retains separate issuer-scoped record identifiers even when values coincide across source providers.

# Integration

```text
authorized scoped connector or event evidence
   ↓
scope-bound duplicate observation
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

Historical case `ECX08` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1431; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read fictional imported candidate records with same amount but provider IDs P1/P2; report separate references and duplicate qualification unresolved.

Proposed acceptance IDs ECX01, ECX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/ingestion/processing/duplicate_detection.rs is named in **rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md**, line 1150. No Rust implementation exists at the pinned path.
