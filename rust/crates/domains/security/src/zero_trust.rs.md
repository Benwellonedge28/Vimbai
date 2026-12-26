# zero trust.rs

**Contract:** TRUST5-070 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/zero_trust.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/SECURITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Classify facade reexports by compatibility, simulation, evidence or protected evaluation boundaries. Reexports do not confer authority.

## Boundary

Proposed qualification only. These files are not the unresolved local SECURITY_CONTRACT.md, do not replace it and cannot confer operative authority.

## Failure

FacadeProofUnqualified denies promotion to executable authority.

## Acceptance fixture TRUST5-070-A1

Facade and underlying simulator retain same advisory classification with zero effect dispatch.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/security/src/zero_trust.rs:57](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/security/src/zero_trust.rs#L57).

Observed source: The exact pinned declaration is fn scope() -> BookScope {; the source observation identifies this module boundary, not an executed decision, acceptance or outcome.

Required boundary: Zero-trust evidence summary distinguishes request identity and generic remotely supplied/current qualification status from owner effect; a status label or mere declaration cannot grant authority.

**File-specific proposed acceptance (NotRun):** A fictitious request descriptor has scope label and qualification missing. Expected withheld/indeterminate status, no operation or actual authentication.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/security/src/zero_trust.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/zero_trust.rs). Start at the pinned review anchor **mod tests**, line 53; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/security/src/zero_trust.rs
   ↓
protected caller, owner, or authorized reader
```

## Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

## Serialization

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

## Testing

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1558 · rust/crates/domains/security/src/zero_trust.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/zero_trust.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/zero_trust.rs.md)

Source Git blob: 8e4f3b06ef79667212aec8247bb3ee14d8338c4d. Companion SHA-256: 1e155caa7df846bf78a093712aad7e73ac14fa141c808fb3db0a829ab52e3a87.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml): vimbai_service_security. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [mod tests, L53](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/zero_trust.rs#L53)
- [fn scope, L57](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/zero_trust.rs#L57)
- [fn a_policy, L61](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/zero_trust.rs#L61)

Local test declarations located: 10; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Access policy administration and evaluation evidence

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Access policy administration and evaluation evidence

### 14.1 Document identity

**Work package** Access policy administration and evaluation evidence · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/domains/security/src/zero_trust.rs` · **Design path** `rust/crates/domains/security/src/zero_trust.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `24d9da3e1669bfb46a358e6e7b57eee0cc80d2a2` · **Review** Complete source and zero_trust_http.rs reviewed. Associated record handlers and bindings inspected.

**Authority and responsible component** Security domain owns AccessPolicy and AccessAttempt administration. API authorization and platform policy engines own protected-request admission.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own versioned Book policy administration, compatibility evaluation, and protected decision evidence access. Existing evaluation is a simulation of supplied facts. Actual protected operations use verified functions in the platform/access boundary.

### 14.3 Existing implementation

`set_access_policy`, `replace_policy`, `delete_policy` and `access_policies_held` operate through Records. At the source revision above, evaluation scanned up to 1,000 policies and selected the earliest matching policy in that window. Subject history also filtered a capped window. Both endpoints relied on simulation inputs supplied by the caller.

#### Local implementation draft against `461947fda30397864fff08de38afe3f9a46d7907`

Both existing evaluation routes retain the legacy model by default. A Book-scoped database query filters by resource and selects the earliest policy by `created_at` and id. Subject history filters by subject before limiting the results. Legacy history is ordered oldest first within the requested recent results. Opt-in cursors on the routed collection endpoints walk by ascending id. The Book and subject filters are applied on every read. Cursors traverse live data without a revision-bound snapshot.

Send `"policy_model": "all_applicable"` as part of the evaluation request to preview all matching policy restrictions. Supply an explicit known `user_clearance`. Roles are arrays of nonempty strings, MFA is Boolean and the optional source address is a literal IP address. Policy records with unknown classifications fail validation in this model, including legacy `standard`; the owner must first choose the intended classification. A refusal in any applicable policy yields a negative simulation result. When no policy applies, the simulation also returns a negative result. `VIMBAI_SECURITY_SIMULATION_POLICY_BUDGET` controls the maximum number of policies read for one simulation and defaults to 4,096. The evaluator reads one extra policy to detect exhaustion and refuses before writing a simulation result if the budget is exceeded.

Responses preserve the legacy fields and also provide `evaluation_mode: simulation`, `authoritative: false`, `policy_model` and `policy_ids`. Historically persisted attempts are projected as simulations on read. Newly recorded attempts persist their model and policy ids. The supplied roles, MFA, clearance, address and timestamp are synthetic. The existing audit history cannot prove a live access check. This draft requires no schema migration.

#### Policy route admission

The hosted engine and the embedded API authenticate policy administration, simulations and attempt reads with the existing identity service. These routes require a configured identity signing key. The actor in the Book scope comes from the current signed access token and stored account status. Client-provided user headers cannot establish the actor. The caller also needs an active administrative role for the requested Book. For an organisation-owned Book, the active authority comes from the owning organisation. A standalone Book uses its Book membership.

Every legacy and published alias applies this check before access to the write replay cache. The cache binds the query string as well as the route, method and body on these writes. A replay made after an administrative role is withdrawn is refused before a previous result can be read. The same proof is required to read simulation history. A key with a previously recorded request that now has a different fingerprint fails with the existing conflict response and causes zero writes.

The check occurs at request admission. The current account token model and the storage transaction still need a commit-time revocation and policy fence for live financial actions. Book policy simulations continue to record synthetic facts.

#### Policy revisions and retirement

Policy responses include a revision token. PUT accepts `expected_revision` in the payload, and DELETE accepts it in the query. A stale token returns HTTP 409. Legacy clients can omit it. The server still rechecks the revision it read at write time. Existing records without a revision expose the token `legacy` until their first successful change.

The store compares the token, archives the prior snapshot and advances the active record in one write. The file store stages the new state before saving it. Retirement keeps the record id reserved and removes the policy from active lists and simulations. The Book administrator can read previous revisions at `GET /zero-trust-data/policies/{id}/revisions`. Each archived revision identifies its successor and the actor who replaced it. Simulated attempts keep the policy revision tokens they used.

This change uses existing Book record storage. Store transfer preserves policy heads, archived revisions and simulation attempts. The migration-only Neo4j adapter cannot write policy revisions. Signed evidence, independent history verification and a separate policy approval lifecycle remain pending.

#### Policy approval, quorum and expiry

New policies can set `approval_required: true`. An existing policy can enable it through the `require_approval` proposal operation. The requirement persists through replacements. The `approval_quorum` sets the number of distinct reviewing administrators, excluding the proposer, and defaults to one. Existing protected policies can change this threshold using a `set_quorum` proposal approved under the previous threshold. Existing policies without the setting retain the compatibility write path.

Create a proposal at `POST /zero-trust-data/policies/{id}/proposals` with the exact `expected_revision` and an `operation` of `replace`, `retire`, `require_approval` or `set_quorum`. A replacement supplies a `policy` object with a known clearance. Review the saved terms at `GET /zero-trust-data/policies/{id}/proposals/{proposal_id}`. Approve at the same path with `/approve` appended and the reviewed `digest` in the request body.

The digest binds the Book, policy, revision, proposer and normalized change. Activation uses the stored terms. The revision comparison consumes the proposal and saves the reviewer, proposer and digest in the revision history as part of the same write. A stale proposal cannot change the policy. Before quorum, an approval returns `activated: false` and the persisted reviewer roster. A repeated vote does not increase the count. Each reviewer is authorized on submission. The vote archive and comparison protect concurrent changes to the roster. The policy transaction stores the full reviewer roster with its prior-revision archive.

New proposals have a server-set deadline in Unix seconds. The default lifetime is 3,600 seconds and deployments can change it with `VIMBAI_POLICY_APPROVAL_TTL_SECONDS`. The deadline and quorum are bound to the digest. Providers recheck the deadline as part of guarded writes. Earlier proposals without a deadline remain readable and require replacement before activation. Store transfer retains proposals and vote records alongside policies and revision history. Revocation fencing for previously recorded reviewers remains pending.

#### Signed approval receipts

Policy approvals use a P-256 signing key for the Book. The server signs the Book, policy, prior and resulting revisions, the proposal digest, the reviewer roster and the resulting policy. The signature and archived revision are saved in the same write. The receipt is returned on activation and is also available as `approval.receipt` in policy history. Existing unsigned history has a null receipt.

Set `VIMBAI_POLICY_SIGNING_KEY_DIRECTORY` to a directory readable by the API runtime and writable only by the operator. Each Book uses an unencrypted PKCS#8 DER file named `<SHA-256 of the UTF-8 Book ID>.pk8`. Provision the key before enabling approvals. Approval requests return HTTP 503 before recording a vote when the key file is missing or invalid. Bearer-token signing keys have a separate purpose and configuration.

For example, with `BOOK_ID` set to the exact Book ID and `KEY_DIRECTORY` set to the protected directory:

```sh
umask 077
key_name=$(printf '%s' "$BOOK_ID" | openssl dgst -sha256 -r | cut -d ' ' -f 1)
openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out book-policy.pem
openssl pkcs8 -topk8 -nocrypt -in book-policy.pem -outform DER -out "$KEY_DIRECTORY/$key_name.pk8"
openssl pkey -in book-policy.pem -pubout -outform DER -out book-policy-public.der
```

Deliver the public key through a trusted channel. Export the receipt object from the approval response or policy history and run this command from the Rust workspace:

```sh
cargo run --locked -p vimbai_service_security --bin verify-policy-receipt -- book-policy-public.der < receipt.json
```

The verifier prints the authenticated document. Compare the Book, policy and revisions with the records you intend to verify. Retain the old trusted public keys when rotating signing keys so historical receipts remain verifiable. The signature is the Book server's attestation of recorded approval. Individual reviewer signatures, key revocation, protected key providers and complete-history checkpoints are separate requirements.

The storage change adds `Records::list_by_text` with an exact scoped text filter, explicit order, deterministic id tie-breaker and an optional id cursor. The adapter reads the selected rows in one statement. The domain continues to own policy semantics and uses the same evaluator for both simulation models. The query bounds returned records; it does not yet enforce a database CPU or deadline budget.

### 14.4 Architectural design

Keep policy admin and simulation distinct from live enforcement. Admin issues scoped revisioned policy mutations and may run test evaluations explicitly marked synthetic. Live audit entries originate only from the authority that actually evaluated or committed. Admin audit queries return authorized redacted evidence using scoped pagination.

### 14.5 Directory and file structure

`zero_trust.rs` owns existing domain shapes and public operations. API `records.rs` adapts the access-policy, evaluate and attempt routes. `tests/zero_trust_http.rs` keeps hosted compatibility cases; add actual guarded route cases to the API test harness. ABAC/RBAC and tenancy retain canonical rule/membership behavior.

### 14.6 File-level specifications

Propose `save_policy(grant, scope, draft, expected_revision) -> Result<PolicyRevision, DomainError>`, `simulate(grant, scope, snapshot, synthetic_facts) -> Result<SimulationResult, DomainError>` and paginated `list_attempts(audit_grant, scoped_query, cursor)`. A SimulationResult cannot satisfy an admission check or produce a grant. Publish typed policy fields and return stable evidence identifiers.

### 14.7 Behavioural contracts

Validate the whole policy and action binding before publication. Deny publication with unknown clearance or stale revision. Audit each policy mutation, with approval where required. Keep simulated records tagged separately and route trusted enforcement evidence through the authorized commit outbox. Use canonical scoped cursor semantics and deterministic ordering.

### 14.8 Data contracts

Retain existing record IDs. Introduce explicit schema/revision, relationship to scope, recorded actor and provenance class. Authority-issued audit time and sequence govern actual decisions. Client time, roles or attributes are simulation input and cannot establish trusted facts. Keep effect explanation metadata distinct from credentials and financial payloads.

### 14.9 Financial invariants

Policy evaluation and simulation write no ledger entries. Posting authorization comes through scoped domain operation and ledger validation with storage fencing. Policy versions referenced by financial receipts remain interpretable.

### 14.10 Error handling

Return validation errors for unknown labels, malformed types and unavailable required facts. Stale revisions conflict. Unauthorized list and cross-scope access fail without exposing evidence. Internal ingestion failure does not create a synthetic trusted approval or audit record.

### 14.11 Integration

Retain the existing route family through versioned compatibility. Domain policy CRUD integrates with approved grants and store receipts, while `api-server/src/tenancy_gate.rs` handles protected admission. Connect ABAC evidence through a single composition contract instead of adding a second rule authority in the domain.

### 14.12 Migration

Preserve and label existing attempts as legacy evidence of evaluations with supplied facts. Import legacy policies under a reviewed mapping for `standard` clearance, multiple matching rules and missing defaults. Publish new policy revisions only after owner approval. Preserve recoverable original records and audit references.

### 14.13 Security and privacy

Restrict policy administration, evaluation and evidence retrieval independently. Source IP is trusted transport evidence for enforcement only when assertions are verified. Redact credentials, protected network details and policy information from unauthorized projections. Use unknown and invalid labels as explicit errors.

### 14.14 Resource management

Replace the fixed 1,000-record policy window with complete evaluation under a configurable work budget and cursor-based lists. Treat oversized or malformed limit values as typed validation failures. Bound audit size and protected query work without dropping relevant rules silently.

### 14.15 Implementation sequence

Approve legacy mapping and operation ownership → implement versioned policy and simulation separation → integrate actual evidence and scoped queries → run guarded API/provider conformance.

### 14.16 Verification

Plan `simulated_result_cannot_authorize_mutation`, `synthetic_attempts_are_distinct_from_enforcement_evidence`, `unknown_clearance_refuses_policy_publication`, `all_applicable_rules_are_covered_or_evaluation_refuses` and `scoped_audit_does_not_leak_other_books`. Keep existing tests as compatibility evidence and add true hosted and local boundary fixtures.

### 14.17 Acceptance criteria

D4 requires scoped CRUD authority, compatibility version and legacy mapping. Acceptance requires privileged operations to use only verified context, complete policy evaluation or typed refusal, and an authoritative audit trail from actual entry points.

### 14.18 Outstanding decisions

Live financial enforcement still requires trusted transaction context, operation-specific RBAC and ABAC integration, and a policy and revocation check under the financial write fence. The stricter ADR-010 boundary in this draft applies to security administration. Other legacy routes still use the existing tenancy behavior. Controlled suspension and rollback, legacy classification mapping, and independently verifiable ledger evidence remain prerequisites. See the delivery manifest for the execution evidence for this local draft.

### 15. Source layout checkpoint

The source checkpoint on `461947fda30397864fff08de38afe3f9a46d7907` retains the public `zero_trust` entry points and uses the existing store records. `policies/` owns creation, transitions, archived revisions and active pages. `approvals/` owns policy proposal digest binding, expiry, distinct reviewers and quorum. `evaluation/` owns simulation requests, applicable-policy queries, condition checks and recorded explanations. `access_evidence/` owns simulation records and the existing policy approval receipt signer and verifier. These receipt signatures attest individual approvals. Simulation attempts retain their existing provenance.

`classification/` exposes a versioned registry and scoped assignment comparison. Strict simulation still uses the built-in four clearance labels. Custom registry storage and authoritative assignment resolution require integration with the Book and organisation authorities. The legacy simulation contract continues to interpret its historical `standard` label as the lowest clearance. A separate policy migration can require an explicit mapping.

The phased implementation still requires authoritative context, live enforcement and commit-time revalidation, publication governance, durable policy and security evidence integration, and the remaining security families in the supplied design. The archive records source coverage and verification status for this checkpoint.

### 16. Hosted request context checkpoint

The hosted Book security routes resolve the actor from the existing live account and access-token check. They bind the actor and the requested Book to the Book returned by the existing tenancy authority. A private API request extension carries the result to handlers across the replay layer. The domain context keeps the token expiry, source of the authentication evidence, storage scope and organisation identity. Device and network evidence stay absent until a trusted provider supplies them. The current token check does not establish MFA or device assurance.

Hosted simulation attempts record the authenticated actor separately from the subject and synthetic facts. Existing attempt records may omit the actor. The API still reports simulation results as non-authoritative. The transaction context comparison compares executor-supplied command bytes and policy revision. The hosted API uses admission context for Book security administration. Live RBAC and ABAC composition and revalidation inside the ledger write transaction still require integration.

The `compatibility/` modules own historical defaults, attempt projections and simulation model selection. Both simulation models share the evaluator. A classification upgrade plan requires a stored policy and an explicit mapping. It carries the previous revision for downstream review and activation. Existing policy records and legacy defaults remain in use until a migration is approved and published.

Context construction failures can return stable codes, recovery actions and a server-generated correlation identifier. The public formatter accepts a typed error and has no access to credentials, client evidence or financial data. The existing identity and tenancy gates retain their response and authority.

### 17. Protected evaluation composition checkpoint

The security evaluator accepts an executor-selected resource and action, canonical command bytes, checked attributes and an organisation authority snapshot. It asks the existing RBAC store for the baseline permission, applies every applicable Book restriction, and reuses the ABAC evaluator for attribute rules. The protected checks require currently assigned roles and a complete same-organisation inheritance hierarchy. Unusable comparison evidence and exhausted rule budgets yield indeterminate decisions. Active denies block the operation. Approval and step-up requirements are distinct outcomes.

Protected ABAC evaluation processes declared decimal fields using the shared Money parser. It accepts exact integers and plain decimal text under a configured digit budget. JSON float values and scientific notation are refused as comparison evidence. Currency checks still belong to the financial executor that derives these attributes. The existing simulation entry points retain their established semantics.

The execution recheck compares the original command, policy revision and credential lifetime and then reevaluates the supplied current authority. Live callers must obtain that authority from a consistent read within the actual storage fence and persist the required evidence with the operation. Hosted Book security routes still use their existing admission layer. The composed evaluator has no wired ledger caller, durable provider for the combined snapshot, standalone Book provider, or approval consumption transaction. The integration test sources describe the intended boundary cases. Compilation and test execution remain deferred.

### 18. Durable signed policy authority checkpoint

The policy repository reads one signed Book snapshot and loads its roles, assignments, attribute rules, Book restrictions and classification registry into the existing evaluators. An organisation-owned Book uses its organisation identifier. An independent Book has a separate policy namespace and can use local SQLite. The signed payload binds the Book, ownership boundary, publisher, predecessor, effective interval and full policy content. A host-supplied publication key verifies the envelope. The revision is the SHA-256 digest of the signed payload bytes.

A transactional initial write creates the sole Book head on SQLite or PostgreSQL. Guarded successor writes compare and archive the active revision and advance the head together before the signed or credential deadline. Exact already-active retries return the same revision. Publishers cannot change historical signatures. A caller verifies the current revision against an independent pin on every load and supplies the same pin as the expected predecessor at activation. A stale pin, restored stale data, expired snapshot or unverifiable signature prevents authoritative evaluation. Unsupported storage providers refuse initial publication.

The authority envelope uses kind `vimbai.book-protection-authority.v1` and a per-Book deployment publication key that a trusted host configures independently of Book data. The proposal approval receipt verifier continues to require its separate document kind. Publication is available as an internal repository operation. Automatic migration from legacy policies, a durable pin distribution and key-rotation workflow, maker-checker publication ceremony, and revalidation under the actual ledger transaction remain outstanding. Dedicated test sources cover reload, signed scope, concurrent publication, stale pins and independent Books.

### 19. Publication trust and independent evidence checkpoint

A Book may configure multiple public publication keys with a scope and separate publication and verification deadlines. A successor must be signed by a currently eligible key. A retired key can verify an independently pinned predecessor while its verification window remains open. Revocation ends both privileges. A publication write uses the earliest applicable credential, document and key deadline. Trusted key configuration remains a host responsibility. Rotation of configured keys is independent of policy revision activation.

The ES256 verifier uses the existing P-256 provider and enforces the allowed algorithm, public key identity, canonical signature format and signed document purpose. An independently configured checkpoint key can pin the active authority revision. The checkpoint must match Book and organisation scope, remain within its validity interval, and either repeat the retained anchor or advance by one with the exact predecessor digest. The host must retain the anchor outside the Book data store. A publication key cannot serve as the independent checkpoint key in the repository path.

Policy approval evidence can be exported as a scoped bundle. Independent verification checks the receipt signature, the original Book and archive identifiers, the archived policy digest, the successor revision, the proposal digest and a distinct maker-checker quorum. A redacted summary is available after verifying the bundle. These proofs concern signed Book policy approvals. Durable host anchor distribution and key storage, compromised-key recovery, and ledger commit-time authorisation and evidence persistence remain open.

### 20. Protected manual journal transaction checkpoint

The application-level manual journal command accepts a trusted Book context, a verified authority snapshot, and an operation idempotency key. It validates decimal inputs, derives the total debit through the accounting validator, and binds a permit to canonical command bytes. The existing accounting writer validates, stamps and persists the journal. Decisions with unsatisfied obligations stop before reaching the write path. The guarded call carries the exact authority envelope digest and the earliest credential, policy, assignment or Book restriction transition after evaluation.

SQLite reserves the writer before reading authority or journal state. PostgreSQL takes the journal's Book lock and holds a row lock on the authority while checking the revision and envelope. First activation on PostgreSQL uses the same Book lock. Journal rows, lines and a linked security evidence record commit together. A repeated idempotency key conflicts and rolls the attempted changes back. The evidence record contains journal and command digests, actor and revision. It does not store financial input. Existing non-protected Books continue through the established append path. When a protected authority head is configured, the transactional providers refuse unguarded normal journal creation for that Book.

This checkpoint adds an in-process manual posting entry point. The HTTP route and all other accounting producers still need to obtain trusted context and current pins and invoke the protected route. Live membership and session revocation fencing, approval consumption, idempotent response recovery, protection of import and recovery entry points, and full provider conformance are outstanding. The source integration test covers exact amounts, a stale revision, repeating an idempotency key and refusing an unguarded write. Builds and test execution remain deferred.

### 21. Hosted protected journal and replay checkpoint

Both existing manual journal POST aliases now use the protected path when a deployment trust file or protected Book head is present. The handler verifies the bearer credential against the configured identity authority, resolves current tenancy membership for the authenticated actor and requires organisation membership for attached Books. The body cannot substitute identity, Book or organisation claims. A protected manual request supplies explicit posted status and one idempotency key. A trusted host supplies the expected authority revision and key lifecycle configuration. An absent or stale pin for a protected Book blocks posting. The surrounding generic response cache is bypassed for this operation.

Deployments set `VIMBAI_JOURNAL_TRUST_DIRECTORY` to a host-controlled directory separate from Book backup and replication. The configured file is `<security_authority_head_id(book_id)>.json`, where the identifier is SHA-256 of the UTF-8 string `vimbai.security-authority.` followed by the exact Book identifier. The file binds `book_id`, optional `organisation_id`, `revision`, `keys`, `authority_envelope_bytes`, `authority_records`, `evaluation_rules` and `decimal_digits`. Each key supplies base64 SPKI DER in `spki_der_base64` plus UTC Unix seconds `not_before`, `publish_until`, `verify_until` and optional `revoked_at`. The host may set the positive read budget `VIMBAI_JOURNAL_TRUST_MAX_BYTES`. Updating and protecting these pins is a deployment responsibility. A stale pin after authority activation disables protected posting until the matching trusted file is installed.

Retries repeat the protected checks. The SQLite and PostgreSQL recovery paths check current policy under their write fence, bind the operation key to its original Book, actor and command, and resolve the matching journal and line records. Accounting verifies the recovered entry hash before returning it. A conflicting command fails and a successful retry returns the original journal ID. HTTP test sources cover an injected identity header, a retry without the bearer credential, and mismatched reuse of the same key.

Tenant membership is checked at ingress. A transaction-level fence for independent membership changes, session revocation and host-side trust updates is still prospective. Protected drafts and automated accounting producers need their own protected command integration. Approval consumption, recovery and backup policy integration remain outstanding. Compilation and test execution remain deferred.

### 22. Durable hosted admission and revocation checkpoint

Hosted login creates a durable session and issues an access token with its signed session identifier. Token validation checks the current account status, credential epoch and active session. Refresh keeps the same session and consumes its old refresh grant while holding the existing process lock. Password change or reset advances the account epoch. Revoking a session prevents existing session-bound access tokens from being accepted by hosted identity and the protected manual journal handler. Older sessionless tokens need a fresh login for protected journals. Refresh grants remain process-local and cannot outlive the original durable session.

The protected journal handler captures narrow, non-secret field preconditions from the verified account, session, Book and applicable membership. Native SQLite and PostgreSQL journal writes and protected receipt recovery check those records under the same fence as the policy revision. PostgreSQL locks the admitted rows against concurrent updates. SQLite uses its reserved writer transaction. Changes in role, membership state, Book ownership, account status, session activity or credential epoch refuse the guarded operation. No raw credential or session token is added to journal evidence. Platform and shared record updates now merge under provider transaction locks so unrelated concurrent updates cannot write stale authorisation state back.

Logical dumps cannot reinstate active hosted sessions. Source cases cover admission changes before writes and receipt recovery, and HTTP replay with a revoked bearer token. Protected financial producers outside manual journals, offline authority, externally managed signing-key revocation fencing, MFA evidence propagation to this hosted context, and verified physical backup recovery remain open. No compilation or tests have been executed for this checkpoint.

### 23. Single-use reviewed journal checkpoint

A signed Book authority can pin a workflow approval key under `journal_approval`. The configuration carries `spki_der_base64`, `required_reviewers`, `max_validity_seconds` and `envelope_bytes`. The verifier requires a different key from the configured policy publication keys. The workflow signer attests the reviewers it authenticated. On receipt, Vimbai checks their distinct identities and their `journal:approve` assignments at approval and evaluation time. The maker cannot be a reviewer. A denied operation or another unresolved obligation prevents posting.

For an approval-required manual journal, the caller supplies `security_approval` as a string containing the signed ES256 envelope. The signed payload uses kind `vimbai.journal-approval.v1` and operation `journal:post`. It binds `approval_id`, Book and organisation, `maker_id`, `reviewers`, `authority_revision`, `command_sha256`, `operation_key_sha256`, `approved_at` and `expires_at`. The operation digest covers the canonical journal body after removing the approval field and applying the fixed manual-post metadata. The key digest covers the trimmed idempotency key. Approval timestamps use UTC epoch seconds. The commit deadline is capped at the proof expiry and at relevant reviewer assignment transitions.

SQLite and PostgreSQL insert the approval consumption record in the journal transaction and enforce one consumption per Book and approval ID. The record links the exact signed envelope to the journal and the existing journal security evidence. Replaying the same authorized command resolves the original journal and verifies that the evidence and consumption record agree. Attempting to consume the same approval identity for another posting rolls back the journal, lines and all evidence. Source tests cover separate duties, incorrect permissions, command alteration, retry and duplicate approval consumption.

The signing contract is available for an independently trusted workflow provider. Vimbai's workflow service does not yet issue these journal approval proofs or fence the reviewers' live sessions and memberships. Hosted proof verification, signer custody, and application integration for other financial producers remain distinct readiness checks. Builds and tests remain deferred.

### 24. Protected workflow and approval issuance

A hosted client opens a review with `POST /accounting/journal-reviews`. The request contains the original `journal` command and an exact quorum-sized `reviewers` roster. Each assigned reviewer uses their own authenticated session for `POST /accounting/journal-reviews/{review_id}/approve`. The maker collects the proof at `POST /accounting/journal-reviews/{review_id}/proof`. Every request repeats the original command and the same idempotency key. The maker includes the returned `security_approval` string when submitting the final manual journal.

Protected Book policy must require approval for the journal posting and explicitly permit `journal:approve` for the assigned reviewers through applicable RBAC, ABAC and Book rules. These routes evaluate that authority before obtaining the storage guard. SQLite and PostgreSQL check the actor's admission and the current Book authority under transactional locks. The workflow stores immutable task assignments and append-only votes in protected record kinds. The legacy workflow task editor cannot create either record type. Logical restore marks old review records and votes as untrusted for proof issuance. A restored review cannot issue a new proof.

The host sets `VIMBAI_JOURNAL_WORKFLOW_SIGNING_DIRECTORY` to an operator-controlled directory outside Book data and backups. The per-Book file `<security_authority_head_id(book_id)>.pk8` contains a PKCS#8 DER P-256 key for the signed authority's pinned workflow verification key. The signing path checks key identity and verifies the proof before release. A missing key or a mismatched pin stops proof issuance. Protect the signing directory with a dedicated service identity and rotate the workflow key through a new signed Book authority revision.

Reviewer admission is checked when casting each vote. Later reviewer account, session or membership revocation does not yet fence a previously recorded vote at final journal commit. Reviewer role assignments remain checked by the proof verifier. Protection of other accounting producers, independent offline authority, and verified physical backup recovery are still outstanding. Test sources cover incomplete quorum, maker separation, vote replay, and command or key binding. Builds and test execution remain deferred.

### 25. Hosted reviewer revocation at proof release and journal commit

Each hosted vote records the row addresses and fingerprints of the non-secret account status, credential epoch, durable session, Book affiliation and membership facts used to admit that reviewer. The storage adapter constructs the evidence after locking and checking the original request. The HTTP payload cannot set it. Session tokens and passwords are excluded. Logical backups remove the admission snapshot and preserve restored votes as history.

Before releasing a signed proof, SQLite or PostgreSQL checks the review's maker, exact command and key digests, roster, approval timestamps, and original reviewer admissions in one transaction. Before posting a new journal, the native provider repeats those checks and keeps the relevant rows stable through the journal transaction. The earliest reviewer session expiry caps the write. A committed revocation, password epoch change, or membership change invalidates the affected vote. Session activity timestamps can advance without affecting a vote.

Previously recorded votes without a hosted admission snapshot cannot authorise a new hosted posting. If a review becomes stale before posting, begin a new review with a fresh operation key. Recovery of an already committed receipt remains subject to the maker's current checks and verifies the stored journal and approval-consumption evidence. Local approval authority, broader accounting producers and verified physical recovery still require their own integration.

The adapter test sources cover refusal of client-supplied admission evidence, session and membership revocation, credential epoch change, and acceptance after an unrelated session field changes. Each refusal case checks that the journal tip, lines, entry, and evidence remain unchanged. Builds and tests are deferred.

### 26. Protected period close and reopening

The hosted period mutation routes under both accounting prefixes resolve the actor from the durable identity session. Book policy uses resource type `period` with separate `close` and `reopen` actions. The policy evaluates the normalized month and effective date. Accounting supplies the validated command, the adapter assigns the verified actor to the result, and the request's actor fields carry no authority. Required approvals and other unmet obligations stop the operation. The protected period routes require an idempotency key.

SQLite reserves the writer and PostgreSQL takes the same Book lock used by journal posting. Under that fence the provider checks live admission and the signed authority revision, then locates the active close for the month. It writes the period change and immutable security evidence together. The receipt binds the exact operation and includes a digested result snapshot for replay. Repeating a prior close after a subsequent reopen returns the original result without closing the month again. Using the same period operation key with different input is refused. Unprotected Books continue using their existing routes.

The protected period path currently covers standalone close and reopen. Application workflows that combine period closing with other financial writes still require their own protected orchestration. Period approval workflows and restore verification are pending. Source coverage exercises authenticated actor attribution, refusal to post into a closed period, operation-key conflicts and safe historical replay. Builds and tests remain deferred.

### 27. Protected journal reversals

Both accounting reversal aliases use the authenticated Book admission and the distinct `journal:reverse` permission. The optional date defaults to the original entry's effective date. The client supplies the original identifier in the route and can supply a date. Accounting calculates the inverse using the original journal's exact lines and checks its existing integrity stamp before preparing the command. Older journals that cannot be verified with the exact representation require migration or reconciliation before using this protected route.

The guard binds the original entry identifier and stamp, the canonical inverse, the signed authority revision, and the operation key. SQLite and PostgreSQL recheck the original identifier and stamp under the journal transaction's lock. The existing ledger-kernel exact inverse check, duplicate-reversal constraint, closed-period check, and journal integrity stamp still govern the append. The reversal and its audit evidence commit together. An exact retry returns the original reversal receipt. Changing the date under that key conflicts, and a separate key cannot reverse the same original again. Ordinary Book record updates and deletes cannot edit posted journal rows or their lines while protected authority is active.

The hosted regression source exercises authentication, exact inverse amounts, command-key binding and duplicate blocking. The native provider cases cover a stale original stamp, a different target and an inverse with changed amounts. They check that a refused candidate creates no evidence and leaves the journal head unchanged. Reversal-specific approval workflow, automated producer integration, offline authority and verified restoration remain pending. Builds and tests are deferred.

### 28. Bounded exact monetary policy inputs

The protected manual posting and reversal paths now use the same exact decimal admission for policy amounts. A plain-decimal scan bounds the number of digits before allocating a monetary value. It identifies the fractional precision that affects the value, so trailing zeros can be admitted within the digit budget. A non-zero digit beyond the journal wire scale is refused before accounting arithmetic. Platform ABAC uses this shared literal scanner for rule evaluation. The derived debit total is checked for exact representation and rendered as plain decimal text before it reaches a security rule.

Trusted Book configuration reads now stop after one byte beyond the deployment's configured allowance and reject oversized content. The same byte-budget definition admits signed authority envelopes. The crate test source exercises oversized and infinite inputs, decimal exponent rejection, exact fractional limits and derived-amount precision. Compilation and test execution remain deferred.

### 29. Bounded offline journal authority

The security domain distinguishes a locally authoritative Book from a shared replica. The local context requires authentication from the local identity verifier and an independently supplied Book security domain. A shared replica accepts only a signed lease from a separate trusted issuer and a command signed by the device key identified by that lease. Lease scope covers one Book, its organisation, one actor, one device, a bounded operation set, an authority revision and a revocation epoch.

The verifier checks a trusted time interval against the retained clock lower bound and requires the entire interval to fit within the lease's validity. It checks independently configured size and command-count limits before advancing the sequence. The proposed next anchor binds the exact signed payload and lease. An exact retry of the retained submission can be recognised. A gap, fork or command substitution is refused. Accepted replica evidence is provisional and carries separate privacy-preserving conflict and quarantine projections.

Connected revalidation checks current identity, Book scope, role, signed authority revision, lease expiry and the device's scoped revocation state before submitting the original command for standard accounting authorisation. It does not publish a ledger receipt. This checkpoint implements the offline security interfaces and source regressions. The existing encrypted transport intentionally remains separate. The runtime still needs an atomic provisional record and sequence-anchor write, a trusted time and key configuration provider, and reconciliation integrated with the authoritative ledger commit. Builds and tests are deferred.

### 30. Durable encrypted offline staging

The local-runtime integration contract loads the retained lease head, verifies the signed lease and device submission, and replans the write under the native Book transaction. The transaction matches the protected authority and command, checks the preceding submission and retained device clock, appends the provisional record, and updates both checkpoints. A retry of the durable head returns the original record identity and can advance the clock checkpoint. Divergence, rollback, a missing predecessor record, or a restored unverified checkpoint prevents staging.

The staged payload contains the signed lease and submission inside an authenticated encrypted record. The integration requires an independently provided Book master key. It derives a single-record AES-256-GCM key through HKDF-SHA256 with a fresh random salt, and authenticates the Book, organisation, actor, device, lease and sequence as associated data. Logical restores preserve encrypted history but disable those imported checkpoints for new writes. This does not qualify physical backups or whole-store rollback detection.

SQLite and PostgreSQL persist provisional intake without posting a journal. The runtime must still supply reviewed Book key and clock providers and connect the native staging contract to the shared-replica transport. Authoritative reconciliation must pass through the existing accounting commit path. Source regressions cover encrypted context binding and tampering, retries, forks, clock rollback, and preservation of the ledger tip. Builds and tests are deferred.

### 31. On-device transport and key provisioning

The local runtime mounts `POST /accounting/offline-journal-submissions` when configured for loopback intake. The hosted router does not expose this route. The body carries `device_id`, `lease` and `submission`. The endpoint uses the local issuer's durable authenticated session and the existing Book membership authority. It checks the registered device and the SQLite or PostgreSQL staging transaction checks the same device row before writing. Success returns HTTP 202 with the provisional identifier, sequence and replay flag.

Set `VIMBAI_OFFLINE_STAGING_DIRECTORY` and the positive `VIMBAI_OFFLINE_STAGING_CONFIG_BYTES` limit to enable intake. The local server must bind to loopback. Use an operator-controlled directory on Unix. The reader checks that the directory and public configuration files are not group- or world-writable, and that the storage key file has no group or world permissions. A platform ACL or keystore provider is still required for non-Unix deployments of this endpoint.

The configuration filename is `<security_authority_head_id(book_id)>.replica.json`. It carries `book_id`, `organisation_id`, `storage_key_id`, `issuer`, `devices`, `minimum_time`, `clock_uncertainty_seconds`, `maximum_lease_seconds`, `maximum_commands`, `lease_bytes`, `submission_bytes`, `command_bytes` and `operations`. The issuer and each device verification object provide `spki_der_base64`, `not_before`, `verify_until` and optional `revoked_at`. Each device entry carries `actor_id`, `revocation_epoch` and `verification`. Provision different keys for the issuer, device and the existing authority publication. The raw 32-byte Book master key is read from `<security_authority_head_id(book_id)>.<sha256(storage_key_id)>.key`. The existing signed authority pin is still required.

The host uses its operating-system clock as the configured lower bound and adds its configured forward uncertainty for conservative lease and key expiry checks. Native staging retains the device's observed lower bound, so a later rollback behind the stored observation is refused. This does not supply a hardware-attested clock. Disk-based pins are read on each request. Platform device and account revocation are checked under the transaction fence, while a concurrent disk configuration replacement is not a transactional revocation event. Whole-store rollback protection and connected authoritative reconciliation remain outstanding. The HTTP test source covers loopback-only enablement, authentication, encrypted durable replay, revoked verification keys and absence of ledger effects. Builds and tests are deferred.

### 32. Connected confirmation of offline journals

The authoritative API process can mount `POST /accounting/offline-journal-confirmations` when bound to loopback and configured with `VIMBAI_OFFLINE_CONFIRMATION_DIRECTORY` and `VIMBAI_OFFLINE_CONFIRMATION_CONFIG_BYTES`. The directory holds that deployment's independently protected Book and device configuration. It uses the same replica configuration schema as local intake. Confirmation reads only public verification configuration and has no dependency on the local replica's staging encryption key. The local runtime does not mount the authoritative confirmation route.

The authenticated actor submits the original signed lease and signed device command. The handler verifies the current signed Book authority, actor and device scope, key validity, revocation epoch, lease and retained sequence. It submits the verified manual journal through the existing accounting entry point and its current application policy decision. Reversals, drafts and unresolved approval obligations require their own reconciliation workflow. The current path rejects them without consuming the sequence.

SQLite and PostgreSQL fence the device, authority and sequence along with the journal append. The entry, lines, security evidence, immutable confirmation receipt, and confirmation head commit together. The transaction checks the preceding receipt and its ledger links before extending the sequence. Exact replays, including earlier submissions in the same lease, return the original receipt while current admission and policy permit. A changed payload at a confirmed sequence conflicts. A successful HTTP response includes the actual committed journal identifier and integrity hash.

The staging and confirmation endpoints are separate. A replica or sync client still needs to deliver signed staged submissions to the authoritative endpoint through a configured trusted transport and persist accepted receipts in replica state. The source tests cover gaps, forks, prior-confirmation replay and independent endpoint exposure. Builds and tests are deferred.

### 33. Signed authority receipts and replica confirmation

An authority confirmation now returns `signed_receipt` alongside its existing receipt summary. The signed document binds the Book and organisation, actor, device, lease, sequence, submission digest, recorded commit time, journal ID and hash. The authority verifies its signing key against the configured public pin before approaching the journal write. It signs only after the journal and confirmation records are durable. If delivery or signing fails after commit, retrying the same signed submission recovers the original journal effect.

Supply `receipt_verification` in the authority and replica configuration using the same public verification fields as the issuer. Replicas also need a positive `receipt_bytes` budget. The authority reads the private PKCS#8 DER key from `<security_authority_head_id(book_id)>.<receipt_verification_key_id>.receipt.pk8` under its confirmation directory. The receipt key must differ from the policy publication, lease issuance and device keys. Replicas use only the public pin.

The configured loopback replica endpoint `POST /accounting/offline-journal-receipts` accepts `device_id` and the signed `receipt` object. It verifies the configured key, current local identity and device, receipt scope, and the authenticated retained ciphertext. SQLite and PostgreSQL atomically save the signed proof, update the exact staged record's status, and advance the retained clock floor. Replays are idempotent. A missing staged record, an altered receipt, a conflicting payload, restored unverified state or a rewound clock prevents the change. Confirming the replica status does not post a journal on the replica.

The client still needs to transport the original signed submission to the authority and bring the signed receipt back. HTTP and native database regression sources cover verification and application. Builds and test execution remain deferred.

### 34. Resumable offline journal delivery

The local-runtime route `POST /accounting/offline-journal-outbox` accepts `device_id` and an optional `lease_digest`. It uses the existing authenticated local Book admission and a registered-device fence. SQLite and PostgreSQL select one provisional item for the actor and device. The stores use an indexed lease and exact sequence order and reject a rewind behind the device's retained clock. The local runtime authenticates the ciphertext and revalidates the original signatures before releasing the signed envelopes. Successful outbox responses are marked `Cache-Control: no-store`. A drained outbox returns HTTP 204.

Flutter's `OfflineJournalDelivery` uses separately supplied credentials for the loopback replica and the configured HTTPS authority. It declines redirects, bounds response bytes and work per cycle, applies the signed authority receipt through the local runtime, and resumes at the next durable item. Calls for one Book and device are serialized within the client. A transport error leaves provisional records available for the next sync. A receipt is applied only through the existing signature and scope checks.

An application or deployment enables this path via `BookSyncService.configureOfflineJournalDelivery`, supplying its Book/device binding, two credential providers, and budgets. Both single-Book and shared-Book sync calls then include offline journal delivery for configured Books. A paused offline journal delivery can coexist with legacy Book sync. End-user provisioning and unattended scheduling remain outside this checkpoint. The loopback authority route can be exposed to the HTTPS client through the deployment's trusted TLS ingress. HTTP, Flutter, and native adapter test sources cover outbox order, lost responses, key isolation and redirect refusal. Builds and tests remain deferred.

### 35. Attenuated delegation and proof of possession

The security crate verifies ES256 delegation chains rooted in an independently admitted Book authority. Each signed grant identifies its issuer, delegate key, parent grant, Book and organisation, exact operations, device scope, elapsed validity window, operation quota, remaining hops, policy revision and revocation epoch. Every link must preserve the security domain, narrow or preserve operation and device scope, stay within its issuer's validity and quota, and reduce the remaining hops. The verifier also rejects cycles, incorrect signing keys and oversized chains.

To exercise verified authority, the delegate signs a purpose-specific challenge binding the exact command digest, operation, device, nonce and operation ordinal. Verification checks the caller's authenticated identity and the current policy revision and revocations, including every ancestor. It returns the challenge and the root and ancestor quota identifiers for an executor to consume in its write transaction. These interfaces do not themselves execute an operation. General multi-hop delegation still needs a durable nonce and shared quota consumer and authorised operation routing. Existing signed offline leases remain direct grants and now share scope, numeric limits, expiry and revocation checks with the delegation module.

The source regressions cover a valid two-hop chain, attempts to widen its permissions or quota, changed command proofs, signing-key substitution and revocation of a cached chain's ancestor. Builds and tests are deferred.

### 36. Delegated journal execution

A protected Book can configure one `journal_delegation` policy in its signed authority document. The policy carries the root actor and independent SPKI pin, operation and hop limits, chain, grant and proof byte budgets, challenge lifetime, and an epoch with revoked grant and key digests. Its root is scoped to manual journal posting. The root and requesting actor must retain their ordinary posting authority. Required approvals remain closed on this path until the delegated approval flow is implemented.

The hosted `POST /accounting/journal-delegation-challenges` route accepts a journal command and returns the server-generated nonce, exact command digest, operation, authority revision and expiry. The companion `POST /accounting/delegated-journals` route accepts the same journal command, nonce, signed grants, leaf SPKI and signed operation proof. Both use the caller's durable authenticated admission and the protected journal operation key. The application rechecks the root and delegate under the active signed revision, binds the original challenge to the canonical command, and uses the normal ledger writer. This path supports signed multi-hop chains for the device-independent manual posting action.

SQLite and PostgreSQL recheck the original issued challenge under the existing Book transaction, consume a Book-scoped nonce once and advance the shared counters for the root and every ancestor. A grant ordinal must advance its retained leaf counter by one. The ledger effect, counters, and nonce receipt use one transaction. A retry with the matching idempotency key and proof recovers the saved journal while the challenge and authority remain current. Reusing the nonce with a different key conflicts. Sibling grants share the root counter. Logical restores mark delegation evidence as unverified and refuse to treat it as an active quota or challenge state.

This checkpoint leaves externally signed grant issuance to the provisioned root and its authorised delegates. The HTTP source regression exercises exact replay, command substitution, nonce reuse and sibling exhaustion. Builds and tests remain deferred.

### 37. Protected chart and journal disclosure

The hosted chart account and posted journal reads now use durable bearer sessions, live Book or organisation membership, and the active signed authority. The accounting and records aliases both apply separate `account:read`, `account:list`, `journal:read`, and `journal:list` permissions. Policy operators can grant these individually. Access that requires an outstanding obligation is refused. Unprotected Books retain their legacy response contracts.

SQLite and PostgreSQL recheck the exact read command, authority, session and membership in the transaction that fetches the requested records. The journal collection returns posted entry metadata. Single-entry reads include the bounded set of journal lines, preserving the stored monetary values. The disclosure checks Book and parent bindings, page and line order, and explicit response field allowlists. Originating user identifiers and internal security fields are excluded. Successful protected responses carry `Cache-Control: no-store`.

Protected collections return `items`, `has_more` and `next_after_id`. Clients continue with `after_id` and may supply `limit`. Only journal collections accept `start_date` and `end_date`. The operator can configure `ledger_read_page_limit` and `ledger_read_line_limit`. Each page is individually authorised against current state. Statement, analytics, reconciliation and other reporting routes remain outside this integration. HTTP and security test sources cover session revocation, separate permissions, ordered pages and scoped journal lines. Builds and tests remain deferred.

### 38. Protected financial report disclosure

The hosted general ledger, trial balance, income statement and balance sheet routes share the signed Book disclosure decision and durable session admission on both accounting aliases. Each report requires its own baseline permission and applicable Book policy. The permission names are `report:general-ledger`, `report:trial-balance`, `report:income-statement` and `report:balance-sheet`. The authorisation binds the exact report, query fields, Book and active policy revision. Responses carry `Cache-Control: no-store`.

SQLite and PostgreSQL recheck the admission and policy before capturing one statement snapshot of the Book chart, journal entries and lines. Resource budgets cover records, bytes and a bound on account-by-journal calculation work. A budget overrun refuses the report, including when the snapshot contains a single oversized record. The configuration fields are `ledger_report_record_limit`, `ledger_report_byte_limit` and `ledger_report_work_limit`. Large Books may require a configured budget or a separate reporting projection. A snapshot with inconsistent Book, account or line references is refused.

The existing accounting calculators use the captured rows to produce their existing report shapes. Historical cutoffs apply to journal effective dates and use the chart in the captured snapshot. Source coverage includes a revoked session, an independent report permission, exact balances, invalid dates, an oversized calculation and a missing line set. Cash flow, reconciliation, historical chart versions and other read paths remain outside this checkpoint. Builds and tests remain deferred.

### 39. Protected cash flow and saved reconciliation reads

Both hosted accounting aliases require `report:cash-flow` for cash flow in a protected Book. The existing cash-flow calculation receives the chart, journals, and cash-register records from one authorised SQLite or PostgreSQL snapshot. The protected path checks each active cash-register balance for exact representation and requires its account code to resolve to the captured chart. The cash-register total in the response is the value at the time of the snapshot. Journal movement and opening and closing cash still use the requested effective dates.

The saved bank reconciliation list and latest routes require `report:bank-reconciliation-list` and `report:bank-reconciliation-latest`, respectively. Both check the live session, membership and policy and bind the exact selector to the storage read. Storage applies the Book, account, and date filters before the result limit. Latest selects one row, with statement date, creation time and row ID as descending tie-breakers. The list returns summaries. Latest also returns allowlisted journal matches. The protected projection omits actor identifiers, rejects unexpected nested fields, and validates the exact monetary fields it discloses.

Protected reports now apply the configured byte limit to the captured input, the encoded query and the JSON response. Malformed encodings and oversized or incomplete responses fail before disclosure. The regression sources cover forged identity, revoked sessions, foreign-Book rows, date filters, record ordering and restricted fields. Reconciliation creation and the separate banking and cashbook reconciliation routes remain outside this integration. Builds and tests remain deferred.

### 40. Protected reconciliation creation and period reads

The protected accounting reconciliation create route on both hosted aliases requires a durable write admission, an idempotency key, and the separate `report:bank-reconciliation-create` permission. The command binds the Book, chart account, valid statement date and exact statement balance. It assigns the creation time and actor at the service and derives the book balance from the posted journal snapshot. Semantically equal supported decimal spellings share one command. The existing legacy calculation remains accessible to unprotected Books.

SQLite and PostgreSQL recheck the signed policy, durable session and membership. They capture the inputs, calculate the report and commit the record and operation evidence together. No ledger posting is created. A repeat reauthorises the caller and verifies the saved result digest before returning it. A different command cannot reuse the same key. Generic scoped and shared mutations cannot replace a protected record through the legacy path. Evidence imported through a logical dump requires verified recovery before it can serve replays.

The hosted closed-period list uses its own `report:closed-periods` permission and a consistent Book snapshot. It returns period boundaries and reopened dates without actor identifiers and private annotations. An inconsistent period history fails disclosure. Regression sources exercise active and reopened periods, authoritative input balances, idempotency and revoked sessions. The separate banking and cashbook reconciliation services still require their own integration. Builds and tests remain deferred.

### 41. Protected account drill-down and ledger integrity

Both hosted accounting aliases now apply distinct permissions to the single-account ledger, period activity and posting history. The permissions are `report:account-ledger`, `report:account-period-activity` and `report:account-postings`. The route supplies the account identity, and the signed policy sees the exact account and date or cursor selectors. The existing accounting calculations operate on the authorised, bounded SQLite or PostgreSQL snapshot. Posting history returns only the selected account's posted lines. Pages continue with `after_id` and include totals for the returned page. Each page uses a fresh authorised snapshot. The protected implementation currently reads the bounded Book snapshot for each page, so it does not claim an indexed per-account scan.

The `report:ledger-integrity` permission gates verification on both aliases. The verifier reconstructs the journal from scoped parent and line records and uses Vimbai's existing ledger hash-chain authority. It retains all stamped entries for the walk, including entries outside the posted reports. It rejects incomplete relationships before verification and reports the captured and checked counts separately. A failed chain walk cannot be released as a successful verification. The result verifies the captured history. Independent checkpoints are still needed to detect complete history replacement.

Source coverage includes revoked sessions, path account binding, pagination, cutoff totals, journal-line reconstruction and the distinction between a failed walk and a valid complete walk. Separate banking and cashbook reconciliation services and other ledger-derived routes remain outside this checkpoint. Builds and tests remain deferred.

### 42. Independent ledger checkpoints

Protected ledger integrity can compare the journal against an externally signed retained checkpoint. The host supplies `ledger_checkpoint` in the Book trust configuration with `spki_der_base64`, `envelope`, `pin` containing the sequence and signed payload digest, and `max_envelope_bytes`. The checkpoint key must differ from every Book policy publication key. The pinned envelope binds its Book and organisation, sequence, predecessor, prefix count and hash, and issuance and expiry. The ledger store holds neither the private signer nor the retained pin.

The existing accounting and ledger kernel verifier checks the complete captured journal first. It then supplies the exact head at the signed position. A longer journal can pass if that prefix matches. A valid but shorter or replaced journal fails the checkpoint comparison. An internally invalid chain is reported as such. An unconfigured Book reports that checkpoint status explicitly.

Both hosted accounting aliases provide `/ledger/checkpoint-candidate` behind the separate `report:ledger-checkpoint-candidate` permission. This response carries the Book, organisation and current prefix only. The operator adds the sequence, predecessor and validity window and signs outside the API. An already configured Book must match its retained checkpoint before the candidate is released.

The standalone `verify-ledger-checkpoint TRUST.json MAX_DOCUMENT_BYTES [PREVIOUS.json]` command reads the signed envelope on standard input. Trusted input contains `book_id`, optional `organisation_id`, `spki_der_base64`, the retained `pin`, an independently observed `observed_prefix`, and `previous_prefix` when advancing. The historical and new prefixes for advancement must come from the same successfully verified journal walk. The command verifies a retained checkpoint or emits a successor pin after checking both prefixes, the signed predecessor, time bounds and signer continuity. Installing and independently preserving the returned pin remain operator actions. Book-wide history availability and snapshot budgets still constrain verification, and Merkle proofs remain outside this integration. Builds and tests remain deferred.

### 43. Authenticated ledger archives and isolated recovery

The operator command `ledger-recovery seal|verify|restore TRUST.json MAX_DOCUMENT_BYTES INPUT [OUTPUT]` uses a trusted Book and organisation scope, an archive ID, a dedicated 32-byte backup key, an external checkpoint signer and retained pin, and configured record and decimal budgets. Seal reads an existing logical JSONL dump and selects the named Book's chart, journal and journal lines. It validates account and journal relationships, reconstructs ledger edges, checks exact journal amounts through the accounting authority, and verifies the full chain and retained prefix. It seals the manifest and selected dump together under authenticated encryption. Scope, archive ID and key identity participate in the encryption binding.

Verify authenticates the encrypted bytes before parsing the dump. It checks the manifest digest, sizes and counts, rebuilds the journal, and compares both the independently retained prefix and the full head recorded in the manifest. Restore runs the same checks, writes into a new private staging directory, reads the restored records and edges back, and completes SQLite integrity and WAL checks before publishing `ledger.sqlite` without overwriting an existing directory. The publication path requires a supported Unix filesystem. Its receipt contains evidence identifiers and counts. Imported data is an isolated ledger copy with its chart and posting relationships. Identity, tenancy, policies, journal receipt state, and other Book records need their own recovery workflows.

The hosted metadata-only restore aliases require durable admission for protected Books and refuse the request because they have no verified archive bytes. Live restore cutover, PostgreSQL publication, physical backup recovery and automated backup scheduling remain open. Source coverage includes archive substitution, ciphertext tampering, cross-Book selection, and the protected metadata route. Builds and tests remain deferred.

### 44. Isolated PostgreSQL recovery and publication approval

The operator command now supports `restore-postgres TRUST.json MAX_DOCUMENT_BYTES ARCHIVE`. Its trusted configuration names a local Unix socket directory, database, user and a fresh schema in `postgres_target`. The tool verifies the archive and retained checkpoint before opening a database connection. The PostgreSQL adapter creates the schema, applies the existing store migrations, inserts the scoped ledger records and edges, reads them back and persists the recovery receipt within one transaction. It refuses an existing schema and requires durable commit and an owner-only schema grant. The schema and receipt remain isolated. No running Book is replaced.

An operator can configure `activation_approval` with a trusted independent public key and signed envelope file. When configured, SQLite and PostgreSQL publication require that approval. The signer must differ from the retained checkpoint signer. The approval binds the archive digest, Book and organisation, retained checkpoint, destination provider and destination digest within a validity window. Publication rechecks the checkpoint and approval window after readback. The receipt records the destination digest and whether independent approval was applied.

`plan-sqlite` takes the proposed isolated output directory and `plan-postgres` uses `postgres_target`. These commands verify the archive and emit the exact approval fields without creating storage. The external approver adds issuance and expiry and signs the document outside the recovery command. The operator path remains available where the trusted configuration does not require independent approval. No automatic promotion of an isolated SQLite file or PostgreSQL schema occurs.

Source regression coverage includes rollback after a rejected PostgreSQL readback, refusal to replace a schema, exact target binding, signer independence and failed readback. The protected reconciliation callback also carries the thread-safety bound required by the PostgreSQL worker. Builds and tests remain deferred.

### 45. Durable authenticator assurance and live recovery preflight

Hosted password authentication issues an MFA challenge bound to the account's current credentials and factor configuration. The identity platform's authenticator-app flow verifies the TOTP code, advances the stored step and creates the durable session in one provider operation. A failed session insert leaves the step available. Password or factor changes invalidate the bound challenge. The challenge audit event omits the code. The existing recovery-code and legacy delivery flows can complete ordinary sign-in and carry basic session assurance.

Protected policy evaluation derives recent MFA from the durable session and the current factor binding. The assurance window is capped by the access-token lifetime. The session, account credential epoch and factor epoch are included in protected storage checks. New workflow vote evidence captures these fields. Older vote evidence retains its previous interpretation. Existing clients with a challenge issued before this change need to sign in again to obtain a bound challenge.

Both hosted accounting aliases expose `/ledger/recovery-readiness` for Books with signed protection and a retained checkpoint. The route requires live security administration through the owning organisation or the independent Book, a current durable hosted session, and the separate `report:ledger-recovery-readiness` permission. It checks the current journal against the retained prefix and returns the live policy revision, checkpoint digest, journal head and evidence expiry. Policy rules can require fresh MFA. The response describes a read-only preflight. An isolated ledger remains separate until a live cutover path is implemented and verified.

Source cases cover native TOTP replay and atomic rollback, authenticator evidence in the durable session, authenticated preflight, and revoked-session refusal. Builds and tests remain deferred.

### 46. Terminal device quarantine and recovery isolation

Both hosted accounting aliases accept a signed-Book operation at `POST /offline-device-quarantines` under their existing prefixes. It requires a current hosted session, security administration through the owning organisation or independent Book, and the separate `sync-device:quarantine` permission in the active signed Book policy. The request selects a Book-scoped device and one of `device_compromised`, `device_lost` or `device_recovery_isolation`. An optional replacement identifies a distinct, active registration for the same device owner. It records the replacement in the receipt. Replacement trust and key provisioning follow the existing provisioning paths.

SQLite and PostgreSQL recheck the admission and signed policy under their native transaction and commit device ineligibility with the scoped operation evidence. A currently authorised retry with the same key and command returns the original receipt. Changing the command under the same key is refused. Native staging, confirmation, receipt reconciliation and new legacy sync-entry persistence check the registered device under their storage transactions. Legacy sync still processes its wider batch and audit as separate operations. Previously committed journal entries, pending encrypted work and a member's separately authorised reads retain their existing lifecycle.

Logical restoration marks device registrations ineligible and imports quarantine records as historical evidence. An import cannot overwrite an existing quarantine receipt. Operators must provision a fresh registration for a replacement. A disconnected replica learns server quarantine when it reconnects. This change covers registered devices and leaves identity, session and organisation containment to their own controls.

Regression source covers an unauthenticated request, exact replay, an altered retry, an invalid replacement, a stale device at the native write boundary, an active replacement and logical restoration. Builds and tests remain deferred.

### 47. Monetary admission and explicit rounding evidence

Protected hosted manual posting, workflow, delegated posting, offline staging and authoritative offline confirmation check manual monetary input before parsing it as Money or cloning the journal command for accounting. A signed offline submission that fails the amount checks leaves its pending record and sequence unchanged. The journal retains the exact six-place wire contract and the existing ledger authority decides balance and posting validity.

The host may set `journal_amount_limits` in the existing Book trust configuration. Its positive fields are `max_lines`, `max_operand_bytes` and `max_scan_work`. The work allowance charges one unit per line and per encoded amount byte. The amount input allowance is a bound on admitted decimal bytes and does not measure process memory. When the object is omitted, all three allowances use the existing configured host trust byte limit. The existing `decimal_digits` setting still applies to each amount and the derived policy total. Transport body limits remain separate. The public in-process posting entry point retains its caller-owned resource admission and applies the common per-operand checks.

The protected manual command accepts amounts already expressed in the Book's functional money under ADR-012. Currency and rounding selectors in the command or lines are refused because this interface cannot apply them. Existing accounting and currency modules retain ownership of conversion. The security monetary contract can compare an exact canonical currency code with a trusted expectation using the shared currency catalogue.

The rounding evidence API records an explicit currency-display result from the existing Money half-even operation with its exact adjustment. Verification recomputes the complete record against the expected literal and trusted Book, organisation, policy revision and currency. The result is available for display integrations and requires the caller to supply authoritative policy inputs. Posted journal amounts never consume this evidence or round input implicitly.

Regression sources cover budget boundaries, unsupported selectors, invalid offline input before staging, half-even results, negative adjustments, scope and revision changes, currency mismatches and altered evidence. Builds and tests remain deferred.

### 48. Read-only comparison of signed Book authority revisions

A trusted host can call `AuthorityRepository::compare_successor` with the pinned active revision, a proposed signed successor, and labelled scenarios supplied through the existing security context and protected request interfaces. The signer must be eligible to publish and the signed publisher and Book scope must match the admission. The candidate must directly succeed the pinned revision. Scenario actor evidence, resources and operations are resolved by the host. The compatibility simulation endpoints retain their historical response contracts.

The comparison evaluates the same scenarios under both snapshots at one sampled instant and reports the verdict, reason, obligations and change for each label. Labels are unique and ordered. Caller-supplied quotas bound the scenario count and command and label bytes. Each run uses the evaluator's configured rule and decimal limits. The report contains no raw commands or request attributes. An indeterminate outcome is identified explicitly. The report covers the policy evaluator, and the execution path still applies any separate workflow and commit rules.

The comparison rechecks the original head and candidate expiry before returning. It does not write, activate, approve or suspend policy. A separate decision verification function reruns the protected decision under current inputs and rejects differences in operation binding or outcome. The host must obtain those inputs through its normal trusted execution boundary.

Regression sources cover active and candidate scope, candidate signatures, exact ancestry, deterministic label ordering, quota refusal, stale pins, and decision verification against changed commands. Builds and tests remain deferred.

### 49. Signed organisation restrictions and exact resource selection

A signed Book authority document may carry an `organisation_restrictions` object containing the owning `organisation_id` and a nonempty `rules` array. The existing trusted Book publisher signs the whole snapshot. Independent Books and snapshots naming another organisation refuse the inherited layer. Publication and preview use the same scoped decoder. Each Book carries its own signed copy, so an organisation-wide change requires publishing successor snapshots to its affected Books.

Rules in either layer may select an exact `resource_id` in addition to the resource type and optional action. Omitting the selector applies the rule across the selected resource type and action. IDs come from the operation executor. The evaluator requires baseline RBAC and a matching Book rule, then combines restrictions across the applicable layers. An organisation restriction can deny or impose further conditions. It cannot supply the missing Book rule. Existing ABAC and MFA semantics continue to apply. Older snapshots omit the optional fields and retain their existing interpretation.

Both rule layers count toward snapshot and evaluation resource limits. Applicable state may change at either layer's start or expiry, and the existing native commit guard remains bounded by the next captured policy transition. The guard and policy comparison use a shared policy epoch binding to the verified revision and envelope. This archive does not introduce an independent organisation publisher or distribute one change atomically across multiple Books.

Regression source covers foreign and independent Book scope, exact resource targeting, rule start and expiry boundaries, incomplete evaluation, inherited restrictions failing to supply a Book rule, and concurrent successors invalidating a pinned preview. Builds and tests remain deferred.

### 50. Manual journal warning acknowledgements and enforcement obligations

Both protected manual journal posting aliases can issue a redacted HTTP 422 response with `code` set to `security.journal.warning_acknowledgement_required` and a `challenge` value. The caller can explicitly acknowledge the warning by resending the same operation key and canonical journal with `security_warning_acknowledgement` set to that challenge. The challenge binds the admitted user, Book and organisation, executor-selected operation and resource, active authority revision and envelope, idempotency key and exact command prior to acknowledgement. A changed command, operation key or authority needs a fresh acknowledgement.

The security domain recognises the existing ABAC warning and approval obligations. Denied or indeterminate operations stay closed, and step-up requires trusted authentication and reevaluation. A warning and a review can both apply. The maker acknowledgement becomes part of the command reviewed by the workflow, and the approval must cover that exact command. The client still controls whether to represent the warning to a person. The protocol records an authenticated acknowledgement of the exact command.

The native journal transaction stores a commitment to the acknowledgement in existing security evidence. The raw acknowledgement does not become part of the posted journal record. Exact retries verify the commitment under current authorisation. An operation with a warning remains refused on offline confirmation, delegated posting, reversal, period changes and protected disclosure until those boundaries can honour its obligations.

Regression source covers structured warning responses, no posting before acknowledgement, changed operation keys and commands, committed warning evidence, retry under an advanced authority, and the combination of a warning with reviewed approval. Builds and tests remain deferred.

### 51. Retained offline confirmation checkpoints

An authoritative confirmation host can configure `retained_confirmations` under an enrolled device in the existing controlled replica configuration. Each entry maps a lease digest to the JSON text of a previously signed confirmation. The operator retains this evidence independently of the database. Only the entry for the current, verified lease is used. A different lease has its own sequence and optional checkpoint. The receipt must still verify with the currently configured receipt verification key.

Confirmation checks the pinned receipt against the authenticated Book, actor, organisation, device and lease. The SQLite and PostgreSQL paths repeat the retained check during commit and replay. They require a live head at or beyond the retained sequence and find the exact receipt, linked journal, and matching journal security evidence. A missing or inconsistent checkpoint refuses the operation. This checks the retained posting and the head relationship. A full chain audit and automatic external checkpoint retention remain separate work.

Staging and confirmation share sequence classification for successors, exact current retries and historical submissions. A historical confirmation still requires its original durable receipt. The signed lease, command and receipt paths enforce the configured signature algorithm and a strict envelope shape. The validator uses the signed command's original bytes for identity and passes a decoded object to existing accounting validation.

Regression sources cover an externally retained checkpoint missing from storage, a valid checkpoint followed by a subsequent posting and an older retry, a signed pin with a mismatched journal hash, protocol envelope changes, gaps and forks. Builds and tests remain deferred.

### 52. Recovery data protection, placement and archive age

The operator recovery CLI accepts an optional Book-scoped `protection` object. It names the Book and owning organisation, the declared `trust_model` and decrypting `endpoint`, a `residency` allowlist, an `evidence` setting and `retention` settings. It refuses an inconsistent endpoint before opening backup key material. A customer-controlled end-to-end deployment can run recovery on an authorised customer endpoint or local device. Operator declarations describe placement and encryption and do not attest the host's geography, volume encryption or hardware.

The `residency` object lists `allowed_regions` and maps `placements` from exact destination digest to its `region` and `protection`. SQLite destinations use the canonical parent and exact new directory. PostgreSQL destinations include the canonical local socket, database, user and fresh schema. Sealed archive files use the `sealed-archive` destination provider, with their canonical path as the sole identity element. The existing destination digest contract remains `sha256(JSON(["vimbai.ledger-recovery-destination.v1", provider, identity]))`. Seal targets require `authenticated_archive`. Review and database restore targets require operator-declared `encrypted_storage`.

When the protection object is supplied, sealing includes the authenticated seal time. Verification and publication refuse older un-timestamped, future-dated or expired archives under the configured `maximum_age_seconds` and optional `earliest_seal`. Legacy sealing without protection preserves the previous archive shape. Summary output contains only the recovery stage and verification time. Issuing an approval candidate requires `scoped_evidence`. Recovery publication keeps the full scoped receipt at the isolated target.

The file provider requires private key permissions and controlled configuration permissions on Unix. Plaintext input and key reads use bounded zeroising buffers where supported. Other parsed representations and provider copies are outside this memory-wiping boundary. The file provider refuses to operate on platforms where the current implementation cannot check file ACLs. CLI errors use stable categories and omit local paths and journal contents.

Regression sources cover the scope and endpoint policy, exact placement, retention boundaries, summary projection, legacy and timestamped manifests, exact-length key loading and rejection of group-readable key material. Builds and tests remain deferred.

### 53. Immutable simulation evidence and redacted verification

New admitted simulations record the trusted recorder time, actor and owning organisation as well as the synthetic subject and decision. The existing simulation policy analysis produces stable reason codes and retains its published legacy descriptions. The versioned SHA-256 digest binds the record ID, Book and actor, organisation, model, applied policy IDs and revisions, synthetic facts, decision and both the synthetic and trusted times.

An authenticated Book security administrator can use `GET /zero-trust-data/attempts/{attempt_id}/evidence` to inspect a sealed attempt written under that administrator's own scope. The summary omits the actor, synthetic subject, network address, resource and asserted attributes. It labels the result as simulation evidence. An optional query parameter `expected_sha256` compares an independently retained digest after the server verifies the stored record. A digest kept only with the record can detect accidental inconsistency and cannot detect a coherent replacement of the entire record and digest.

The optional host setting `VIMBAI_SECURITY_EVIDENCE_MAX_AGE_SECONDS` bounds this summary disclosure using the trusted recorder time. The setting is a disclosure window, with no deletion or change to the compatibility history. Historical unsealed records remain readable through that history.

Native record APIs in SQLite and PostgreSQL reject ordinary attempt updates and deletes. A logical restore may add a new record or repeat an identical import, with a conflict for replacement. This does not protect against direct database administration outside those APIs.

Regression sources cover retained digest checks, redacted summaries, immutable attempt storage, altered restored data and historical compatibility. Builds and tests remain deferred.

### 54. Shared concurrency fences and offline commit verification

The security crate now constructs native journal guards through one path for protected posting, disclosure, shared-replica staging, outbox release and receipt application. It binds the exact command and operation key to the Book, actor, verified policy revision and envelope. The guard deadline is capped by the credential, authority expiry and next policy transition. Offline operations also apply the expiry of their lease or verification key where required.

Every shared-replica route requires a durable admission fence. Independent local posting keeps its standalone authority contract. Native rechecks compare the returned record ID and Book scope in addition to the suspended or revoked fields captured in the identity and tenancy records. Workflow release still attaches approval to the exact operation and validates reviewer admissions inside the provider transaction before releasing the proof.

After authoritative offline posting, the API re-reads the durable effect through the current native replay guard before releasing a signed receipt. The read verifies the posting evidence, and the returned journal ID and hash must match the effect being reported. If authority changes after storage commits and before receipt release, the journal remains committed and the current response can be refused. An exact retry under a fresh valid admission can recover the existing effect.

Regression source covers missing durable admission, an incorrect row ID or Book, and mismatched reported effects. The existing offline HTTP workflow reaches the guarded readback during a new posting and a retry. Builds and tests remain deferred.

### 55. Independently approved authority suspension and rollback

The trusted host can call `AuthorityRepository::activate_lifecycle` to publish a signed Book authority successor with `lifecycle.action` set to `suspend`, `resume` or `rollback`. A rollback also names `target_revision`. The host supplies a separate, trusted approver public key and a signed `vimbai.book-authority-lifecycle-approval.v1` document. The approval names the Book and organisation, publisher and distinct reviewer, current and candidate revision digests, and issuance and expiration times. Its deadline limits publication alongside the policy and credential deadlines. Lifecycle publication is available through the Rust repository API.

A suspension or resumption keeps the exact policy configuration. While suspended, the Book cannot load the active authority for protected operations. Native guarded transactions also reject the suspended head. A regular policy publication cannot resume that head. A rollback from an active head walks and verifies archived ancestry within the configured snapshot record budget, then compares the candidate policy configuration with its named ancestor. It publishes a newly signed successor. Rollback cannot restore a prior delegation configuration in place of the current one.

SQLite and PostgreSQL reject ordinary row changes to the signed authority and archive. The guarded archive operation checks that the archived revision and envelope match the current head and its successor. Local restore can add missing authority records or repeat an identical import. The host still controls independent pin updates and key custody.

Regression source covers refusal without separate approval, refusal with a shared key or reviewer, suspension, guarded write refusal, resumption, historical content binding and immutable native storage. Builds and tests remain deferred.

### 56. Book-scoped recovery key custody and key retention

The existing operator recovery configuration can opt into a `key_custody` policy containing an operator-provisioned `recipient`, positive `threshold`, `maximum_seconds` and `grant_document_bytes`, the trusted `custodians` roster, and the `grant_files` supplied for the operation. Each custodian has an `id`, `spki_der_base64`, `not_before`, `verify_until` and optional `revoked_at`. Duplicate identities or key fingerprints are rejected at setup. Grant files are independently issued, signed `vimbai.backup-key-custody-grant.v1` envelopes. The roster never resolves trusted keys from those documents.

A grant binds the Book and organisation, archive ID, backup key ID, recipient, exact command, exact destination where applicable, the independently retained checkpoint digest, and the custody policy digest. It names the custodian and its issuance and expiration. The public `CustodyPolicy::digest` returns the canonical roster digest for signing. Verification counts distinct authorised custodians and rejects roles shared with the checkpoint signer or recipient. Stale or revoked signers and grants for another command, destination, checkpoint or policy are refused. The permit remains usable only until the shortest applicable expiry. The provider rechecks it before opening the configured key file. It does not reconstruct missing key material or replace any separately configured publication approval.

The organisation publication registry resolves each member Book against its owning organisation and rejects reused publication fingerprints across the Books in that roster. The key lifecycle API evaluates whether a configured verification key can be removed using its declared lifetime, provider retention deadline and trusted inventory of dependent evidence. It does not delete or destroy key material.

Regression source covers distinct custodian signatures, altered operation and scope, revocation deadlines, key-roster isolation and the retention window. Builds and tests remain deferred.

### 57. Risk findings in signed policy previews

Each scenario in the Rust policy comparison API includes a risk assessment derived from the before and after outcomes and the trusted security context. The comparison identifies newly permitted access, removal of approval, step-up or warning requirements, and newly permitted journal, reconciliation, period administration or device quarantine operations. It also identifies new permits for a context lacking verified MFA or device evidence, and new permits under local authentication. The local authentication indicator describes credential provenance. It does not establish whether the device was disconnected or a replica.

An indeterminate result produces an incomplete assessment. It cannot yield a finding that an operation was newly permitted. Findings use stable indicators and a review priority derived from those indicators. The comparison is scoped to the supplied scenarios and leaves the active policy unchanged. No runtime authorisation or automated restriction consumes the risk rating.

The report omits scenario identities, resource identifiers, supplied facts and command bytes. Hosts should keep the scenario labels suitable for disclosure. The report can produce a versioned SHA-256 review fingerprint for separate retention. The fingerprint commits to the report, including the Book, revision pair, evaluation time and per-scenario findings. It provides neither a signature nor a reconstruction of the underlying scenario. Continuous risk monitoring, historical access anomaly detection and offline lease risk assessment remain outstanding.

Regression sources cover the labelled comparison of signed policy revisions, loss of step-up and approval requirements, and indeterminate evaluations. Builds and tests remain deferred.

### 58. Bounded request admission and authority work

The existing API governor reserves finite capacity when a request arrives. The configured active count and waiting allowance bound the combined number of executing and waiting requests. Accepted waiters share the executor's ordered semaphore. A single deadline covers waiting and handler execution. Completion, cancellation and deadline expiry release capacity. The overload response includes a stable error code and omits the request's Book, actor and financial data.

The deployment can set `VIMBAI_API_MAX_WAITING` to zero or to a positive queue allowance. Its default is 256. `VIMBAI_API_STARTS_PER_SECOND` optionally limits starts in each API process, with an initial and maximum burst equal to the active request limit. Expired waits and rejected arrivals do not charge that rate budget. A queued request that reaches the executor with insufficient start credit receives HTTP 429. The governor accounts for handler futures through response creation. Streaming response bodies and detached work have their own resource boundaries. Tenant-specific fairness and deployment-wide rate coordination remain outstanding.

Signed authority snapshots now charge role inheritance edges and grant and deny patterns against `authority_records` in addition to the existing record counts. Operators with tightly budgeted snapshots may need to raise that setting before cutover. This is an admission budget for the complete snapshot. It does not meter each step of repeated RBAC evaluation. Delegation chain verification admits the complete batch by signature count, per-envelope bytes and total envelope and key bytes before verifying signatures.

Regression source covers full-queue refusal, capacity release, rate-credit replenishment, complete chain preflight and exact nested record charging. Builds and tests remain deferred.

### 59. Signed incident response evidence

The security crate now has a Book-scoped incident state machine and six typed response plans. It derives minimum urgency and escalation from the incident class, reported material impact and phase. The stages require retained initial evidence, confirmed scope, containment receipts, corrective action receipts and verification of recovery. Recovery receipts and closure review require a different configured public key from the responder. The notification policy can require a signed dispatch receipt for all incidents, only critical incidents, or accept a signed decision record. This policy records the organisation's operational requirement and delegates dispatch to the host.

The trusted host supplies the Book, owning organisation, responder and independent reviewer keys and maximum attestation size and lifetime. Each signed attestation binds the exact incident digest, preceding evidence head, stage, checkpoint, scoped Book, specific artifact digest and validity window. The live entry point records acceptance using the trusted clock. Duplicate checkpoint or artifact evidence and out-of-order checkpoints are refused. The caller retains accepted events and times and independently pins the evidence head. Replay verifies every attestation in order and rejects missing or modified history when it cannot reproduce the retained head.

This is a Rust orchestration API. The host must preserve evidence artifacts, configure and verify the operational signers, execute the relevant platform actions and persist the incident events. The signed references attest to action by those configured parties. They do not read the provider's artifact themselves. Automatic quarantine, notification delivery, durable incident storage and hosted incident routes remain outstanding. Builds and tests remain deferred.

### 60. Post-quantum provider requirements and migration

The security policy recognises ML-KEM parameter sets and specified ML-DSA and SLH-DSA signature sets. These names refer to NIST [FIPS 203](https://csrc.nist.gov/pubs/fips/203/final), [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final) and [FIPS 205](https://csrc.nist.gov/pubs/fips/205/final). An exact provider suite pairs key establishment with a signature requirement. A hybrid signature requires both configured signature checks over the same canonical payload. The provider owns authenticated negotiation, key resolution, cryptographic verification and any protocol-specific hybrid combiner.

The migration policy chooses an exact live suite from the configured cutover time. The observed suite must match and be independently declared supported by the trusted provider. The retained ES256 evidence path separately requires an existing trusted key, an exact Book and organisation match, the documented purpose, a payload size budget and a revision pinned before cutover. That path expires at the configured retention deadline. The prior incident evidence purpose is now included in the existing ES256 signature policy.

This checkpoint adds provider interfaces and executable policy logic. The live journal, recovery and offline sync paths still use their existing cryptographic providers. No post-quantum provider or deployment cutover is configured here. Regression sources check the cutover boundary, unavailable and mismatched suites, both hybrid components, and wrong or expired legacy pins. Builds and tests remain deferred.

### 61. Security control evidence assessments

The security crate evaluates Book-scoped control observations against a deployment revision and a reviewed profile. Requirements specify evidence freshness and whether a failed control can receive a temporary exception. A profile binds the Book, organisation, deployment revision, requirements, reviewed mappings, observer key, separate exception approver key and envelope budget into an assessment digest. Existing compliance-domain records and regulatory services retain their authority.

Each observation uses the signed `vimbai.security-control-observation.v1` purpose and binds the profile, scope, control, artifact digest, observation time and outcome. A signed `vimbai.security-control-exception.v1` approval names the exact failed artifact and records justification, compensating evidence and an expiry. Only a current observation can receive an active exception result. The assessment distinguishes supported, failed, missing, stale and active exception. An exception never creates a supported result.

Framework adapters validate the reference notation and the profile's security surface for selected editions of ISO/IEC 27001, ISO/IEC 27701, ISO 22301, the AICPA Trust Services Criteria for SOC 2, OWASP ASVS and MASVS, and NIST SSDF. A jurisdictional reference names the jurisdiction, instrument, revision and provision. Trusted deployments supply reviewed control mappings and independently verify the claims in the underlying artifacts. The adapters check syntax and scope and do not supply a comprehensive control catalogue or determine legal applicability.

The Rust API produces evidence-status reports. It does not issue certification, change authorisation or publish audit findings. Durable evidence collection and hosted assessment routes remain outstanding. Regression sources exercise scope, status, exception separation and expiry, and framework reference validation. Builds and tests remain deferred.

Framework edition references. [ISO management system standards](https://www.iso.org/management-system-standards-list.html) · [ISO 22301](https://www.iso.org/standard/75106.html) · [AICPA 2017 Trust Services Criteria with revised points of focus](https://www.aicpa-cima.com/resources/download/2017-trust-services-criteria-with-revised-points-of-focus-2022) · [OWASP ASVS 5.0.0](https://asvs.owasp.org/) · [OWASP MASVS 2.1.0](https://mas.owasp.org/news/2024/01/18/masvs-v210-release--masvs-privacy/) · [NIST SP 800-218](https://csrc.nist.gov/pubs/sp/800/218/final).

### 62. Shared security checks and Book quarantine

The foundation modules now own validated actor and action identifiers, credential intervals, exact RBAC permissions, revision digest parsing, Book scope comparisons, security result conversion and the shared Book key domain. Existing context, policy, key and posting code consume these checks. The published key-domain import remains available. Protected evaluation delegates its organisation comparison to the organisation isolation module.

Book quarantine and release are separate Rust entry points. They use the existing signed authority repository and refuse a candidate whose signed action differs from the requested operation. Quarantine requires suspension; release requires resumption. Both retain the existing publisher and independent review requirements and native revision comparison and archival. The helper controls protected operations governed by the signed Book authority. Organisation-wide enforcement and hosted incident orchestration remain outstanding.

Regression sources cover credential time boundaries, exact permission construction and rejection of a signed suspension or resumption through the opposite entry point. Builds and tests remain deferred.

### 63. Scoped containment and protected-operation requirements

A signed Book authority can include a `containment` object. It can name actor IDs, durable session IDs, SHA-256 digests of canonical commands, registered replica IDs, and the suspended owning organisation. The snapshot budget counts these entries. The owning organisation must match the signed Book scope. Protected evaluation checks the admitted actor, hosted session and owning organisation. Guard preparation checks the exact command before binding the signed policy revision to native execution. Replica staging, outbox release and receipt application check the integration identifier from verified evidence. This contains access within the Book covered by the policy. Identity-provider revocation and organisation-wide propagation across Books are separate operational steps.

The sharing requirement accepts an independently verified recipient and evaluates the exact invitation, proposed role and wrapped key under `book-share:invite`. A recipient outside the owning organisation requires an explicit signed `external_sharing` setting. The adjustment requirement evaluates `journal:adjust` against a proposed posted reconciliation journal bound to the exact source document and authoritative debit total. Both contracts issue command-bound guards. The existing invitation and reconciliation-adjustment endpoints still need a native guarded executor. Legacy routes do not automatically acquire these checks.

Policy rollback cannot alter containment or the external-sharing setting. Updating these settings requires publication of a new signed policy and matching the current authority revision. Source regression cases cover an unrelated organisation, a held identity and command, and an organisation hold in its own Book.

Executable verification passed with Rust 1.100.1. The security crate passed 86 tests, the protected-journal and backpressure HTTP targets passed 9 tests, the API server compiled, and the dependency boundary check passed. The full workspace test suite and production qualification are still pending.

### 64. Hosted protected Book invitations

The hosted member invitation endpoint now resolves the signed authority from the Book in the route. It authenticates the inviter as a current Book security administrator and resolves the recipient through the identity store and, for internal invitations, through the owning organisation's active membership. The signed `book-share:invite` policy governs the exact invitation, and an external recipient requires the Book's signed external-sharing setting.

SQLite and PostgreSQL commit the membership change, wrapped-key record and audit receipt together while rechecking the policy revision and admission records. The command preserves an active member's existing role and refuses to reinstate a removed membership. A fresh authorised exact retry returns the original receipt. The same idempotency key with changed invitation content is refused. Protected invites bypass the generic HTTP replay cache and the protected Book's wrapped-key slots cannot be written through the general metadata route.

The SQLite-backed HTTP test exercises authentication before replay, changed-payload rejection, and a single stored membership, wrapped key and audit receipt. The legacy Book-sync HTTP suite and dependency boundary check pass. The PostgreSQL transaction implementation compiles. A live PostgreSQL run, separately guarded invitation acceptance or membership changes, and the hosted reconciliation-adjustment transaction remain outstanding.
