Status: proposed local specification (D2 candidate); repository integration and review pending. Base commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Authority: `docs/design/DESIGN.md` and global mandates. No runtime implementation is asserted.

# Readiness, freeze and controlled evolution

## State model
D0 discovered; D1 architectural draft; D2 detailed specification; D3 integration verified; D4 implementation-ready; D5 design frozen; D6 implementation complete; D7 production verified. Blockers are orthogonal to state. D5 freezes the design baseline, not the implementation. D7 requires separate runtime evidence. No state is inferred from document length or path mention.

Record fields: component ID, source commit/blob, contract digest, dependency snapshot digest, readiness state, gate results, evidence references, unresolved decisions, reviewer identities, approval revision, supersedes and invalidation reason. Gate results are Pass, Fail, Unknown or NotApplicable(reason, reviewer). Unknown never passes. Proposed interfaces: `evaluate(record: &Record, snapshot: &EvidenceSnapshot) -> GateReport`; `transition(record: &Record, target: State, approval: &Approval) -> Result<Record, TransitionError>`.

## Gates and transition algorithm
D1 requires scope and ownership; D2 requires exact data types, interfaces, algorithms, invariants, state transitions, errors, resource policies, security and recovery contracts, migration and tests; D3 requires verified provider and consumer contracts and applicable repository instructions; D4 requires all applicable design gates passed and no unresolved decisions; D5 requires explicit approval of immutable digest and version; D6 requires implementation evidence against that digest; D7 requires executed security, resilience and functional conformance evidence. Evaluate against a single snapshot. Reject stale approvals, skipped gates and missing evidence. Persist transition and audit evidence atomically. A failed gate preserves previous record but marks current eligibility blocked. Changes to source or dependency evidence invalidate affected gates transitively; retain historical frozen versions and create a new candidate revision rather than silently editing them.

## Change control
A change request identifies defect or new requirement, affected contract IDs, compatibility classification, migration and rollback plan, security impact and downstream consumers. Reuse unaffected evidence only when its inputs and assumptions remain valid. Breaking changes require explicit version and migration approval. Emergency security fixes may accelerate review but never waive evidence integrity or authorization. Do not promise zero future rework.

## Security and resilience
Approvals bind exact digests and authorized identities. Protect evidence from tampering; never store secrets or customer records. Recover last verified snapshot after interrupted write. No mandatory remote approval service for sovereign deployments; local governance can supply equivalent authorized evidence. Configurable processing budgets must not weaken gates. Engineering registry failure must not interrupt deployed accounting services.

## Acceptance
FRZ-01 missing algorithm blocks D2; FRZ-02 unknown dependency blocks D3; FRZ-03 unresolved decision blocks D4; FRZ-04 stale approval blocks D5; FRZ-05 D5 allowed before runtime implementation; FRZ-06 D7 blocked without executed tests; FRZ-07 changed dependency invalidates affected readiness; FRZ-08 historical frozen digest preserved; FRZ-09 unauthorized transition rejected; FRZ-10 interrupted update preserves prior record. Freeze requires review of actual governance tooling and repository instructions.


## Batch 386 assessment

The [Batch 386 checkpoint](batch-386.md) records the revision and each updated specification. No component reaches D4 in this batch. Backend proposals require closure of grants, schema and receipt semantics. Access control proposals require closure of ADR-010, rule and approval ownership, active callers and offline policy. Freeze additionally requires real-backend, security and resilience evidence plus the applicable approval.


## Batch 387 readiness decisions

- [Strict RBAC permission parser](../../rust/crates/platform/access-control/rbac/src/permission.rs.md) is D4 for isolated token/pattern construction and matching. Production registry adoption stays with RBAC/app contracts.
- [Validated gateway mount table](../../rust/crates/adapters/gateway/src/addresses.rs.md) is D4 for strict manifest decoding, safe path mapping and profile partition, with existing wrappers retained. Middleware and deployment activation are separately governed.
- Remaining Batch 387 rows are D2. Membership and detach conflicts, verified storage receipts and offline integration remain unresolved. See the [checkpoint](batch-387.md). No freeze is claimed.


## Batch 388 readiness assessment

The isolated tenancy membership selector reaches D4 after confirmation of membership precedence. This does not advance protected API, storage/admission or deployment readiness. Book detachment retirement is an approved target and remaining compatibility work must be complete before production cutover. See the [Batch 388 checkpoint](batch-388.md).


## Batch 389 readiness

The [sequence codec](../../docs/architecture/sync/protocol-v2.md) reaches D4 as an isolated contract. The [provider transaction](../../docs/architecture/sync/store-contract.md), middleware integration, wire activation and migration remain D2. No requirements are frozen.


## Batch 390 readiness

The strict additive pure migration planner reaches D4 for the specified input classification and decisions. The migration and membership integration remain D2. See the [checkpoint](batch-390.md) for limits of SQLite specimen verification and pending real provider evidence.


## Batch 391 readiness

The pure page-shape validator reaches D4 for its exact input and refusal order. Cursor lease admission, provider transaction, export, restore and middleware integration remain D2. See the [checkpoint](batch-391.md).


## Batch 392 readiness

The [sync authority stamp codec](../../docs/architecture/book-sync-at-scale.md) reaches D4 in isolation. Protected scope and provider integration remain D2. No phase or design is frozen.


## Batch 393 readiness

The [checked revision planner](../../docs/architecture/book-sync-at-scale.md) is D4 for the isolated input/output contract. The mutation matrix, provider port and activation remain D2. Scope and verification evidence is in the [Batch 393 checkpoint](batch-393.md).


## Batch 394 readiness

The authority layout and writer port remain D2. Complete runtime writer inventory, protected session/policy consistency, provider migration and real transaction evidence are prerequisites. See [Batch 394](batch-394.md).


## Batch 395 readiness

The isolated [session eligibility selector](../../docs/architecture/book-sync-at-scale.md) is D4. Credential migration, definitive policy/session ordering in product providers and activation remain D2. See [Batch 395](batch-395.md).


## Batch 396 readiness

The isolated post-verification mapper in [Book access](../../docs/architecture/book-access-and-navigation.md) is D4. Issuance and verifier integration, qualified transport, registered operations, live session and policy evidence remain D2. See [Batch 396](batch-396.md).


## Batch 397 readiness

The isolated [protected key resolver](../../docs/architecture/book-access-and-navigation.md) is D4 over a prevalidated snapshot. Signed credential implementation, endpoint negotiation, local and hosted signer/key custody and product provider fences remain D2. See [Batch 397](batch-397.md).


## Batch 398 readiness

The isolated [live key selector](../../docs/architecture/book-sync-at-scale.md) is D4 over validated proof and rows. Schema approval, qualified real provider integration, downstream admission and recovery remain D2. See [Batch 398](batch-398.md).


## Batch 399 readiness

The isolated [provider qualification decision](../../docs/architecture/book-sync-at-scale.md) is D4. Production evidence acquisition, storage and key fence publication, recovery proof and runtime activation are D2. See the [checkpoint](batch-399.md).


## Batch 400 readiness

The isolated canonical representation of validated v1 intents is D4. Atomic live authority publishing, signed checkpoint persistence, replay qualification and runtime activation are D2. See [Batch 400](batch-400.md).


## Batch 401 readiness

The isolated [per-Book receipt stream](../../docs/architecture/book-sync-at-scale.md) is D4. Exact capture qualification, trusted checkpoint persistence, backend recovery and runtime integration remain D2. See [Batch 401](batch-401.md).
