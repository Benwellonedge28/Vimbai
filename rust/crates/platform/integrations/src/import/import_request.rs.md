# Ownership

This file owns scoped import request identity.

Exact planned placement: [pinned master](../../INTEGRATIONS-DESIGN.md) at source line 1548; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): Planned module named on line 1548 of the pinned master; no implementation at this path.
Proposed qualified behavior: Bind original source digest and current authorization before reading; different mappings under same intent conflict.

Reconciliation rule: A proposed import request retains original issuer/provider and scoped source identity rather than merging request records by equal amounts.

# Integration

```text
authorized scoped connector or event evidence
   ↓
scoped import request identity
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

Historical case `ECX08` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1431; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Read two fictional import requests with identical amount 20 but source provider IDs P1/P2 and distinct Book references; preserve separate requests.

Proposed acceptance IDs ECX01, ECX08, ECX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/import/import_request.rs is named in **rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md**, line 1548. No Rust implementation exists at the pinned path.
