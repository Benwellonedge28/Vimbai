# graphql_http.rs design contract

**Contract:** TRUST11-014 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/graphql_http.rs). Pinned source sampled (e9aa02c2b7722381322dce49ff0c6bb47c588889). Source header sampled at pin, fixture requirements proposed below.

## Owned behavior

Bind qualified typed operation/variables, independent current authority and exact production response semantics.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

GraphqlOperationUnqualified returns refusal, never canned effects. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST11-014-A1

Syntactically accepted but unqualified mutation dispatches zero domain effects. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Distinguish projection from authoritative ledger effect

[Review scope](../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e9aa02c2b7722381322dce49ff0c6bb47c588889`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** GraphQL API qualification

**Typed input and preconditions:** Pinned selection and exact journal balance fixtures in MemoryGraph; candidate method and owner receipt identity..

**Required result:** Keep projection and numerical validation statuses separate and preserve response compatibility.

**Failure/no-effect boundary:** No fake effect from balanced response; no new provider requests from this suite.

**Acceptance cases (NotRun):**

- B112-21-A: Selected fields render without a data mutation claim.
- B112-21-B: Balanced fixture lacking Ledger owner receipt is not Posted.
