# Vimbai Ledger Core — Commitment Protocol

## As built, 2027-01-01

This section states what the code and tests show today. The design below it is kept as written.

### Purpose

The exact bytes the ledger commits to, how one commitment binds the one before it, and what a commitment does and does not prove.
Requirements: sections 21 to 28, 59 to 65 and 83 of [RECONCILED-REQUIREMENTS.md](../../../RECONCILED-REQUIREMENTS.md). The field numbers
here are normative; the code that produces them is `canonicalisation/journal_encoding.rs`, and the vectors in
`test_vectors/canonicalisation/format-one-journal.json` are reproduced byte for byte.

### Framing

Every field is written as: field number (2 bytes), type code (1 byte), length (8 bytes), value; all big-endian. Type codes: 1 text (UTF-8),
2 number (u64), 3 list, 4 amount (six-place text), 5 identifier (kind byte then text), 6 date (ISO text), 7 absent, 8 raw bytes,
9 record. An absent value is written as type 7 with length 0, never as an empty text.

### Format 1 journal commitment

Header: 1 purpose code (1 = journal), 2 format ("1"), 3 algorithm ("sha-256"), 4 scope record (1 Book, 2 organisation or absent),
5 sequence, 6 predecessor digest (32 bytes), 7 the entry record.

Entry record: 1 id, 2 operation, 3 effective day or absent, 4 recorded at, 5 description or absent, 6 reference or absent, 7 source
module, 8 the entry it reverses or absent, 9 policy revision, 10 lines, 11 status.

Line record: 1 id, 2 account, 3 debit, 4 credit, 5 currency, 6 description or absent, 7 dimensions (a list of records, 1 key, 2 value,
in key order).

The digest is SHA-256 of these bytes, tagged with the purpose. Digests of different purposes never compare equal, so a journal
commitment cannot be offered as a checkpoint or a genesis.

### Stored entries

Accounting's stored journal commits at sequence 0 and is ordered by its links; the operation is `journal:{id}`; line ids are their
positions from 1; an entry in the Book's own money commits currency ""; the recorded time is committed empty because the store sets it
after the stamp (`integrity/hash_chains/stored_journal.rs`). An entry is format 1 when it says `hash_format` = "1"; older entries keep
the legacy stamp and verify under it.

### Genesis and linking

The first entry's predecessor is the Book's genesis digest: purpose 5, format, and the scope. Each later entry's predecessor is the
digest of the entry before it. Changing any fact of any entry changes its digest and breaks the next link.

### Receipts and finality

A commitment is not a receipt. A store receipt says an entry was durably written; the kernel neither issues nor assumes one. Finality
across devices is Offline Sync's and distributed contracts', which are not built.

### What a commitment proves

That the facts supplied give the stored digest and follow the digest before. It does not prove that no entry is missing after the
last, or that the whole history was not rebuilt; a trusted checkpoint does (`integrity/checkpoints`).

### Versioning

A change to any field number, type, order or the algorithm is a new format with a new name (LC-033). Formats the build verifies are
`foundation::versions::SUPPORTED_FORMATS`; any other is refused (LC-027).

## The design

**Status:** proposed normative design; implementation and independent qualification pending.

**Authority:** `LEDGER-DESIGN.md`, sections 21–28, 59–65, 83; latest alias dispositions control physical paths.

## Purpose and scope

Specify versioned financial bytes, operation fingerprint, predecessor, receipts, finality and authority evidence; no transport or consensus implementation.

## Specific contract and counterexample

Commitment input binds version, scope, operation identity, canonical intent, complete effects, expected predecessor and evidence references. The database atomically binds the resulting receipt to the durable outcome. A digest is not authorization or proof of durability. Reject mismatched receipt, unsupported profile or stale predecessor; uncertain outcome remains unresolved until authoritative lookup.

## Ownership and assumptions

Common owns exact primitives; ledger-core owns financial predicates and commitment semantics; Database owns durable execution; Application composes authoritative context. External policy, identity, transport and replication are not reimplemented here. Historical evidence is interpreted using its original approved profile.

## Detailed normative requirements

The following retained source sections provide the complete applicable parent requirements. Their original numbering is intentional for traceability; later parent reconciliation decisions take precedence over superseded physical paths.

## 21. Canonical financial representation

Equivalent authoritative inputs under the same format version produce identical commitment bytes. Specify field order, exact decimal representation, type boundaries, optional values, collection ordering, encoding and domain separation. Preserve historical canonical JSON and hash semantics. Generic encoding and decimal primitives belong to Common; ledger schema belongs here. Wire adapters translate external formats, not define competing commitment encodings.

| File under canonicalisation/ | Exclusive contract |
|---|---|
| mod.rs | Export canonical record encoding. |
| contract.rs | Define canonical bytes and supported schema contracts. |
| version.rs | Select explicit format version; reject unsupported versions. |
| encoding.rs | Compose deterministic encoding using approved primitives. |
| ordering.rs | Define ledger field and collection order; preserve meaningful sequence. |
| field_rules.rs | Specify required, optional, absent and null distinctions. |
| amount_encoding.rs | Encode exact Money without float, rounding or scale loss; delegate generic decimal rules. |
| identifier_encoding.rs | Encode typed identifiers unambiguously. |
| date_encoding.rs | Encode effective and recorded times with defined precision. |
| dimension_encoding.rs | Encode dimension bindings under schema order. |
| metadata_encoding.rs | Encode only version-defined committed metadata. |
| journal_encoding.rs | Encode journal fields and movement multiplicity. |
| transaction_encoding.rs | Encode operation identity, effect set and relevant preconditions. |
| domain_separation.rs | Distinguish journal, receipt, checkpoint and proof commitment purposes. |
| historical_formats.rs | Dispatch immutable historical encoding implementations. |
| verification.rs | Verify supplied bytes against applicable schema and test vectors. |

Acceptance: golden vectors across supported platforms; equivalent decimal spellings follow explicit version rules; reordered unordered fields produce identical bytes; ordered movements preserve order where required; ambiguous concatenation, unsupported versions and silent historical re-encoding fail. No new commitment format activated without compatibility review.

### Original requirement preservation — section 21

Common owns generic encoding primitives; Wire owns transport representation; ledger-core alone specifies financial commitment field semantics. Preserve absent/null distinctions, meaningful ordering and exact decimal values. Historical format dispatch must not silently normalize previously committed bytes.

## 22. Cryptographically verifiable ledger

Preserve existing SHA-256 hash chain and genesis semantics for historical records. Proposed versioned commitments conceptually bind format version V, ledger scope S, predecessor H(i-1) and canonical entry E(i): H(i) = Hash(encode(V,S,H(i-1),E(i))). Encoding must be unambiguous and domain separated. A hash chain alone cannot detect complete replacement or truncation without independently trusted evidence. Merkle commitments supplement rather than replace history and require an approved profile. Security owns trust policy and key management; Common owns generic cryptographic primitives. Core owns financial commitment semantics and pure verification.

| File under integrity/ | Exclusive contract |
|---|---|
| mod.rs | Export integrity contracts. |
| contract.rs | Define financial commitment and evidence semantics. |
| digest.rs | Typed digest binding using approved Common primitive. |
| commitment.rs | Compose versioned financial commitment bytes and digest. |
| algorithm_reference.rs | Identify approved algorithm. |
| algorithm_version.rs | Bind algorithm revision and reject downgrade. |
| genesis.rs | Define lineage genesis, preserving legacy genesis. |
| history/mod.rs | Export history predicates. |
| history/predecessor.rs | Verify predecessor binding. |
| history/continuity.rs | Verify sequence continuity. |
| history/ordering.rs | Verify authoritative ordering, not wall-clock sorting. |
| history/missing_entries.rs | Detect gaps relative to supplied boundaries. |
| history/duplicate_entries.rs | Detect duplicate identities or sequence positions. |
| history/fork_detection.rs | Identify incompatible commitments at same lineage position. |
| history/verification.rs | Compose history predicates. |
| hash_chains/mod.rs | Export chain contracts. |
| hash_chains/legacy.rs | Preserve historical chain algorithm and canonical bytes. |
| hash_chains/versioned_chain.rs | Compose approved versioned chain links. |
| hash_chains/entry_commitment.rs | Delegate to integrity/commitment.rs. |
| hash_chains/chain_head.rs | Bind current head and sequence evidence. |
| hash_chains/chain_segment.rs | Represent bounded history segment and endpoints. |
| hash_chains/verification.rs | Verify chain links using history predicates. |
| merkle/mod.rs | Conditional approved Merkle profile exports. |
| merkle/leaf.rs | Bind financial commitment to domain-separated leaf. |
| merkle/node.rs | Compose domain-separated node digest. |
| merkle/root.rs | Bind root to ordered history and tree size. |
| merkle/construction.rs | Construct approved tree profile deterministically. |
| merkle/incremental.rs | Extend approved tree state without rewriting history. |
| merkle/verification.rs | Verify root and path using approved profile. |
| checkpoints/mod.rs | Export checkpoint evidence contracts. |
| checkpoints/model.rs | Represent scope, lineage, head, sequence and format. |
| checkpoints/history_binding.rs | Bind checkpoint to committed history. |
| checkpoints/sequence_binding.rs | Verify covered sequence boundary. |
| checkpoints/trusted_reference.rs | Consume independently established trust evidence. |
| checkpoints/signed_evidence.rs | Bind externally verified signature evidence; no key management. |
| checkpoints/verification.rs | Verify checkpoint correspondence and distinguish untrusted anchors. |
| proofs/mod.rs | Export financial proof contracts. |
| proofs/inclusion.rs | Verify entry inclusion using approved commitment profile. |
| proofs/consistency.rs | Verify append-only extension evidence. |
| proofs/completeness.rs | Verify claimed coverage against trusted boundaries; inclusion alone is insufficient. |
| proofs/history_segment.rs | Verify segment endpoints and continuity. |
| proofs/proof_version.rs | Dispatch supported proof formats. |
| proofs/verification.rs | Compose proof predicates and report evidence limitations. |
| privacy_proofs/mod.rs | Conditional privacy proof contracts, not a new cryptographic engine. |
| privacy_proofs/statement.rs | Define financial statement being proven. |
| privacy_proofs/public_inputs.rs | Bind explicit public inputs with minimal disclosure. |
| privacy_proofs/commitment_binding.rs | Bind statement to authoritative financial commitment. |
| privacy_proofs/provider_contract.rs | Specify approved external proof verification evidence. |
| privacy_proofs/verification.rs | Verify evidence binding; unsupported provider or profile refuses explicitly. |

Acceptance: legacy vectors verify unchanged; modified entry, predecessor, sequence, scope or format fails; trusted checkpoints detect truncation and replacement within their coverage; untrusted checkpoints cannot certify complete history. Merkle inclusion does not prove completeness; consistency proof must bind both roots and sizes. Privacy proof support is conditional on approved provider and reviewed statement semantics; never claim confidentiality or correctness merely from a digest. All checks are deterministic, budgeted, store-free and reuse authoritative predicates. No consensus, network, signing-key custody or duplicate cryptographic engine.



### Original requirement preservation — section 22

Common or approved providers own general cryptographic primitives; Security owns trust and key policy. Core owns financial commitment composition and verification. A Merkle inclusion proof alone proves neither complete history nor accounting legitimacy. Independently trusted checkpoints are necessary to detect replacement or truncation relative to the trusted boundary. Privacy proofs remain conditional extensions, not mandatory offline dependencies.

## 23. Temporal financial integrity

The financial time machine requires distinct effective financial time, recording time and authoritative commitment order. Historical queries and temporal storage belong to Ledger Services and Database; Accounting determines recognition dates. Common owns calendar and timestamp primitives. No wall-clock reading inside deterministic validation. A backdated entry changes effective history but never rewrites recording history. Continuous reports do not require closing periods.

| File under temporal/ | Exclusive contract |
|---|---|
| mod.rs | Export temporal contracts. |
| effective_date.rs | Bind supplied recognition date to the journal; validate using Common. |
| recording_time.rs | Bind authoritative recording timestamp, not caller clock. |
| transaction_time.rs | Bind source occurrence time independently of commit order. |
| approval_reference.rs | Reference approval time evidence from security contracts. |
| synchronisation_reference.rs | Preserve external replication occurrence evidence without changing financial dates. |
| valid_interval.rs | Validate effective applicability interval using Common interval semantics. |
| revision_interval.rs | Bind historical revision applicability; do not mutate committed records. |
| historical_policy.rs | Reference policy revision effective for the financial event. |
| historical_classification.rs | Bind historical dimension/classification revision. |
| historical_rate.rs | Delegate rate identity validation to currency contracts. |
| bitemporal/mod.rs | Export effective/recorded history contracts. |
| bitemporal/model.rs | Represent the two temporal axes and sequence evidence. |
| bitemporal/effective_history.rs | Validate supplied effective-history membership. |
| bitemporal/recorded_history.rs | Validate supplied recording cutoff and commitment order. |
| bitemporal/correction_history.rs | Bind subsequent corrections to original history without replacement. |
| bitemporal/verification.rs | Compose temporal evidence checks. |
| verification.rs | Report temporal integrity or missing evidence. |

Example: a transaction effective 1 March and committed 5 March appears in an effective-date report for 1 March generated after commitment, but not in a report of what was known on 2 March. Preserve both views. Acceptance: backdating, equal timestamps, clock rollback, historical rate changes and correction chains produce deterministic results; sequence is not inferred from timestamps.

### 23. Requirement-preservation clarification

Temporal acceptance shall distinguish source occurrence, effective date, recording time, approval time, replication time and commit sequence. A missing timestamp must not be invented; equal or reversed clock readings do not establish causality. Ledger-services owns query selection and Database owns temporal indexes; Core only validates supplied temporal bindings.

## 24. Concurrency integrity contracts

The kernel defines financial read dependencies and commit-time conditions, not locks, MVCC, scheduling or distributed locking. Database must enforce invariant-preserving isolation; Runtime coordinates bounded operational retries. Independent Books may execute concurrently; no global ledger lock is required. A validated plan is not an indefinitely reusable authority.

| File under concurrency_contracts/ | Exclusive contract |
|---|---|
| mod.rs | Export concurrency evidence contracts. |
| state_version.rs | Typed authoritative state revision using Common primitives. |
| expected_state.rs | Bind expected head, sequence and relevant state revisions. |
| preconditions.rs | Compose required commit predicates; reuse posting preconditions. |
| read_dependencies.rs | Identify account, period, policy, authority and history facts relied upon. |
| write_effects.rs | Reference transaction effect set, not a second write plan. |
| conflict.rs | Represent observed mismatch without financial success. |
| conflict_classification.rs | Distinguish stale state, duplicate, authority change and divergent history. |
| compare_and_swap.rs | Define expected-state equality and required atomic outcome. |
| fencing.rs | Bind externally issued authority epoch/fence to the plan. |
| isolation_requirements.rs | Specify protected financial dependencies and prohibited anomalies. |
| serialisation_requirements.rs | Require equivalent invariant-preserving serial execution where needed. |
| snapshot_binding.rs | Bind all context facts to compatible authoritative snapshots. |
| atomic_group.rs | Reference transaction/atomic_group.rs; no duplicate group implementation. |
| stale_validation.rs | Reject plans whose required state has changed. |
| retry_equivalence.rs | Delegate payload identity to transaction/idempotency; require fresh validation when state changes. |
| concurrent_reversal.rs | Require atomic uniqueness of full reversal and applicable remaining-effect checks. |
| concurrent_period_closure.rs | Require period revision and eligibility at commit. |
| verification.rs | Verify supplied commit evidence against preconditions. |

MVCC and snapshot isolation are backend mechanisms, not proof of correctness: write skew, phantoms and stale reads must be prevented where they affect financial invariants. Optimistic CAS, pessimistic locks and serializable transactions are acceptable only if they satisfy the same contract. Deadlock retry must not duplicate a committed effect. If A validates while a period is open and B closes it first, A must be refused or revalidated under an explicitly permitted adjustment policy. Acceptance: competing head updates, reversal races, period closure, authority revocation, uncertain commits and independent Book execution tested against SQLite and PostgreSQL. No backend success claim based solely on pure kernel tests.

### 24. Requirement-preservation clarification

For every predicate read during validation, the commit contract must identify its protected revision or equivalent predicate protection, including absence checks and range reads. Database chooses the isolation mechanism; Core does not implement locking or retries. An unrelated Book update must not invalidate a plan unless an explicitly declared shared dependency changes.

## 25. Persistence integrity contracts

Database is the persistence authority. No SQL, SQLite/PostgreSQL connections, pools, migrations, WAL, storage engines or filesystem persistence in Core. Future supported backends must satisfy the same financial contract; unsupported capabilities fail closed. Neo4j remains legacy read-only under ADR-007.

| File under persistence_contracts/ | Exclusive contract |
|---|---|
| mod.rs | Export backend-neutral requirements. |
| immutable_record.rs | Reference immutable model and prohibit destructive updates. |
| append_contract.rs | Require append-only authoritative financial history. |
| atomic_commit.rs | Require all effects, head, uniqueness and idempotency outcome in one atomic boundary. |
| durability_requirements.rs | Specify declared failure model and evidence required before final acknowledgement. |
| uniqueness_requirements.rs | Require scoped journal, operation and reversal uniqueness. |
| sequence_requirements.rs | Require checked progression under the approved sequence profile. |
| predecessor_requirements.rs | Delegate predecessor verification to integrity history. |
| commit_receipt.rs | Reference canonical transaction receipt; no competing receipt type. |
| snapshot_contract.rs | Bind snapshot scope, revision and completeness evidence. |
| history_completeness.rs | Delegate completeness proof to integrity verification. |
| projection_consistency.rs | Require derived views to identify source head and freshness. |
| migration_requirements.rs | Require historical meaning and commitment preservation. |
| corruption_evidence.rs | Represent malformed or inconsistent persisted financial records. |
| verification.rs | Check supplied persistence evidence, not perform storage operations. |

A durable receipt must bind operation identity, scope, exact effects, committed sequence/head and format version. It must originate from the authoritative commit boundary; a prepared plan or fabricated caller receipt is insufficient. Database must atomically persist provisional account creation where applicable under ADR-015. Acceptance: backend conformance for rollback, duplicate retries, power loss, migration, concurrent updates and receipt lookup. A projection failure cannot undo a committed journal or cause reposting; rebuild from authoritative history.

### 25. Requirement-preservation clarification

A receipt verifier must distinguish evidence of a durable authoritative commit from a structurally valid receipt supplied by an untrusted party. Backend capability declarations alone are insufficient. Database owns durable outcome lookup and atomic uniqueness; the canonical transaction receipt is reused throughout persistence, offline and distributed contracts.

## 26. Distributed financial integrity

No Raft, Paxos, networking, leader election or consensus implementation in Core. Application and approved infrastructure coordinate distributed workflows. Financial scope and authority lineage remain explicit; no assumption of global atomicity across independent databases.

| File under distributed_contracts/ | Exclusive contract |
|---|---|
| mod.rs | Export distributed financial evidence. |
| authority_reference.rs | Bind approved authority and epoch; no election. |
| replica_reference.rs | Identify supplied replica evidence. |
| ledger_identity.rs | Bind permanent ledger lineage and Book scope. |
| partition_reference.rs | Identify declared partition context without network discovery. |
| sequence_binding.rs | Reuse authoritative sequence and predecessor checks. |
| causal_evidence.rs | Bind supplied causal dependencies, not infer from wall clocks. |
| ordering_requirements.rs | Require approved lineage ordering and reject ambiguous finality. |
| fencing_requirements.rs | Delegate fence binding to concurrency contracts. |
| checkpoint_agreement.rs | Compare verified checkpoints under the same scope/profile. |
| conflicting_history.rs | Identify incompatible authoritative branches without selecting a winner. |
| finality_evidence.rs | Require approved authority evidence and durable participant receipts. |
| replication/mod.rs | Export financial segment contracts. |
| replication/segment_contract.rs | Bind segment scope, start/end and format. |
| replication/completeness.rs | Reuse integrity completeness checks. |
| replication/predecessor_binding.rs | Verify segment joins against trusted head. |
| replication/verification.rs | Compose segment checks; no transfer. |
| cross_ledger/mod.rs | Export participant effect contracts. |
| cross_ledger/transaction_binding.rs | Bind workflow identity and declared participant set. |
| cross_ledger/participant_reference.rs | Identify independently authoritative ledgers. |
| cross_ledger/effect_commitment.rs | Bind each participant's exact financial effects. |
| cross_ledger/outcome_evidence.rs | Verify declared outcome against required receipts. |
| cross_ledger/partial_commit.rs | Identify committed subset without false atomicity. |
| cross_ledger/verification.rs | Compose participant verification results. |

Outcomes: Proposed (no commitment), Prepared (protocol preconditions established), Partially committed (some effects durable), Committed (all required participant receipts verified), Aborted (no committed effects under the declared abort contract), Compensated (new corrective effects recorded), Indeterminate (insufficient evidence). Compensation is not rollback of immutable history. Acceptance: partition, delayed receipt, duplicate participant, conflicting epoch, incomplete participant set and compensation all preserve truthful outcomes. No finality inferred merely from a remote acknowledgement.

### 26. Requirement-preservation clarification

Participant finality is relative to the declared coordination protocol, participant set and authority epoch. A compensated workflow retains original committed effects and separately verified corrective effects; neither compensation nor an abort label can erase a partial commit. Core verifies evidence only; Application and approved distributed infrastructure own coordination.

## 27. Offline financial integrity

Independent offline Books can commit locally under their own authority. Disconnected shared replicas require explicit delegated authority and synchronization rules; absent authority, effects remain provisional. Offline Sync owns replication, transport and conflict workflows. Last-write-wins cannot overwrite committed financial history.

| File under offline_contracts/ | Exclusive contract |
|---|---|
| mod.rs | Export offline financial contracts. |
| authority_model.rs | Distinguish independent authority, delegated authority and provisional replica. |
| local_ledger_identity.rs | Reuse permanent ledger lineage identity. |
| replica_identity.rs | Bind replica reference from distributed contracts. |
| device_reference.rs | Bind authoritative device identity evidence. |
| delegated_authority_evidence.rs | Verify supplied scope, epoch and applicable validity constraints. |
| local_sequence.rs | Bind local sequence to approved lineage; no invented global order. |
| provisional_effect.rs | Represent uncommitted intent distinctly from final journal. |
| authoritative_effect.rs | Require normal commitment plan and durable receipt for local finality. |
| origin_binding.rs | Preserve origin and operation identity across synchronization. |
| duplicate_equivalence.rs | Reuse transaction idempotency equivalence. |
| conflict_classification.rs | Reuse concurrency and distributed conflict categories. |
| history_segment.rs | Reuse distributed segment contract. |
| reconciliation_evidence.rs | Bind verified imported history and externally resolved conflict outcome. |
| rejection_evidence.rs | Preserve refusal reason without inventing financial effects. |
| recovery_evidence.rs | Reference recovery verification evidence. |
| verification.rs | Compose offline authority and financial integrity checks. |

Acceptance: offline standalone posting works without central service; disconnected shared intent cannot masquerade as committed; replayed import is idempotent; expired or revoked delegation is handled according to approved authority policy; conflicting final branches are surfaced, not merged. Runtime and Security establish applicable trusted time and revocation semantics; Core cannot promise online revocation knowledge while disconnected.

### 27. Requirement-preservation clarification

Imported provisional intents must pass the normal authoritative posting path before becoming final. Imported already-final records must retain identity and original commitment and must not be reposted. Offline Sync owns conflict resolution and transfer; Identity, Tenancy and Security own delegation and revocation decisions. Core must not infer current online authority from stale offline evidence.

## 28. Financial security contracts

Core binds financial records to authoritative security evidence. Identity, RBAC, ABAC, Security, Tenancy and Application own authentication, permissions, MFA, policy evaluation, encryption and key custody. A valid signature is neither financial balance nor permission. A balanced journal is not proof of authority.

| File under security_contracts/ | Exclusive contract |
|---|---|
| mod.rs | Export financial evidence bindings. |
| actor_reference.rs | Bind authenticated principal reference supplied by authority. |
| authorisation_binding.rs | Bind authoritative permission result to operation and scope. |
| policy_binding.rs | Bind applicable security policy revision and decision evidence. |
| approval_binding.rs | Bind maker-checker or multi-person approval to exact canonical intent. |
| transaction_binding.rs | Reuse operation fingerprint and financial effect binding. |
| source_binding.rs | Bind originating document/event evidence without storing documents. |
| signature_evidence.rs | Consume approved signature verification evidence; no signature engine. |
| key_reference.rs | Preserve historical key identity and verification profile. |
| evidence_freshness.rs | Validate supplied authority revision and applicable time constraints. |
| scope_constraints.rs | Reuse financial scope predicates; no tenancy membership engine. |
| replay_constraints.rs | Reuse operation identity and idempotency checks. |
| disclosure_constraints.rs | Minimise financial diagnostic disclosure; no encryption implementation. |
| integrity_requirements.rs | Require exact binding of evidence to canonical payload. |
| commit_requirements.rs | Include authority and approval preconditions in commitment plan. |
| verification.rs | Compose evidence binding checks; missing or indeterminate evidence is not permission. |

Session revocation and key rotation require external authority evidence; historical verification uses the original applicable profile. Encryption at rest and end-to-end encryption remain external. Security audit receives financial evidence references. Acceptance: modified approved amount, wrong Book, wrong principal, stale policy, missing MFA evidence where required, replay and invalid signature evidence cannot pass authoritative posting. Do not trust client assertions as authoritative evidence.

### 28. Requirement-preservation clarification

Approval and permission evidence must bind the operation identity, exact intent, scope, relevant authority revision and applicable validity conditions. A verified signature alone is insufficient. External security authorities determine approval quorum, MFA, revocation and trust; the kernel checks binding and required evidence presence, not those policies independently.

## 59. Advanced monetary representation contracts

Common Money remains the sole authoritative monetary value type. Exact decimal strings are the interchange target; arbitrary supported precision and magnitude are not a promise of infinite memory. Historical, current, future, custom and redenominated currencies require stable versioned identity, subdivision and effective-date evidence from Common Currency. Non-decimal subdivisions may require exact rational conversion evidence; a non-terminating rational must not be silently coerced into Money. Reject or obtain explicit authorized rounding/residual treatment before posting. No float inputs or outputs in target authoritative APIs; legacy float paths isolated and retired under compatibility governance. Test huge coefficients, tiny scales, trailing zeros, signed zero, malformed exponent, unknown currency, redenomination and residual conservation. Existing six-decimal wire contract remains binding pending approved amendment; internal arithmetic is not capped by that boundary. Never silently accept an incompatible wire amount.

## 60. Long-term cryptographic verification

Canonical commitments bind version, domain tag, scope, sequence, predecessor, exact financial payload and required evidence references. Use unambiguous framing; historical encodings remain verifiable byte-for-byte. Common/approved providers own primitives; kernel owns commitment semantics. Algorithm changes require versioned transition evidence linking old and new commitments without rewriting history. Key rotation, revocation and compromise evidence must distinguish signing-time validity from current trust. Unknown algorithms or missing trust evidence yield unsupported or incomplete assurance, not downgrade. Independent checkpoint provenance and coverage are mandatory for claims of authenticity/completeness. Selective disclosure proofs are optional only under approved protocol and provider; prove exactly the disclosed predicate, never imply undisclosed balance or completeness. Golden vectors cover cross-version transitions, malformed proofs and domain substitution.

## 61. Historical semantic preservation

Bind each committed record to applicable currency, account identity, policy, classification, period and canonicalisation versions. Effective time and recording time are separate; corrections append new records and preserve what was known at each recorded cutoff. Historical policy snapshots must remain resolvable or verification is incomplete. Migration must preserve identifiers, exact amounts, scope, ordering, original commitment bytes and correction linkage; compare pre/post manifests and replay results under trusted checkpoints. No reclassification or redenomination by mutating historical facts. Ledger Services owns historical queries, DB owns storage, Accounting owns policy interpretation. Test old format replay, changed chart labels, retroactive corrections and missing policy evidence.

## 62. Continuous financial integrity

Every durable posting exposes a consistent effect set and committed head to downstream consumers. Ledger Services/Accounting/Reporting provide statements at arbitrary valid effective and recorded cutoffs, with explicit projection freshness and completeness. No mandatory month-end/year-end closure to read reports. Applicable closed-period constraints remain enforced; report windows are not posting locks. Time-driven accruals and other domain facts require authoritative posting under ADR-013, not invented kernel effects. A projection must not present unposted or partially processed facts as committed. Test posting-to-report integration, late corrections, concurrent reads and projection rebuild against the same committed cutoff. Kernel supplies exact predicates and evidence, not reporting or scheduling.

## 63. Sovereign and federated financial integrity

Standalone offline Books may have local authoritative history without internet or central server. Shared replicas require explicit authority scope, epoch, delegation validity and reconciliation rules. A federation preserves each ledger identity and jurisdictional policy reference; cross-ledger workflows bind participant effects and outcomes without collapsing independent histories into one. No last-write-wins for committed records. Revoked/expired authority cannot silently create final shared effects; uncertain evidence yields provisional or indeterminate state under approved policy. Device restoration must establish trusted head and prevent stale authority reuse. Tenancy, Security, Sync and infrastructure own authority issuance, transport and coordination. Test partitions, split brain, replay after restoration, delegation expiry and cross-scope substitution.

## 64. Cross-platform deterministic execution

Identical canonical inputs, versioned context and sufficient budget must yield identical financial results and commitment bytes across supported architectures. Avoid floats, locale-dependent parsing, unordered map iteration, platform-sized numeric serialization, implicit clocks and random identifiers inside pure validation. Explicit ordering and checked integer conversions are mandatory. Parallel reduction must preserve exact arithmetic and canonical order; budget differences may change completion status but not successful financial semantics. Publish versioned vectors with expected bytes, digests, errors and assurance flags. Run supported mobile/desktop/server target matrix; unsupported targets are not certified. Compare streaming, batch and scalar paths against the same oracle.

## 65. Financial protocol versioning

Version intent, canonical encoding, commitment, receipt, evidence and portable bundle contracts independently where necessary. Maintain compatibility matrix of readable, writable, verifiable and unsupported versions. Negotiate only approved versions; reject unknown required fields and unsupported semantics rather than defaulting. Additive optional fields must not change historical commitment meaning. Breaking changes follow ADR-004 and explicit architectural approval; six-decimal interchange amendment remains unresolved. Historical verification remains available even when historical write formats are retired. Migration requires reversible deployment planning where feasible, verified old-history readability and no downgrade of financial guarantees. Wire owns transport encoding; kernel owns financial schema semantics.

## 83. Database boundary and atomic commitment conformance

Evidence: complete `rust/crates/adapters/database/DATABASE-DESIGN.md` retrieved at the same revision (123,123 characters). Sections 28–52 and especially 40–43 define financial persistence boundaries. ADR-007, ADR-010 and ADR-011 remain binding.

| Database capability | Core contract | Required acceptance |
|---|---|---|
| Scope and authority (28–29) | Bind authoritative Book and state revision | Cross-Book substitutions rejected before durable write |
| Encoding and Money (30–32) | Canonical financial commitment schema; Common exact types | SQLite/PostgreSQL preserve exact values and canonical evidence; no float coercion |
| Schema and transactions (33–36) | Validated effect set and preconditions | Journal, head, reversal uniqueness and receipt commit atomically or not at all |
| Concurrency (37–38) | State dependencies and conflict semantics | Concurrent writers cannot commit stale heads, duplicate reversals or invalid effects |
| Idempotency (39) | Operation identity and canonical payload equivalence | Same intent returns original durable result; conflicting payload rejected |
| Commitment (40–43) | Single pure validator and commitment plan | No generic writer bypass; revalidate or reject changed authoritative state |
| Immutability (44) | Historical transition invariants | No update/delete path rewrites posted effects |
| Queries/indexes/streaming (45–47) | Completeness verification contract | Pagination has stable cutoff and no silent truncation |
| Temporal/snapshot/continuous (48–50) | Effective versus recorded semantics | Consistent snapshot evidence binds all relevant records |
| Migration (51–52) | Historical semantic and commitment verification | Migration preserves original commitments; unsupported versions fail closed |

Database implements locks, isolation, durable uniqueness, transactions, retry coordination, physical storage and recovery. Core must not implement SQL, connection pools, locks across processes, replication, schema migrations or transaction managers. A pure precondition check is not isolation; a prepared commitment is not a receipt; a timeout is not rollback. After ambiguous outcome, the database resolves durable operation identity before any retry. The application must not publish a successful financial result before authoritative commit evidence. SQLite and PostgreSQL must run the same conformance vectors against real backends; fake backend success is insufficient. Backend capability gaps refuse unsupported guarantees. No new storage backend is authorised by this specification.

## Acceptance and evidence

Apply the acceptance criteria in the retained sections and the parent sections 88.11–88.18. Record canonical path, test revision, exact input, expected and observed outcome, evidence artifact and reviewer. No test or proof execution is claimed by this document.

## Revision history

- Initial supporting design: derived from Semantic Review 4 and the frozen 300-finding master reconciliation. Open source-level qualification remains binding.

## Individual qualification — batch 2

These proposed obligations refine the retained requirements. They do not create a second implementation authority. Acceptance scenarios are mandatory future evidence, not executed tests.

### CP-Q01 — Intent identity

**Parent invariants:** LC-022.

**Normative obligation:** Scope operation identity by authoritative Book and operation namespace; bind the versioned canonical intent fingerprint. Same identity with different fingerprint is conflict, not retry.

**Acceptance scenario:** Replay identity with altered amount; no new effects or success receipt.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### CP-Q02 — Protected dependencies

**Parent invariants:** LC-021, LC-024.

**Normative obligation:** Prepare a deterministic plan binding complete effects, predecessor and every financial read dependency. Database must recheck or protect these within the atomic transaction.

**Acceptance scenario:** Concurrent policy or account change invalidates prepared plan; refuse or revalidate.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### CP-Q03 — Atomic durable outcome

**Parent invariants:** LC-023, LC-024.

**Normative obligation:** Commit effects, operation identity, head advancement and receipt evidence as one durable outcome. Receipt publication follows commit, not preparation.

**Acceptance scenario:** Inject failure between effect and receipt writes; no partial authoritative result.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### CP-Q04 — Ambiguous response

**Parent invariants:** LC-022, LC-023.

**Normative obligation:** A lost response is indeterminate until authoritative outcome lookup. Return existing bound receipt if committed; retry only after proven absence under the same identity and valid preconditions.

**Acceptance scenario:** Disconnect after durable commit; lookup returns original receipt without reposting.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### CP-Q05 — Authority and finality

**Parent invariants:** LC-031, LC-032.

**Normative obligation:** Bind authority epoch, participants and applicable finality evidence to the plan. Local provisional state cannot be promoted by a client assertion.

**Acceptance scenario:** Partition and stale epoch produce no shared authoritative finality.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### CP-Q06 — Versioned commitment

**Parent invariants:** LC-026, LC-027, LC-033.

**Normative obligation:** Use approved domain-separated canonical profile and algorithm identifiers. Preserve historical bytes; no implicit downgrade or rehashing as replacement history.

**Acceptance scenario:** Substitute profile or predecessor while retaining digest; verification fails.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

## Cross-document consistency qualification — pass 1

The controlling physical inventory is LEDGER-DESIGN.md sections 88.14–88.18 and 88.23. Earlier paths are historical requirement references, not instructions to create additional files. Resolve the following aliases before assigning implementation or verification work. All original obligations remain binding.

No explicit reference to the 32 reconciled source aliases was detected in this document by literal path matching.

The parent design controls ownership; approved ADRs control compatibility. This review does not certify semantic equivalence or executed conformance.

## Cross-document consistency qualification — pass 2

Apply the controlling interpretations in LEDGER-DESIGN.md section 88.24, including protected absence before retry, current authorization for receipt disclosure, observational verification and external activation authority. The following minimum evidence dependencies supplement, not replace, the local acceptance scenarios. Historical test references resolve through the canonical inventory. Execution remains pending.

| Local obligation | Parent LC dependencies | Minimum verification targets |
|---|---|---|
| CP-Q01 | LC-022 | `tests/idempotency.rs` |
| CP-Q02 | LC-021, LC-024 | `tests/concurrency_contracts.rs`, `tests/posting_contracts.rs` |
| CP-Q03 | LC-023, LC-024 | `tests/persistence_contracts.rs`, `tests/posting_contracts.rs` |
| CP-Q04 | LC-022, LC-023 | `tests/idempotency.rs`, `tests/persistence_contracts.rs` |
| CP-Q05 | LC-031, LC-032 | `tests/distributed_contracts.rs`, `tests/offline_contracts.rs` |
| CP-Q06 | LC-026, LC-027, LC-033 | `tests/canonicalisation.rs`, `tests/compatibility.rs`, `tests/hash_chains.rs` |

## Cross-document consistency qualification — pass 3

Bind validated lines and account evidence into the immutable plan; database execution must protect account dependencies through atomic commitment.

| Obligation | Parent invariant | Canonical predicate | Minimum test |
|---|---|---|---|
| JG-01 | LC-005 | `src/invariants/double_entry/non_negative.rs` | `tests/double_entry.rs` |
| JG-02 | LC-006 | `src/invariants/double_entry/line_structure.rs` | `tests/double_entry.rs` |
| JG-03 | LC-007 | `src/invariants/double_entry/line_structure.rs` | `tests/compound_journals.rs` |
| JG-04 | LC-011 | `src/invariants/scope/account.rs` | `tests/posting_contracts.rs` |

#### JG-01 — LC-005

For conventional debit/credit representation both exact amounts must be nonnegative. Reject a negative side even if net totals balance. A signed external movement must be explicitly normalized by its owning adapter before validation; never take absolute values silently.

Negative acceptance: Debit -1, credit 0; debit 0, credit -1; balanced journal containing negative lines: all refuse.

#### JG-02 — LC-006

Exactly one side of a monetary line must be strictly positive and the other exactly zero. Do not net two positive sides into one or accept them because the journal balances.

Negative acceptance: Debit 10 and credit 10 on one line refuses; separate debit and credit lines may pass this predicate only.

#### JG-03 — LC-007

A monetary line with both sides zero is invalid; an empty monetary journal cannot establish a financial posting. Nonmonetary metadata belongs outside monetary lines. Do not discard invalid lines to manufacture a successful validation.

Negative acceptance: Zero-only line among valid lines, empty journal, and decimal zero with trailing zeros refuse as monetary movements.

#### JG-04 — LC-011

Every monetary line requires authoritative account evidence bound to its identifier, book, applicable effective policy and protected dependency version. Missing, foreign or mismatched evidence cannot verify; stale evidence requires revalidation or refusal. Account creation and lifecycle remain external; approved provisional creation must be bound to the same atomic effect set.

Negative acceptance: Unknown account, same identifier in another book, stale account version and unbound provisional account all prevent verified commitment.

Execution evidence remains pending.


## Cross-crate ownership qualification (88.26)

The controlling interface contracts are in `LEDGER-DESIGN.md` section 88.26. The following acceptance scenarios are mandatory for this document’s scope; evidence remains pending.

- XO-03 (Accounting): An otherwise balanced but incomplete declared effect set cannot be committed.
- XO-05 (Database): Crash after commit before response resolves the original outcome without duplicate effects.
- XO-06 (Application): Concurrent policy change invalidates a prepared plan before durable commitment.
- XO-07 (Security and access control): A valid authorization for a different book cannot authorize commitment.
- XO-11 (Offline-sync): Two divergent provisional histories cannot both become final by local validation alone.
- XO-14 (Events and automation): Redelivery of an automation event cannot produce a second committed effect for the same operation.


## Comprehensive semantic consistency — section 88.39

These controlling interpretations refine existing obligations; no prior requirement is removed. Acceptance remains pending execution.

- **SC-05:** Validation certificate binds intent and preconditions, not durability. Only authoritative persistence execution can supply durable receipt evidence; Core verifies its binding. Acceptance: Crash after validation but before persistence must not return committed status.
- **SC-06:** Unknown outcome is not rejection. Retry requires authoritative outcome resolution or atomic idempotency enforcement; receipt disclosure requires current authorization. Acceptance: Lost response plus revoked actor must not duplicate effects or disclose receipt.
- **SC-07:** Standalone offline authority is distinct from provisional shared-scope processing. Finality requires evidence under the applicable authority and participant protocol. Acceptance: Partitioned stale epoch cannot produce final shared-scope commitment.
- **SC-08:** Effective date and recording order are independent. Arbitrary reporting windows do not imply permission to post into a protected period. Acceptance: Backdated adjustment changes applicable report view without rewriting prior recording order.


## Interface and ownership consistency — section 88.40

Controlling design interpretations; executable acceptance pending.

- **SC-15 — Commitment interface:** Pure preparation binds the validated effect set and expected state. Database executes the complete plan atomically; receipt verification checks evidence rather than minting a receipt. Final signature names remain subject to consumer review. Acceptance: A caller with only a prepared plan cannot obtain a committed outcome without authoritative persistence evidence. (Main design: 41.2; 75; 83.)
- **SC-17 — Canonical schema ownership:** Common supplies generic encoding primitives, Core specifies financial commitment schema, Wire maps transport. Transport normalization cannot alter committed semantics or substitute transport bytes for historical commitment bytes. Acceptance: Different transport encodings of equivalent inputs yield the same commitment under the same profile; historical bytes remain verifiable. (Main design: 21; 35; 41.3.)
- **SC-20 — Concurrency interface:** Plan binds all financial read dependencies and effect set; persistence protects them through invariant-preserving isolation. Core specifies predicates, not locks or MVCC. Fresh context is required when dependencies change. Acceptance: Concurrent period closure and posting cannot both succeed in an ordering that violates period eligibility. (Main design: 24; 25; 83.)


## Physical responsibility uniqueness — section 88.41

- **SC-27:** `posting/batch/dependencies.rs` / `transaction/dependencies.rs`. Consolidate delegation-only path. Batch supplies its dependency graph to the canonical graph validator; preserve batch scope and cycle rejection. Acceptance (pending): A cyclic batch fails through the same predicate as a cyclic transaction.
- **SC-29:** `posting/verification/receipt_binding.rs` / `transaction/verification/outcome.rs`. Consolidate delegation-only path. Posting supplies expected intent and effects to canonical outcome verification; never infer durability from preparation. Acceptance (pending): Receipt for a different effect set or scope fails.
- **SC-30:** `transaction/idempotency/receipt_binding.rs` / `transaction/verification/outcome.rs`. Retain distinct composition candidate: bind prior outcome to original operation and payload using canonical receipt verification; do not implement receipt checks again. Acceptance (pending): Valid receipt for a different operation fails retry equivalence.


## Monetary and distributed responsibility uniqueness — section 88.42

- **SC-43:** `src/concurrency_contracts/write_effects.rs` / `src/posting/effect_set.rs`. Retain only for concurrency-specific write footprint and dependency binding; no second effect set or plan. Acceptance (pending): A changed write footprint invalidates the expected-state evidence.
- **SC-46:** `src/offline_contracts/duplicate_equivalence.rs` / `src/transaction/idempotency/duplicate_equivalence.rs`. Consolidate delegation-only path; offline origin binding supplies canonical scoped identity and payload, without redefining equivalence. Acceptance (pending): Same offline operation with changed payload is conflicting reuse, not a retry.


## Canonical inventory baseline — section 88.44

Resolve physical references through the 46 terminal aliases and 617-path register in LEDGER-DESIGN.md §88.44. All existing obligations remain binding at canonical destinations. This document does not authorize separate delegation-only files, new compatibility facades, or source-level readiness claims. Distinct composition, module exports, test coverage and dependency order remain subject to qualification.


## Module hierarchy qualification — section 88.45

Apply MH-01–MH-06 in LEDGER-DESIGN.md §88.45 to this specification. Resolve historical aliases before assigning implementation ownership. Candidate module paths do not authorize public exports or bypasses of validated types. Source declarations, consumer compatibility and executable coverage remain unverified.


## Implementation prerequisite alignment (88.46)

Database executes the G4 atomic contract; no kernel callback writes financial state. This is a proposed qualification prerequisite, not a verified import graph. Existing obligations remain binding.


## G0/G1 prerequisite qualification (main design 88.47)

Apply the canonical prerequisite register to this specification. Common owns exact monetary primitives; ledger vocabulary binds scope, currency, version and evidence without a competing representation. Resource budgets are cumulative; diagnostics cannot determine financial success. Historical currency and effective/recorded time must remain distinct. Verify this document’s applicable predicates against their existing acceptance obligations before dependent gates qualify. The register is a proposed semantic dependency subset, not a verified import graph. No new path or public export is approved by this update.


## G2 financial predicate prerequisites (main design 88.48)

Apply the G2 register to the applicable obligations in this document. Reuse exact Common monetary primitives and canonical scope, double-entry and conservation predicates. Corrections preserve original history and full reversal uniqueness; partial reversal remains unapproved. Period evidence is revision-bound and atomic enforcement belongs to persistence, not pure validation. Unsupported policy evidence must not be represented as verified. Qualification requires negative cases for mismatched scope, amounts, multiplicity and stale revisions. The proposed semantic prerequisites do not establish actual imports or executable conformance.


## G3 canonical evidence prerequisites (main design 88.49)

Apply the G3 register to applicable obligations in this document. Preserve versioned canonical bytes and exact decimal amounts; bind cryptographic evidence to scope, lineage and algorithm version. Trusted checkpoints require independently established trust; inclusion does not establish completeness. Security evidence must bind the actor, operation, policy revision and freshness without duplicating external authorization or key custody. Reject unsupported algorithms, substituted evidence and incomplete verification. Conditional privacy proof providers require approved capabilities. Proposed prerequisites do not establish executable conformance.


## G4 posting and atomic commitment prerequisites (main design 88.50)

Apply the G4 register to applicable obligations in this document. Pure validation and commitment planning must not claim persistence. Bind exact effects, scope, operation identity, payload and expected revisions to the plan; Database must enforce atomic preconditions and return durable evidence. Reject partial effects, stale revisions, conflicting reuse and fabricated receipts. Resolve uncertain outcomes before retry. Preserve exact decimal amounts and immutable history. Proposed prerequisites do not establish executable conformance.


## G5 distributed processing and recovery prerequisites (main design 88.51)

Apply the G5 register to applicable obligations in this document. Bind evidence to ledger lineage, scope, operation, authority and historical version. Provisional effects and partial cross-ledger outcomes are not final commitments. Reject stale fencing, incomplete replication, lossy conversion and unsupported versions. Reconciliation does not post; recovery must preserve acknowledged effects and verify replay equivalence before activation. General recovery verification remains distinct from activation. External components execute replication, persistence and restoration. Proposed prerequisites do not establish executable conformance.


## G6/G7 verification and public integration prerequisites (main design 88.52)

Apply the canonical prerequisite register to applicable obligations in this document. Full and incremental results must agree on exact financial effects, coverage and canonical evidence; vary partitions and chunk boundaries, invalidate stale context and preserve cumulative budgets. Independent verification requires independently trusted inputs and explicit completeness and assurance. Legacy facades delegate to canonical predicates and cannot authorize lossy posting. Public export and consumer migration qualification remain pending; no new public API is approved by this register.


## Qualification artifact alignment (88.53)

Require owner-run atomic commitment and crash evidence. All 70 G8 artifact contracts are registered in the main design; no executable evidence is claimed. Existing obligations remain binding.


## Public API boundary qualification (main design §88.54)

Prepared plans and durable receipts are distinct; backend rechecks atomically. All PE-01–PE-12 rules apply; proposed visibility does not certify actual Rust exports. Preserve earlier obligations and require source-level qualification before release.


## Protected public contract qualification (main design §88.55)

Backend atomically rechecks plan preconditions; raw receipts require verification. PT-01–PT-08 apply in addition to earlier obligations. Actual symbol enforcement remains unverified.


## Legacy interface migration qualification (main design §88.56)

Resolve uncertain outcomes before retry during migration. LM-01–LM-08 supplement earlier requirements; executable qualification remains pending.


## Physical inventory qualification (main design §88.57)

Preserve single commitment authority and backend preconditions across file boundaries. All PI-01–PI-08 gates apply; actual physical approval and executable evidence remain pending.


## Dependency-derived implementation sequencing (main design §88.58)

Require atomic backend conformance before writer cutover. The semantic waves are planning aids only; actual dependencies, external approvals and applicable G0–G8 qualification gates remain mandatory. Tests accompany implementation; failed checks block promotion.


## Final cross-document consistency (main design §88.59)

Apply CC-01–CC-12 as controlling interpretations of retained historical proposals. This document has 18 distinct explicit Rust/JSON path references: 17 canonical and 1 historical aliases; none unresolved under the stated audit scope. Historical alias references do not authorize duplicate files. All applicable earlier obligations remain binding at their canonical destinations. Structural agreement does not establish executable conformance or D4 readiness.


## Final replacement candidate qualification (main design §88.60)

Apply FR-01–FR-12 and the controlling precedence in §88.60. This specification contributes atomic commitment and outcome resolution to the release evidence. Retain all prior obligations and report missing or indeterminate evidence as pending, not passed. Record source revision, configuration, evidence digest and independent reviewer for applicable acceptance results. Owner approval of the documentation does not establish implementation or D4 readiness. No physical creation or incompatible contract change is authorized by this candidate.
