# compliance_http.rs design contract

**Contract:** TRUST10-009 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/compliance_http.rs). Pinned source sampled (3b29ab4781c82d82b3c0cba28b7cd27303203d73). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Check declared profile and versioned evidence on HTTP boundary with explicit applicability handling.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ComplianceProfileUnsupported cannot clear requirements. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-009-A1

Unknown configured jurisdiction returns review/refusal and no mutation. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
