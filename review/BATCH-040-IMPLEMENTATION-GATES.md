# Batch 040 implementation and non-regression protocol

**Design only.** All new design candidates are Proposed / NotRun. Apply this protocol to an affected slice, not as approval to change implementation, financial policy, external providers or deployment state. The evidence bar applies whether a human or coding model implements the slice.

## Build one vertical slice without dropping existing behavior

1. Read the scope and named owner in each contract, linked pinned master, current implementation and tests. If the implementation branch differs from the pin, record a three-way comparison: pinned behavior, current behavior and target requirement. Reconcile affected current behaviors before making a replacement.
2. Characterize the baseline first: old clients, every alias and version, existing valid and rejected inputs, local/offline/remote profiles where applicable and independent owner readback. Record method, shape, ordering, error class, cursor, exact numbers/units, IDs and historical visibility separately. Characterize known misleading legacy behavior without qualifying it as a new success criterion.
3. Implement through existing authority types: Common exact Money/Units and date semantics; Calculations pure arithmetic; named domain owner for business truth; Ledger authorities for validation and durable posting; adapters for transport/storage and clients for presentation. No duplicate authority. Safe Rust only throughout authored Rust including tests and benches; no unsafe allowance. Every proposed implementation Rust file gets a Markdown companion.
4. Keep new capability off until its own profile is qualified. Preserve old clients/accepted interfaces. A stricter safety fix needs an explicit, reviewed behavioral delta and migration; do not reproduce a defect or silently label it as a valid effect.
5. Compare old and candidate outcomes first, then qualify the target. Do not activate effects or make irreversible migration changes when a required gate did not pass for this candidate.

## Logical exchange types and exact processing order

These are conceptual types, not advertised new symbols or default wire fields. Adapt existing equivalent fields. Do not change wire shape without explicit compatibility coverage. All IDs are typed opaque identities; a name, matching amount or correlation ID does not resolve an effect.

| Logical value | Required semantics |
|---|---|
| Scope | Verified principal and tenant. Book and object when required. Missing required scope is invalid; empty/default Book is not a fallback. |
| SourceSnapshot | Owner, immutable revision/cut, coverage and admitted freshness. Match the actual owner and snapshot identity; retain gaps explicitly. |
| OperationIdentity | On writes only: scope, stable action, original owning idempotency identity and canonical semantic digest. Correlation ID may differ across duplicate transports. |
| AuthorityEvidence | Owner, scope, purpose, generation, decision and freshness. Authentication, authorization and commercial entitlement remain distinct. |
| QualifiedOutcome | RefusedBeforeHandoff; Open with staged/admitted/forwarded/unknown phase; Confirmed with owner-qualified terminal proof. After a possible downstream effect, rejection likewise needs authoritative proof. |
| Coverage | Complete only for every named portion at required cut. Partial or Unavailable differs from complete-empty. |
| GateEvidence | Contract/fixture, source and tested executable/configuration digests, profile, observer, observed result and safe artifact reference. Status: NotRun, Blocked, Failed, or Pass. |

Normalize in the existing exact domain type; check required versions and resource grants. Resolve current scope, authority and cut before owner invocation. Route reads through owner read paths only; missing prerequisites do not justify a fallback. For writes compare original identity at the owning boundary; same digest resolves original, different digest refuses before any new work. Bind terminal success to independent owner evidence; record transport, domain, ledger and external confirmation independently. After possible handoff, timeout means Unknown until same-identity proof. The resolver does not dispatch a new mutation. Release resource ownership on observed cleanup, not cancel signal alone.

## Compatibility gates and recovery

| Order | Gate | Pass requires | Stop or rollback |
|---|---|---|---|
| 0 | Baseline | Exact source, original behavior, named profiles/tests and source-owner conflict resolutions. | Unresolved conflict: preserve safe current surface and disable proposed capability. |
| 1 | Boundary and carrier | Golden test compares supported legacy and target semantics with exact money, scopes, IDs, statuses and errors. | No silent input coercion, loss of legacy accepted data or widening of scope. |
| 2 | Owner result | Each read or write points to one owner, with independent success and refusal observations. | Missing scope, authority ambiguity or unqualified capability stops before dispatch. |
| 3 | Interruption and concurrency | Fault before handoff, after staging, and after durable effect but before reply; duplicate and conflicting intent, cancellation and revision fences. | Unknown remains open; no repeated effect or guessed abort. |
| 4 | Migration | Exact ID, history, source cut, scope, count, quantity/Money, ownership, unresolved intent and receipt continuity. Test prior reader, writer, and rollback-reader compatibility independently. | Old generation stays sole writer until fenced cutover. No rollback to an old writer that cannot interpret committed new records. |
| 5 | Qualification | Required CI actually runs on applicable profile and exact artifact/config. An isolated backup restore is required when durability changes. | NotRun, Blocked, Failed, missing or skipped mandatory proof prevents promotion. |
| 6 | Activation | Separate approval and exact activation target plus before/after client and independent owner checks. | Roll back config or code only after data-format compatibility; otherwise fence new writes and perform qualified forward recovery. Do not reverse legitimate financial effects as software rollback. |

For each changed effect retain a client observation and independently queried owner observation with original identity, pre-state and post-state. A response, ACK, green job, hash of metadata or matching total alone is insufficient.

## Reconciled cross-component decisions

- Inventory target authority is design-only. Preserve current source-owned records and separate physical quantity, custody, legal ownership, valuation and financial settlement until approved migration proves equivalence.
- Gateway/API: test base and prefixed aliases, strip vs preserve, and exact monetary carriers directly. Do not equate successful proxying and protected operation qualification or register unsupported methods based on design text.
- Integration: preserve shipped GraphQL compatibility during migration without treating sample rows or fallback rates as provider facts, posted records or recognized financial outcomes.
- Clients: remote-only Flutter/Android still surfaces engine-unavailable. A separate qualified local engine may be introduced only as a named profile; no second Book writer, no cross-device commitment from a locally saved draft.
- Persistence: passing one storage profile does not qualify another. Provider-specific skips and incomplete backup or restore evidence stay visible.
- CI/CD: approval, attempt and delivered artifact evidence are separately qualified. Always compare exact executable and config/migration digests with staged evidence before promotion.
- Documents are not evidence that future code cannot regress. Release is conditional on the measured gates for the exact candidate and operating profile.

## Worked implementation slice: Gateway route compatibility

**Pinned files to open first:** gateway/go/config/config.go, gateway/go/config/services.json, gateway/go/main.go and gateway/go/main_test.go. Compare with the current branch before editing. The change under this slice is to characterize and qualify route configuration/forwarding without altering dispatch semantics. Activation defaults OFF for any replacement forwarding path; no need for product input to implement this gate.

1. At the loader, distinguish property absent from explicit false before translating into the existing Route shape. The source also returns no dynamic routes on read/JSON parse failure. Before changing error behavior, capture this characterization independently from the stricter target rule: refuse activation of an invalid candidate, keep prior working generation and visibly mark the invalid candidate. Do not silently replace the working registry with an empty one or label invalid input valid.
2. Create a temporary non-production route catalogue: A at /fixture-a with no strip field, B at /fixture-b with explicit false, C at /fixture-c with explicit true, all targeting an in-process controlled observation server. No production secrets, data, destinations or writes. Test GET path suffix /rows and the query q=keep%20exact under each. Baseline expectation for A and C is base path /rows; B forwards /fixture-b/rows. Independently capture path, escaped representation and query. Repeat at /v1/fixture-a/rows, /v1/fixture-b/rows and /v1/fixture-c/rows with same query; pinned route registration reuses the same handler, so do not assume v1 is stripped. Derive golden expected v1 forwarding from the exact prior candidate capture at pinned base. For each test assert one observation and same route-specific upstream selection. A later deliberate alias change needs an explicit compatibility amendment and tests.
3. Build and test with A/B/C registered together and repeat at equal concurrency; inputs must still resolve route-local StripPrefix and never inherit the last registered setting. Negative fixture: malformed candidate configuration leaves prior qualified active generation selected. A request unable to prove owner outcome must be represented separately from HTTP transport completion, even if the upstream delivered a successful envelope.
4. Record source SHA, runtime binary/config digest, path observations for all six cases, isolated upstream identity and candidate gate status. If any path/query, method or proof classification changed unintentionally, keep the current qualified generation active and release nothing.

## Worked implementation slice: local and remote Book capability separation

**Pinned files to open first:** apps/flutter/test/features/books/book_sync_offline_test.dart, apps/flutter/lib/features/books/data/book_sync_service.dart and apps/flutter/lib/core/api/api_client.dart. Baseline fixture calls createBook under the remote-backed path with a transport that throws a socket error; the public expectation is OfflineException, not a successful locally created Book. Preserve that behavior in the remote-only profile.

Add a separate capability selection result for a qualified local engine through the existing client/engine seam. If no qualified owner is available, return the existing offline result; never build a demo Book, mark the operation applied or invent an ID. The new synthetic positive fixture selects only an approved on-device owner profile. Admit one Book operation in airplane-mode conditions, resolve it from the same local authority after restart by its original identity and verify that no gateway or remote sync call occurred. Distinguish owner-confirmed local scope from provisional shared/remote work. In a separate fixture invoke the remote-only profile with the identical request and unavailable transport: it must retain OfflineException, produce no authoritative local Book and never report synced. Restoring connectivity starts a new authorized reconciliation of the original intent, not a second Book creation by a different owner. Do not change commercial entitlements or use a live phone/real financial data to qualify this phase.
