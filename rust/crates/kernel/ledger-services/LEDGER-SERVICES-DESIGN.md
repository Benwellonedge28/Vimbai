Worked for 1m 36s

### Vimbai Ledger Services — Comprehensive System Design

### 0. Binding reconciliation with Ledger Core

Baseline: repository commit `77fab4aae4704665ce848f2b9cacdaf500b8b285`; Ledger Core design Git blob `4bea505c8c096a97584d41667e71b28d9d6495eb`; original Ledger Services design Git blob `821e08feb5764c2919e597506595d4087beed377`.

This section is normative and takes precedence over any ambiguous ownership, interface, calculation or implementation statement in sections 1–58 below. Those sections, their directory inventories, examples and feature requirements are retained. No change to Ledger Core is authorized. Target APIs are design requirements, not claims of implemented functionality.

#### 0.1 Authority and dependency contract

Ledger Core remains pure, deterministic and store-free. It owns financial validation, exact double-entry and reversal invariants, canonical commitments, proof semantics, financial transaction constraints, receipt binding and financial preconditions. Ledger Services owns account resolution, ledger reading, reconciliation, service evidence collection, document lifecycle, query orchestration and derived views. The database adapter owns actual atomic commit, durable storage, isolation, CAS, uniqueness and recovery execution. Accounting owns business intent, accounting policies and correction decisions. Application/security authorities supply trusted execution context. Preserve the existing dependency exception for Ledger Services; never introduce a reverse dependency or a new posting engine.

#### 0.2 Cross-document traceability and binding corrections

| Ledger Services sections | Ledger Core sections | Binding reconciliation |
|---|---|---|
| 4–12, 42 | 7–10, 14–17, 41–42 | Use Common Money and shared arithmetic; delegate authoritative validation to Core. Reference templates and suggestions are non-authoritative. Preserve account resolution and ambiguity handling. |
| 13–17, 27–30 | 19, 23–25, 29 | Read committed evidence at explicit snapshot/watermark; exact derived totals are not independent balances. Stable pagination, scope and completeness are mandatory. |
| 18–19 | 29 | Services owns matching, discrepancy workflow and reconciliation evidence; Core owns reusable financial integrity checks. No tolerance may override posting invariants. |
| 20–21, 26, 31 | 11, 21–22, 34 | Retrieve evidence and invoke Core commitment/proof verification. Never duplicate canonicalization, hashing or proof algorithms. |
| 22, 28–30 | 18, 23–25 | Preserve effective and recording time independently; use adapter snapshots and Core temporal constraints. Reporting requires no artificial period closure. |
| 23, 43 | 12–13, 24–25, 28 | Document lifecycle is distinct from financial transaction lifecycle. Bind approval to revision and posted state to verified durable receipt; adapter executes CAS. |
| 24–25 | 12–13, 20–22 | Trace intent, effects and receipt; inspect correction chains without executing corrections or independently validating reversals. |
| 32–36 | 26–27, 30–36 | Coordinate diagnostics, portability, recovery and offline/distributed verification; no consensus, sync or recovery engine duplication. |
| 37–41, 44–45 | 28, 31–36, 42–44 | Consume trusted scope and policy evidence; preserve privacy, interoperability, resource controls and external domain ownership. |
| 46–58 | 37–50 | Preserve existing public APIs or explicitly migrate them; require conformance evidence before D4. |

#### 0.3 Posting, receipt and lifecycle contract

A service may collect evidence or forward a request to the established execution path, but may not independently authorize or commit a financial posting. Accounting constructs intent; trusted context accompanies it; Core validates exact effects and preconditions; the execution layer commits atomically through the adapter and returns a durable receipt. Services verifies receipt binding before exposing a document as posted. A successful validation is not proof of persistence. An unknown commit outcome remains unknown until authoritative lookup resolves it. Equivalent retries return the original committed outcome; conflicting reuse of an operation identity fails. Do not generate a new operation identity merely to retry an uncertain commit. Document state transitions use expected revision, trusted actor, approval binding, atomic status/history update and idempotency; a document transition cannot rewrite financial history. Reversal and correction requests return to accounting and the authoritative posting path.

#### 0.4 Exact calculations and evidence

Use `vimbai_common::Money` and approved shared arithmetic. Never round or convert to floating point to decide an authoritative financial result. For a compatible currency and snapshot, reconciliation variance is exact control balance minus exact subsidiary total; report the exact variance even if an explicit operational tolerance classifies it as acceptable. Missing, malformed, unauthorized or incomplete evidence is not zero. Never sum incompatible currencies without an explicit authoritative valuation policy and provenance. Preserve debit/credit sign conventions and Core invariants. Derived balance, trial balance and historical calculations must retain scope, currency, effective/recording boundaries, source completeness and watermark. Reuse Core financial checks and Common/calculations primitives; service aggregation is not a competing posting validator.

#### 0.5 Integrity, concurrency and recovery

Distinguish caller-supplied diagnostics from independent verification of stored history. Bind evidence to book, snapshot, canonical format version, sequence and trusted reference. A locally consistent chain without a trusted checkpoint cannot establish absence of truncation or replacement. Report assurance limitations explicitly. Use adapter-provided snapshot, isolation and CAS contracts; stale preconditions require revalidation through the authoritative path. A partial stream or exhausted resource budget yields incomplete/indeterminate results with continuation where safe, never a complete financial total. Offline provisional authority and distributed partial evidence must not be labelled globally committed or verified. Recovery qualification verifies restored evidence through Core and reports gaps; recovery execution remains with its existing authority.

#### 0.6 Existing file migration and proposed tree interpretation

| Existing file | Required treatment |
|---|---|
| `src/accounts.rs` | Preserve account lookup interfaces; replace fixed retrieval and ambiguous fallback with complete scoped resolution. |
| `src/control_account.rs` | Preserve reports and resolution workflow; exact evidence, extensible relationships and explicit tolerance policy. |
| `src/double_entry.rs` | Preserve reference APIs; delegate validation to Core, including `validate_money_lines`; never define reserved Core validators. |
| `src/integrity.rs` | Preserve diagnostic APIs with explicit assurance; authoritative verification obtains stored evidence and invokes Core. |
| `src/state_machine.rs` | Preserve document lifecycle; add revision-aware atomic transitions and receipt evidence; do not implement Core financial transaction state machine. |
| `src/lib.rs`, `Cargo.toml` | Preserve Safe Rust and approved dependencies; expose controlled service interfaces. |

All proposed `verification.rs`, `validation.rs`, `exact_totals.rs`, `completeness.rs`, `snapshot_binding.rs` and similarly named modules in the retained tree are interpreted according to their service context: evidence collection, orchestration, mapping, query completeness or delegation. They must not implement duplicate financial invariants, hash algorithms, monetary types or storage engines. Preserve existing directory/file requirements unless an explicit later implementation migration records equivalent ownership and compatibility.

#### 0.7 Qualification gates

Require executable tests for exact balanced/unbalanced journals through Core; duplicate reversal line multiplicity; conflicting idempotency keys and uncertain commit lookup; receipt mismatch; concurrent document approval and stale revision; snapshot-consistent pagination beyond 2,000 records; missing subsidiary evidence; nonzero variance inside policy tolerance; currency mismatch; historical effective versus recording time; tampered/truncated history and missing trusted checkpoint; offline provisional authority; cross-book authorization; recovery evidence gaps; resource exhaustion; legacy API migration; and dependency boundary checks. Verify `cargo run -p xtask -- boundaries` and applicable CI. No production-readiness claim until tests and independent review pass.

#### 0.8 Preservation and change control

Sections 1–58 remain in force except where this section resolves ambiguity. No feature is deleted by this reconciliation; implementation-level equivalence and test coverage remain to be demonstrated. If a required Core interface is not yet implemented, mark the service integration blocked or unsupported; never substitute a competing implementation. Any future Core design change requires separate owner authorization.


#### 0.9 Detailed integration and feature qualification

The integration contract and feature traceability matrix appended below form part of this design amendment. They refine service behavior without modifying Core or requiring a new dependency. In particular, repair of service metadata after a successful financial commit must use the original receipt and never trigger a duplicate posting.
# Ledger Services integration contract — design amendment

Pinned baseline: 77fab4aae4704665ce848f2b9cacdaf500b8b285. This contract elaborates the normative reconciliation section; it does not amend Ledger Core. Names below describe semantic requirements, not existing Rust symbols.

| Operation | Required input evidence | Successful output | Failure behavior | Core design reference |
|---|---|---|---|---|
| Journal validation | Exact intent, trusted scope, policy and state versions | Core validation result, not a commit | Reject or unsupported if exact interface absent | 9–14, 41 |
| Posted document transition | Expected document revision, approval bound to content, durable receipt bound to operation and effects | Atomic lifecycle update and history | Stale revision, invalid receipt or unresolved commit; no posted claim | 12–13, 24–25, 28 |
| Ledger read | Authorized Book, effective and recording bounds, snapshot | Exact movements with completeness and watermark | Partial or denied; never substitute zero | 19, 23–25 |
| Control reconciliation | Compatible control and subsidiary evidence, currency, snapshot and policy | Exact variance, classification and evidence links | Incompatible or missing evidence is indeterminate | 29 |
| History verification | Canonical version, ordered records, trusted reference and scope | Core verification result with assurance limitations | Tampering, gap, unknown version or missing anchor explicitly reported | 11, 21–22, 34 |
| Reversal inspection | Original and reversal records, correction links | Core exact reversal result and service trace | Missing original or invalid multiplicity reported | 20, 41 |
| Recovery verification | Restored snapshot, expected checkpoint and completeness evidence | Verification report, not recovery execution | Quarantine or escalation to recovery authority | 25, 30 |
| Offline/distributed inspection | Authority evidence, local and remote watermarks | Explicit provisional or committed status supported by evidence | Unresolved divergence or partial evidence | 26–27 |

## Failure and retry rules

Preserve operation identity across uncertain commit retries. Do not retry a conflicting payload under the same identity. Resolve commit outcome via the authoritative execution layer. A document update failure after a financial commit requires receipt-based repair of service metadata, not reposting. Never infer that a rejected document transition implies reversal of an already committed journal. A financial reversal requires a new authorized accounting intent and Core validation.

## Calculation and read consistency

For each compatible currency and Book, derive closing movement balance from opening balance plus signed movements using the authoritative account sign convention. Trial balance compares exact debit and credit totals for a complete compatible scope; a filtered subset is not necessarily balanced. Reconciliation variance is control balance minus subsidiary total with the same sign convention. A tolerance changes classification only, not the exact variance. Temporal queries bind effective date and recording cutoff independently; a backdated entry recorded later must not appear in an earlier knowledge snapshot. Never add different currencies without authorized valuation evidence. Use Common Money and existing shared arithmetic, not a new numeric implementation.

## Implementation dependencies

Core owns invariant and receipt semantics; adapter owns commit, isolation and CAS; Services owns evidence retrieval and service orchestration. If a required target interface is absent, record a blocked integration and fail closed for authoritative operations. Preserve existing APIs via explicit compatibility adapters only where they cannot bypass these rules.
# Feature traceability and qualification

All original Ledger Services sections 1–58 remain intact under the normative amendment. This matrix is section-level traceability, not proof of implementation equivalence.

| Services sections | Preserved capability | Acceptance evidence required |
|---|---|---|
| 1–9 | Existing architecture, inventory, context and expanded tree | Approved dependency graph and scoped context tests |
| 10–12 | Account resolution, references, templates, suggestions, validation delegation | Ambiguous roles, historical assignment, >2000 accounts, exact Core validation |
| 13–17 | Journal, general ledger, balances, trial balance, subsidiary reads | Stable pagination, exact totals, filtered scope and currency tests |
| 18–19 | Control and general reconciliation | Missing evidence, exact variance, policy tolerance, matching and resolution audit |
| 20–22 | Integrity, history, time machine | Tamper/truncation, checkpoint absence, backdated recording cutoff |
| 23–26 | Document lifecycle, transaction tracing, corrections, evidence | CAS race, approval revision mismatch, receipt mismatch, reversal multiplicity |
| 27–30 | Projections, views, query engine, snapshots | Watermark lag, continuation, resource exhaustion, snapshot mismatch |
| 31–36 | Independent verification, diagnostics, recovery, portability, offline/distributed | Trusted anchor, incomplete restore, provisional status, cross-node divergence |
| 37–43 | Security, resources, performance, migration, observability, money, concurrency | Cross-book denial, exact decimal round trip, stale state, legacy API regression |
| 44–45 | Accounting and wider platform integration | Domain ownership, evidence ingestion, audit, entitlement and payment independence |
| 46–58 | APIs, invariants, tests, benchmarks, examples, dependency architecture, documentation and readiness | API compatibility, boundary gate, executable CI and independent review |

## Qualification cases

1. Financial commit succeeds but lifecycle update fails: recover metadata using the original receipt; no second posting.
2. Same operation identity with different payload: conflict; no new financial effects.
3. A document changes after approval: invalidate the old approval binding.
4. A complete chain lacks an independently trusted reference: report limited assurance, not full historical completeness.
5. Pagination interrupted before final page: return incomplete status and safe continuation, not an authoritative total.
6. Reconciliation tolerance accepts a nonzero difference: retain exact difference and policy version.
7. Historical query before recording time excludes later-recorded backdated movements.
8. Offline provisional history is never represented as globally committed without authority evidence.
9. A filtered trial balance is not asserted to satisfy whole-Book balance.
10. Core target API missing: mark blocked, do not recreate the algorithm in Services.

All cases are proposed tests; none are claimed executed. Original per-file inventory remains preserved, but individual file-level implementation conformance is pending.


# Directory ownership reconciliation — revision 3

Pinned commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Evidence: Ledger Core §5 and Ledger Services §6, retrieved from the repository. All 34 proposed service directories are retained. The following rules are normative for their implementation; names in the core column refer to the proposed design, not necessarily implemented Rust modules.

| Ledger Services `src/` directory | Related Ledger Core design modules | Service boundary |
|---|---|---|
| foundation | foundation, model | Service request/result envelopes; import financial primitives and errors rather than redefine them. |
| context | security_contracts, posting/context.rs | Bind trusted Book, actor and snapshot evidence; no authentication or policy engine. |
| account_resolution | accounting_constraints, model | Resolve configured account roles using complete indexed evidence; core validates posting eligibility. |
| account_reference | model, dimensions | Read account metadata and historical references; no competing financial identifiers. |
| principles | invariants, validation, monetary | Reference explanations and templates only; delegate authoritative validation and arithmetic. |
| journal_read | journal, persistence_contracts | Retrieve committed records and completeness evidence; use core record semantics. |
| ledger_read | journal, balance_integrity | Read and group committed movements at a declared snapshot; no posting. |
| balances | balance_integrity, monetary | Aggregate exact amounts using shared arithmetic; core checks balance evidence. |
| trial_balance | balance_integrity, invariants | Construct complete trial balance from compatible snapshots; delegate invariant checks. |
| subsidiary_ledgers | reconciliation_contracts | Read subsidiary evidence from owning domains; no duplicate subsidiary transaction engine. |
| reconciliation | reconciliation_contracts | Coordinate matching, discrepancy lifecycle and evidence; core verifies mathematical facts. |
| control_accounts | reconciliation_contracts | Resolve configured control relationships and compare complete evidence; no hardcoded tolerance for posting. |
| financial_integrity | integrity, verification | Fetch authoritative inputs and invoke core verification; no independent hash or invariant implementation. |
| history | journal, temporal, persistence_contracts | Read immutable history and identify missing evidence; never rewrite posted records. |
| temporal | temporal | Coordinate effective-time and recording-time queries; core defines temporal semantics. |
| lifecycle | transaction, posting | Own document workflow transitions only; posted status requires bound committed receipt. |
| transaction_trace | transaction, posting, journal | Traverse evidence links and report completeness; core owns operation identity and effect semantics. |
| corrections | corrections | Inspect correction chains; core validates exact reversals; domains decide corrections. |
| financial_evidence | integrity, security_contracts | Collect and present evidence; do not mint trusted proof or authorization. |
| projections | persistence_contracts, balance_integrity | Inspect projection freshness and derived totals; never promote stale projection to authority. |
| ledger_views | journal, dimensions | Compose authorized views; no independent financial truth. |
| queries | persistence_contracts, resource_management | Coordinate pagination, filtering and exact aggregation; adapter executes storage queries. |
| snapshots | persistence_contracts, concurrency_contracts | Request and bind adapter snapshots; no MVCC implementation. |
| verification | verification, integrity | Orchestrate independent verification with trusted reference; core evaluates proof semantics. |
| financial_diagnostics | validation, diagnostics | Explain evidence-backed anomalies; distinguish diagnostic from authoritative outcomes. |
| recovery_verification | recovery_contracts | Inspect restored state and receipts; adapter performs recovery; core verifies financial consistency. |
| portability | interoperability, canonicalisation | Coordinate authorized import/export evidence; no alternative canonical encoding. |
| offline_verification | offline_contracts | Evaluate available evidence via core; synchronization owns transport and authority acquisition. |
| distributed_verification | distributed_contracts | Inspect cross-node evidence and finality; no consensus or distributed lock implementation. |
| security_context | security_contracts | Consume trusted authorization and scope evidence; no independent policy evaluation. |
| resource_management | resource_management | Enforce service budgets and continuation; never silently truncate authoritative results. |
| performance | performance | Measure service latency, throughput and completeness; no duplicate runtime scheduler. |
| compatibility | compatibility | Adapt legacy service interfaces with explicit migration and fail-closed authority boundaries. |
| diagnostics | diagnostics | Map core errors without losing provenance or precision; redact sensitive context. |

## Existing entry points

| File | Migration requirement |
|---|---|
| `lib.rs` | Preserve public exports or provide documented migration; forbid unsafe code. |
| `accounts.rs` | Delegate to account resolution and reference modules; replace fixed retrieval limits with complete indexed or paginated reads. |
| `control_account.rs` | Delegate to reconciliation and control accounts; invalid variance is an error, not zero. |
| `double_entry.rs` | Preserve reference services; delegate validation to core `validate_money_lines`; no second validator. |
| `integrity.rs` | Delegate to financial integrity and verification; caller-supplied totals are diagnostic only. |
| `state_machine.rs` | Delegate document lifecycle; enforce revision-aware atomic updates and trusted actor evidence. |
| `Cargo.toml` | Retain permitted dependencies; no reverse dependency from core. |

## Acceptance gates

Every proposed nested file must inherit its parent ownership rule, but individual file review remains required. Tests, benches and examples must demonstrate service behavior, not reimplement core algorithms. Before deleting or consolidating any file, record its public interfaces, requirements, calculations and replacement test coverage. No production qualification until repository boundary checks and executable integration tests pass.


# Nested-file reconciliation — batch 1

Pinned repository commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Inventory transcribed from the actual Ledger Services design trees. All entries are proposed design files, not claims of implemented Rust code.

Each module rule applies to every listed file. The file-specific duty below is a design allocation, not a verified implementation. `mod.rs` files expose controlled interfaces only.

## foundation
Reuse Common and Core types; service-only result envelopes and completeness evidence; never redefine Money or financial identity.

| Relative Rust file | Assigned duty |
|---|---|
| `foundation/mod.rs` | Controlled module exports; no independent engine. |
| `foundation/types.rs` | Types within the module boundary above; reuse authoritative types and preserve errors. |
| `foundation/identifiers.rs` | Identifiers within the module boundary above; reuse authoritative types and preserve errors. |
| `foundation/references.rs` | References within the module boundary above; reuse authoritative types and preserve errors. |
| `foundation/scope.rs` | Scope within the module boundary above; reuse authoritative types and preserve errors. |
| `foundation/versions.rs` | Versions within the module boundary above; reuse authoritative types and preserve errors. |
| `foundation/capabilities.rs` | Capabilities within the module boundary above; reuse authoritative types and preserve errors. |
| `foundation/errors.rs` | Errors within the module boundary above; reuse authoritative types and preserve errors. |
| `foundation/results.rs` | Results within the module boundary above; reuse authoritative types and preserve errors. |
| `foundation/completeness.rs` | Completeness within the module boundary above; reuse authoritative types and preserve errors. |
| `foundation/consistency.rs` | Consistency within the module boundary above; reuse authoritative types and preserve errors. |
| `foundation/provenance.rs` | Provenance within the module boundary above; reuse authoritative types and preserve errors. |
| `foundation/contracts.rs` | Contracts within the module boundary above; reuse authoritative types and preserve errors. |

## context
Bind trusted scope, policy, actor and snapshot evidence; validate context completeness, delegate financial validity to Core.

| Relative Rust file | Assigned duty |
|---|---|
| `context/mod.rs` | Controlled module exports; no independent engine. |
| `context/request.rs` | Request within the module boundary above; reuse authoritative types and preserve errors. |
| `context/book_context.rs` | Book context within the module boundary above; reuse authoritative types and preserve errors. |
| `context/organisation_context.rs` | Organisation context within the module boundary above; reuse authoritative types and preserve errors. |
| `context/caller_context.rs` | Caller context within the module boundary above; reuse authoritative types and preserve errors. |
| `context/financial_context.rs` | Financial context within the module boundary above; reuse authoritative types and preserve errors. |
| `context/currency_context.rs` | Currency context within the module boundary above; reuse authoritative types and preserve errors. |
| `context/temporal_context.rs` | Temporal context within the module boundary above; reuse authoritative types and preserve errors. |
| `context/policy_context.rs` | Policy context within the module boundary above; reuse authoritative types and preserve errors. |
| `context/snapshot_context.rs` | Snapshot context within the module boundary above; reuse authoritative types and preserve errors. |
| `context/consistency_context.rs` | Consistency context within the module boundary above; reuse authoritative types and preserve errors. |
| `context/execution_context.rs` | Execution context within the module boundary above; reuse authoritative types and preserve errors. |
| `context/evidence_context.rs` | Evidence context within the module boundary above; reuse authoritative types and preserve errors. |
| `context/validation.rs` | Validation within the module boundary above; reuse authoritative types and preserve errors. |

## account_resolution
Resolve authoritative account assignments using indexed or complete paginated reads; preserve ambiguity and historical effective dates; no invented accounts.

| Relative Rust file | Assigned duty |
|---|---|
| `account_resolution/mod.rs` | Controlled module exports; no independent engine. |
| `account_resolution/request.rs` | Request within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/resolver.rs` | Resolver within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/result.rs` | Result within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/purpose.rs` | Purpose within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/purpose_reference.rs` | Purpose reference within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/role_reference.rs` | Role reference within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/resolution_policy.rs` | Resolution policy within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/candidates.rs` | Candidates within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/eligibility.rs` | Eligibility within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/ambiguity.rs` | Ambiguity within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/missing_account.rs` | Missing account within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/inactive_account.rs` | Inactive account within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/historical_resolution.rs` | Historical resolution within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/resolution_evidence.rs` | Resolution evidence within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/batch_resolution.rs` | Batch resolution within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/lookup/mod.rs` | Controlled module exports; no independent engine. |
| `account_resolution/lookup/by_identifier.rs` | By identifier within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/lookup/by_purpose.rs` | By purpose within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/lookup/by_role.rs` | By role within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/lookup/by_reference.rs` | By reference within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/lookup/paginated.rs` | Paginated within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/compatibility/mod.rs` | Controlled module exports; no independent engine. |
| `account_resolution/compatibility/legacy_name_lookup.rs` | Legacy name lookup within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/compatibility/legacy_role_mapping.rs` | Legacy role mapping within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/compatibility/migration_evidence.rs` | Migration evidence within the module boundary above; reuse authoritative types and preserve errors. |
| `account_resolution/compatibility/deprecation.rs` | Deprecation within the module boundary above; reuse authoritative types and preserve errors. |

## account_reference
Expose authoritative account metadata; reuse shared classifications and normal-side semantics; no posting rules.

| Relative Rust file | Assigned duty |
|---|---|
| `account_reference/mod.rs` | Controlled module exports; no independent engine. |
| `account_reference/descriptor.rs` | Descriptor within the module boundary above; reuse authoritative types and preserve errors. |
| `account_reference/classification.rs` | Classification within the module boundary above; reuse authoritative types and preserve errors. |
| `account_reference/normal_balance.rs` | Normal balance within the module boundary above; reuse authoritative types and preserve errors. |
| `account_reference/hierarchy_reference.rs` | Hierarchy reference within the module boundary above; reuse authoritative types and preserve errors. |
| `account_reference/parent_reference.rs` | Parent reference within the module boundary above; reuse authoritative types and preserve errors. |
| `account_reference/control_reference.rs` | Control reference within the module boundary above; reuse authoritative types and preserve errors. |
| `account_reference/subsidiary_reference.rs` | Subsidiary reference within the module boundary above; reuse authoritative types and preserve errors. |
| `account_reference/status.rs` | Status within the module boundary above; reuse authoritative types and preserve errors. |
| `account_reference/effective_assignment.rs` | Effective assignment within the module boundary above; reuse authoritative types and preserve errors. |
| `account_reference/historical_descriptor.rs` | Historical descriptor within the module boundary above; reuse authoritative types and preserve errors. |
| `account_reference/reference_validation.rs` | Reference validation within the module boundary above; reuse authoritative types and preserve errors. |
| `account_reference/lookup.rs` | Lookup within the module boundary above; reuse authoritative types and preserve errors. |

## principles
Reference and advisory output only; delegate authoritative journal validation to Core; templates never confer posting approval.

| Relative Rust file | Assigned duty |
|---|---|
| `principles/mod.rs` | Controlled module exports; no independent engine. |
| `principles/catalogue.rs` | Catalogue within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/account_types.rs` | Account types within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/normal_balance.rs` | Normal balance within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/accounting_equation.rs` | Accounting equation within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/account_rules.rs` | Account rules within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/reference_examples.rs` | Reference examples within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/validation_service.rs` | Validation service within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/validation_response.rs` | Validation response within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/templates/mod.rs` | Controlled module exports; no independent engine. |
| `principles/templates/reference.rs` | Reference within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/templates/catalogue.rs` | Catalogue within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/templates/version.rs` | Version within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/templates/parameters.rs` | Parameters within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/templates/rendering.rs` | Rendering within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/templates/validation.rs` | Validation within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/suggestions/mod.rs` | Controlled module exports; no independent engine. |
| `principles/suggestions/request.rs` | Request within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/suggestions/result.rs` | Result within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/suggestions/candidate.rs` | Candidate within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/suggestions/ambiguity.rs` | Ambiguity within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/suggestions/explanation.rs` | Explanation within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/compatibility/mod.rs` | Controlled module exports; no independent engine. |
| `principles/compatibility/legacy_account_types.rs` | Legacy account types within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/compatibility/legacy_templates.rs` | Legacy templates within the module boundary above; reuse authoritative types and preserve errors. |
| `principles/compatibility/legacy_responses.rs` | Legacy responses within the module boundary above; reuse authoritative types and preserve errors. |

## journal_read
Read committed scoped records with stable snapshot and completeness evidence; delegate canonical structure and financial verification to Core.

| Relative Rust file | Assigned duty |
|---|---|
| `journal_read/mod.rs` | Controlled module exports; no independent engine. |
| `journal_read/request.rs` | Request within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/descriptor.rs` | Descriptor within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/journal_reader.rs` | Journal reader within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/line_reader.rs` | Line reader within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/journal_detail.rs` | Journal detail within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/journal_summary.rs` | Journal summary within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/journal_reference.rs` | Journal reference within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/source_reference.rs` | Source reference within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/filters.rs` | Filters within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/ordering.rs` | Ordering within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/pagination.rs` | Pagination within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/streaming.rs` | Streaming within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/completeness.rs` | Completeness within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/readers/mod.rs` | Controlled module exports; no independent engine. |
| `journal_read/readers/by_identifier.rs` | By identifier within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/readers/by_transaction.rs` | By transaction within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/readers/by_account.rs` | By account within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/readers/by_source.rs` | By source within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/readers/by_period.rs` | By period within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/readers/by_effective_date.rs` | By effective date within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/readers/by_recording_time.rs` | By recording time within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/verification/mod.rs` | Controlled module exports; no independent engine. |
| `journal_read/verification/scope.rs` | Scope within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/verification/structure.rs` | Structure within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/verification/completeness.rs` | Completeness within the module boundary above; reuse authoritative types and preserve errors. |
| `journal_read/verification/evidence.rs` | Evidence within the module boundary above; reuse authoritative types and preserve errors. |

## ledger_read
Read ledger movements in stable order; use exact arithmetic and explicit opening position; never infer completeness from page size.

| Relative Rust file | Assigned duty |
|---|---|
| `ledger_read/mod.rs` | Controlled module exports; no independent engine. |
| `ledger_read/ledger_reference.rs` | Ledger reference within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/request.rs` | Request within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/reader.rs` | Reader within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/account_ledger.rs` | Account ledger within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/general_ledger.rs` | General ledger within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/ledger_entry.rs` | Ledger entry within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/ledger_window.rs` | Ledger window within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/opening_position.rs` | Opening position within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/closing_position.rs` | Closing position within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/movements.rs` | Movements within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/running_position.rs` | Running position within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/filters.rs` | Filters within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/ordering.rs` | Ordering within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/pagination.rs` | Pagination within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/streaming.rs` | Streaming within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/historical_reader.rs` | Historical reader within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/consistency.rs` | Consistency within the module boundary above; reuse authoritative types and preserve errors. |
| `ledger_read/completeness.rs` | Completeness within the module boundary above; reuse authoritative types and preserve errors. |

## balances
Aggregate exact committed movements by compatible currency, scope and snapshot; Core owns balance integrity; projections remain derived.

| Relative Rust file | Assigned duty |
|---|---|
| `balances/mod.rs` | Controlled module exports; no independent engine. |
| `balances/request.rs` | Request within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/balance_reader.rs` | Balance reader within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/balance_result.rs` | Balance result within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/balance_basis.rs` | Balance basis within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/opening_balance.rs` | Opening balance within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/closing_balance.rs` | Closing balance within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/running_balance.rs` | Running balance within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/debit_total.rs` | Debit total within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/credit_total.rs` | Credit total within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/net_movement.rs` | Net movement within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/normal_balance.rs` | Normal balance within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/historical_balance.rs` | Historical balance within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/currency_balance.rs` | Currency balance within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/dimension_balance.rs` | Dimension balance within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/account_group_balance.rs` | Account group balance within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/batch_balances.rs` | Batch balances within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/snapshot_binding.rs` | Snapshot binding within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/derived_balance.rs` | Derived balance within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/discrepancy.rs` | Discrepancy within the module boundary above; reuse authoritative types and preserve errors. |
| `balances/verification.rs` | Verification within the module boundary above; reuse authoritative types and preserve errors. |

## trial_balance
Build exact debit and credit totals from complete compatible records; adjustments must be committed or explicitly hypothetical; delegate invariant verification.

| Relative Rust file | Assigned duty |
|---|---|
| `trial_balance/mod.rs` | Controlled module exports; no independent engine. |
| `trial_balance/request.rs` | Request within the module boundary above; reuse authoritative types and preserve errors. |
| `trial_balance/result.rs` | Result within the module boundary above; reuse authoritative types and preserve errors. |
| `trial_balance/builder.rs` | Builder within the module boundary above; reuse authoritative types and preserve errors. |
| `trial_balance/account_rows.rs` | Account rows within the module boundary above; reuse authoritative types and preserve errors. |
| `trial_balance/opening_trial_balance.rs` | Opening trial balance within the module boundary above; reuse authoritative types and preserve errors. |
| `trial_balance/movement_trial_balance.rs` | Movement trial balance within the module boundary above; reuse authoritative types and preserve errors. |
| `trial_balance/closing_trial_balance.rs` | Closing trial balance within the module boundary above; reuse authoritative types and preserve errors. |
| `trial_balance/adjusted_trial_balance.rs` | Adjusted trial balance within the module boundary above; reuse authoritative types and preserve errors. |
| `trial_balance/historical_trial_balance.rs` | Historical trial balance within the module boundary above; reuse authoritative types and preserve errors. |
| `trial_balance/dimension_trial_balance.rs` | Dimension trial balance within the module boundary above; reuse authoritative types and preserve errors. |
| `trial_balance/completeness.rs` | Completeness within the module boundary above; reuse authoritative types and preserve errors. |
| `trial_balance/discrepancy.rs` | Discrepancy within the module boundary above; reuse authoritative types and preserve errors. |
| `trial_balance/snapshot_binding.rs` | Snapshot binding within the module boundary above; reuse authoritative types and preserve errors. |
| `trial_balance/verification.rs` | Verification within the module boundary above; reuse authoritative types and preserve errors. |

## Acceptance gates
- No authoritative validation implementation outside Core; no float conversion or silent zero substitution.
- Compare duplicate normal_balance interfaces in account_reference, principles and balances: one authoritative classification mapping, distinct reference and presentation adapters only.
- Share cursor/snapshot mechanics between journal_read and ledger_read rather than fork pagination semantics.
- Test ambiguous accounts, historical assignment changes, cross-Book requests, incomplete streams, mixed currencies and stale snapshots.
- Remaining 25 module directories and individual calculations require further review.


# Nested-file reconciliation — batch 2

Pinned commit `77fab4aae4704665ce848f2b9cacdaf500b8b285`; Ledger Services sections 17–25. Proposed files, not existing implementations. Core module names refer to its target design, not guaranteed available APIs.

## `subsidiary_ledgers/` — section 17
Core boundary: `reconciliation_contracts, balance_integrity`. Read domain-owned subsidiary evidence at the same Book, currency, cutoff and snapshot as control totals; never manufacture missing source records.

| Proposed file | Service allocation |
|---|---|
| `subsidiary_ledgers/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `subsidiary_ledgers/reference.rs` | Service-level reference for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. |
| `subsidiary_ledgers/relationship.rs` | Service-level relationship for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. |
| `subsidiary_ledgers/reader.rs` | Service-level reader for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. |
| `subsidiary_ledgers/movements.rs` | Service-level movements for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. |
| `subsidiary_ledgers/balances.rs` | Produce balances from exact scoped Money evidence; reject incompatible currencies or incomplete inputs. |
| `subsidiary_ledgers/control_relationship.rs` | Service-level control relationship for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. |
| `subsidiary_ledgers/completeness.rs` | Service-level completeness for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. |
| `subsidiary_ledgers/snapshot_binding.rs` | Service-level snapshot binding for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. |
| `subsidiary_ledgers/discrepancy.rs` | Service-level discrepancy for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. |
| `subsidiary_ledgers/views/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `subsidiary_ledgers/views/entity_view.rs` | Service-level entity view for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. |
| `subsidiary_ledgers/views/account_view.rs` | Service-level account view for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. |
| `subsidiary_ledgers/views/transaction_view.rs` | Service-level transaction view for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. |
| `subsidiary_ledgers/views/dimension_view.rs` | Service-level dimension view for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. |
| `subsidiary_ledgers/verification/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `subsidiary_ledgers/verification/relationship.rs` | Coordinate relationship evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `subsidiary_ledgers/verification/scope.rs` | Coordinate scope evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `subsidiary_ledgers/verification/balance.rs` | Coordinate balance evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `subsidiary_ledgers/verification/completeness.rs` | Coordinate completeness evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |

## `control_accounts/` — section 18
Core boundary: `reconciliation_contracts, monetary`. Compute signed actual minus expected with exact Money; retain absolute variance and nonzero tolerance results; configuration and correction approval remain external.

| Proposed file | Service allocation |
|---|---|
| `control_accounts/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `control_accounts/reference.rs` | Service-level reference for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/descriptor.rs` | Service-level descriptor for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/relationship.rs` | Service-level relationship for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/relationship_version.rs` | Service-level relationship version for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/relationship_reader.rs` | Service-level relationship reader for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/control_balance.rs` | Produce control balance from exact scoped Money evidence; reject incompatible currencies or incomplete inputs. |
| `control_accounts/subsidiary_balance.rs` | Produce subsidiary balance from exact scoped Money evidence; reject incompatible currencies or incomplete inputs. |
| `control_accounts/expected_balance.rs` | Produce expected balance from exact scoped Money evidence; reject incompatible currencies or incomplete inputs. |
| `control_accounts/actual_balance.rs` | Produce actual balance from exact scoped Money evidence; reject incompatible currencies or incomplete inputs. |
| `control_accounts/variance.rs` | Produce variance from exact scoped Money evidence; reject incompatible currencies or incomplete inputs. |
| `control_accounts/reconciliation_policy.rs` | Service-level reconciliation policy for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/reconciliation_result.rs` | Service-level reconciliation result for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/classifications/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `control_accounts/classifications/control_type.rs` | Service-level control type for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/classifications/error_type.rs` | Service-level error type for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/classifications/severity.rs` | Service-level severity for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/classifications/catalogue.rs` | Service-level catalogue for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/errors/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `control_accounts/errors/record.rs` | Service-level record for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/errors/reader.rs` | Service-level reader for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/errors/registration.rs` | Service-level registration for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/errors/assignment.rs` | Service-level assignment for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/errors/resolution.rs` | Service-level resolution for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/errors/write_off_reference.rs` | Service-level write off reference for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/errors/history.rs` | Service-level history for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/reports/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `control_accounts/reports/report.rs` | Service-level report for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/reports/builder.rs` | Service-level builder for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/reports/snapshot.rs` | Service-level snapshot for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/reports/summary.rs` | Service-level summary for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/reports/reader.rs` | Service-level reader for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/reports/completeness.rs` | Service-level completeness for control accounts; use the module boundary above and shared context/evidence contracts. |
| `control_accounts/verification/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `control_accounts/verification/relationship.rs` | Coordinate relationship evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `control_accounts/verification/balance.rs` | Coordinate balance evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `control_accounts/verification/evidence.rs` | Coordinate evidence evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `control_accounts/verification/result.rs` | Coordinate result evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |

## `reconciliation/` — section 19
Core boundary: `reconciliation_contracts, transaction`. Match scoped evidence without double consumption; preserve ambiguity and unmatched records; never post corrections automatically.

| Proposed file | Service allocation |
|---|---|
| `reconciliation/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `reconciliation/request.rs` | Service-level request for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/context.rs` | Service-level context for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/result.rs` | Service-level result for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/session.rs` | Service-level session for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/reconciliation_reference.rs` | Service-level reconciliation reference for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/evidence.rs` | Service-level evidence for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/variance.rs` | Produce variance from exact scoped Money evidence; reject incompatible currencies or incomplete inputs. |
| `reconciliation/tolerance_policy.rs` | Service-level tolerance policy for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/completeness.rs` | Service-level completeness for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/consistency.rs` | Service-level consistency for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/matching/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `reconciliation/matching/reference_match.rs` | Service-level reference match for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/matching/exact_amount_match.rs` | Service-level exact amount match for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/matching/identity_match.rs` | Service-level identity match for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/matching/date_constraints.rs` | Service-level date constraints for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/matching/candidate.rs` | Service-level candidate for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/matching/ambiguity.rs` | Service-level ambiguity for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/matching/unmatched.rs` | Service-level unmatched for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/discrepancies/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `reconciliation/discrepancies/missing_record.rs` | Service-level missing record for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/discrepancies/duplicate_record.rs` | Service-level duplicate record for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/discrepancies/amount_mismatch.rs` | Service-level amount mismatch for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/discrepancies/currency_mismatch.rs` | Service-level currency mismatch for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/discrepancies/classification_mismatch.rs` | Service-level classification mismatch for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/discrepancies/timing_difference.rs` | Service-level timing difference for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/discrepancies/scope_mismatch.rs` | Service-level scope mismatch for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/sessions/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `reconciliation/sessions/initiation.rs` | Service-level initiation for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/sessions/progress.rs` | Service-level progress for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/sessions/checkpoint.rs` | Service-level checkpoint for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/sessions/completion.rs` | Service-level completion for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/sessions/history.rs` | Service-level history for reconciliation; use the module boundary above and shared context/evidence contracts. |
| `reconciliation/verification/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `reconciliation/verification/matching.rs` | Coordinate matching evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `reconciliation/verification/evidence.rs` | Coordinate evidence evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `reconciliation/verification/completeness.rs` | Coordinate completeness evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `reconciliation/verification/result.rs` | Coordinate result evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |

## `financial_integrity/` — section 20
Core boundary: `invariants, integrity, verification, persistence_contracts`. Retrieve authoritative evidence and delegate financial predicates to Core; distinguish diagnostic, incomplete, failed and independently verified outcomes.

| Proposed file | Service allocation |
|---|---|
| `financial_integrity/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `financial_integrity/request.rs` | Service-level request for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/context.rs` | Service-level context for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/result.rs` | Service-level result for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/engine.rs` | Service-level engine for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/check_reference.rs` | Service-level check reference for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/check_catalogue.rs` | Service-level check catalogue for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/check_scope.rs` | Service-level check scope for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/check_status.rs` | Service-level check status for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/evidence.rs` | Service-level evidence for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/assurance.rs` | Service-level assurance for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/completeness.rs` | Service-level completeness for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/checks/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `financial_integrity/checks/journal_balance.rs` | Acquire scoped evidence for journal balance; invoke authoritative predicate and report coverage. |
| `financial_integrity/checks/trial_balance.rs` | Acquire scoped evidence for trial balance; invoke authoritative predicate and report coverage. |
| `financial_integrity/checks/account_balance.rs` | Acquire scoped evidence for account balance; invoke authoritative predicate and report coverage. |
| `financial_integrity/checks/journal_structure.rs` | Acquire scoped evidence for journal structure; invoke authoritative predicate and report coverage. |
| `financial_integrity/checks/hash_integrity.rs` | Acquire scoped evidence for hash integrity; invoke authoritative predicate and report coverage. |
| `financial_integrity/checks/history_continuity.rs` | Acquire scoped evidence for history continuity; invoke authoritative predicate and report coverage. |
| `financial_integrity/checks/record_completeness.rs` | Acquire scoped evidence for record completeness; invoke authoritative predicate and report coverage. |
| `financial_integrity/checks/duplicate_identity.rs` | Acquire scoped evidence for duplicate identity; invoke authoritative predicate and report coverage. |
| `financial_integrity/checks/reference_integrity.rs` | Acquire scoped evidence for reference integrity; invoke authoritative predicate and report coverage. |
| `financial_integrity/checks/correction_integrity.rs` | Acquire scoped evidence for correction integrity; invoke authoritative predicate and report coverage. |
| `financial_integrity/checks/currency_integrity.rs` | Acquire scoped evidence for currency integrity; invoke authoritative predicate and report coverage. |
| `financial_integrity/checks/scope_integrity.rs` | Acquire scoped evidence for scope integrity; invoke authoritative predicate and report coverage. |
| `financial_integrity/checks/period_integrity.rs` | Acquire scoped evidence for period integrity; invoke authoritative predicate and report coverage. |
| `financial_integrity/checks/projection_integrity.rs` | Acquire scoped evidence for projection integrity; invoke authoritative predicate and report coverage. |
| `financial_integrity/execution/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `financial_integrity/execution/plan.rs` | Service-level plan for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/execution/runner.rs` | Service-level runner for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/execution/batch.rs` | Service-level batch for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/execution/incremental.rs` | Service-level incremental for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/execution/checkpoint.rs` | Service-level checkpoint for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/execution/progress.rs` | Service-level progress for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/execution/cancellation.rs` | Service-level cancellation for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/findings/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `financial_integrity/findings/finding.rs` | Service-level finding for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/findings/classification.rs` | Service-level classification for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/findings/severity.rs` | Service-level severity for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/findings/affected_records.rs` | Service-level affected records for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/findings/evidence.rs` | Service-level evidence for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/findings/remediation_reference.rs` | Service-level remediation reference for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/reports/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `financial_integrity/reports/report.rs` | Service-level report for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/reports/summary.rs` | Service-level summary for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/reports/coverage.rs` | Service-level coverage for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/reports/limitations.rs` | Service-level limitations for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/reports/historical_report.rs` | Service-level historical report for financial integrity; use the module boundary above and shared context/evidence contracts. |
| `financial_integrity/reports/reader.rs` | Service-level reader for financial integrity; use the module boundary above and shared context/evidence contracts. |

## `history/` — section 21
Core boundary: `integrity, temporal, persistence_contracts`. Read immutable history with stable ordering and coverage; use Core continuity checks and database snapshots, never rewrite committed history.

| Proposed file | Service allocation |
|---|---|
| `history/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `history/history_reference.rs` | Service-level history reference for history; use the module boundary above and shared context/evidence contracts. |
| `history/request.rs` | Service-level request for history; use the module boundary above and shared context/evidence contracts. |
| `history/reader.rs` | Service-level reader for history; use the module boundary above and shared context/evidence contracts. |
| `history/entry_history.rs` | Service-level entry history for history; use the module boundary above and shared context/evidence contracts. |
| `history/account_history.rs` | Service-level account history for history; use the module boundary above and shared context/evidence contracts. |
| `history/transaction_history.rs` | Service-level transaction history for history; use the module boundary above and shared context/evidence contracts. |
| `history/correction_history.rs` | Service-level correction history for history; use the module boundary above and shared context/evidence contracts. |
| `history/lifecycle_history.rs` | Service-level lifecycle history for history; use the module boundary above and shared context/evidence contracts. |
| `history/source_history.rs` | Service-level source history for history; use the module boundary above and shared context/evidence contracts. |
| `history/historical_metadata.rs` | Service-level historical metadata for history; use the module boundary above and shared context/evidence contracts. |
| `history/sequence.rs` | Service-level sequence for history; use the module boundary above and shared context/evidence contracts. |
| `history/ordering.rs` | Service-level ordering for history; use the module boundary above and shared context/evidence contracts. |
| `history/history_segment.rs` | Service-level history segment for history; use the module boundary above and shared context/evidence contracts. |
| `history/continuity.rs` | Service-level continuity for history; use the module boundary above and shared context/evidence contracts. |
| `history/pagination.rs` | Service-level pagination for history; use the module boundary above and shared context/evidence contracts. |
| `history/streaming.rs` | Service-level streaming for history; use the module boundary above and shared context/evidence contracts. |
| `history/completeness.rs` | Service-level completeness for history; use the module boundary above and shared context/evidence contracts. |
| `history/verification.rs` | Coordinate verification evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |

## `temporal/` — section 22
Core boundary: `temporal, persistence_contracts`. Bind effective and recorded cutoffs independently; retain original policy, classification and currency references; use database temporal reads and Core semantics.

| Proposed file | Service allocation |
|---|---|
| `temporal/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `temporal/request.rs` | Service-level request for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/effective_time.rs` | Service-level effective time for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/recorded_time.rs` | Service-level recorded time for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/transaction_time.rs` | Service-level transaction time for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/approval_time.rs` | Service-level approval time for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/synchronisation_time.rs` | Service-level synchronisation time for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/financial_window.rs` | Service-level financial window for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/historical_position.rs` | Service-level historical position for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/historical_policy.rs` | Service-level historical policy for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/historical_classification.rs` | Service-level historical classification for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/historical_currency.rs` | Service-level historical currency for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/bitemporal/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `temporal/bitemporal/query.rs` | Service-level query for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/bitemporal/effective_view.rs` | Service-level effective view for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/bitemporal/recorded_view.rs` | Service-level recorded view for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/bitemporal/as_known_at.rs` | Service-level as known at for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/bitemporal/as_effective_at.rs` | Service-level as effective at for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/bitemporal/subsequent_adjustments.rs` | Service-level subsequent adjustments for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/bitemporal/comparison.rs` | Service-level comparison for temporal; use the module boundary above and shared context/evidence contracts. |
| `temporal/verification/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `temporal/verification/temporal_scope.rs` | Coordinate temporal scope evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `temporal/verification/historical_completeness.rs` | Coordinate historical completeness evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `temporal/verification/evidence.rs` | Coordinate evidence evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |

## `lifecycle/` — section 23
Core boundary: `transaction, posting, concurrency_contracts`. Manage document states only; require trusted actor and revision-bound approval; database CAS and immutable transition evidence; posted only after verified committed receipt.

| Proposed file | Service allocation |
|---|---|
| `lifecycle/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `lifecycle/document_reference.rs` | Service-level document reference for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/document_revision.rs` | Service-level document revision for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/state.rs` | Service-level state for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/state_reference.rs` | Service-level state reference for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/state_catalogue.rs` | Service-level state catalogue for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/lifecycle_policy.rs` | Service-level lifecycle policy for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/lifecycle_version.rs` | Service-level lifecycle version for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/transition.rs` | Service-level transition for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/transition_request.rs` | Service-level transition request for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/transition_result.rs` | Service-level transition result for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/transition_context.rs` | Service-level transition context for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/preconditions.rs` | Service-level preconditions for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/postconditions.rs` | Service-level postconditions for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/actor_evidence.rs` | Service-level actor evidence for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/revision_binding.rs` | Service-level revision binding for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/idempotency.rs` | Service-level idempotency for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/concurrency.rs` | Service-level concurrency for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/posting_receipt.rs` | Service-level posting receipt for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/history/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `lifecycle/history/event.rs` | Service-level event for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/history/reader.rs` | Service-level reader for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/history/ordering.rs` | Service-level ordering for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/history/evidence.rs` | Service-level evidence for lifecycle; use the module boundary above and shared context/evidence contracts. |
| `lifecycle/history/verification.rs` | Coordinate verification evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `lifecycle/transitions/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `lifecycle/transitions/create_draft.rs` | Coordinate create draft document transition under revision CAS, policy and trusted actor evidence; never commit financial effects directly. |
| `lifecycle/transitions/submit.rs` | Coordinate submit document transition under revision CAS, policy and trusted actor evidence; never commit financial effects directly. |
| `lifecycle/transitions/return_for_revision.rs` | Coordinate return for revision document transition under revision CAS, policy and trusted actor evidence; never commit financial effects directly. |
| `lifecycle/transitions/approve.rs` | Coordinate approve document transition under revision CAS, policy and trusted actor evidence; never commit financial effects directly. |
| `lifecycle/transitions/cancel.rs` | Coordinate cancel document transition under revision CAS, policy and trusted actor evidence; never commit financial effects directly. |
| `lifecycle/transitions/confirm_posting.rs` | Coordinate confirm posting document transition under revision CAS, policy and trusted actor evidence; never commit financial effects directly. |
| `lifecycle/transitions/archive.rs` | Coordinate archive document transition under revision CAS, policy and trusted actor evidence; never commit financial effects directly. |
| `lifecycle/verification/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `lifecycle/verification/allowed_transition.rs` | Coordinate allowed transition evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `lifecycle/verification/revision.rs` | Coordinate revision evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `lifecycle/verification/actor.rs` | Coordinate actor evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `lifecycle/verification/approval.rs` | Coordinate approval evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `lifecycle/verification/posting.rs` | Coordinate posting evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |
| `lifecycle/verification/history.rs` | Coordinate history evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |

## `transaction_trace/` — section 24
Core boundary: `transaction, posting, integrity`. Traverse authorised provenance edges bidirectionally; bind to snapshot and scope; distinguish inaccessible from missing evidence without leaking cross-Book data.

| Proposed file | Service allocation |
|---|---|
| `transaction_trace/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `transaction_trace/request.rs` | Service-level request for transaction trace; use the module boundary above and shared context/evidence contracts. |
| `transaction_trace/transaction_reference.rs` | Service-level transaction reference for transaction trace; use the module boundary above and shared context/evidence contracts. |
| `transaction_trace/source_reference.rs` | Service-level source reference for transaction trace; use the module boundary above and shared context/evidence contracts. |
| `transaction_trace/journal_reference.rs` | Service-level journal reference for transaction trace; use the module boundary above and shared context/evidence contracts. |
| `transaction_trace/trace_reader.rs` | Service-level trace reader for transaction trace; use the module boundary above and shared context/evidence contracts. |
| `transaction_trace/trace_graph.rs` | Service-level trace graph for transaction trace; use the module boundary above and shared context/evidence contracts. |
| `transaction_trace/financial_effects.rs` | Service-level financial effects for transaction trace; use the module boundary above and shared context/evidence contracts. |
| `transaction_trace/source_documents.rs` | Service-level source documents for transaction trace; use the module boundary above and shared context/evidence contracts. |
| `transaction_trace/approval_references.rs` | Service-level approval references for transaction trace; use the module boundary above and shared context/evidence contracts. |
| `transaction_trace/related_transactions.rs` | Service-level related transactions for transaction trace; use the module boundary above and shared context/evidence contracts. |
| `transaction_trace/correction_links.rs` | Service-level correction links for transaction trace; use the module boundary above and shared context/evidence contracts. |
| `transaction_trace/settlement_links.rs` | Service-level settlement links for transaction trace; use the module boundary above and shared context/evidence contracts. |
| `transaction_trace/lifecycle_links.rs` | Service-level lifecycle links for transaction trace; use the module boundary above and shared context/evidence contracts. |
| `transaction_trace/integrity_links.rs` | Service-level integrity links for transaction trace; use the module boundary above and shared context/evidence contracts. |
| `transaction_trace/cross_book_references.rs` | Service-level cross book references for transaction trace; use the module boundary above and shared context/evidence contracts. |
| `transaction_trace/completeness.rs` | Service-level completeness for transaction trace; use the module boundary above and shared context/evidence contracts. |
| `transaction_trace/verification.rs` | Coordinate verification evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |

## `corrections/` — section 25
Core boundary: `corrections, balance_integrity, temporal`. Inspect committed correction chains; delegate reversal validation to Core; aggregate exact signed effects without double counting; accounting owns correction decisions.

| Proposed file | Service allocation |
|---|---|
| `corrections/mod.rs` | Expose only the module’s approved service interfaces; no duplicate implementation. |
| `corrections/correction_reference.rs` | Service-level correction reference for corrections; use the module boundary above and shared context/evidence contracts. |
| `corrections/reader.rs` | Service-level reader for corrections; use the module boundary above and shared context/evidence contracts. |
| `corrections/original_journal.rs` | Service-level original journal for corrections; use the module boundary above and shared context/evidence contracts. |
| `corrections/reversal_journal.rs` | Service-level reversal journal for corrections; use the module boundary above and shared context/evidence contracts. |
| `corrections/adjustment_journal.rs` | Service-level adjustment journal for corrections; use the module boundary above and shared context/evidence contracts. |
| `corrections/reclassification_journal.rs` | Service-level reclassification journal for corrections; use the module boundary above and shared context/evidence contracts. |
| `corrections/correction_chain.rs` | Service-level correction chain for corrections; use the module boundary above and shared context/evidence contracts. |
| `corrections/cumulative_effect.rs` | Produce cumulative effect from exact scoped Money evidence; reject incompatible currencies or incomplete inputs. |
| `corrections/remaining_effect.rs` | Produce remaining effect from exact scoped Money evidence; reject incompatible currencies or incomplete inputs. |
| `corrections/historical_impact.rs` | Service-level historical impact for corrections; use the module boundary above and shared context/evidence contracts. |
| `corrections/policy_reference.rs` | Service-level policy reference for corrections; use the module boundary above and shared context/evidence contracts. |
| `corrections/approval_reference.rs` | Service-level approval reference for corrections; use the module boundary above and shared context/evidence contracts. |
| `corrections/verification.rs` | Coordinate verification evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. |

## Cross-module acceptance cases

- A control total of 50,000 and subsidiary total of 49,500 yields +500; reversed operands yield −500. A tolerance never changes the exact variance.
- Duplicate matching candidates remain ambiguous; one source record cannot satisfy two matches without an explicit allocation contract.
- A missing trusted checkpoint cannot establish complete historical integrity; cancellation returns partial coverage.
- A late-recorded adjustment changes the later known-at view, not the earlier recorded-time view.
- Concurrent approval and revision updates cannot both succeed against the same expected revision; an uncertain posting outcome requires receipt lookup, not a fresh posting.
- Cross-Book trace traversal requires independent authorization for each scope; hidden edges must not expose protected identifiers.
- Reversal multiplicity and canonical hash semantics are delegated to Core; correction summaries must not count the same committed journal twice.

Batch inventory: 260 proposed files across nine modules. File allocation is preliminary; individual implementation and calculation conformance remain untested.


# Nested-file reconciliation — batch 3

Pinned commit `77fab4aae4704665ce848f2b9cacdaf500b8b285`; Ledger Services sections 26–33. Proposed file allocations, not implemented Rust APIs. Core design remains read-only.

## `financial_evidence/` — section 26
Core boundary: `integrity, security_contracts, persistence_contracts`. Resolve authorized evidence references; bind source, journal, transaction, account, policy, snapshot, approval and correction identities to the same scope. Verify commitments through Core; do not copy documents or implement signatures.

| Proposed file | Service allocation |
|---|---|
| `financial_evidence/mod.rs` | Expose approved interfaces; delegate shared functionality. |
| `financial_evidence/evidence_reference.rs` | Provide service-level evidence reference within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_evidence/evidence_type.rs` | Provide service-level evidence type within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_evidence/evidence_manifest.rs` | Provide service-level evidence manifest within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_evidence/provenance.rs` | Provide service-level provenance within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_evidence/source_binding.rs` | Bind source identity/version to authorized scope and snapshot; reject mismatch or missing evidence. |
| `financial_evidence/journal_binding.rs` | Bind journal identity/version to authorized scope and snapshot; reject mismatch or missing evidence. |
| `financial_evidence/transaction_binding.rs` | Bind transaction identity/version to authorized scope and snapshot; reject mismatch or missing evidence. |
| `financial_evidence/account_binding.rs` | Bind account identity/version to authorized scope and snapshot; reject mismatch or missing evidence. |
| `financial_evidence/policy_binding.rs` | Bind policy identity/version to authorized scope and snapshot; reject mismatch or missing evidence. |
| `financial_evidence/snapshot_binding.rs` | Bind snapshot identity/version to authorized scope and snapshot; reject mismatch or missing evidence. |
| `financial_evidence/approval_binding.rs` | Bind approval identity/version to authorized scope and snapshot; reject mismatch or missing evidence. |
| `financial_evidence/correction_binding.rs` | Bind correction identity/version to authorized scope and snapshot; reject mismatch or missing evidence. |
| `financial_evidence/integrity_binding.rs` | Bind integrity identity/version to authorized scope and snapshot; reject mismatch or missing evidence. |
| `financial_evidence/completeness.rs` | Record examined and missing ranges; distinguish complete, partial and unknown evidence; never silently certify partial data. |
| `financial_evidence/reader.rs` | Read authorized records through adapter interfaces; propagate missing records and snapshot expiry. |
| `financial_evidence/verification.rs` | Coordinate verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |

## `projections/` — section 27
Core boundary: `balance_integrity, persistence_contracts, reconciliation_contracts`. Expose derived views with source watermark and version; compare only compatible sequence spaces. Rebuild execution belongs to infrastructure; stale views never substitute for current authoritative records.

| Proposed file | Service allocation |
|---|---|
| `projections/mod.rs` | Expose approved interfaces; delegate shared functionality. |
| `projections/projection_reference.rs` | Provide service-level projection reference within the module boundary; reuse shared context, evidence and error contracts. |
| `projections/descriptor.rs` | Provide service-level descriptor within the module boundary; reuse shared context, evidence and error contracts. |
| `projections/version.rs` | Provide service-level version within the module boundary; reuse shared context, evidence and error contracts. |
| `projections/reader.rs` | Read authorized records through adapter interfaces; propagate missing records and snapshot expiry. |
| `projections/source_boundary.rs` | Compare source and projection positions only within the same sequence namespace and version; expose unknown or stale state. |
| `projections/watermark.rs` | Compare source and projection positions only within the same sequence namespace and version; expose unknown or stale state. |
| `projections/freshness.rs` | Compare source and projection positions only within the same sequence namespace and version; expose unknown or stale state. |
| `projections/completeness.rs` | Record examined and missing ranges; distinguish complete, partial and unknown evidence; never silently certify partial data. |
| `projections/consistency.rs` | Provide service-level consistency within the module boundary; reuse shared context, evidence and error contracts. |
| `projections/lag.rs` | Compare source and projection positions only within the same sequence namespace and version; expose unknown or stale state. |
| `projections/discrepancy.rs` | Provide service-level discrepancy within the module boundary; reuse shared context, evidence and error contracts. |
| `projections/invalidation_contract.rs` | Provide service-level invalidation contract within the module boundary; reuse shared context, evidence and error contracts. |
| `projections/rebuild_contract.rs` | Provide service-level rebuild contract within the module boundary; reuse shared context, evidence and error contracts. |
| `projections/balance_projection.rs` | Use exact common Money aggregation with compatible units, scope and snapshot; reuse shared balance service; propagate arithmetic errors. |
| `projections/movement_projection.rs` | Provide service-level movement projection within the module boundary; reuse shared context, evidence and error contracts. |
| `projections/account_projection.rs` | Provide service-level account projection within the module boundary; reuse shared context, evidence and error contracts. |
| `projections/dimension_projection.rs` | Provide service-level dimension projection within the module boundary; reuse shared context, evidence and error contracts. |
| `projections/verification.rs` | Coordinate verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |

## `ledger_views/` — section 28
Core boundary: `balance_integrity, temporal, reconciliation_contracts`. Compose existing service readers using a common snapshot; preserve completeness and authorization. Do not implement statutory statements or new financial formulas.

| Proposed file | Service allocation |
|---|---|
| `ledger_views/mod.rs` | Expose approved interfaces; delegate shared functionality. |
| `ledger_views/view_reference.rs` | Provide service-level view reference within the module boundary; reuse shared context, evidence and error contracts. |
| `ledger_views/view_definition.rs` | Provide service-level view definition within the module boundary; reuse shared context, evidence and error contracts. |
| `ledger_views/view_request.rs` | Provide service-level view request within the module boundary; reuse shared context, evidence and error contracts. |
| `ledger_views/view_result.rs` | Provide service-level view result within the module boundary; reuse shared context, evidence and error contracts. |
| `ledger_views/general_ledger_view.rs` | Compose general ledger view from existing readers and exact aggregation; preserve scope, provenance and completeness. |
| `ledger_views/account_statement_view.rs` | Compose account statement view from existing readers and exact aggregation; preserve scope, provenance and completeness. |
| `ledger_views/journal_view.rs` | Compose journal view from existing readers and exact aggregation; preserve scope, provenance and completeness. |
| `ledger_views/movement_view.rs` | Compose movement view from existing readers and exact aggregation; preserve scope, provenance and completeness. |
| `ledger_views/balance_view.rs` | Compose balance view from existing readers and exact aggregation; preserve scope, provenance and completeness. |
| `ledger_views/trial_balance_view.rs` | Compose trial balance view from existing readers and exact aggregation; preserve scope, provenance and completeness. |
| `ledger_views/subsidiary_view.rs` | Compose subsidiary view from existing readers and exact aggregation; preserve scope, provenance and completeness. |
| `ledger_views/dimension_view.rs` | Compose dimension view from existing readers and exact aggregation; preserve scope, provenance and completeness. |
| `ledger_views/currency_view.rs` | Compose currency view from existing readers and exact aggregation; preserve scope, provenance and completeness. |
| `ledger_views/comparative_view.rs` | Compose comparative view from existing readers and exact aggregation; preserve scope, provenance and completeness. |
| `ledger_views/historical_view.rs` | Compose historical view from existing readers and exact aggregation; preserve scope, provenance and completeness. |
| `ledger_views/reconciliation_view.rs` | Compose reconciliation view from existing readers and exact aggregation; preserve scope, provenance and completeness. |
| `ledger_views/integrity_view.rs` | Compose integrity view from existing readers and exact aggregation; preserve scope, provenance and completeness. |
| `ledger_views/provenance_view.rs` | Compose provenance view from existing readers and exact aggregation; preserve scope, provenance and completeness. |
| `ledger_views/completeness.rs` | Record examined and missing ranges; distinguish complete, partial and unknown evidence; never silently certify partial data. |

## `queries/` — section 29
Core boundary: `persistence_contracts, concurrency_contracts, monetary, resource_management`. Use adapter-backed stable ordering and snapshot-bound cursors; aggregate exact Money by compatible currency and scope. Partial results cannot masquerade as totals.

| Proposed file | Service allocation |
|---|---|
| `queries/mod.rs` | Expose approved interfaces; delegate shared functionality. |
| `queries/request.rs` | Provide service-level request within the module boundary; reuse shared context, evidence and error contracts. |
| `queries/query_plan.rs` | Provide service-level query plan within the module boundary; reuse shared context, evidence and error contracts. |
| `queries/result.rs` | Provide service-level result within the module boundary; reuse shared context, evidence and error contracts. |
| `queries/scope.rs` | Provide service-level scope within the module boundary; reuse shared context, evidence and error contracts. |
| `queries/consistency.rs` | Provide service-level consistency within the module boundary; reuse shared context, evidence and error contracts. |
| `queries/completeness.rs` | Record examined and missing ranges; distinguish complete, partial and unknown evidence; never silently certify partial data. |
| `queries/filters/mod.rs` | Expose approved interfaces; delegate shared functionality. |
| `queries/filters/account.rs` | Provide service-level account within the module boundary; reuse shared context, evidence and error contracts. |
| `queries/filters/journal.rs` | Provide service-level journal within the module boundary; reuse shared context, evidence and error contracts. |
| `queries/filters/transaction.rs` | Provide service-level transaction within the module boundary; reuse shared context, evidence and error contracts. |
| `queries/filters/date.rs` | Provide service-level date within the module boundary; reuse shared context, evidence and error contracts. |
| `queries/filters/currency.rs` | Provide service-level currency within the module boundary; reuse shared context, evidence and error contracts. |
| `queries/filters/dimension.rs` | Provide service-level dimension within the module boundary; reuse shared context, evidence and error contracts. |
| `queries/filters/source.rs` | Provide service-level source within the module boundary; reuse shared context, evidence and error contracts. |
| `queries/filters/classification.rs` | Provide service-level classification within the module boundary; reuse shared context, evidence and error contracts. |
| `queries/pagination/mod.rs` | Expose approved interfaces; delegate shared functionality. |
| `queries/pagination/cursor.rs` | Carry stable ordered continuation and snapshot identity; enforce resource policy without losing or duplicating records. |
| `queries/pagination/page.rs` | Carry stable ordered continuation and snapshot identity; enforce resource policy without losing or duplicating records. |
| `queries/pagination/continuation.rs` | Carry stable ordered continuation and snapshot identity; enforce resource policy without losing or duplicating records. |
| `queries/pagination/snapshot_binding.rs` | Bind snapshot identity/version to authorized scope and snapshot; reject mismatch or missing evidence. |
| `queries/pagination/completeness.rs` | Record examined and missing ranges; distinguish complete, partial and unknown evidence; never silently certify partial data. |
| `queries/aggregation/mod.rs` | Expose approved interfaces; delegate shared functionality. |
| `queries/aggregation/exact_totals.rs` | Use exact common Money aggregation with compatible units, scope and snapshot; reuse shared balance service; propagate arithmetic errors. |
| `queries/aggregation/grouped_movements.rs` | Use exact common Money aggregation with compatible units, scope and snapshot; reuse shared balance service; propagate arithmetic errors. |
| `queries/aggregation/account_totals.rs` | Use exact common Money aggregation with compatible units, scope and snapshot; reuse shared balance service; propagate arithmetic errors. |
| `queries/aggregation/dimension_totals.rs` | Use exact common Money aggregation with compatible units, scope and snapshot; reuse shared balance service; propagate arithmetic errors. |
| `queries/aggregation/temporal_totals.rs` | Use exact common Money aggregation with compatible units, scope and snapshot; reuse shared balance service; propagate arithmetic errors. |
| `queries/streaming/mod.rs` | Expose approved interfaces; delegate shared functionality. |
| `queries/streaming/reader.rs` | Read authorized records through adapter interfaces; propagate missing records and snapshot expiry. |
| `queries/streaming/batch.rs` | Carry stable ordered continuation and snapshot identity; enforce resource policy without losing or duplicating records. |
| `queries/streaming/continuation.rs` | Carry stable ordered continuation and snapshot identity; enforce resource policy without losing or duplicating records. |
| `queries/streaming/checkpoint.rs` | Carry stable ordered continuation and snapshot identity; enforce resource policy without losing or duplicating records. |
| `queries/streaming/completion.rs` | Record examined and missing ranges; distinguish complete, partial and unknown evidence; never silently certify partial data. |

## `snapshots/` — section 30
Core boundary: `persistence_contracts, concurrency_contracts, temporal`. Bind all dependent queries to one authorized adapter snapshot with sequence and temporal boundaries. Do not implement isolation or invent snapshot identities.

| Proposed file | Service allocation |
|---|---|
| `snapshots/mod.rs` | Expose approved interfaces; delegate shared functionality. |
| `snapshots/snapshot_reference.rs` | Provide service-level snapshot reference within the module boundary; reuse shared context, evidence and error contracts. |
| `snapshots/descriptor.rs` | Provide service-level descriptor within the module boundary; reuse shared context, evidence and error contracts. |
| `snapshots/request.rs` | Provide service-level request within the module boundary; reuse shared context, evidence and error contracts. |
| `snapshots/reader.rs` | Read authorized records through adapter interfaces; propagate missing records and snapshot expiry. |
| `snapshots/sequence_boundary.rs` | Provide service-level sequence boundary within the module boundary; reuse shared context, evidence and error contracts. |
| `snapshots/temporal_boundary.rs` | Provide service-level temporal boundary within the module boundary; reuse shared context, evidence and error contracts. |
| `snapshots/consistency_level.rs` | Provide service-level consistency level within the module boundary; reuse shared context, evidence and error contracts. |
| `snapshots/scope_binding.rs` | Bind scope identity/version to authorized scope and snapshot; reject mismatch or missing evidence. |
| `snapshots/balance_snapshot.rs` | Provide service-level balance snapshot within the module boundary; reuse shared context, evidence and error contracts. |
| `snapshots/reconciliation_snapshot.rs` | Provide service-level reconciliation snapshot within the module boundary; reuse shared context, evidence and error contracts. |
| `snapshots/integrity_snapshot.rs` | Provide service-level integrity snapshot within the module boundary; reuse shared context, evidence and error contracts. |
| `snapshots/historical_snapshot.rs` | Provide service-level historical snapshot within the module boundary; reuse shared context, evidence and error contracts. |
| `snapshots/projection_snapshot.rs` | Provide service-level projection snapshot within the module boundary; reuse shared context, evidence and error contracts. |
| `snapshots/completeness.rs` | Record examined and missing ranges; distinguish complete, partial and unknown evidence; never silently certify partial data. |
| `snapshots/verification.rs` | Coordinate verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |

## `verification/` — section 31
Core boundary: `verification, integrity, corrections, reconciliation_contracts`. Acquire evidence and invoke Core checks; report each check, coverage, trusted reference and limitations. Missing evidence or failed critical checks cannot be reported as verified.

| Proposed file | Service allocation |
|---|---|
| `verification/mod.rs` | Expose approved interfaces; delegate shared functionality. |
| `verification/request.rs` | Provide service-level request within the module boundary; reuse shared context, evidence and error contracts. |
| `verification/result.rs` | Provide service-level result within the module boundary; reuse shared context, evidence and error contracts. |
| `verification/verification_plan.rs` | Coordinate verification plan; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |
| `verification/assurance_level.rs` | Provide service-level assurance level within the module boundary; reuse shared context, evidence and error contracts. |
| `verification/evidence_reader.rs` | Read authorized records through adapter interfaces; propagate missing records and snapshot expiry. |
| `verification/coverage.rs` | Record examined and missing ranges; distinguish complete, partial and unknown evidence; never silently certify partial data. |
| `verification/limitations.rs` | Record examined and missing ranges; distinguish complete, partial and unknown evidence; never silently certify partial data. |
| `verification/journal_verification.rs` | Coordinate journal verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |
| `verification/transaction_verification.rs` | Coordinate transaction verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |
| `verification/account_verification.rs` | Coordinate account verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |
| `verification/balance_verification.rs` | Coordinate balance verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |
| `verification/reversal_verification.rs` | Coordinate reversal verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |
| `verification/history_verification.rs` | Coordinate history verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |
| `verification/checkpoint_verification.rs` | Coordinate checkpoint verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |
| `verification/proof_verification.rs` | Coordinate proof verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |
| `verification/reconciliation_verification.rs` | Coordinate reconciliation verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |
| `verification/snapshot_verification.rs` | Coordinate snapshot verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |
| `verification/portable_verification.rs` | Coordinate portable verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |
| `verification/report.rs` | Return evidence, failures and limitations; do not authorize activation or claim successful recovery without complete required checks. |

## `financial_diagnostics/` — section 32
Core boundary: `invariants, balance_integrity, reconciliation_contracts`. Identify deterministic anomalies from scoped evidence; reuse integrity findings and exact comparisons. Never execute remediation or duplicate Intelligence.

| Proposed file | Service allocation |
|---|---|
| `financial_diagnostics/mod.rs` | Expose approved interfaces; delegate shared functionality. |
| `financial_diagnostics/diagnostic_request.rs` | Provide service-level diagnostic request within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/diagnostic_result.rs` | Provide service-level diagnostic result within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/finding.rs` | Provide service-level finding within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/classification.rs` | Provide service-level classification within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/evidence.rs` | Provide service-level evidence within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/affected_scope.rs` | Provide service-level affected scope within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/detection/mod.rs` | Expose approved interfaces; delegate shared functionality. |
| `financial_diagnostics/detection/duplicate_movements.rs` | Provide service-level duplicate movements within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/detection/missing_references.rs` | Provide service-level missing references within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/detection/orphaned_records.rs` | Provide service-level orphaned records within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/detection/balance_discrepancies.rs` | Provide service-level balance discrepancies within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/detection/sequence_anomalies.rs` | Provide service-level sequence anomalies within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/detection/correction_anomalies.rs` | Provide service-level correction anomalies within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/detection/stale_projections.rs` | Provide service-level stale projections within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/detection/incomplete_history.rs` | Provide service-level incomplete history within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/explanation/mod.rs` | Expose approved interfaces; delegate shared functionality. |
| `financial_diagnostics/explanation/financial_context.rs` | Provide service-level financial context within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/explanation/contributing_records.rs` | Provide service-level contributing records within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/explanation/discrepancy_explanation.rs` | Provide service-level discrepancy explanation within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/explanation/remediation_reference.rs` | Provide service-level remediation reference within the module boundary; reuse shared context, evidence and error contracts. |
| `financial_diagnostics/verification.rs` | Coordinate verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |

## `recovery_verification/` — section 33
Core boundary: `recovery_contracts, persistence_contracts, integrity`. Compare restored records and balances with trusted pre-recovery evidence; verify replay and projection coverage. Return activation evidence, not infrastructure activation or repair.

| Proposed file | Service allocation |
|---|---|
| `recovery_verification/mod.rs` | Expose approved interfaces; delegate shared functionality. |
| `recovery_verification/recovery_reference.rs` | Provide service-level recovery reference within the module boundary; reuse shared context, evidence and error contracts. |
| `recovery_verification/recovery_context.rs` | Provide service-level recovery context within the module boundary; reuse shared context, evidence and error contracts. |
| `recovery_verification/restored_history.rs` | Compare restored history with trusted source evidence; distinguish missing, changed and unverifiable records. |
| `recovery_verification/restored_balances.rs` | Use exact common Money aggregation with compatible units, scope and snapshot; reuse shared balance service; propagate arithmetic errors. |
| `recovery_verification/restored_accounts.rs` | Compare restored accounts with trusted source evidence; distinguish missing, changed and unverifiable records. |
| `recovery_verification/restored_relationships.rs` | Compare restored relationships with trusted source evidence; distinguish missing, changed and unverifiable records. |
| `recovery_verification/restored_documents.rs` | Compare restored documents with trusted source evidence; distinguish missing, changed and unverifiable records. |
| `recovery_verification/restored_evidence.rs` | Compare restored evidence with trusted source evidence; distinguish missing, changed and unverifiable records. |
| `recovery_verification/checkpoint_comparison.rs` | Provide service-level checkpoint comparison within the module boundary; reuse shared context, evidence and error contracts. |
| `recovery_verification/source_comparison.rs` | Provide service-level source comparison within the module boundary; reuse shared context, evidence and error contracts. |
| `recovery_verification/replay_verification.rs` | Coordinate replay verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |
| `recovery_verification/missing_records.rs` | Provide service-level missing records within the module boundary; reuse shared context, evidence and error contracts. |
| `recovery_verification/duplicate_records.rs` | Provide service-level duplicate records within the module boundary; reuse shared context, evidence and error contracts. |
| `recovery_verification/divergence.rs` | Provide service-level divergence within the module boundary; reuse shared context, evidence and error contracts. |
| `recovery_verification/projection_rebuild_verification.rs` | Coordinate projection rebuild verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. |
| `recovery_verification/recovery_report.rs` | Return evidence, failures and limitations; do not authorize activation or claim successful recovery without complete required checks. |
| `recovery_verification/activation_evidence.rs` | Return evidence, failures and limitations; do not authorize activation or claim successful recovery without complete required checks. |

## Cross-module acceptance cases

- A projection at sequence 9,850 versus source 10,000 has lag 150 sequence positions, not necessarily 150 movements unless one movement per sequence is proven. Different sequence namespaces are incomparable.
- A cursor from snapshot A cannot continue on snapshot B without explicit restart; a concurrent commit must not alter a pinned query total.
- A valid hash chain without a trusted endpoint does not prove absence of truncation or wholesale replacement.
- Recovery with missing required evidence returns incomplete, even when every available record passes validation.
- Evidence references and diagnostic findings must not disclose unauthorized cross-Book records.
- All checks above are design acceptance cases, not executed tests.

# Nested-file reconciliation — batch 4

Pinned commit `77fab4aae4704665ce848f2b9cacdaf500b8b285`; Ledger Services sections 34–41. Proposed allocations only. Core design remains read-only.

## `portability/` — section 34
Core boundary: `interoperability, integrity, persistence_contracts`. Verify identity, exact monetary values, history and commitments across source and destination; never perform transport or import writes.

| Proposed file | Service allocation |
|---|---|
| `portability/mod.rs` | Expose approved interfaces and delegate shared contracts. |
| `portability/portable_reference.rs` | Resolve scoped portable reference using authoritative identifiers; reject mismatch. |
| `portability/financial_manifest.rs` | Provide service-level financial manifest under this module boundary; reuse shared scope, snapshot and error contracts. |
| `portability/account_manifest.rs` | Provide service-level account manifest under this module boundary; reuse shared scope, snapshot and error contracts. |
| `portability/journal_manifest.rs` | Provide service-level journal manifest under this module boundary; reuse shared scope, snapshot and error contracts. |
| `portability/relationship_manifest.rs` | Provide service-level relationship manifest under this module boundary; reuse shared scope, snapshot and error contracts. |
| `portability/history_manifest.rs` | Provide service-level history manifest under this module boundary; reuse shared scope, snapshot and error contracts. |
| `portability/evidence_manifest.rs` | Provide service-level evidence manifest under this module boundary; reuse shared scope, snapshot and error contracts. |
| `portability/snapshot_manifest.rs` | Provide service-level snapshot manifest under this module boundary; reuse shared scope, snapshot and error contracts. |
| `portability/export_reader.rs` | Provide service-level export reader under this module boundary; reuse shared scope, snapshot and error contracts. |
| `portability/export_completeness.rs` | Provide service-level export completeness under this module boundary; reuse shared scope, snapshot and error contracts. |
| `portability/import_inspection.rs` | Provide service-level import inspection under this module boundary; reuse shared scope, snapshot and error contracts. |
| `portability/identity_preservation.rs` | Compare stable scoped identities, reject collisions and undocumented remapping. |
| `portability/source_destination_comparison.rs` | Provide service-level source destination comparison under this module boundary; reuse shared scope, snapshot and error contracts. |
| `portability/migration_equivalence.rs` | Compare exact values, links, history and commitment versions, not merely row counts. |
| `portability/verification_report.rs` | Report scope, coverage, evidence, limitations and typed outcome; never conceal failure. |

## `offline_verification/` — section 35
Core boundary: `offline_contracts, integrity`. Distinguish independent local authority from shared replica confirmation; do not implement synchronization.

| Proposed file | Service allocation |
|---|---|
| `offline_verification/mod.rs` | Expose approved interfaces and delegate shared contracts. |
| `offline_verification/local_scope.rs` | Provide service-level local scope under this module boundary; reuse shared scope, snapshot and error contracts. |
| `offline_verification/local_history.rs` | Provide service-level local history under this module boundary; reuse shared scope, snapshot and error contracts. |
| `offline_verification/local_snapshot.rs` | Provide service-level local snapshot under this module boundary; reuse shared scope, snapshot and error contracts. |
| `offline_verification/local_balance.rs` | Provide service-level local balance under this module boundary; reuse shared scope, snapshot and error contracts. |
| `offline_verification/authority_reference.rs` | Resolve scoped authority reference using authoritative identifiers; reject mismatch. |
| `offline_verification/confirmation_status.rs` | Expose local durability separately from shared authority acceptance. |
| `offline_verification/pending_movements.rs` | Separate pending movements from confirmed totals; label any combined view. |
| `offline_verification/unsynchronised_history.rs` | Provide service-level unsynchronised history under this module boundary; reuse shared scope, snapshot and error contracts. |
| `offline_verification/rejected_movements.rs` | Provide service-level rejected movements under this module boundary; reuse shared scope, snapshot and error contracts. |
| `offline_verification/conflicting_history.rs` | Provide service-level conflicting history under this module boundary; reuse shared scope, snapshot and error contracts. |
| `offline_verification/reconciliation_evidence.rs` | Provide service-level reconciliation evidence under this module boundary; reuse shared scope, snapshot and error contracts. |
| `offline_verification/portable_recovery_evidence.rs` | Provide service-level portable recovery evidence under this module boundary; reuse shared scope, snapshot and error contracts. |
| `offline_verification/verification_report.rs` | Report scope, coverage, evidence, limitations and typed outcome; never conceal failure. |

## `distributed_verification/` — section 36
Core boundary: `distributed_contracts, integrity`. Verify participant outcomes against authority evidence; never infer global finality from a partial commit or implement consensus.

| Proposed file | Service allocation |
|---|---|
| `distributed_verification/mod.rs` | Expose approved interfaces and delegate shared contracts. |
| `distributed_verification/authority_reference.rs` | Resolve scoped authority reference using authoritative identifiers; reject mismatch. |
| `distributed_verification/replica_reference.rs` | Resolve scoped replica reference using authoritative identifiers; reject mismatch. |
| `distributed_verification/partition_reference.rs` | Resolve scoped partition reference using authoritative identifiers; reject mismatch. |
| `distributed_verification/replica_snapshot.rs` | Provide service-level replica snapshot under this module boundary; reuse shared scope, snapshot and error contracts. |
| `distributed_verification/replica_watermark.rs` | Provide service-level replica watermark under this module boundary; reuse shared scope, snapshot and error contracts. |
| `distributed_verification/history_comparison.rs` | Provide service-level history comparison under this module boundary; reuse shared scope, snapshot and error contracts. |
| `distributed_verification/checkpoint_comparison.rs` | Provide service-level checkpoint comparison under this module boundary; reuse shared scope, snapshot and error contracts. |
| `distributed_verification/replica_divergence.rs` | Provide service-level replica divergence under this module boundary; reuse shared scope, snapshot and error contracts. |
| `distributed_verification/missing_segments.rs` | Provide service-level missing segments under this module boundary; reuse shared scope, snapshot and error contracts. |
| `distributed_verification/conflicting_segments.rs` | Provide service-level conflicting segments under this module boundary; reuse shared scope, snapshot and error contracts. |
| `distributed_verification/finality_evidence.rs` | Require evidence for every required participant under the accepted protocol. |
| `distributed_verification/cross_ledger/mod.rs` | Expose approved interfaces and delegate shared contracts. |
| `distributed_verification/cross_ledger/participant_reference.rs` | Resolve scoped participant reference using authoritative identifiers; reject mismatch. |
| `distributed_verification/cross_ledger/transaction_reference.rs` | Resolve scoped transaction reference using authoritative identifiers; reject mismatch. |
| `distributed_verification/cross_ledger/participant_outcome.rs` | Provide service-level participant outcome under this module boundary; reuse shared scope, snapshot and error contracts. |
| `distributed_verification/cross_ledger/partial_commit.rs` | Report partial outcome and unresolved participants; never claim atomic success. |
| `distributed_verification/cross_ledger/compensation_reference.rs` | Link authorized committed compensation; do not generate or post it. |
| `distributed_verification/cross_ledger/outcome_verification.rs` | Provide service-level outcome verification under this module boundary; reuse shared scope, snapshot and error contracts. |
| `distributed_verification/verification_report.rs` | Report scope, coverage, evidence, limitations and typed outcome; never conceal failure. |

## `security_context/` — section 37
Core boundary: `security_contracts`. Consume trusted authorization, enforce scope and minimize disclosure; never implement policy decisions or identity.

| Proposed file | Service allocation |
|---|---|
| `security_context/mod.rs` | Expose approved interfaces and delegate shared contracts. |
| `security_context/caller_reference.rs` | Resolve scoped caller reference using authoritative identifiers; reject mismatch. |
| `security_context/authorised_scope.rs` | Provide service-level authorised scope under this module boundary; reuse shared scope, snapshot and error contracts. |
| `security_context/access_evidence.rs` | Provide service-level access evidence under this module boundary; reuse shared scope, snapshot and error contracts. |
| `security_context/evidence_binding.rs` | Provide service-level evidence binding under this module boundary; reuse shared scope, snapshot and error contracts. |
| `security_context/disclosure_scope.rs` | Provide service-level disclosure scope under this module boundary; reuse shared scope, snapshot and error contracts. |
| `security_context/field_visibility.rs` | Provide service-level field visibility under this module boundary; reuse shared scope, snapshot and error contracts. |
| `security_context/query_scope.rs` | Provide service-level query scope under this module boundary; reuse shared scope, snapshot and error contracts. |
| `security_context/export_scope.rs` | Provide service-level export scope under this module boundary; reuse shared scope, snapshot and error contracts. |
| `security_context/cross_book_scope.rs` | Provide service-level cross book scope under this module boundary; reuse shared scope, snapshot and error contracts. |
| `security_context/historical_access.rs` | Provide service-level historical access under this module boundary; reuse shared scope, snapshot and error contracts. |
| `security_context/privileged_access_reference.rs` | Resolve scoped privileged access reference using authoritative identifiers; reject mismatch. |
| `security_context/redaction.rs` | Use trusted disclosure scope; redact before serialization, including errors and logs. |
| `security_context/verification.rs` | Provide service-level verification under this module boundary; reuse shared scope, snapshot and error contracts. |

## `resource_management/` — section 38
Core boundary: `resource_management`. Apply external budgets and explicit incomplete results; no silent truncation or independent scheduler.

| Proposed file | Service allocation |
|---|---|
| `resource_management/mod.rs` | Expose approved interfaces and delegate shared contracts. |
| `resource_management/budget.rs` | Enforce externally supplied budget with explicit exhaustion and continuation. |
| `resource_management/query_budget.rs` | Enforce externally supplied query budget with explicit exhaustion and continuation. |
| `resource_management/memory_budget.rs` | Enforce externally supplied memory budget with explicit exhaustion and continuation. |
| `resource_management/computation_budget.rs` | Enforce externally supplied computation budget with explicit exhaustion and continuation. |
| `resource_management/pagination_budget.rs` | Enforce externally supplied pagination budget with explicit exhaustion and continuation. |
| `resource_management/streaming_budget.rs` | Enforce externally supplied streaming budget with explicit exhaustion and continuation. |
| `resource_management/evidence_budget.rs` | Enforce externally supplied evidence budget with explicit exhaustion and continuation. |
| `resource_management/verification_budget.rs` | Enforce externally supplied verification budget with explicit exhaustion and continuation. |
| `resource_management/result_budget.rs` | Enforce externally supplied result budget with explicit exhaustion and continuation. |
| `resource_management/progress.rs` | Provide service-level progress under this module boundary; reuse shared scope, snapshot and error contracts. |
| `resource_management/cancellation.rs` | Provide service-level cancellation under this module boundary; reuse shared scope, snapshot and error contracts. |
| `resource_management/exhaustion.rs` | Return typed resource exhaustion and completeness status, never a fabricated total. |
| `resource_management/continuation.rs` | Bind continuation to scope, snapshot, query and policy; reject stale or tampered tokens. |

## `performance/` — section 39
Core boundary: `performance, persistence_contracts`. Optimize store-aware reads without changing exact results or weakening snapshot consistency.

| Proposed file | Service allocation |
|---|---|
| `performance/mod.rs` | Expose approved interfaces and delegate shared contracts. |
| `performance/query_cost.rs` | Provide service-level query cost under this module boundary; reuse shared scope, snapshot and error contracts. |
| `performance/query_planning.rs` | Provide service-level query planning under this module boundary; reuse shared scope, snapshot and error contracts. |
| `performance/indexed_lookup.rs` | Provide service-level indexed lookup under this module boundary; reuse shared scope, snapshot and error contracts. |
| `performance/batch_lookup.rs` | Provide service-level batch lookup under this module boundary; reuse shared scope, snapshot and error contracts. |
| `performance/incremental_aggregation.rs` | Provide service-level incremental aggregation under this module boundary; reuse shared scope, snapshot and error contracts. |
| `performance/streaming_aggregation.rs` | Provide service-level streaming aggregation under this module boundary; reuse shared scope, snapshot and error contracts. |
| `performance/reusable_snapshot.rs` | Provide service-level reusable snapshot under this module boundary; reuse shared scope, snapshot and error contracts. |
| `performance/projection_selection.rs` | Select only projections satisfying requested watermark and consistency. |
| `performance/incremental_reconciliation.rs` | Provide service-level incremental reconciliation under this module boundary; reuse shared scope, snapshot and error contracts. |
| `performance/incremental_verification.rs` | Provide service-level incremental verification under this module boundary; reuse shared scope, snapshot and error contracts. |
| `performance/memory_efficiency.rs` | Provide service-level memory efficiency under this module boundary; reuse shared scope, snapshot and error contracts. |
| `performance/result_streaming.rs` | Provide service-level result streaming under this module boundary; reuse shared scope, snapshot and error contracts. |
| `performance/performance_evidence.rs` | Provide service-level performance evidence under this module boundary; reuse shared scope, snapshot and error contracts. |

## `compatibility/` — section 40
Core boundary: `compatibility`. Adapt existing callers to canonical service paths; never preserve false financial success or duplicate Core validators.

| Proposed file | Service allocation |
|---|---|
| `compatibility/mod.rs` | Expose approved interfaces and delegate shared contracts. |
| `compatibility/legacy_accounts.rs` | Provide service-level legacy accounts under this module boundary; reuse shared scope, snapshot and error contracts. |
| `compatibility/legacy_control_accounts.rs` | Provide service-level legacy control accounts under this module boundary; reuse shared scope, snapshot and error contracts. |
| `compatibility/legacy_double_entry.rs` | Delegate authoritative validation to Core and adapt response only. |
| `compatibility/legacy_integrity.rs` | Provide service-level legacy integrity under this module boundary; reuse shared scope, snapshot and error contracts. |
| `compatibility/legacy_state_machine.rs` | Use revision-bound atomic transitions and verified committed receipts. |
| `compatibility/legacy_account_types.rs` | Provide service-level legacy account types under this module boundary; reuse shared scope, snapshot and error contracts. |
| `compatibility/legacy_templates.rs` | Provide service-level legacy templates under this module boundary; reuse shared scope, snapshot and error contracts. |
| `compatibility/legacy_tolerances.rs` | Require explicit versioned tolerance; preserve exact nonzero variance. |
| `compatibility/legacy_name_resolution.rs` | Return ambiguity or missing assignment; do not silently choose by name. |
| `compatibility/legacy_error_types.rs` | Provide service-level legacy error types under this module boundary; reuse shared scope, snapshot and error contracts. |
| `compatibility/legacy_responses.rs` | Provide service-level legacy responses under this module boundary; reuse shared scope, snapshot and error contracts. |
| `compatibility/version_negotiation.rs` | Provide service-level version negotiation under this module boundary; reuse shared scope, snapshot and error contracts. |
| `compatibility/migration_requirements.rs` | Provide service-level migration requirements under this module boundary; reuse shared scope, snapshot and error contracts. |
| `compatibility/deprecation.rs` | Provide service-level deprecation under this module boundary; reuse shared scope, snapshot and error contracts. |
| `compatibility/verification.rs` | Provide service-level verification under this module boundary; reuse shared scope, snapshot and error contracts. |

## `diagnostics/` — section 41
Core boundary: `diagnostics`. Translate typed errors and expose sanitized evidence; runtime owns telemetry transport and scheduling.

| Proposed file | Service allocation |
|---|---|
| `diagnostics/mod.rs` | Expose approved interfaces and delegate shared contracts. |
| `diagnostics/error_codes.rs` | Provide service-level error codes under this module boundary; reuse shared scope, snapshot and error contracts. |
| `diagnostics/severity.rs` | Provide service-level severity under this module boundary; reuse shared scope, snapshot and error contracts. |
| `diagnostics/error_context.rs` | Provide service-level error context under this module boundary; reuse shared scope, snapshot and error contracts. |
| `diagnostics/correlation_reference.rs` | Resolve scoped correlation reference using authoritative identifiers; reject mismatch. |
| `diagnostics/query_diagnostics.rs` | Provide service-level query diagnostics under this module boundary; reuse shared scope, snapshot and error contracts. |
| `diagnostics/reconciliation_diagnostics.rs` | Provide service-level reconciliation diagnostics under this module boundary; reuse shared scope, snapshot and error contracts. |
| `diagnostics/integrity_diagnostics.rs` | Provide service-level integrity diagnostics under this module boundary; reuse shared scope, snapshot and error contracts. |
| `diagnostics/lifecycle_diagnostics.rs` | Provide service-level lifecycle diagnostics under this module boundary; reuse shared scope, snapshot and error contracts. |
| `diagnostics/completeness_diagnostics.rs` | Provide service-level completeness diagnostics under this module boundary; reuse shared scope, snapshot and error contracts. |
| `diagnostics/resource_diagnostics.rs` | Provide service-level resource diagnostics under this module boundary; reuse shared scope, snapshot and error contracts. |
| `diagnostics/performance_metrics.rs` | Emit bounded sanitized metrics through runtime interfaces. |
| `diagnostics/redaction.rs` | Use trusted disclosure scope; redact before serialization, including errors and logs. |
| `diagnostics/remediation.rs` | Provide service-level remediation under this module boundary; reuse shared scope, snapshot and error contracts. |

## Acceptance cases

- Migration with identical row counts but altered Money or correction links fails equivalence.
- Independent offline Book remains authoritative locally; a disconnected shared replica cannot claim shared confirmation.
- Missing participant evidence yields incomplete or partial outcome, not global success.
- Revoked scope cannot be bypassed by a continuation token, historical query or diagnostic export.
- Resource exhaustion and cancellation cannot yield a complete financial total.
- Streaming and indexed aggregation equal authoritative snapshot results exactly.
- Legacy nonzero variance remains visible even within approved tolerance.
- Diagnostics redact unauthorized identifiers and values before emission.
- Distributed verification remains conditional on accepted distributed architecture; no implementation claim.


## Financial calculation contract — revision 8

Baseline: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Services §§15–16,18,42 compared with Core §§15–19. This amendment takes precedence over ambiguous service examples, not over Core. Proposed interfaces are requirements, not claims that APIs already exist.

| Calculation | Normative service rule | Authority |
|---|---|---|
| Debit/credit totals | Sum exact nonnegative posted sides separately within one denomination and snapshot | Common Money; Core validation |
| Signed movement | D − C in debit-positive representation | Core exact delta |
| Opening/closing | Closing = opening + signed movements; opening strictly before window start | Core balance integrity |
| Normal balance | Debit-normal display = signed balance; credit-normal display = negative signed balance; retain abnormal negative balances | Core applicable model |
| Running balance | Apply each movement in stable authoritative order; opening counted once | Core running balance |
| Trial balance | For each account signed closing S, debit=max(S,0), credit=max(−S,0); sum rows independently | Core trial balance constraints |
| Control variance | Actual general-ledger position minus expected subsidiary position, both in same sign convention | Core reconciliation contracts |
| Absolute variance | abs(signed variance); tolerance nonnegative, explicit, versioned; equality at boundary permitted only by policy | Authorized policy |
| Currency | Aggregate functional amounts by applicable Book denomination; transaction amounts grouped by currency; never infer missing rates | Core currency integrity; Accounting FX |
| Dimensions | Group by versioned assignments; overlapping groups not additive unless disjoint allocation evidence exists | Core dimension constraints |
| Historical balance | Effective window plus recorded-time cutoff and immutable snapshot; later adjustments do not rewrite earlier knowledge | Core temporal semantics |
| Corrections | Sum committed original and linked correction effects exactly once; delegate reversal eligibility and remaining reversible amount to Core | Core corrections |
| Projection lag | Compare compatible contiguous sequence watermarks; sequence difference is not necessarily record count | Store evidence; Core snapshot contract |

### Corrections to existing service prose

Section 15.1 has missing variable labels in its explanatory bullets. Define B_c as closing, B_o as opening, D as debit movements and C as credit movements. The credit-normal equation is valid only when opening and closing use credit-positive representation. Do not apply normal-side inversion twice. Section 16 example totals are both 22,000; equality is necessary only for a complete balanced scope, not proof of correctness. Filtered scopes can legitimately have nonzero net movement. Section 18 example is +500 under the explicit actual-minus-expected convention. Section 27 sequence difference of 150 is a sequence gap, not a proven count of unprocessed movements unless sequence semantics establish one movement per sequence. Section 42 decimal-string transport must follow the existing Common Money boundary; do not invent scale or rounding rules.

### Evaluation order and completeness

1. Authorize Book and scope, bind denomination, model version, temporal boundaries and snapshot.
2. Retrieve authoritative committed movements with stable unique identities; deduplicate only proven identical records; conflicting identities fail verification.
3. Validate evidence using Core, then aggregate through shared exact primitives. Do not silently coerce invalid input to zero.
4. Compare results only across compatible scope, basis, denomination and snapshot. Report incomplete/stale/invalid independently of numeric variance.
5. Return exact value, basis, coverage, provenance and verification status. Partial totals must be explicitly partial; no final reconciled status on incomplete evidence.

### Qualification vectors (design-level, not Rust execution)

| Case | Input | Expected |
|---|---|---|
| Debit normal | opening 100, D 25, C 40 | 85 |
| Credit normal | opening 100 credit-positive, D 25, C 40 | 115 |
| Abnormal balance | signed opening 10, D 0, C 15 | signed −5; debit-normal display −5 |
| Exact fractional | D 0.100001 + 0.200002, C 0.300003 | zero |
| Trial balance | signed rows 12, −7, −5 | debit 12, credit 12 |
| Control | actual 50000, expected 49500 | +500, absolute 500 |
| Negative variance | actual 49500, expected 50000 | −500, absolute 500 |
| Tolerance | variance 0.01, policy inclusive 0.01 | within tolerance, not exactly reconciled |
| Missing evidence | expected unavailable | incomplete, no fabricated zero |
| Mixed currency | USD 10 and EUR 10 | separate groups, no 20 total |
| Reversal | original +100, committed reversal −100 | cumulative zero; Core verifies link |
| Historical | +100 recorded Jan 1, −20 effective Jan 1 recorded Jan 10 | as known Jan 5: 100; as known Jan 11: 80 |
| Pagination | same snapshot, pages [10,20] and [−5] | 25; repeated identity cannot add twice |
| Projection | authoritative 10000, projection 9850 | sequence gap 150; count unknown without evidence |

Property requirements: partitioned and streaming sums equal full sums for identical complete evidence; ordering changes do not change exact totals but running positions follow authoritative ordering; adding a valid full reversal yields zero cumulative effect; no rounding during aggregation; arithmetic errors propagate explicitly. Test very large values within actual Common Money capability and resource policies; do not claim unlimited implementation capacity. Accounting owns valuation, recognition, allocations and financial statements. No independent FX, rounding, reversal or posting implementation is authorized here.


# API and dependency reconciliation — revision 9

Baseline: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Services §§46,51; Core §§41,42. All signatures below are target contracts, not verified existing symbols. Core design is read-only.

## Interface allocations

| Service operation | Required inputs and outputs | Authority and failure contract |
|---|---|---|
| resolve_account | Purpose/reference, trusted Book scope, effective time, snapshot; resolved identity or explicit ambiguity | Store supplies assignments; no name fallback or invented account |
| read_ledger | Scope, filters, stable ordering, snapshot, budget; rows or stream with completeness and continuation | Store supplies committed records; Core semantics govern financial interpretation |
| reconcile_control_account | Relationship version, compatible snapshots, currency and tolerance policy; signed variance and evidence | Exact Common Money; no posting; incomplete evidence cannot produce success |
| verify_financial_history | Trusted checkpoint reference, scope, budget, history stream; coverage and findings | Core verifies history and commitments; service cannot manufacture trust |
| transition_document | Expected revision, transition, actor evidence, operation identity; durable outcome and new revision | Store atomic compare-and-transition; approval bound to revision; posting confirmation requires committed receipt |
| validate financial input | Exact lines and applicable trusted context; validation result and explanations | Delegate to Core validate_money_lines or approved existing entry point; never imply commit |
| inspect correction | Original and correction references, scope and snapshot; cumulative effects and verification | Core check_reversal / future verify_exact_reversal; no independent reversal validator |

## Explicit execution ports

Section 46 omits concrete store access. Implementations must accept an explicit store adapter or existing Graph handle and trusted BookScope through the existing permitted interface. No global mutable store or implicit tenant. A service-owned read port may adapt existing store operations but must not define a second persistence engine. Streaming ports must propagate read failures, cancellation and incomplete coverage; an iterator ending after an error is not proof of completeness. Async versus synchronous signatures must follow actual adapter capabilities and caller inventory, not be imposed by this amendment.

## Result and error contract

Separate transport/operational failure from valid financial findings. A successful Result can carry an unreconciled or failed verification finding, but never claim verification passed. Preserve underlying LedgerError and StoreError categories through typed mapping; redact confidential details at disclosure boundary. Distinguish unauthorized scope, missing account, ambiguity, stale revision, stale snapshot, incomplete evidence, invalid financial input, resource exhaustion, conflict, and unknown commit outcome. Unknown outcome requires authoritative operation-identity lookup before retry. No error-to-zero, empty-success or fabricated receipt conversions. Continuations bind scope, query, ordering, snapshot and applicable authorization; reauthorize on resume.

## Dependency contract

Consumers -> Ledger Services -> Ledger Core and Common; Ledger Services -> existing database adapter under R2 exception only. Core -> permitted foundational dependencies; never Services or database adapter. No direct Services dependency on Accounting, Identity, RBAC, ABAC, Security, offline-sync, application or API-server. Consume their evidence through existing permitted contracts; if unavailable, stop and request an approved boundary decision. Do not introduce a new shared crate or change Core design to resolve a convenience dependency. Runtime owns scheduling; database owns isolation; accounting owns posting intent and policy. Run `cargo run -p xtask -- boundaries` and inspect actual Cargo manifests and callers before implementation. Existing Graph, BookScope, StoreError and published contracts require explicit migration and compatibility tests.

## Acceptance matrix

| Case | Required outcome |
|---|---|
| Caller supplies another Book identifier | Deny unless trusted scope authorizes it |
| Snapshot changes during pagination | Stable original snapshot or explicit failure |
| Store fails mid-stream | Incomplete/error; no verified total |
| Core rejects input | Preserve rejection; no fallback validator |
| Approval revision changes | Reject stale transition |
| Receipt missing or mismatched | Do not confirm posting |
| Retry after uncertain commit | Resolve durable operation identity first |
| Dependency cycle or new exception | Boundary gate fails; no silent bypass |
| Legacy caller | Preserve compatible behavior or explicitly version migration |

These are design qualification requirements, not executed Rust tests. Actual source signatures, caller inventory and dependency gate execution remain pending. No repository modification is authorized by this amendment.


# Testing and production qualification contract — revision 10

Baseline: pinned commit 77fab4aae4704665ce848f2b9cacdaf500b8b285; Services §§47–50,54; Core §§43–47. All existing LS-001–LS-050 invariants remain mandatory. This is a test design, not test execution.

## Integration test file allocations

| Proposed test path | Invariants (LS-) | Required assertions |
|---|---|---|
| tests/foundation.rs | 001 005 012 038 039 | Reject invalid scope, incompatible evidence and untrusted context; preserve typed errors. |
| tests/service_context.rs | 001 005 012 038 039 | Reject invalid scope, incompatible evidence and untrusted context; preserve typed errors. |
| tests/account_resolution.rs | 010 011 012 014 035 | Resolve beyond 2000 records; reject ambiguous or missing assignments; rename and historical revision fixtures. |
| tests/account_ambiguity.rs | 010 011 012 014 035 | Resolve beyond 2000 records; reject ambiguous or missing assignments; rename and historical revision fixtures. |
| tests/historical_account_resolution.rs | 010 011 012 014 035 | Resolve beyond 2000 records; reject ambiguous or missing assignments; rename and historical revision fixtures. |
| tests/account_reference.rs | 010 011 012 014 035 | Resolve beyond 2000 records; reject ambiguous or missing assignments; rename and historical revision fixtures. |
| tests/double_entry_delegation.rs | 001 002 003 004 005 006 | Compare service response with actual Core validator; propagate errors and exact results; no alternate production validator. |
| tests/journal_read.rs | 005 006 007 008 009 015 017 018 | Compare complete snapshot against independently enumerated fixture totals; test malformed values, currencies and empty versus missing evidence. |
| tests/ledger_read.rs | 005 006 007 008 009 015 017 018 | Compare complete snapshot against independently enumerated fixture totals; test malformed values, currencies and empty versus missing evidence. |
| tests/exact_balances.rs | 005 006 007 008 009 015 017 018 | Compare complete snapshot against independently enumerated fixture totals; test malformed values, currencies and empty versus missing evidence. |
| tests/trial_balance.rs | 005 006 007 008 009 015 017 018 | Compare complete snapshot against independently enumerated fixture totals; test malformed values, currencies and empty versus missing evidence. |
| tests/subsidiary_ledgers.rs | 005 006 007 008 009 015 017 018 | Compare complete snapshot against independently enumerated fixture totals; test malformed values, currencies and empty versus missing evidence. |
| tests/control_accounts.rs | 011 018 019 020 030 | Test signed variance, explicit tolerance, missing relationships, duplicate matches and diagnostic-only caller figures; no posting side effects. |
| tests/reconciliation.rs | 011 018 019 020 030 | Test signed variance, explicit tolerance, missing relationships, duplicate matches and diagnostic-only caller figures; no posting side effects. |
| tests/reconciliation_errors.rs | 011 018 019 020 030 | Test signed variance, explicit tolerance, missing relationships, duplicate matches and diagnostic-only caller figures; no posting side effects. |
| tests/reconciliation_reports.rs | 011 018 019 020 030 | Test signed variance, explicit tolerance, missing relationships, duplicate matches and diagnostic-only caller figures; no posting side effects. |
| tests/integrity_checks.rs | 003 009 020 021 022 023 024 | Corrupt commitments, truncate history, vary effective and recorded time; require trusted checkpoint for completeness claims. |
| tests/authoritative_evidence.rs | 003 009 020 021 022 023 024 | Corrupt commitments, truncate history, vary effective and recorded time; require trusted checkpoint for completeness claims. |
| tests/history.rs | 003 009 020 021 022 023 024 | Corrupt commitments, truncate history, vary effective and recorded time; require trusted checkpoint for completeness claims. |
| tests/temporal_queries.rs | 003 009 020 021 022 023 024 | Corrupt commitments, truncate history, vary effective and recorded time; require trusted checkpoint for completeness claims. |
| tests/lifecycle.rs | 025 026 027 028 029 | Race approvals against revision changes; inject lost commit response; verify receipt identity, scope and revision; reject stale approvals. |
| tests/lifecycle_concurrency.rs | 025 026 027 028 029 | Race approvals against revision changes; inject lost commit response; verify receipt identity, scope and revision; reject stale approvals. |
| tests/approval_binding.rs | 025 026 027 028 029 | Race approvals against revision changes; inject lost commit response; verify receipt identity, scope and revision; reject stale approvals. |
| tests/posting_receipt.rs | 025 026 027 028 029 | Race approvals against revision changes; inject lost commit response; verify receipt identity, scope and revision; reject stale approvals. |
| tests/transaction_trace.rs | 004 013 024 030 | Trace both directions; preserve reversal multiplicity through Core; reject unauthorized evidence and correction side effects. |
| tests/corrections.rs | 004 013 024 030 | Trace both directions; preserve reversal multiplicity through Core; reject unauthorized evidence and correction side effects. |
| tests/financial_evidence.rs | 004 013 024 030 | Trace both directions; preserve reversal multiplicity through Core; reject unauthorized evidence and correction side effects. |
| tests/projection_consistency.rs | 008 009 015 016 017 035 036 | Concurrent inserts between pages; compare streamed and materialized totals at same snapshot; reject expired or tampered continuation. |
| tests/ledger_views.rs | 008 009 015 016 017 035 036 | Concurrent inserts between pages; compare streamed and materialized totals at same snapshot; reject expired or tampered continuation. |
| tests/pagination.rs | 008 009 015 016 017 035 036 | Concurrent inserts between pages; compare streamed and materialized totals at same snapshot; reject expired or tampered continuation. |
| tests/streaming.rs | 008 009 015 016 017 035 036 | Concurrent inserts between pages; compare streamed and materialized totals at same snapshot; reject expired or tampered continuation. |
| tests/snapshot_consistency.rs | 008 009 015 016 017 035 036 | Concurrent inserts between pages; compare streamed and materialized totals at same snapshot; reject expired or tampered continuation. |
| tests/independent_verification.rs | 021 022 033 037 047 | Inject missing records, corrupt checkpoints, interrupted restoration; never claim full assurance or repair records automatically. |
| tests/financial_diagnostics.rs | 021 022 033 037 047 | Inject missing records, corrupt checkpoints, interrupted restoration; never claim full assurance or repair records automatically. |
| tests/recovery_verification.rs | 021 022 033 037 047 | Inject missing records, corrupt checkpoints, interrupted restoration; never claim full assurance or repair records automatically. |
| tests/portability.rs | 031 032 034 044 046 | Compare identities and exact values before/after migration; distinguish local authority from shared replica; reject partial distributed finality. |
| tests/offline_verification.rs | 031 032 034 044 046 | Compare identities and exact values before/after migration; distinguish local authority from shared replica; reject partial distributed finality. |
| tests/distributed_verification.rs | 031 032 034 044 046 | Compare identities and exact values before/after migration; distinguish local authority from shared replica; reject partial distributed finality. |
| tests/tenant_isolation.rs | 013 014 035 036 037 039 048 | Attempt cross-Book cursor reuse, exhaust budgets, compare old callers; require identical correctness across subscription tiers. |
| tests/resource_exhaustion.rs | 013 014 035 036 037 039 048 | Attempt cross-Book cursor reuse, exhaust budgets, compare old callers; require identical correctness across subscription tiers. |
| tests/compatibility.rs | 013 014 035 036 037 039 048 | Attempt cross-Book cursor reuse, exhaust budgets, compare old callers; require identical correctness across subscription tiers. |
| tests/property_tests.rs | 007 038 040 041 042 043 045 049 050 | Generate balanced and invalid histories, permutations and partitions; preserve regression fixtures; gate readiness on executable evidence. |
| tests/regression_tests.rs | 007 038 040 041 042 043 045 049 050 | Generate balanced and invalid histories, permutations and partitions; preserve regression fixtures; gate readiness on executable evidence. |

## Shared fixtures

- `tests/support/mod.rs`: shared deterministic mod fixture or helper; use real public contracts, explicit scope and reproducible seeds; no fabricated successful receipts.
- `tests/support/fixtures.rs`: shared deterministic fixtures fixture or helper; use real public contracts, explicit scope and reproducible seeds; no fabricated successful receipts.
- `tests/support/books.rs`: shared deterministic books fixture or helper; use real public contracts, explicit scope and reproducible seeds; no fabricated successful receipts.
- `tests/support/accounts.rs`: shared deterministic accounts fixture or helper; use real public contracts, explicit scope and reproducible seeds; no fabricated successful receipts.
- `tests/support/journals.rs`: shared deterministic journals fixture or helper; use real public contracts, explicit scope and reproducible seeds; no fabricated successful receipts.
- `tests/support/balances.rs`: shared deterministic balances fixture or helper; use real public contracts, explicit scope and reproducible seeds; no fabricated successful receipts.
- `tests/support/reconciliation.rs`: shared deterministic reconciliation fixture or helper; use real public contracts, explicit scope and reproducible seeds; no fabricated successful receipts.
- `tests/support/histories.rs`: shared deterministic histories fixture or helper; use real public contracts, explicit scope and reproducible seeds; no fabricated successful receipts.
- `tests/support/documents.rs`: shared deterministic documents fixture or helper; use real public contracts, explicit scope and reproducible seeds; no fabricated successful receipts.
- `tests/support/snapshots.rs`: shared deterministic snapshots fixture or helper; use real public contracts, explicit scope and reproducible seeds; no fabricated successful receipts.
- `tests/support/evidence.rs`: shared deterministic evidence fixture or helper; use real public contracts, explicit scope and reproducible seeds; no fabricated successful receipts.
- `tests/support/generators.rs`: shared deterministic generators fixture or helper; use real public contracts, explicit scope and reproducible seeds; no fabricated successful receipts.
- `tests/support/assertions.rs`: shared deterministic assertions fixture or helper; use real public contracts, explicit scope and reproducible seeds; no fabricated successful receipts.

## Benchmarks

| File | Measurement |
|---|---|
| benches/account_resolution.rs | lookup latency |
| benches/large_account_catalogue.rs | catalogue scaling beyond 2000 |
| benches/journal_queries.rs | filtered query latency |
| benches/ledger_streaming.rs | throughput and peak memory |
| benches/balance_aggregation.rs | exact aggregation throughput |
| benches/trial_balance.rs | complete trial balance latency |
| benches/reconciliation.rs | matching throughput and ambiguity |
| benches/integrity_scanning.rs | scan throughput and coverage |
| benches/temporal_queries.rs | bitemporal query latency |
| benches/transaction_tracing.rs | trace completeness and latency |
| benches/pagination.rs | stable cursor throughput |
| benches/projection_reads.rs | freshness and latency |
| benches/history_verification.rs | verified history throughput |
| benches/resource_consumption.rs | budget enforcement and peak memory |

Every benchmark records dataset size, backend, hardware, build, seed, concurrency, p50/p95/p99 where applicable, peak memory and correctness checks. No fixed throughput claim; compare against reviewed baselines.

## Examples

- `examples/resolve_account.rs`: exercise published service API with explicit Book context; show success and typed failure; never bypass authorization or fabricate financial evidence.
- `examples/read_general_ledger.rs`: exercise published service API with explicit Book context; show success and typed failure; never bypass authorization or fabricate financial evidence.
- `examples/read_account_balance.rs`: exercise published service API with explicit Book context; show success and typed failure; never bypass authorization or fabricate financial evidence.
- `examples/read_trial_balance.rs`: exercise published service API with explicit Book context; show success and typed failure; never bypass authorization or fabricate financial evidence.
- `examples/reconcile_control_account.rs`: exercise published service API with explicit Book context; show success and typed failure; never bypass authorization or fabricate financial evidence.
- `examples/inspect_financial_history.rs`: exercise published service API with explicit Book context; show success and typed failure; never bypass authorization or fabricate financial evidence.
- `examples/query_historical_position.rs`: exercise published service API with explicit Book context; show success and typed failure; never bypass authorization or fabricate financial evidence.
- `examples/trace_transaction.rs`: exercise published service API with explicit Book context; show success and typed failure; never bypass authorization or fabricate financial evidence.
- `examples/verify_financial_integrity.rs`: exercise published service API with explicit Book context; show success and typed failure; never bypass authorization or fabricate financial evidence.
- `examples/verify_restored_history.rs`: exercise published service API with explicit Book context; show success and typed failure; never bypass authorization or fabricate financial evidence.
- `examples/inspect_offline_financial_state.rs`: exercise published service API with explicit Book context; show success and typed failure; never bypass authorization or fabricate financial evidence.

## Cross-layer fault and property qualification

- Run pure Core tests independently of storage. Service integration tests use actual Core APIs; storage conformance runs against supported SQLite and PostgreSQL adapters, not a substitute in-memory success stub.
- Inject faults before commit, after durable commit before acknowledgement, during lifecycle CAS, during pagination, and during restore. Assert no duplicate effects, no false posted status, and explicit uncertain/incomplete outcomes. Recovery must resolve operation identity through authoritative evidence.
- Generate exact decimal inputs, including six-decimal wire cases, negative movements, very large values and incompatible currencies. Compare partitioned aggregation with whole-set aggregation only for identical complete scope and snapshot. Verify no silent rounding or truncation.
- Race period closure and posting in integration layer; race approval and document edits in service layer. Verify history and receipt binding after restart.
- Test offline reads with networking disabled, shared replica divergence and independent local Book authority. Distributed scenarios remain conditional on implemented architecture; unavailable capability is unqualified, not passed.
- Preserve all 18 mandatory regression scenarios and all 25 qualification checklist items in Services §48; this supplement does not replace them. Every LS invariant needs an executable test or explicit architectural review evidence, with unresolved items blocking applicable readiness.

## Execution and evidence gates

Run the actual workspace package tests after resolving the package name from Cargo.toml, then workspace integration checks, `cargo run -p xtask -- boundaries`, and `./scripts/preflight.sh` from the appropriate repository root. Record commit, command, exit code, logs, backend versions, seed, coverage and skipped cases. Verify first-party unsafe prohibition in every integration crate root. Examples must compile against real APIs. Benchmarks must verify outputs before timing. Do not claim readiness from this document or from ZIP integrity. No Core design change is authorized.


#### Cross-design conflict register (revision 11)

# Cross-design conflict register — revision 11

Pinned baseline: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. This register consolidates the previously retrieved design sections and prior amendments. These are normative service-side resolutions, not assertions that every overlap is an existing defect. Core remains unchanged.

| ID | Services sections | Core sections | Conflict or ambiguity | Resolution |
|---|---|---|---|---|
| CR-01 | 12, 46 | 41–42 | Validation wrappers versus reserved Core functions | Delegate; preserve typed errors and exact results; no local validator. |
| CR-02 | 15–16, 42 | 14–19 | Balance formula and normal-side ambiguity | Use one signed movement convention; derive presentation separately; verify via Core. |
| CR-03 | 18–19 | 29 | Tolerance versus exact integrity | Tolerance classifies operational variance only; never authorizes invalid posting. |
| CR-04 | 20, 31 | 21–22, 41 | Duplicate integrity/proof implementation | Services retrieves evidence; Core verifies commitments; missing trusted anchor limits assurance. |
| CR-05 | 22, 30 | 18, 23–25 | Historical query versus period management | Use effective and recorded boundaries; no period close prerequisite for reads. |
| CR-06 | 23, 43 | 12–13, 24–25 | Document posted state versus durable commitment | Require receipt bound to revision and operation; adapter atomically persists transitions; unknown outcome is not success. |
| CR-07 | 25 | 20, 41 | Correction inspection versus reversal validation | Core validates exact reversal; Accounting chooses correction; Services traces effects. |
| CR-08 | 27 | 19, 25 | Projection sequence gap versus movement count | Report sequence lag only unless contiguous one-movement sequence is proven. |
| CR-09 | 29, 38 | 24–25, 37 | Resource limits versus complete totals | Return continuation or explicit incomplete status; never present partial totals as complete. |
| CR-10 | 33–34 | 25–27, 34–36 | Recovery and migration verification versus execution | Services compares evidence; adapter executes recovery and migration; activation requires external authority. |
| CR-11 | 35–36 | 26–27 | Offline authority versus distributed finality | Distinguish independent local Book from replica; partial participant outcome is not global finality. |
| CR-12 | 37 | 28, 42 | Security context versus policy engine | Consume trusted scoped evidence; do not authenticate or independently authorize; bind cursors to scope. |
| CR-13 | 40, 46, 51 | 41–44 | Compatibility versus dependency rules | Preserve existing public surfaces or explicitly migrate; no new dependency exception. |
| CR-14 | 44–45 | 17, 42–43 | Accounting and domain integration versus policy ownership | Consume external policy and evidence; no duplicate accounting, audit, sync or intelligence engine. |
| CR-15 | 47–54 | 44–47 | Design coverage versus production qualification | Require executable evidence, caller migration and boundary gates; design mappings alone do not qualify. |

## Closure rules

Each resolution requires a named implementation owner, source path, caller inventory, acceptance test and evidence reference before implementation closure. Preserve the original feature and replace only competing authority with delegation. If the pinned source differs, stop and rebase the design review; never bypass the blob guard. Unavailable Core target APIs are implementation prerequisites, not permission to invent a fallback financial engine.

## Remaining review

This is a targeted conflict register based on prior retrieved sections, not an exhaustive line-by-line comparison. Verify section references against the exact checkout, inspect actual callers and manifests, reconcile per-file contracts, and execute repository gates before declaring completion.


# Detailed implementation contracts — batch 1

Pinned design baseline: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. These are proposed contracts, not existing Rust signatures. Derived from the previously retrieved inventory and conflict register.

Common requirements: safe Rust; no reverse dependency from Core; Common Money only; bounded resource consumption; typed errors; no confidential diagnostic payloads. Store access only through the existing permitted adapter. Context and result types must be reconciled with actual Graph, BookScope and StoreError callers before implementation. No new dependency exception.

## `src/foundation/mod.rs`
- Input: Approved module interfaces.
- Output: Public exports.
- Algorithm and exclusion: Expose only reviewed service contracts; no computation.
- Acceptance: Private internals cannot be imported externally.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/foundation/types.rs`
- Input: Common and Core types.
- Output: Service envelopes.
- Algorithm and exclusion: Wrap authoritative types without redefining Money or identities.
- Acceptance: Exact amounts survive round trip.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/foundation/identifiers.rs`
- Input: Authoritative identifiers.
- Output: Typed service references.
- Algorithm and exclusion: Validate identifier representation and scope binding; never mint financial IDs.
- Acceptance: Wrong-scope identifier rejected.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/foundation/references.rs`
- Input: Typed source references.
- Output: Bound reference.
- Algorithm and exclusion: Preserve owner, identity and version; resolve through owner.
- Acceptance: Missing reference remains explicit.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/foundation/scope.rs`
- Input: Trusted BookScope.
- Output: Scoped request.
- Algorithm and exclusion: Intersect requested scope with trusted scope; refuse expansion.
- Acceptance: Foreign Book denied.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/foundation/versions.rs`
- Input: Owner version evidence.
- Output: Version binding.
- Algorithm and exclusion: Compare exact version tokens; reject unsupported versions.
- Acceptance: Stale token refused.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/foundation/capabilities.rs`
- Input: Trusted capability evidence.
- Output: Capability reference.
- Algorithm and exclusion: Consume externally evaluated permissions; never grant privileges.
- Acceptance: Caller flag cannot grant access.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/foundation/errors.rs`
- Input: Core and store errors.
- Output: Typed service error.
- Algorithm and exclusion: Preserve cause and retry classification; redact confidential payload.
- Acceptance: Invalid amount not converted to zero.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/foundation/results.rs`
- Input: Value and evidence status.
- Output: Result envelope.
- Algorithm and exclusion: Bind result to scope, snapshot and completeness.
- Acceptance: Partial result cannot claim complete.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/foundation/completeness.rs`
- Input: Coverage and continuation.
- Output: Completeness status.
- Algorithm and exclusion: Require exhausted authoritative coverage before complete.
- Acceptance: Interrupted stream incomplete.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/foundation/consistency.rs`
- Input: Snapshot and watermark evidence.
- Output: Consistency status.
- Algorithm and exclusion: Compare compatible scope and boundary; refuse mismatches.
- Acceptance: Mixed snapshots rejected.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/foundation/provenance.rs`
- Input: Owner references and versions.
- Output: Provenance envelope.
- Algorithm and exclusion: Bind source identity, snapshot and policy without copying confidential documents.
- Acceptance: Missing source disclosed.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/foundation/contracts.rs`
- Input: Reviewed service operations.
- Output: Interface contracts.
- Algorithm and exclusion: Define service boundaries and delegate authoritative financial checks.
- Acceptance: No competing validator.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/context/mod.rs`
- Input: Approved context interfaces.
- Output: Public exports.
- Algorithm and exclusion: Expose trusted construction boundary; hide unchecked constructors.
- Acceptance: Untrusted construction unavailable.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/context/request.rs`
- Input: Caller request.
- Output: Validated request shape.
- Algorithm and exclusion: Parse requested scope and options without granting authority.
- Acceptance: Malformed request rejected.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/context/book_context.rs`
- Input: Trusted Book reference.
- Output: Book-bound context.
- Algorithm and exclusion: Bind every operation to authorized Book.
- Acceptance: Known foreign ID denied.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/context/organisation_context.rs`
- Input: Trusted organisation evidence.
- Output: Organisation binding.
- Algorithm and exclusion: Check Book relationship through authoritative evidence.
- Acceptance: Cross-tenant mismatch denied.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/context/caller_context.rs`
- Input: Trusted caller evidence.
- Output: Actor reference.
- Algorithm and exclusion: Bind actor and delegated authority; ignore self-asserted role.
- Acceptance: Forged actor refused.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/context/financial_context.rs`
- Input: Authoritative financial model.
- Output: Financial context.
- Algorithm and exclusion: Bind account and policy references; delegate invariants to Core.
- Acceptance: Missing required policy fails.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/context/currency_context.rs`
- Input: Book denomination and currency evidence.
- Output: Currency binding.
- Algorithm and exclusion: Preserve denomination and rate references; no FX calculation.
- Acceptance: Mixed denomination rejected.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/context/temporal_context.rs`
- Input: Requested effective and recorded boundaries.
- Output: Temporal context.
- Algorithm and exclusion: Validate boundary representation and delegate temporal integrity.
- Acceptance: Historical cutoff preserved.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/context/policy_context.rs`
- Input: External policy version evidence.
- Output: Policy binding.
- Algorithm and exclusion: Bind applicable revision; never evaluate accounting or security policy independently.
- Acceptance: Stale policy rejected.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/context/snapshot_context.rs`
- Input: Store snapshot token.
- Output: Snapshot binding.
- Algorithm and exclusion: Bind token to Book and query lifetime; never fabricate isolation.
- Acceptance: Expired token fails explicitly.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/context/consistency_context.rs`
- Input: Requested consistency and store evidence.
- Output: Consistency requirement.
- Algorithm and exclusion: Check achieved level against requested level.
- Acceptance: Stale projection not current.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/context/execution_context.rs`
- Input: Trusted budget and cancellation.
- Output: Execution context.
- Algorithm and exclusion: Propagate budget and cancellation to adapters and Core.
- Acceptance: Cancelled work not complete.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/context/evidence_context.rs`
- Input: Evidence references and disclosure scope.
- Output: Evidence binding.
- Algorithm and exclusion: Require authorized references and minimize disclosure.
- Acceptance: Unauthorized evidence omitted or refused explicitly.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.

## `src/context/validation.rs`
- Input: All required context bindings.
- Output: Validated context or error.
- Algorithm and exclusion: Check completeness, scope and compatibility before I/O; delegate financial validity.
- Acceptance: Missing actor or Book fails closed.
- Failure and concurrency: reject invalid or stale required evidence; preserve immutable version bindings; propagate cancellation and typed errors without partial success claims.



# account_resolution — implementation contracts

Baseline: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed contracts, not verified Rust signatures. Module input: trusted purpose/role or identifier, effective date, scoped snapshot. Module output: eligible account candidates and provenance. Module algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search. Module acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.

## `src/account_resolution/mod.rs`

- Input: approved interfaces.
- Output: reviewed exports.
- Algorithm: expose only approved interfaces; no financial computation.
- Acceptance: private implementation not publicly exported.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/request.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: validated request contract.
- Algorithm: normalize request without changing scope or temporal meaning; reject unsupported options.
- Acceptance: invalid request rejected before store access.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/resolver.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: resolver component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate resolver responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/result.rs`

- Input: eligible account candidates and provenance.
- Output: typed result envelope.
- Algorithm: retain provenance, completeness and typed errors without converting failure to success.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/purpose.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: purpose component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate purpose responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/purpose_reference.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: purpose reference component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate purpose reference responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/role_reference.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: role reference component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate role reference responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/resolution_policy.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: resolution policy component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate resolution policy responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/candidates.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: candidates component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate candidates responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/eligibility.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: eligibility component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate eligibility responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/ambiguity.rs`

- Input: eligible candidates and completeness evidence.
- Output: explicit ambiguity outcome.
- Algorithm: retain all authorized candidate identities; never select first match.
- Acceptance: multiple matches do not resolve automatically.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/missing_account.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: missing account component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate missing account responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/inactive_account.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: inactive account component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate inactive account responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/historical_resolution.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: historical resolution component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate historical resolution responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/resolution_evidence.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: resolution evidence component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate resolution evidence responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/batch_resolution.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: batch resolution component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate batch resolution responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/lookup/mod.rs`

- Input: approved interfaces.
- Output: reviewed exports.
- Algorithm: expose only approved interfaces; no financial computation.
- Acceptance: private implementation not publicly exported.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/lookup/by_identifier.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot; identifier selector.
- Output: eligible account candidates and provenance.
- Algorithm: apply exact identifier predicate within authorized snapshot; query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search.
- Acceptance: nonmatching records excluded; two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/lookup/by_purpose.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot; purpose selector.
- Output: eligible account candidates and provenance.
- Algorithm: apply exact purpose predicate within authorized snapshot; query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search.
- Acceptance: nonmatching records excluded; two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/lookup/by_role.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot; role selector.
- Output: eligible account candidates and provenance.
- Algorithm: apply exact role predicate within authorized snapshot; query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search.
- Acceptance: nonmatching records excluded; two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/lookup/by_reference.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot; reference selector.
- Output: eligible account candidates and provenance.
- Algorithm: apply exact reference predicate within authorized snapshot; query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search.
- Acceptance: nonmatching records excluded; two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/lookup/paginated.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: paginated component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate paginated responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/compatibility/mod.rs`

- Input: approved interfaces.
- Output: reviewed exports.
- Algorithm: expose only approved interfaces; no financial computation.
- Acceptance: private implementation not publicly exported.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/compatibility/legacy_name_lookup.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: legacy name lookup component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate legacy name lookup responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/compatibility/legacy_role_mapping.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: legacy role mapping component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate legacy role mapping responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/compatibility/migration_evidence.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: migration evidence component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate migration evidence responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_resolution/compatibility/deprecation.rs`

- Input: trusted purpose/role or identifier, effective date, scoped snapshot.
- Output: deprecation component of eligible account candidates and provenance.
- Algorithm: query authoritative assignments, filter by effective interval and eligibility, return unique match only after complete search; isolate deprecation responsibility and retain source identity.
- Acceptance: two eligible matches remain ambiguous; renamed account resolves by stable identity.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.


# account_reference — implementation contracts

Baseline: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed contracts, not verified Rust signatures. Module input: account identifier and metadata revision. Module output: versioned account descriptor. Module algorithm: read authoritative metadata and preserve classification and hierarchy references; do not infer posting permission. Module acceptance: historical rename preserves identity; wrong Book rejected.

## `src/account_reference/mod.rs`

- Input: approved interfaces.
- Output: reviewed exports.
- Algorithm: expose only approved interfaces; no financial computation.
- Acceptance: private implementation not publicly exported.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_reference/descriptor.rs`

- Input: account identifier and metadata revision.
- Output: descriptor component of versioned account descriptor.
- Algorithm: read authoritative metadata and preserve classification and hierarchy references; do not infer posting permission; isolate descriptor responsibility and retain source identity.
- Acceptance: historical rename preserves identity; wrong Book rejected.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_reference/classification.rs`

- Input: account identifier and metadata revision.
- Output: classification component of versioned account descriptor.
- Algorithm: read authoritative metadata and preserve classification and hierarchy references; do not infer posting permission; isolate classification responsibility and retain source identity.
- Acceptance: historical rename preserves identity; wrong Book rejected.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_reference/normal_balance.rs`

- Input: authoritative classification and exact signed amount.
- Output: normal-side metadata or presentation amount.
- Algorithm: reuse authoritative normal-side convention; convert sign once only.
- Acceptance: credit-normal and debit-normal examples preserve exact value.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_reference/hierarchy_reference.rs`

- Input: account identifier and metadata revision.
- Output: hierarchy reference component of versioned account descriptor.
- Algorithm: read authoritative metadata and preserve classification and hierarchy references; do not infer posting permission; isolate hierarchy reference responsibility and retain source identity.
- Acceptance: historical rename preserves identity; wrong Book rejected.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_reference/parent_reference.rs`

- Input: account identifier and metadata revision.
- Output: parent reference component of versioned account descriptor.
- Algorithm: read authoritative metadata and preserve classification and hierarchy references; do not infer posting permission; isolate parent reference responsibility and retain source identity.
- Acceptance: historical rename preserves identity; wrong Book rejected.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_reference/control_reference.rs`

- Input: account identifier and metadata revision.
- Output: control reference component of versioned account descriptor.
- Algorithm: read authoritative metadata and preserve classification and hierarchy references; do not infer posting permission; isolate control reference responsibility and retain source identity.
- Acceptance: historical rename preserves identity; wrong Book rejected.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_reference/subsidiary_reference.rs`

- Input: account identifier and metadata revision.
- Output: subsidiary reference component of versioned account descriptor.
- Algorithm: read authoritative metadata and preserve classification and hierarchy references; do not infer posting permission; isolate subsidiary reference responsibility and retain source identity.
- Acceptance: historical rename preserves identity; wrong Book rejected.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_reference/status.rs`

- Input: account identifier and metadata revision.
- Output: status component of versioned account descriptor.
- Algorithm: read authoritative metadata and preserve classification and hierarchy references; do not infer posting permission; isolate status responsibility and retain source identity.
- Acceptance: historical rename preserves identity; wrong Book rejected.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_reference/effective_assignment.rs`

- Input: account identifier and metadata revision.
- Output: effective assignment component of versioned account descriptor.
- Algorithm: read authoritative metadata and preserve classification and hierarchy references; do not infer posting permission; isolate effective assignment responsibility and retain source identity.
- Acceptance: historical rename preserves identity; wrong Book rejected.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_reference/historical_descriptor.rs`

- Input: account identifier and metadata revision.
- Output: historical descriptor component of versioned account descriptor.
- Algorithm: read authoritative metadata and preserve classification and hierarchy references; do not infer posting permission; isolate historical descriptor responsibility and retain source identity.
- Acceptance: historical rename preserves identity; wrong Book rejected.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_reference/reference_validation.rs`

- Input: account identifier and metadata revision.
- Output: reference validation component of versioned account descriptor.
- Algorithm: read authoritative metadata and preserve classification and hierarchy references; do not infer posting permission; isolate reference validation responsibility and retain source identity.
- Acceptance: historical rename preserves identity; wrong Book rejected.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/account_reference/lookup.rs`

- Input: account identifier and metadata revision.
- Output: lookup component of versioned account descriptor.
- Algorithm: read authoritative metadata and preserve classification and hierarchy references; do not infer posting permission; isolate lookup responsibility and retain source identity.
- Acceptance: historical rename preserves identity; wrong Book rejected.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.


# principles — implementation contracts

Baseline: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed contracts, not verified Rust signatures. Module input: reference request or proposed journal lines. Module output: advisory reference or Core validation result. Module algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval. Module acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.

## `src/principles/mod.rs`

- Input: approved interfaces.
- Output: reviewed exports.
- Algorithm: expose only approved interfaces; no financial computation.
- Acceptance: private implementation not publicly exported.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/catalogue.rs`

- Input: reference request or proposed journal lines.
- Output: catalogue component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate catalogue responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/account_types.rs`

- Input: reference request or proposed journal lines.
- Output: account types component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate account types responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/normal_balance.rs`

- Input: authoritative classification and exact signed amount.
- Output: normal-side metadata or presentation amount.
- Algorithm: reuse authoritative normal-side convention; convert sign once only.
- Acceptance: credit-normal and debit-normal examples preserve exact value.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/accounting_equation.rs`

- Input: reference request or proposed journal lines.
- Output: accounting equation component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate accounting equation responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/account_rules.rs`

- Input: reference request or proposed journal lines.
- Output: account rules component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate account rules responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/reference_examples.rs`

- Input: reference request or proposed journal lines.
- Output: reference examples component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate reference examples responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/validation_service.rs`

- Input: reference request or proposed journal lines.
- Output: validation service component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate validation service responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/validation_response.rs`

- Input: advisory reference or Core validation result.
- Output: typed validation response envelope.
- Algorithm: retain provenance, completeness and typed errors without converting failure to success.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/templates/mod.rs`

- Input: approved interfaces.
- Output: reviewed exports.
- Algorithm: expose only approved interfaces; no financial computation.
- Acceptance: private implementation not publicly exported.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/templates/reference.rs`

- Input: reference request or proposed journal lines.
- Output: reference component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate reference responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/templates/catalogue.rs`

- Input: reference request or proposed journal lines.
- Output: catalogue component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate catalogue responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/templates/version.rs`

- Input: reference request or proposed journal lines.
- Output: version component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate version responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/templates/parameters.rs`

- Input: reference request or proposed journal lines.
- Output: parameters component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate parameters responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/templates/rendering.rs`

- Input: reference request or proposed journal lines.
- Output: rendering component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate rendering responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/templates/validation.rs`

- Input: reference request or proposed journal lines.
- Output: validation component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate validation responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/suggestions/mod.rs`

- Input: approved interfaces.
- Output: reviewed exports.
- Algorithm: expose only approved interfaces; no financial computation.
- Acceptance: private implementation not publicly exported.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/suggestions/request.rs`

- Input: reference request or proposed journal lines.
- Output: validated request contract.
- Algorithm: normalize request without changing scope or temporal meaning; reject unsupported options.
- Acceptance: invalid request rejected before store access.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/suggestions/result.rs`

- Input: advisory reference or Core validation result.
- Output: typed result envelope.
- Algorithm: retain provenance, completeness and typed errors without converting failure to success.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/suggestions/candidate.rs`

- Input: reference request or proposed journal lines.
- Output: candidate component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate candidate responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/suggestions/ambiguity.rs`

- Input: eligible candidates and completeness evidence.
- Output: explicit ambiguity outcome.
- Algorithm: retain all authorized candidate identities; never select first match.
- Acceptance: multiple matches do not resolve automatically.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/suggestions/explanation.rs`

- Input: reference request or proposed journal lines.
- Output: explanation component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate explanation responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/compatibility/mod.rs`

- Input: approved interfaces.
- Output: reviewed exports.
- Algorithm: expose only approved interfaces; no financial computation.
- Acceptance: private implementation not publicly exported.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/compatibility/legacy_account_types.rs`

- Input: reference request or proposed journal lines.
- Output: legacy account types component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate legacy account types responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/compatibility/legacy_templates.rs`

- Input: reference request or proposed journal lines.
- Output: legacy templates component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate legacy templates responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/principles/compatibility/legacy_responses.rs`

- Input: reference request or proposed journal lines.
- Output: legacy responses component of advisory reference or Core validation result.
- Algorithm: render versioned reference data; delegate financial validation to Core; never confer posting approval; isolate legacy responses responsibility and retain source identity.
- Acceptance: unbalanced proposal rejected by Core; template cannot authorize posting.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.


# journal_read — implementation contracts

Baseline: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed contracts, not verified Rust signatures. Module input: scoped journal query and snapshot. Module output: committed records with completeness evidence. Module algorithm: read adapter records with stable unique ordering; preserve line multiplicity and commit evidence. Module acceptance: pagination across equal timestamps has no omissions or duplicates.

## `src/journal_read/mod.rs`

- Input: approved interfaces.
- Output: reviewed exports.
- Algorithm: expose only approved interfaces; no financial computation.
- Acceptance: private implementation not publicly exported.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/request.rs`

- Input: scoped journal query and snapshot.
- Output: validated request contract.
- Algorithm: normalize request without changing scope or temporal meaning; reject unsupported options.
- Acceptance: invalid request rejected before store access.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/descriptor.rs`

- Input: scoped journal query and snapshot.
- Output: descriptor component of committed records with completeness evidence.
- Algorithm: read adapter records with stable unique ordering; preserve line multiplicity and commit evidence; isolate descriptor responsibility and retain source identity.
- Acceptance: pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/journal_reader.rs`

- Input: scoped journal query and snapshot.
- Output: journal reader component of committed records with completeness evidence.
- Algorithm: read adapter records with stable unique ordering; preserve line multiplicity and commit evidence; isolate journal reader responsibility and retain source identity.
- Acceptance: pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/line_reader.rs`

- Input: scoped journal query and snapshot.
- Output: line reader component of committed records with completeness evidence.
- Algorithm: read adapter records with stable unique ordering; preserve line multiplicity and commit evidence; isolate line reader responsibility and retain source identity.
- Acceptance: pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/journal_detail.rs`

- Input: scoped journal query and snapshot.
- Output: journal detail component of committed records with completeness evidence.
- Algorithm: read adapter records with stable unique ordering; preserve line multiplicity and commit evidence; isolate journal detail responsibility and retain source identity.
- Acceptance: pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/journal_summary.rs`

- Input: scoped journal query and snapshot.
- Output: journal summary component of committed records with completeness evidence.
- Algorithm: read adapter records with stable unique ordering; preserve line multiplicity and commit evidence; isolate journal summary responsibility and retain source identity.
- Acceptance: pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/journal_reference.rs`

- Input: scoped journal query and snapshot.
- Output: journal reference component of committed records with completeness evidence.
- Algorithm: read adapter records with stable unique ordering; preserve line multiplicity and commit evidence; isolate journal reference responsibility and retain source identity.
- Acceptance: pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/source_reference.rs`

- Input: scoped journal query and snapshot.
- Output: source reference component of committed records with completeness evidence.
- Algorithm: read adapter records with stable unique ordering; preserve line multiplicity and commit evidence; isolate source reference responsibility and retain source identity.
- Acceptance: pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/filters.rs`

- Input: scoped journal query and snapshot.
- Output: validated filters contract.
- Algorithm: normalize filters without changing scope or temporal meaning; reject unsupported options.
- Acceptance: invalid filters rejected before store access.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/ordering.rs`

- Input: scoped journal query and snapshot.
- Output: validated ordering contract.
- Algorithm: normalize ordering without changing scope or temporal meaning; reject unsupported options.
- Acceptance: invalid ordering rejected before store access.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/pagination.rs`

- Input: query-bound cursor and snapshot.
- Output: page and continuation or explicit end.
- Algorithm: validate cursor scope/filter/order/snapshot binding; use unique tie breaker; never infer end from arbitrary cap.
- Acceptance: changed filter or scope rejects cursor.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/streaming.rs`

- Input: pinned query and resource budget.
- Output: ordered stream with terminal completeness state.
- Algorithm: apply backpressure and cancellation; preserve continuation; do not silently truncate.
- Acceptance: interrupted stream reports incomplete.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/completeness.rs`

- Input: coverage and terminal adapter evidence.
- Output: complete, incomplete or unknown state.
- Algorithm: require explicit coverage of requested scope; missing evidence is not empty success.
- Acceptance: truncated input cannot be complete.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/readers/mod.rs`

- Input: approved interfaces.
- Output: reviewed exports.
- Algorithm: expose only approved interfaces; no financial computation.
- Acceptance: private implementation not publicly exported.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/readers/by_identifier.rs`

- Input: scoped journal query and snapshot; identifier selector.
- Output: committed records with completeness evidence.
- Algorithm: apply exact identifier predicate within authorized snapshot; read adapter records with stable unique ordering; preserve line multiplicity and commit evidence.
- Acceptance: nonmatching records excluded; pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/readers/by_transaction.rs`

- Input: scoped journal query and snapshot; transaction selector.
- Output: committed records with completeness evidence.
- Algorithm: apply exact transaction predicate within authorized snapshot; read adapter records with stable unique ordering; preserve line multiplicity and commit evidence.
- Acceptance: nonmatching records excluded; pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/readers/by_account.rs`

- Input: scoped journal query and snapshot; account selector.
- Output: committed records with completeness evidence.
- Algorithm: apply exact account predicate within authorized snapshot; read adapter records with stable unique ordering; preserve line multiplicity and commit evidence.
- Acceptance: nonmatching records excluded; pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/readers/by_source.rs`

- Input: scoped journal query and snapshot; source selector.
- Output: committed records with completeness evidence.
- Algorithm: apply exact source predicate within authorized snapshot; read adapter records with stable unique ordering; preserve line multiplicity and commit evidence.
- Acceptance: nonmatching records excluded; pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/readers/by_period.rs`

- Input: scoped journal query and snapshot; period selector.
- Output: committed records with completeness evidence.
- Algorithm: apply exact period predicate within authorized snapshot; read adapter records with stable unique ordering; preserve line multiplicity and commit evidence.
- Acceptance: nonmatching records excluded; pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/readers/by_effective_date.rs`

- Input: scoped journal query and snapshot; effective date selector.
- Output: committed records with completeness evidence.
- Algorithm: apply exact effective date predicate within authorized snapshot; read adapter records with stable unique ordering; preserve line multiplicity and commit evidence.
- Acceptance: nonmatching records excluded; pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/readers/by_recording_time.rs`

- Input: scoped journal query and snapshot; recording time selector.
- Output: committed records with completeness evidence.
- Algorithm: apply exact recording time predicate within authorized snapshot; read adapter records with stable unique ordering; preserve line multiplicity and commit evidence.
- Acceptance: nonmatching records excluded; pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/verification/mod.rs`

- Input: approved interfaces.
- Output: reviewed exports.
- Algorithm: expose only approved interfaces; no financial computation.
- Acceptance: private implementation not publicly exported.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/verification/scope.rs`

- Input: scoped journal query and snapshot.
- Output: scope component of committed records with completeness evidence.
- Algorithm: read adapter records with stable unique ordering; preserve line multiplicity and commit evidence; isolate scope responsibility and retain source identity.
- Acceptance: pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/verification/structure.rs`

- Input: scoped journal query and snapshot.
- Output: structure component of committed records with completeness evidence.
- Algorithm: read adapter records with stable unique ordering; preserve line multiplicity and commit evidence; isolate structure responsibility and retain source identity.
- Acceptance: pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/verification/completeness.rs`

- Input: coverage and terminal adapter evidence.
- Output: complete, incomplete or unknown state.
- Algorithm: require explicit coverage of requested scope; missing evidence is not empty success.
- Acceptance: truncated input cannot be complete.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/journal_read/verification/evidence.rs`

- Input: scoped journal query and snapshot.
- Output: evidence component of committed records with completeness evidence.
- Algorithm: read adapter records with stable unique ordering; preserve line multiplicity and commit evidence; isolate evidence responsibility and retain source identity.
- Acceptance: pagination across equal timestamps has no omissions or duplicates.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.


# ledger_read — implementation contracts

Baseline: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed contracts, not verified Rust signatures. Module input: account or general ledger window and snapshot. Module output: ordered movements and positions. Module algorithm: read committed movements, bind opening position to same snapshot, accumulate exact signed movements. Module acceptance: concurrent writes do not change pinned results.

## `src/ledger_read/mod.rs`

- Input: approved interfaces.
- Output: reviewed exports.
- Algorithm: expose only approved interfaces; no financial computation.
- Acceptance: private implementation not publicly exported.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/ledger_reference.rs`

- Input: account or general ledger window and snapshot.
- Output: ledger reference component of ordered movements and positions.
- Algorithm: read committed movements, bind opening position to same snapshot, accumulate exact signed movements; isolate ledger reference responsibility and retain source identity.
- Acceptance: concurrent writes do not change pinned results.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/request.rs`

- Input: account or general ledger window and snapshot.
- Output: validated request contract.
- Algorithm: normalize request without changing scope or temporal meaning; reject unsupported options.
- Acceptance: invalid request rejected before store access.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/reader.rs`

- Input: account or general ledger window and snapshot.
- Output: reader component of ordered movements and positions.
- Algorithm: read committed movements, bind opening position to same snapshot, accumulate exact signed movements; isolate reader responsibility and retain source identity.
- Acceptance: concurrent writes do not change pinned results.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/account_ledger.rs`

- Input: account or general ledger window and snapshot.
- Output: account ledger component of ordered movements and positions.
- Algorithm: read committed movements, bind opening position to same snapshot, accumulate exact signed movements; isolate account ledger responsibility and retain source identity.
- Acceptance: concurrent writes do not change pinned results.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/general_ledger.rs`

- Input: account or general ledger window and snapshot.
- Output: general ledger component of ordered movements and positions.
- Algorithm: read committed movements, bind opening position to same snapshot, accumulate exact signed movements; isolate general ledger responsibility and retain source identity.
- Acceptance: concurrent writes do not change pinned results.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/ledger_entry.rs`

- Input: account or general ledger window and snapshot.
- Output: ledger entry component of ordered movements and positions.
- Algorithm: read committed movements, bind opening position to same snapshot, accumulate exact signed movements; isolate ledger entry responsibility and retain source identity.
- Acceptance: concurrent writes do not change pinned results.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/ledger_window.rs`

- Input: account or general ledger window and snapshot.
- Output: ledger window component of ordered movements and positions.
- Algorithm: read committed movements, bind opening position to same snapshot, accumulate exact signed movements; isolate ledger window responsibility and retain source identity.
- Acceptance: concurrent writes do not change pinned results.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/opening_position.rs`

- Input: account or general ledger window and snapshot.
- Output: opening position component of ordered movements and positions.
- Algorithm: read committed movements, bind opening position to same snapshot, accumulate exact signed movements; isolate opening position responsibility and retain source identity.
- Acceptance: concurrent writes do not change pinned results.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/closing_position.rs`

- Input: account or general ledger window and snapshot.
- Output: closing position component of ordered movements and positions.
- Algorithm: read committed movements, bind opening position to same snapshot, accumulate exact signed movements; isolate closing position responsibility and retain source identity.
- Acceptance: concurrent writes do not change pinned results.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/movements.rs`

- Input: account or general ledger window and snapshot.
- Output: movements component of ordered movements and positions.
- Algorithm: read committed movements, bind opening position to same snapshot, accumulate exact signed movements; isolate movements responsibility and retain source identity.
- Acceptance: concurrent writes do not change pinned results.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/running_position.rs`

- Input: account or general ledger window and snapshot.
- Output: running position component of ordered movements and positions.
- Algorithm: read committed movements, bind opening position to same snapshot, accumulate exact signed movements; isolate running position responsibility and retain source identity.
- Acceptance: concurrent writes do not change pinned results.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/filters.rs`

- Input: account or general ledger window and snapshot.
- Output: validated filters contract.
- Algorithm: normalize filters without changing scope or temporal meaning; reject unsupported options.
- Acceptance: invalid filters rejected before store access.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/ordering.rs`

- Input: account or general ledger window and snapshot.
- Output: validated ordering contract.
- Algorithm: normalize ordering without changing scope or temporal meaning; reject unsupported options.
- Acceptance: invalid ordering rejected before store access.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/pagination.rs`

- Input: query-bound cursor and snapshot.
- Output: page and continuation or explicit end.
- Algorithm: validate cursor scope/filter/order/snapshot binding; use unique tie breaker; never infer end from arbitrary cap.
- Acceptance: changed filter or scope rejects cursor.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/streaming.rs`

- Input: pinned query and resource budget.
- Output: ordered stream with terminal completeness state.
- Algorithm: apply backpressure and cancellation; preserve continuation; do not silently truncate.
- Acceptance: interrupted stream reports incomplete.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/historical_reader.rs`

- Input: account or general ledger window and snapshot.
- Output: historical reader component of ordered movements and positions.
- Algorithm: read committed movements, bind opening position to same snapshot, accumulate exact signed movements; isolate historical reader responsibility and retain source identity.
- Acceptance: concurrent writes do not change pinned results.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/consistency.rs`

- Input: account or general ledger window and snapshot.
- Output: consistency component of ordered movements and positions.
- Algorithm: read committed movements, bind opening position to same snapshot, accumulate exact signed movements; isolate consistency responsibility and retain source identity.
- Acceptance: concurrent writes do not change pinned results.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/ledger_read/completeness.rs`

- Input: coverage and terminal adapter evidence.
- Output: complete, incomplete or unknown state.
- Algorithm: require explicit coverage of requested scope; missing evidence is not empty success.
- Acceptance: truncated input cannot be complete.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.


# balances — implementation contracts

Baseline: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed contracts, not verified Rust signatures. Module input: account set, denomination, window and snapshot. Module output: exact Money totals and provenance. Module algorithm: aggregate compatible committed movements using Common Money; delegate integrity checks to Core. Module acceptance: mixed currencies separated; incomplete input cannot produce complete total.

## `src/balances/mod.rs`

- Input: approved interfaces.
- Output: reviewed exports.
- Algorithm: expose only approved interfaces; no financial computation.
- Acceptance: private implementation not publicly exported.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/request.rs`

- Input: account set, denomination, window and snapshot.
- Output: validated request contract.
- Algorithm: normalize request without changing scope or temporal meaning; reject unsupported options.
- Acceptance: invalid request rejected before store access.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/balance_reader.rs`

- Input: account set, denomination, window and snapshot.
- Output: balance reader component of exact Money totals and provenance.
- Algorithm: aggregate compatible committed movements using Common Money; delegate integrity checks to Core; isolate balance reader responsibility and retain source identity.
- Acceptance: mixed currencies separated; incomplete input cannot produce complete total.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/balance_result.rs`

- Input: exact Money totals and provenance.
- Output: typed balance result envelope.
- Algorithm: retain provenance, completeness and typed errors without converting failure to success.
- Acceptance: mixed currencies separated; incomplete input cannot produce complete total.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/balance_basis.rs`

- Input: account set, denomination, window and snapshot.
- Output: balance basis component of exact Money totals and provenance.
- Algorithm: aggregate compatible committed movements using Common Money; delegate integrity checks to Core; isolate balance basis responsibility and retain source identity.
- Acceptance: mixed currencies separated; incomplete input cannot produce complete total.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/opening_balance.rs`

- Input: snapshot and window start.
- Output: exact opening Money.
- Algorithm: aggregate committed movements strictly before start under requested temporal basis.
- Acceptance: boundary movement counted once.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/closing_balance.rs`

- Input: opening Money and signed movements.
- Output: exact closing Money.
- Algorithm: add exact movements to opening; reject incompatible denominations.
- Acceptance: 100 + 25 - 40 = 85.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/running_balance.rs`

- Input: account set, denomination, window and snapshot.
- Output: running balance component of exact Money totals and provenance.
- Algorithm: aggregate compatible committed movements using Common Money; delegate integrity checks to Core; isolate running balance responsibility and retain source identity.
- Acceptance: mixed currencies separated; incomplete input cannot produce complete total.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/debit_total.rs`

- Input: committed debit movements.
- Output: exact debit total.
- Algorithm: sum debit-side amounts without float conversion.
- Acceptance: 0.1 + 0.2 = 0.3 exactly.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/credit_total.rs`

- Input: committed credit movements.
- Output: exact credit total.
- Algorithm: sum credit-side amounts without float conversion.
- Acceptance: large exact values retain precision.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/net_movement.rs`

- Input: account set, denomination, window and snapshot.
- Output: net movement component of exact Money totals and provenance.
- Algorithm: aggregate compatible committed movements using Common Money; delegate integrity checks to Core; isolate net movement responsibility and retain source identity.
- Acceptance: mixed currencies separated; incomplete input cannot produce complete total.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/normal_balance.rs`

- Input: authoritative classification and exact signed amount.
- Output: normal-side metadata or presentation amount.
- Algorithm: reuse authoritative normal-side convention; convert sign once only.
- Acceptance: credit-normal and debit-normal examples preserve exact value.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/historical_balance.rs`

- Input: account set, denomination, window and snapshot.
- Output: historical balance component of exact Money totals and provenance.
- Algorithm: aggregate compatible committed movements using Common Money; delegate integrity checks to Core; isolate historical balance responsibility and retain source identity.
- Acceptance: mixed currencies separated; incomplete input cannot produce complete total.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/currency_balance.rs`

- Input: account set, denomination, window and snapshot.
- Output: currency balance component of exact Money totals and provenance.
- Algorithm: aggregate compatible committed movements using Common Money; delegate integrity checks to Core; isolate currency balance responsibility and retain source identity.
- Acceptance: mixed currencies separated; incomplete input cannot produce complete total.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/dimension_balance.rs`

- Input: account set, denomination, window and snapshot.
- Output: dimension balance component of exact Money totals and provenance.
- Algorithm: aggregate compatible committed movements using Common Money; delegate integrity checks to Core; isolate dimension balance responsibility and retain source identity.
- Acceptance: mixed currencies separated; incomplete input cannot produce complete total.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/account_group_balance.rs`

- Input: account set, denomination, window and snapshot.
- Output: account group balance component of exact Money totals and provenance.
- Algorithm: aggregate compatible committed movements using Common Money; delegate integrity checks to Core; isolate account group balance responsibility and retain source identity.
- Acceptance: mixed currencies separated; incomplete input cannot produce complete total.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/batch_balances.rs`

- Input: account set, denomination, window and snapshot.
- Output: batch balances component of exact Money totals and provenance.
- Algorithm: aggregate compatible committed movements using Common Money; delegate integrity checks to Core; isolate batch balances responsibility and retain source identity.
- Acceptance: mixed currencies separated; incomplete input cannot produce complete total.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/snapshot_binding.rs`

- Input: query and authoritative snapshot token.
- Output: bound result context.
- Algorithm: require identical Book, revision and temporal basis across inputs.
- Acceptance: mixed snapshots rejected.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/derived_balance.rs`

- Input: account set, denomination, window and snapshot.
- Output: derived balance component of exact Money totals and provenance.
- Algorithm: aggregate compatible committed movements using Common Money; delegate integrity checks to Core; isolate derived balance responsibility and retain source identity.
- Acceptance: mixed currencies separated; incomplete input cannot produce complete total.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/discrepancy.rs`

- Input: account set, denomination, window and snapshot.
- Output: discrepancy component of exact Money totals and provenance.
- Algorithm: aggregate compatible committed movements using Common Money; delegate integrity checks to Core; isolate discrepancy responsibility and retain source identity.
- Acceptance: mixed currencies separated; incomplete input cannot produce complete total.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/balances/verification.rs`

- Input: result and authoritative evidence.
- Output: typed verification outcome.
- Algorithm: delegate financial invariants to Core and preserve failure evidence.
- Acceptance: tampered evidence cannot pass.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.


# trial_balance — implementation contracts

Baseline: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed contracts, not verified Rust signatures. Module input: account population, basis, denomination and snapshot. Module output: debit and credit rows and discrepancy. Module algorithm: aggregate exact account positions once, split signed positions by side, delegate integrity checks; distinguish hypothetical adjustments. Module acceptance: equal totals do not imply correct classification; incomplete population flagged.

## `src/trial_balance/mod.rs`

- Input: approved interfaces.
- Output: reviewed exports.
- Algorithm: expose only approved interfaces; no financial computation.
- Acceptance: private implementation not publicly exported.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/trial_balance/request.rs`

- Input: account population, basis, denomination and snapshot.
- Output: validated request contract.
- Algorithm: normalize request without changing scope or temporal meaning; reject unsupported options.
- Acceptance: invalid request rejected before store access.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/trial_balance/result.rs`

- Input: debit and credit rows and discrepancy.
- Output: typed result envelope.
- Algorithm: retain provenance, completeness and typed errors without converting failure to success.
- Acceptance: equal totals do not imply correct classification; incomplete population flagged.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/trial_balance/builder.rs`

- Input: account population, basis, denomination and snapshot.
- Output: builder component of debit and credit rows and discrepancy.
- Algorithm: aggregate exact account positions once, split signed positions by side, delegate integrity checks; distinguish hypothetical adjustments; isolate builder responsibility and retain source identity.
- Acceptance: equal totals do not imply correct classification; incomplete population flagged.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/trial_balance/account_rows.rs`

- Input: account population, basis, denomination and snapshot.
- Output: account rows component of debit and credit rows and discrepancy.
- Algorithm: aggregate exact account positions once, split signed positions by side, delegate integrity checks; distinguish hypothetical adjustments; isolate account rows responsibility and retain source identity.
- Acceptance: equal totals do not imply correct classification; incomplete population flagged.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/trial_balance/opening_trial_balance.rs`

- Input: account population, basis, denomination and snapshot.
- Output: opening trial balance component of debit and credit rows and discrepancy.
- Algorithm: aggregate exact account positions once, split signed positions by side, delegate integrity checks; distinguish hypothetical adjustments; isolate opening trial balance responsibility and retain source identity.
- Acceptance: equal totals do not imply correct classification; incomplete population flagged.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/trial_balance/movement_trial_balance.rs`

- Input: account population, basis, denomination and snapshot.
- Output: movement trial balance component of debit and credit rows and discrepancy.
- Algorithm: aggregate exact account positions once, split signed positions by side, delegate integrity checks; distinguish hypothetical adjustments; isolate movement trial balance responsibility and retain source identity.
- Acceptance: equal totals do not imply correct classification; incomplete population flagged.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/trial_balance/closing_trial_balance.rs`

- Input: account population, basis, denomination and snapshot.
- Output: closing trial balance component of debit and credit rows and discrepancy.
- Algorithm: aggregate exact account positions once, split signed positions by side, delegate integrity checks; distinguish hypothetical adjustments; isolate closing trial balance responsibility and retain source identity.
- Acceptance: equal totals do not imply correct classification; incomplete population flagged.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/trial_balance/adjusted_trial_balance.rs`

- Input: account population, basis, denomination and snapshot.
- Output: adjusted trial balance component of debit and credit rows and discrepancy.
- Algorithm: aggregate exact account positions once, split signed positions by side, delegate integrity checks; distinguish hypothetical adjustments; isolate adjusted trial balance responsibility and retain source identity.
- Acceptance: equal totals do not imply correct classification; incomplete population flagged.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/trial_balance/historical_trial_balance.rs`

- Input: account population, basis, denomination and snapshot.
- Output: historical trial balance component of debit and credit rows and discrepancy.
- Algorithm: aggregate exact account positions once, split signed positions by side, delegate integrity checks; distinguish hypothetical adjustments; isolate historical trial balance responsibility and retain source identity.
- Acceptance: equal totals do not imply correct classification; incomplete population flagged.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/trial_balance/dimension_trial_balance.rs`

- Input: account population, basis, denomination and snapshot.
- Output: dimension trial balance component of debit and credit rows and discrepancy.
- Algorithm: aggregate exact account positions once, split signed positions by side, delegate integrity checks; distinguish hypothetical adjustments; isolate dimension trial balance responsibility and retain source identity.
- Acceptance: equal totals do not imply correct classification; incomplete population flagged.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/trial_balance/completeness.rs`

- Input: coverage and terminal adapter evidence.
- Output: complete, incomplete or unknown state.
- Algorithm: require explicit coverage of requested scope; missing evidence is not empty success.
- Acceptance: truncated input cannot be complete.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/trial_balance/discrepancy.rs`

- Input: account population, basis, denomination and snapshot.
- Output: discrepancy component of debit and credit rows and discrepancy.
- Algorithm: aggregate exact account positions once, split signed positions by side, delegate integrity checks; distinguish hypothetical adjustments; isolate discrepancy responsibility and retain source identity.
- Acceptance: equal totals do not imply correct classification; incomplete population flagged.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/trial_balance/snapshot_binding.rs`

- Input: query and authoritative snapshot token.
- Output: bound result context.
- Algorithm: require identical Book, revision and temporal basis across inputs.
- Acceptance: mixed snapshots rejected.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.

## `src/trial_balance/verification.rs`

- Input: result and authoritative evidence.
- Output: typed verification outcome.
- Algorithm: delegate financial invariants to Core and preserve failure evidence.
- Acceptance: tampered evidence cannot pass.
- Boundary: Common Money and Core integrity; existing store adapter only. Preserve scope and snapshot; propagate cancellation, resource and evidence errors; no fabricated results.


# subsidiary_ledgers — proposed implementation contracts

Authority: `reconciliation_contracts, balance_integrity`. Read domain-owned subsidiary evidence at the same Book, currency, cutoff and snapshot as control totals; never manufacture missing source records.

## `src/subsidiary_ledgers/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/reference.rs`
- Input: trusted scoped evidence relevant to reference.
- Output: typed reference result with provenance.
- Processing: Service-level reference for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/relationship.rs`
- Input: trusted scoped evidence relevant to relationship.
- Output: typed relationship result with provenance.
- Processing: Service-level relationship for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/reader.rs`
- Input: authorized query and stable cursor.
- Output: records and continuation evidence.
- Processing: read through existing adapter using stable ordering and bounded pages.
- Acceptance: page boundaries do not omit or duplicate records.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/movements.rs`
- Input: trusted scoped evidence relevant to movements.
- Output: typed movements result with provenance.
- Processing: Service-level movements for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/balances.rs`
- Input: trusted scoped evidence relevant to balances.
- Output: typed balances result with provenance.
- Processing: Produce balances from exact scoped Money evidence; reject incompatible currencies or incomplete inputs. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/control_relationship.rs`
- Input: trusted scoped evidence relevant to control relationship.
- Output: typed control relationship result with provenance.
- Processing: Service-level control relationship for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/snapshot_binding.rs`
- Input: trusted adapter snapshot and requested scope.
- Output: bound snapshot reference.
- Processing: check scope, revision and cutoff compatibility; reject mismatch.
- Acceptance: mixed snapshots refused.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/discrepancy.rs`
- Input: trusted scoped evidence relevant to discrepancy.
- Output: typed discrepancy result with provenance.
- Processing: Service-level discrepancy for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/views/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/views/entity_view.rs`
- Input: trusted scoped evidence relevant to entity view.
- Output: typed entity view result with provenance.
- Processing: Service-level entity view for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/views/account_view.rs`
- Input: trusted scoped evidence relevant to account view.
- Output: typed account view result with provenance.
- Processing: Service-level account view for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/views/transaction_view.rs`
- Input: trusted scoped evidence relevant to transaction view.
- Output: typed transaction view result with provenance.
- Processing: Service-level transaction view for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/views/dimension_view.rs`
- Input: trusted scoped evidence relevant to dimension view.
- Output: typed dimension view result with provenance.
- Processing: Service-level dimension view for subsidiary ledgers; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/verification/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/verification/relationship.rs`
- Input: trusted scoped evidence relevant to relationship.
- Output: typed relationship result with provenance.
- Processing: Coordinate relationship evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/verification/scope.rs`
- Input: trusted scoped evidence relevant to scope.
- Output: typed scope result with provenance.
- Processing: Coordinate scope evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/verification/balance.rs`
- Input: trusted scoped evidence relevant to balance.
- Output: typed balance result with provenance.
- Processing: Coordinate balance evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/subsidiary_ledgers/verification/completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# control_accounts — proposed implementation contracts

Authority: `reconciliation_contracts, monetary`. Compute signed actual minus expected with exact Money; retain absolute variance and nonzero tolerance results; configuration and correction approval remain external.

## `src/control_accounts/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/reference.rs`
- Input: trusted scoped evidence relevant to reference.
- Output: typed reference result with provenance.
- Processing: Service-level reference for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/descriptor.rs`
- Input: trusted scoped evidence relevant to descriptor.
- Output: typed descriptor result with provenance.
- Processing: Service-level descriptor for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/relationship.rs`
- Input: trusted scoped evidence relevant to relationship.
- Output: typed relationship result with provenance.
- Processing: Service-level relationship for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/relationship_version.rs`
- Input: trusted scoped evidence relevant to relationship version.
- Output: typed relationship version result with provenance.
- Processing: Service-level relationship version for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/relationship_reader.rs`
- Input: authorized query and stable cursor.
- Output: records and continuation evidence.
- Processing: read through existing adapter using stable ordering and bounded pages.
- Acceptance: page boundaries do not omit or duplicate records.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/control_balance.rs`
- Input: trusted scoped evidence relevant to control balance.
- Output: typed control balance result with provenance.
- Processing: Produce control balance from exact scoped Money evidence; reject incompatible currencies or incomplete inputs. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/subsidiary_balance.rs`
- Input: trusted scoped evidence relevant to subsidiary balance.
- Output: typed subsidiary balance result with provenance.
- Processing: Produce subsidiary balance from exact scoped Money evidence; reject incompatible currencies or incomplete inputs. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/expected_balance.rs`
- Input: trusted scoped evidence relevant to expected balance.
- Output: typed expected balance result with provenance.
- Processing: Produce expected balance from exact scoped Money evidence; reject incompatible currencies or incomplete inputs. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/actual_balance.rs`
- Input: trusted scoped evidence relevant to actual balance.
- Output: typed actual balance result with provenance.
- Processing: Produce actual balance from exact scoped Money evidence; reject incompatible currencies or incomplete inputs. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/variance.rs`
- Input: compatible actual and expected Money.
- Output: signed and absolute variance.
- Processing: subtract expected from actual exactly; never round to zero.
- Acceptance: nonzero tolerated difference remains nonzero.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/reconciliation_policy.rs`
- Input: trusted scoped evidence relevant to reconciliation policy.
- Output: typed reconciliation policy result with provenance.
- Processing: Service-level reconciliation policy for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/reconciliation_result.rs`
- Input: trusted scoped evidence relevant to reconciliation result.
- Output: typed reconciliation result result with provenance.
- Processing: Service-level reconciliation result for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/classifications/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/classifications/control_type.rs`
- Input: trusted scoped evidence relevant to control type.
- Output: typed control type result with provenance.
- Processing: Service-level control type for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/classifications/error_type.rs`
- Input: trusted scoped evidence relevant to error type.
- Output: typed error type result with provenance.
- Processing: Service-level error type for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/classifications/severity.rs`
- Input: trusted scoped evidence relevant to severity.
- Output: typed severity result with provenance.
- Processing: Service-level severity for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/classifications/catalogue.rs`
- Input: trusted scoped evidence relevant to catalogue.
- Output: typed catalogue result with provenance.
- Processing: Service-level catalogue for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/errors/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/errors/record.rs`
- Input: trusted scoped evidence relevant to record.
- Output: typed record result with provenance.
- Processing: Service-level record for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/errors/reader.rs`
- Input: authorized query and stable cursor.
- Output: records and continuation evidence.
- Processing: read through existing adapter using stable ordering and bounded pages.
- Acceptance: page boundaries do not omit or duplicate records.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/errors/registration.rs`
- Input: trusted scoped evidence relevant to registration.
- Output: typed registration result with provenance.
- Processing: Service-level registration for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/errors/assignment.rs`
- Input: trusted scoped evidence relevant to assignment.
- Output: typed assignment result with provenance.
- Processing: Service-level assignment for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/errors/resolution.rs`
- Input: trusted scoped evidence relevant to resolution.
- Output: typed resolution result with provenance.
- Processing: Service-level resolution for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/errors/write_off_reference.rs`
- Input: trusted scoped evidence relevant to write off reference.
- Output: typed write off reference result with provenance.
- Processing: Service-level write off reference for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/errors/history.rs`
- Input: trusted scoped evidence relevant to history.
- Output: typed history result with provenance.
- Processing: Service-level history for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/reports/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/reports/report.rs`
- Input: trusted scoped evidence relevant to report.
- Output: typed report result with provenance.
- Processing: Service-level report for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/reports/builder.rs`
- Input: trusted scoped evidence relevant to builder.
- Output: typed builder result with provenance.
- Processing: Service-level builder for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/reports/snapshot.rs`
- Input: trusted adapter snapshot and requested scope.
- Output: bound snapshot reference.
- Processing: check scope, revision and cutoff compatibility; reject mismatch.
- Acceptance: mixed snapshots refused.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/reports/summary.rs`
- Input: trusted scoped evidence relevant to summary.
- Output: typed summary result with provenance.
- Processing: Service-level summary for control accounts; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/reports/reader.rs`
- Input: authorized query and stable cursor.
- Output: records and continuation evidence.
- Processing: read through existing adapter using stable ordering and bounded pages.
- Acceptance: page boundaries do not omit or duplicate records.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/reports/completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/verification/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/verification/relationship.rs`
- Input: trusted scoped evidence relevant to relationship.
- Output: typed relationship result with provenance.
- Processing: Coordinate relationship evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/verification/balance.rs`
- Input: trusted scoped evidence relevant to balance.
- Output: typed balance result with provenance.
- Processing: Coordinate balance evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/verification/evidence.rs`
- Input: trusted scoped evidence relevant to evidence.
- Output: typed evidence result with provenance.
- Processing: Coordinate evidence evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/control_accounts/verification/result.rs`
- Input: trusted scoped evidence relevant to result.
- Output: typed result result with provenance.
- Processing: Coordinate result evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# reconciliation — proposed implementation contracts

Authority: `reconciliation_contracts, transaction`. Match scoped evidence without double consumption; preserve ambiguity and unmatched records; never post corrections automatically.

## `src/reconciliation/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/request.rs`
- Input: trusted scoped evidence relevant to request.
- Output: typed request result with provenance.
- Processing: Service-level request for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/context.rs`
- Input: trusted scoped evidence relevant to context.
- Output: typed context result with provenance.
- Processing: Service-level context for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/result.rs`
- Input: trusted scoped evidence relevant to result.
- Output: typed result result with provenance.
- Processing: Service-level result for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/session.rs`
- Input: trusted scoped evidence relevant to session.
- Output: typed session result with provenance.
- Processing: Service-level session for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/reconciliation_reference.rs`
- Input: trusted scoped evidence relevant to reconciliation reference.
- Output: typed reconciliation reference result with provenance.
- Processing: Service-level reconciliation reference for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/evidence.rs`
- Input: trusted scoped evidence relevant to evidence.
- Output: typed evidence result with provenance.
- Processing: Service-level evidence for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/variance.rs`
- Input: compatible actual and expected Money.
- Output: signed and absolute variance.
- Processing: subtract expected from actual exactly; never round to zero.
- Acceptance: nonzero tolerated difference remains nonzero.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/tolerance_policy.rs`
- Input: trusted scoped evidence relevant to tolerance policy.
- Output: typed tolerance policy result with provenance.
- Processing: Service-level tolerance policy for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/consistency.rs`
- Input: trusted scoped evidence relevant to consistency.
- Output: typed consistency result with provenance.
- Processing: Service-level consistency for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/matching/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/matching/reference_match.rs`
- Input: trusted scoped evidence relevant to reference match.
- Output: typed reference match result with provenance.
- Processing: Service-level reference match for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/matching/exact_amount_match.rs`
- Input: trusted scoped evidence relevant to exact amount match.
- Output: typed exact amount match result with provenance.
- Processing: Service-level exact amount match for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/matching/identity_match.rs`
- Input: trusted scoped evidence relevant to identity match.
- Output: typed identity match result with provenance.
- Processing: Service-level identity match for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/matching/date_constraints.rs`
- Input: trusted scoped evidence relevant to date constraints.
- Output: typed date constraints result with provenance.
- Processing: Service-level date constraints for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/matching/candidate.rs`
- Input: trusted scoped evidence relevant to candidate.
- Output: typed candidate result with provenance.
- Processing: Service-level candidate for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/matching/ambiguity.rs`
- Input: trusted scoped evidence relevant to ambiguity.
- Output: typed ambiguity result with provenance.
- Processing: Service-level ambiguity for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/matching/unmatched.rs`
- Input: trusted scoped evidence relevant to unmatched.
- Output: typed unmatched result with provenance.
- Processing: Service-level unmatched for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/discrepancies/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/discrepancies/missing_record.rs`
- Input: trusted scoped evidence relevant to missing record.
- Output: typed missing record result with provenance.
- Processing: Service-level missing record for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/discrepancies/duplicate_record.rs`
- Input: trusted scoped evidence relevant to duplicate record.
- Output: typed duplicate record result with provenance.
- Processing: Service-level duplicate record for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/discrepancies/amount_mismatch.rs`
- Input: trusted scoped evidence relevant to amount mismatch.
- Output: typed amount mismatch result with provenance.
- Processing: Service-level amount mismatch for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/discrepancies/currency_mismatch.rs`
- Input: trusted scoped evidence relevant to currency mismatch.
- Output: typed currency mismatch result with provenance.
- Processing: Service-level currency mismatch for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/discrepancies/classification_mismatch.rs`
- Input: trusted scoped evidence relevant to classification mismatch.
- Output: typed classification mismatch result with provenance.
- Processing: Service-level classification mismatch for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/discrepancies/timing_difference.rs`
- Input: trusted scoped evidence relevant to timing difference.
- Output: typed timing difference result with provenance.
- Processing: Service-level timing difference for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/discrepancies/scope_mismatch.rs`
- Input: trusted scoped evidence relevant to scope mismatch.
- Output: typed scope mismatch result with provenance.
- Processing: Service-level scope mismatch for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/sessions/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/sessions/initiation.rs`
- Input: trusted scoped evidence relevant to initiation.
- Output: typed initiation result with provenance.
- Processing: Service-level initiation for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/sessions/progress.rs`
- Input: trusted scoped evidence relevant to progress.
- Output: typed progress result with provenance.
- Processing: Service-level progress for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/sessions/checkpoint.rs`
- Input: trusted scoped evidence relevant to checkpoint.
- Output: typed checkpoint result with provenance.
- Processing: Service-level checkpoint for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/sessions/completion.rs`
- Input: trusted scoped evidence relevant to completion.
- Output: typed completion result with provenance.
- Processing: Service-level completion for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/sessions/history.rs`
- Input: trusted scoped evidence relevant to history.
- Output: typed history result with provenance.
- Processing: Service-level history for reconciliation; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/verification/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/verification/matching.rs`
- Input: trusted scoped evidence relevant to matching.
- Output: typed matching result with provenance.
- Processing: Coordinate matching evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/verification/evidence.rs`
- Input: trusted scoped evidence relevant to evidence.
- Output: typed evidence result with provenance.
- Processing: Coordinate evidence evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/verification/completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/reconciliation/verification/result.rs`
- Input: trusted scoped evidence relevant to result.
- Output: typed result result with provenance.
- Processing: Coordinate result evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# financial_integrity — proposed implementation contracts

Authority: `invariants, integrity, verification, persistence_contracts`. Retrieve authoritative evidence and delegate financial predicates to Core; distinguish diagnostic, incomplete, failed and independently verified outcomes.

## `src/financial_integrity/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/request.rs`
- Input: trusted scoped evidence relevant to request.
- Output: typed request result with provenance.
- Processing: Service-level request for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/context.rs`
- Input: trusted scoped evidence relevant to context.
- Output: typed context result with provenance.
- Processing: Service-level context for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/result.rs`
- Input: trusted scoped evidence relevant to result.
- Output: typed result result with provenance.
- Processing: Service-level result for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/engine.rs`
- Input: trusted scoped evidence relevant to engine.
- Output: typed engine result with provenance.
- Processing: Service-level engine for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/check_reference.rs`
- Input: trusted scoped evidence relevant to check reference.
- Output: typed check reference result with provenance.
- Processing: Service-level check reference for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/check_catalogue.rs`
- Input: trusted scoped evidence relevant to check catalogue.
- Output: typed check catalogue result with provenance.
- Processing: Service-level check catalogue for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/check_scope.rs`
- Input: trusted scoped evidence relevant to check scope.
- Output: typed check scope result with provenance.
- Processing: Service-level check scope for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/check_status.rs`
- Input: trusted scoped evidence relevant to check status.
- Output: typed check status result with provenance.
- Processing: Service-level check status for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/evidence.rs`
- Input: trusted scoped evidence relevant to evidence.
- Output: typed evidence result with provenance.
- Processing: Service-level evidence for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/assurance.rs`
- Input: trusted scoped evidence relevant to assurance.
- Output: typed assurance result with provenance.
- Processing: Service-level assurance for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/checks/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/checks/journal_balance.rs`
- Input: trusted scoped evidence relevant to journal balance.
- Output: typed journal balance result with provenance.
- Processing: Acquire scoped evidence for journal balance; invoke authoritative predicate and report coverage. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/checks/trial_balance.rs`
- Input: trusted scoped evidence relevant to trial balance.
- Output: typed trial balance result with provenance.
- Processing: Acquire scoped evidence for trial balance; invoke authoritative predicate and report coverage. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/checks/account_balance.rs`
- Input: trusted scoped evidence relevant to account balance.
- Output: typed account balance result with provenance.
- Processing: Acquire scoped evidence for account balance; invoke authoritative predicate and report coverage. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/checks/journal_structure.rs`
- Input: trusted scoped evidence relevant to journal structure.
- Output: typed journal structure result with provenance.
- Processing: Acquire scoped evidence for journal structure; invoke authoritative predicate and report coverage. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/checks/hash_integrity.rs`
- Input: trusted scoped evidence relevant to hash integrity.
- Output: typed hash integrity result with provenance.
- Processing: Acquire scoped evidence for hash integrity; invoke authoritative predicate and report coverage. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/checks/history_continuity.rs`
- Input: trusted scoped evidence relevant to history continuity.
- Output: typed history continuity result with provenance.
- Processing: Acquire scoped evidence for history continuity; invoke authoritative predicate and report coverage. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/checks/record_completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/checks/duplicate_identity.rs`
- Input: trusted scoped evidence relevant to duplicate identity.
- Output: typed duplicate identity result with provenance.
- Processing: Acquire scoped evidence for duplicate identity; invoke authoritative predicate and report coverage. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/checks/reference_integrity.rs`
- Input: trusted scoped evidence relevant to reference integrity.
- Output: typed reference integrity result with provenance.
- Processing: Acquire scoped evidence for reference integrity; invoke authoritative predicate and report coverage. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/checks/correction_integrity.rs`
- Input: trusted scoped evidence relevant to correction integrity.
- Output: typed correction integrity result with provenance.
- Processing: Acquire scoped evidence for correction integrity; invoke authoritative predicate and report coverage. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/checks/currency_integrity.rs`
- Input: trusted scoped evidence relevant to currency integrity.
- Output: typed currency integrity result with provenance.
- Processing: Acquire scoped evidence for currency integrity; invoke authoritative predicate and report coverage. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/checks/scope_integrity.rs`
- Input: trusted scoped evidence relevant to scope integrity.
- Output: typed scope integrity result with provenance.
- Processing: Acquire scoped evidence for scope integrity; invoke authoritative predicate and report coverage. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/checks/period_integrity.rs`
- Input: trusted scoped evidence relevant to period integrity.
- Output: typed period integrity result with provenance.
- Processing: Acquire scoped evidence for period integrity; invoke authoritative predicate and report coverage. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/checks/projection_integrity.rs`
- Input: trusted scoped evidence relevant to projection integrity.
- Output: typed projection integrity result with provenance.
- Processing: Acquire scoped evidence for projection integrity; invoke authoritative predicate and report coverage. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/execution/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/execution/plan.rs`
- Input: trusted scoped evidence relevant to plan.
- Output: typed plan result with provenance.
- Processing: Service-level plan for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/execution/runner.rs`
- Input: trusted scoped evidence relevant to runner.
- Output: typed runner result with provenance.
- Processing: Service-level runner for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/execution/batch.rs`
- Input: trusted scoped evidence relevant to batch.
- Output: typed batch result with provenance.
- Processing: Service-level batch for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/execution/incremental.rs`
- Input: trusted scoped evidence relevant to incremental.
- Output: typed incremental result with provenance.
- Processing: Service-level incremental for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/execution/checkpoint.rs`
- Input: trusted scoped evidence relevant to checkpoint.
- Output: typed checkpoint result with provenance.
- Processing: Service-level checkpoint for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/execution/progress.rs`
- Input: trusted scoped evidence relevant to progress.
- Output: typed progress result with provenance.
- Processing: Service-level progress for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/execution/cancellation.rs`
- Input: trusted scoped evidence relevant to cancellation.
- Output: typed cancellation result with provenance.
- Processing: Service-level cancellation for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/findings/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/findings/finding.rs`
- Input: trusted scoped evidence relevant to finding.
- Output: typed finding result with provenance.
- Processing: Service-level finding for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/findings/classification.rs`
- Input: trusted scoped evidence relevant to classification.
- Output: typed classification result with provenance.
- Processing: Service-level classification for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/findings/severity.rs`
- Input: trusted scoped evidence relevant to severity.
- Output: typed severity result with provenance.
- Processing: Service-level severity for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/findings/affected_records.rs`
- Input: trusted scoped evidence relevant to affected records.
- Output: typed affected records result with provenance.
- Processing: Service-level affected records for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/findings/evidence.rs`
- Input: trusted scoped evidence relevant to evidence.
- Output: typed evidence result with provenance.
- Processing: Service-level evidence for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/findings/remediation_reference.rs`
- Input: trusted scoped evidence relevant to remediation reference.
- Output: typed remediation reference result with provenance.
- Processing: Service-level remediation reference for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/reports/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/reports/report.rs`
- Input: trusted scoped evidence relevant to report.
- Output: typed report result with provenance.
- Processing: Service-level report for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/reports/summary.rs`
- Input: trusted scoped evidence relevant to summary.
- Output: typed summary result with provenance.
- Processing: Service-level summary for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/reports/coverage.rs`
- Input: trusted scoped evidence relevant to coverage.
- Output: typed coverage result with provenance.
- Processing: Service-level coverage for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/reports/limitations.rs`
- Input: trusted scoped evidence relevant to limitations.
- Output: typed limitations result with provenance.
- Processing: Service-level limitations for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/reports/historical_report.rs`
- Input: trusted scoped evidence relevant to historical report.
- Output: typed historical report result with provenance.
- Processing: Service-level historical report for financial integrity; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_integrity/reports/reader.rs`
- Input: authorized query and stable cursor.
- Output: records and continuation evidence.
- Processing: read through existing adapter using stable ordering and bounded pages.
- Acceptance: page boundaries do not omit or duplicate records.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# history — proposed implementation contracts

Authority: `integrity, temporal, persistence_contracts`. Read immutable history with stable ordering and coverage; use Core continuity checks and database snapshots, never rewrite committed history.

## `src/history/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/history_reference.rs`
- Input: trusted scoped evidence relevant to history reference.
- Output: typed history reference result with provenance.
- Processing: Service-level history reference for history; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/request.rs`
- Input: trusted scoped evidence relevant to request.
- Output: typed request result with provenance.
- Processing: Service-level request for history; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/reader.rs`
- Input: authorized query and stable cursor.
- Output: records and continuation evidence.
- Processing: read through existing adapter using stable ordering and bounded pages.
- Acceptance: page boundaries do not omit or duplicate records.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/entry_history.rs`
- Input: trusted scoped evidence relevant to entry history.
- Output: typed entry history result with provenance.
- Processing: Service-level entry history for history; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/account_history.rs`
- Input: trusted scoped evidence relevant to account history.
- Output: typed account history result with provenance.
- Processing: Service-level account history for history; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/transaction_history.rs`
- Input: trusted scoped evidence relevant to transaction history.
- Output: typed transaction history result with provenance.
- Processing: Service-level transaction history for history; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/correction_history.rs`
- Input: trusted scoped evidence relevant to correction history.
- Output: typed correction history result with provenance.
- Processing: Service-level correction history for history; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/lifecycle_history.rs`
- Input: trusted scoped evidence relevant to lifecycle history.
- Output: typed lifecycle history result with provenance.
- Processing: Service-level lifecycle history for history; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/source_history.rs`
- Input: trusted scoped evidence relevant to source history.
- Output: typed source history result with provenance.
- Processing: Service-level source history for history; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/historical_metadata.rs`
- Input: trusted scoped evidence relevant to historical metadata.
- Output: typed historical metadata result with provenance.
- Processing: Service-level historical metadata for history; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/sequence.rs`
- Input: trusted scoped evidence relevant to sequence.
- Output: typed sequence result with provenance.
- Processing: Service-level sequence for history; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/ordering.rs`
- Input: trusted scoped evidence relevant to ordering.
- Output: typed ordering result with provenance.
- Processing: Service-level ordering for history; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/history_segment.rs`
- Input: trusted scoped evidence relevant to history segment.
- Output: typed history segment result with provenance.
- Processing: Service-level history segment for history; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/continuity.rs`
- Input: trusted scoped evidence relevant to continuity.
- Output: typed continuity result with provenance.
- Processing: Service-level continuity for history; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/pagination.rs`
- Input: trusted scoped evidence relevant to pagination.
- Output: typed pagination result with provenance.
- Processing: Service-level pagination for history; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/streaming.rs`
- Input: trusted scoped evidence relevant to streaming.
- Output: typed streaming result with provenance.
- Processing: Service-level streaming for history; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/history/verification.rs`
- Input: trusted scoped evidence relevant to verification.
- Output: typed verification result with provenance.
- Processing: Coordinate verification evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# temporal — proposed implementation contracts

Authority: `temporal, persistence_contracts`. Bind effective and recorded cutoffs independently; retain original policy, classification and currency references; use database temporal reads and Core semantics.

## `src/temporal/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/request.rs`
- Input: trusted scoped evidence relevant to request.
- Output: typed request result with provenance.
- Processing: Service-level request for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/effective_time.rs`
- Input: trusted scoped evidence relevant to effective time.
- Output: typed effective time result with provenance.
- Processing: Service-level effective time for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/recorded_time.rs`
- Input: trusted scoped evidence relevant to recorded time.
- Output: typed recorded time result with provenance.
- Processing: Service-level recorded time for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/transaction_time.rs`
- Input: trusted scoped evidence relevant to transaction time.
- Output: typed transaction time result with provenance.
- Processing: Service-level transaction time for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/approval_time.rs`
- Input: trusted actor, document revision and approval evidence.
- Output: revision-bound approval outcome.
- Processing: check evidence against current revision and policy; commit through adapter CAS where applicable.
- Acceptance: modified document invalidates prior approval.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/synchronisation_time.rs`
- Input: trusted scoped evidence relevant to synchronisation time.
- Output: typed synchronisation time result with provenance.
- Processing: Service-level synchronisation time for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/financial_window.rs`
- Input: trusted scoped evidence relevant to financial window.
- Output: typed financial window result with provenance.
- Processing: Service-level financial window for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/historical_position.rs`
- Input: trusted scoped evidence relevant to historical position.
- Output: typed historical position result with provenance.
- Processing: Service-level historical position for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/historical_policy.rs`
- Input: trusted scoped evidence relevant to historical policy.
- Output: typed historical policy result with provenance.
- Processing: Service-level historical policy for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/historical_classification.rs`
- Input: trusted scoped evidence relevant to historical classification.
- Output: typed historical classification result with provenance.
- Processing: Service-level historical classification for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/historical_currency.rs`
- Input: trusted scoped evidence relevant to historical currency.
- Output: typed historical currency result with provenance.
- Processing: Service-level historical currency for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/bitemporal/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/bitemporal/query.rs`
- Input: trusted scoped evidence relevant to query.
- Output: typed query result with provenance.
- Processing: Service-level query for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/bitemporal/effective_view.rs`
- Input: trusted scoped evidence relevant to effective view.
- Output: typed effective view result with provenance.
- Processing: Service-level effective view for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/bitemporal/recorded_view.rs`
- Input: trusted scoped evidence relevant to recorded view.
- Output: typed recorded view result with provenance.
- Processing: Service-level recorded view for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/bitemporal/as_known_at.rs`
- Input: trusted scoped evidence relevant to as known at.
- Output: typed as known at result with provenance.
- Processing: Service-level as known at for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/bitemporal/as_effective_at.rs`
- Input: trusted scoped evidence relevant to as effective at.
- Output: typed as effective at result with provenance.
- Processing: Service-level as effective at for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/bitemporal/subsequent_adjustments.rs`
- Input: trusted scoped evidence relevant to subsequent adjustments.
- Output: typed subsequent adjustments result with provenance.
- Processing: Service-level subsequent adjustments for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/bitemporal/comparison.rs`
- Input: trusted scoped evidence relevant to comparison.
- Output: typed comparison result with provenance.
- Processing: Service-level comparison for temporal; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/verification/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/verification/temporal_scope.rs`
- Input: trusted scoped evidence relevant to temporal scope.
- Output: typed temporal scope result with provenance.
- Processing: Coordinate temporal scope evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/verification/historical_completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/temporal/verification/evidence.rs`
- Input: trusted scoped evidence relevant to evidence.
- Output: typed evidence result with provenance.
- Processing: Coordinate evidence evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# lifecycle — proposed implementation contracts

Authority: `transaction, posting, concurrency_contracts`. Manage document states only; require trusted actor and revision-bound approval; database CAS and immutable transition evidence; posted only after verified committed receipt.

## `src/lifecycle/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/document_reference.rs`
- Input: trusted scoped evidence relevant to document reference.
- Output: typed document reference result with provenance.
- Processing: Service-level document reference for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/document_revision.rs`
- Input: trusted scoped evidence relevant to document revision.
- Output: typed document revision result with provenance.
- Processing: Service-level document revision for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/state.rs`
- Input: trusted scoped evidence relevant to state.
- Output: typed state result with provenance.
- Processing: Service-level state for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/state_reference.rs`
- Input: trusted scoped evidence relevant to state reference.
- Output: typed state reference result with provenance.
- Processing: Service-level state reference for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/state_catalogue.rs`
- Input: trusted scoped evidence relevant to state catalogue.
- Output: typed state catalogue result with provenance.
- Processing: Service-level state catalogue for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/lifecycle_policy.rs`
- Input: trusted scoped evidence relevant to lifecycle policy.
- Output: typed lifecycle policy result with provenance.
- Processing: Service-level lifecycle policy for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/lifecycle_version.rs`
- Input: trusted scoped evidence relevant to lifecycle version.
- Output: typed lifecycle version result with provenance.
- Processing: Service-level lifecycle version for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/transition.rs`
- Input: trusted scoped evidence relevant to transition.
- Output: typed transition result with provenance.
- Processing: Service-level transition for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/transition_request.rs`
- Input: trusted scoped evidence relevant to transition request.
- Output: typed transition request result with provenance.
- Processing: Service-level transition request for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/transition_result.rs`
- Input: trusted scoped evidence relevant to transition result.
- Output: typed transition result result with provenance.
- Processing: Service-level transition result for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/transition_context.rs`
- Input: trusted scoped evidence relevant to transition context.
- Output: typed transition context result with provenance.
- Processing: Service-level transition context for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/preconditions.rs`
- Input: trusted scoped evidence relevant to preconditions.
- Output: typed preconditions result with provenance.
- Processing: Service-level preconditions for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/postconditions.rs`
- Input: trusted scoped evidence relevant to postconditions.
- Output: typed postconditions result with provenance.
- Processing: Service-level postconditions for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/actor_evidence.rs`
- Input: trusted scoped evidence relevant to actor evidence.
- Output: typed actor evidence result with provenance.
- Processing: Service-level actor evidence for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/revision_binding.rs`
- Input: trusted scoped evidence relevant to revision binding.
- Output: typed revision binding result with provenance.
- Processing: Service-level revision binding for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/idempotency.rs`
- Input: trusted scoped evidence relevant to idempotency.
- Output: typed idempotency result with provenance.
- Processing: Service-level idempotency for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/concurrency.rs`
- Input: trusted scoped evidence relevant to concurrency.
- Output: typed concurrency result with provenance.
- Processing: Service-level concurrency for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/posting_receipt.rs`
- Input: document revision and authoritative commit receipt.
- Output: verified posting linkage.
- Processing: delegate receipt validation and bind committed identity to document; never infer commit from request.
- Acceptance: missing receipt cannot confirm posting.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/history/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/history/event.rs`
- Input: trusted scoped evidence relevant to event.
- Output: typed event result with provenance.
- Processing: Service-level event for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/history/reader.rs`
- Input: authorized query and stable cursor.
- Output: records and continuation evidence.
- Processing: read through existing adapter using stable ordering and bounded pages.
- Acceptance: page boundaries do not omit or duplicate records.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/history/ordering.rs`
- Input: trusted scoped evidence relevant to ordering.
- Output: typed ordering result with provenance.
- Processing: Service-level ordering for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/history/evidence.rs`
- Input: trusted scoped evidence relevant to evidence.
- Output: typed evidence result with provenance.
- Processing: Service-level evidence for lifecycle; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/history/verification.rs`
- Input: trusted scoped evidence relevant to verification.
- Output: typed verification result with provenance.
- Processing: Coordinate verification evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/transitions/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/transitions/create_draft.rs`
- Input: trusted scoped evidence relevant to create draft.
- Output: typed create draft result with provenance.
- Processing: Coordinate create draft document transition under revision CAS, policy and trusted actor evidence; never commit financial effects directly. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/transitions/submit.rs`
- Input: trusted scoped evidence relevant to submit.
- Output: typed submit result with provenance.
- Processing: Coordinate submit document transition under revision CAS, policy and trusted actor evidence; never commit financial effects directly. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/transitions/return_for_revision.rs`
- Input: trusted scoped evidence relevant to return for revision.
- Output: typed return for revision result with provenance.
- Processing: Coordinate return for revision document transition under revision CAS, policy and trusted actor evidence; never commit financial effects directly. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/transitions/approve.rs`
- Input: trusted scoped evidence relevant to approve.
- Output: typed approve result with provenance.
- Processing: Coordinate approve document transition under revision CAS, policy and trusted actor evidence; never commit financial effects directly. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/transitions/cancel.rs`
- Input: trusted scoped evidence relevant to cancel.
- Output: typed cancel result with provenance.
- Processing: Coordinate cancel document transition under revision CAS, policy and trusted actor evidence; never commit financial effects directly. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/transitions/confirm_posting.rs`
- Input: trusted scoped evidence relevant to confirm posting.
- Output: typed confirm posting result with provenance.
- Processing: Coordinate confirm posting document transition under revision CAS, policy and trusted actor evidence; never commit financial effects directly. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/transitions/archive.rs`
- Input: trusted scoped evidence relevant to archive.
- Output: typed archive result with provenance.
- Processing: Coordinate archive document transition under revision CAS, policy and trusted actor evidence; never commit financial effects directly. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/verification/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/verification/allowed_transition.rs`
- Input: trusted scoped evidence relevant to allowed transition.
- Output: typed allowed transition result with provenance.
- Processing: Coordinate allowed transition evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/verification/revision.rs`
- Input: trusted scoped evidence relevant to revision.
- Output: typed revision result with provenance.
- Processing: Coordinate revision evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/verification/actor.rs`
- Input: trusted scoped evidence relevant to actor.
- Output: typed actor result with provenance.
- Processing: Coordinate actor evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/verification/approval.rs`
- Input: trusted actor, document revision and approval evidence.
- Output: revision-bound approval outcome.
- Processing: check evidence against current revision and policy; commit through adapter CAS where applicable.
- Acceptance: modified document invalidates prior approval.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/verification/posting.rs`
- Input: trusted scoped evidence relevant to posting.
- Output: typed posting result with provenance.
- Processing: Coordinate posting evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/lifecycle/verification/history.rs`
- Input: trusted scoped evidence relevant to history.
- Output: typed history result with provenance.
- Processing: Coordinate history evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# transaction_trace — proposed implementation contracts

Authority: `transaction, posting, integrity`. Traverse authorised provenance edges bidirectionally; bind to snapshot and scope; distinguish inaccessible from missing evidence without leaking cross-Book data.

## `src/transaction_trace/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/request.rs`
- Input: trusted scoped evidence relevant to request.
- Output: typed request result with provenance.
- Processing: Service-level request for transaction trace; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/transaction_reference.rs`
- Input: trusted scoped evidence relevant to transaction reference.
- Output: typed transaction reference result with provenance.
- Processing: Service-level transaction reference for transaction trace; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/source_reference.rs`
- Input: trusted scoped evidence relevant to source reference.
- Output: typed source reference result with provenance.
- Processing: Service-level source reference for transaction trace; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/journal_reference.rs`
- Input: trusted scoped evidence relevant to journal reference.
- Output: typed journal reference result with provenance.
- Processing: Service-level journal reference for transaction trace; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/trace_reader.rs`
- Input: authorized query and stable cursor.
- Output: records and continuation evidence.
- Processing: read through existing adapter using stable ordering and bounded pages.
- Acceptance: page boundaries do not omit or duplicate records.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/trace_graph.rs`
- Input: trusted scoped evidence relevant to trace graph.
- Output: typed trace graph result with provenance.
- Processing: Service-level trace graph for transaction trace; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/financial_effects.rs`
- Input: trusted scoped evidence relevant to financial effects.
- Output: typed financial effects result with provenance.
- Processing: Service-level financial effects for transaction trace; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/source_documents.rs`
- Input: trusted scoped evidence relevant to source documents.
- Output: typed source documents result with provenance.
- Processing: Service-level source documents for transaction trace; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/approval_references.rs`
- Input: trusted actor, document revision and approval evidence.
- Output: revision-bound approval outcome.
- Processing: check evidence against current revision and policy; commit through adapter CAS where applicable.
- Acceptance: modified document invalidates prior approval.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/related_transactions.rs`
- Input: trusted scoped evidence relevant to related transactions.
- Output: typed related transactions result with provenance.
- Processing: Service-level related transactions for transaction trace; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/correction_links.rs`
- Input: trusted scoped evidence relevant to correction links.
- Output: typed correction links result with provenance.
- Processing: Service-level correction links for transaction trace; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/settlement_links.rs`
- Input: trusted scoped evidence relevant to settlement links.
- Output: typed settlement links result with provenance.
- Processing: Service-level settlement links for transaction trace; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/lifecycle_links.rs`
- Input: trusted scoped evidence relevant to lifecycle links.
- Output: typed lifecycle links result with provenance.
- Processing: Service-level lifecycle links for transaction trace; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/integrity_links.rs`
- Input: trusted scoped evidence relevant to integrity links.
- Output: typed integrity links result with provenance.
- Processing: Service-level integrity links for transaction trace; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/cross_book_references.rs`
- Input: trusted scoped evidence relevant to cross book references.
- Output: typed cross book references result with provenance.
- Processing: Service-level cross book references for transaction trace; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/transaction_trace/verification.rs`
- Input: trusted scoped evidence relevant to verification.
- Output: typed verification result with provenance.
- Processing: Coordinate verification evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# corrections — proposed implementation contracts

Authority: `corrections, balance_integrity, temporal`. Inspect committed correction chains; delegate reversal validation to Core; aggregate exact signed effects without double counting; accounting owns correction decisions.

## `src/corrections/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/corrections/correction_reference.rs`
- Input: trusted scoped evidence relevant to correction reference.
- Output: typed correction reference result with provenance.
- Processing: Service-level correction reference for corrections; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/corrections/reader.rs`
- Input: authorized query and stable cursor.
- Output: records and continuation evidence.
- Processing: read through existing adapter using stable ordering and bounded pages.
- Acceptance: page boundaries do not omit or duplicate records.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/corrections/original_journal.rs`
- Input: trusted scoped evidence relevant to original journal.
- Output: typed original journal result with provenance.
- Processing: Service-level original journal for corrections; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/corrections/reversal_journal.rs`
- Input: original and reversal records.
- Output: Core verification outcome.
- Processing: invoke Core reversal verifier preserving line multiplicity.
- Acceptance: duplicate-line mismatch fails.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/corrections/adjustment_journal.rs`
- Input: trusted scoped evidence relevant to adjustment journal.
- Output: typed adjustment journal result with provenance.
- Processing: Service-level adjustment journal for corrections; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/corrections/reclassification_journal.rs`
- Input: trusted scoped evidence relevant to reclassification journal.
- Output: typed reclassification journal result with provenance.
- Processing: Service-level reclassification journal for corrections; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/corrections/correction_chain.rs`
- Input: trusted scoped evidence relevant to correction chain.
- Output: typed correction chain result with provenance.
- Processing: Service-level correction chain for corrections; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/corrections/cumulative_effect.rs`
- Input: trusted scoped evidence relevant to cumulative effect.
- Output: typed cumulative effect result with provenance.
- Processing: Produce cumulative effect from exact scoped Money evidence; reject incompatible currencies or incomplete inputs. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/corrections/remaining_effect.rs`
- Input: trusted scoped evidence relevant to remaining effect.
- Output: typed remaining effect result with provenance.
- Processing: Produce remaining effect from exact scoped Money evidence; reject incompatible currencies or incomplete inputs. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/corrections/historical_impact.rs`
- Input: trusted scoped evidence relevant to historical impact.
- Output: typed historical impact result with provenance.
- Processing: Service-level historical impact for corrections; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/corrections/policy_reference.rs`
- Input: trusted scoped evidence relevant to policy reference.
- Output: typed policy reference result with provenance.
- Processing: Service-level policy reference for corrections; use the module boundary above and shared context/evidence contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/corrections/approval_reference.rs`
- Input: trusted actor, document revision and approval evidence.
- Output: revision-bound approval outcome.
- Processing: check evidence against current revision and policy; commit through adapter CAS where applicable.
- Acceptance: modified document invalidates prior approval.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/corrections/verification.rs`
- Input: trusted scoped evidence relevant to verification.
- Output: typed verification result with provenance.
- Processing: Coordinate verification evidence checks; delegate applicable financial predicates to Core; preserve incomplete outcomes. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# financial_evidence — proposed implementation contracts

Authority: `integrity, security_contracts, persistence_contracts`. Resolve authorized evidence references; bind source, journal, transaction, account, policy, snapshot, approval and correction identities to the same scope. Verify commitments through Core; do not copy documents or implement signatures.

## `src/financial_evidence/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_evidence/evidence_reference.rs`
- Input: trusted scoped evidence relevant to evidence reference.
- Output: typed evidence reference result with provenance.
- Processing: Provide service-level evidence reference within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_evidence/evidence_type.rs`
- Input: trusted scoped evidence relevant to evidence type.
- Output: typed evidence type result with provenance.
- Processing: Provide service-level evidence type within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_evidence/evidence_manifest.rs`
- Input: trusted scoped evidence relevant to evidence manifest.
- Output: typed evidence manifest result with provenance.
- Processing: Provide service-level evidence manifest within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_evidence/provenance.rs`
- Input: trusted scoped evidence relevant to provenance.
- Output: typed provenance result with provenance.
- Processing: Provide service-level provenance within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_evidence/source_binding.rs`
- Input: trusted scoped evidence relevant to source binding.
- Output: typed source binding result with provenance.
- Processing: Bind source identity/version to authorized scope and snapshot; reject mismatch or missing evidence. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_evidence/journal_binding.rs`
- Input: trusted scoped evidence relevant to journal binding.
- Output: typed journal binding result with provenance.
- Processing: Bind journal identity/version to authorized scope and snapshot; reject mismatch or missing evidence. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_evidence/transaction_binding.rs`
- Input: trusted scoped evidence relevant to transaction binding.
- Output: typed transaction binding result with provenance.
- Processing: Bind transaction identity/version to authorized scope and snapshot; reject mismatch or missing evidence. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_evidence/account_binding.rs`
- Input: trusted scoped evidence relevant to account binding.
- Output: typed account binding result with provenance.
- Processing: Bind account identity/version to authorized scope and snapshot; reject mismatch or missing evidence. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_evidence/policy_binding.rs`
- Input: trusted scoped evidence relevant to policy binding.
- Output: typed policy binding result with provenance.
- Processing: Bind policy identity/version to authorized scope and snapshot; reject mismatch or missing evidence. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_evidence/snapshot_binding.rs`
- Input: trusted adapter snapshot and requested scope.
- Output: bound snapshot reference.
- Processing: check scope, revision and cutoff compatibility; reject mismatch.
- Acceptance: mixed snapshots refused.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_evidence/approval_binding.rs`
- Input: trusted actor, document revision and approval evidence.
- Output: revision-bound approval outcome.
- Processing: check evidence against current revision and policy; commit through adapter CAS where applicable.
- Acceptance: modified document invalidates prior approval.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_evidence/correction_binding.rs`
- Input: trusted scoped evidence relevant to correction binding.
- Output: typed correction binding result with provenance.
- Processing: Bind correction identity/version to authorized scope and snapshot; reject mismatch or missing evidence. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_evidence/integrity_binding.rs`
- Input: trusted scoped evidence relevant to integrity binding.
- Output: typed integrity binding result with provenance.
- Processing: Bind integrity identity/version to authorized scope and snapshot; reject mismatch or missing evidence. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_evidence/completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_evidence/reader.rs`
- Input: authorized query and stable cursor.
- Output: records and continuation evidence.
- Processing: read through existing adapter using stable ordering and bounded pages.
- Acceptance: page boundaries do not omit or duplicate records.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_evidence/verification.rs`
- Input: trusted scoped evidence relevant to verification.
- Output: typed verification result with provenance.
- Processing: Coordinate verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# projections — proposed implementation contracts

Authority: `balance_integrity, persistence_contracts, reconciliation_contracts`. Expose derived views with source watermark and version; compare only compatible sequence spaces. Rebuild execution belongs to infrastructure; stale views never substitute for current authoritative records.

## `src/projections/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/projection_reference.rs`
- Input: trusted scoped evidence relevant to projection reference.
- Output: typed projection reference result with provenance.
- Processing: Provide service-level projection reference within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/descriptor.rs`
- Input: trusted scoped evidence relevant to descriptor.
- Output: typed descriptor result with provenance.
- Processing: Provide service-level descriptor within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/version.rs`
- Input: trusted scoped evidence relevant to version.
- Output: typed version result with provenance.
- Processing: Provide service-level version within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/reader.rs`
- Input: authorized query and stable cursor.
- Output: records and continuation evidence.
- Processing: read through existing adapter using stable ordering and bounded pages.
- Acceptance: page boundaries do not omit or duplicate records.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/source_boundary.rs`
- Input: trusted scoped evidence relevant to source boundary.
- Output: typed source boundary result with provenance.
- Processing: Compare source and projection positions only within the same sequence namespace and version; expose unknown or stale state. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/watermark.rs`
- Input: projection and source sequence references.
- Output: freshness evidence.
- Processing: compare compatible sequence spaces; do not equate gap with record count.
- Acceptance: incompatible sequences yield unknown freshness.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/freshness.rs`
- Input: trusted scoped evidence relevant to freshness.
- Output: typed freshness result with provenance.
- Processing: Compare source and projection positions only within the same sequence namespace and version; expose unknown or stale state. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/consistency.rs`
- Input: trusted scoped evidence relevant to consistency.
- Output: typed consistency result with provenance.
- Processing: Provide service-level consistency within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/lag.rs`
- Input: trusted scoped evidence relevant to lag.
- Output: typed lag result with provenance.
- Processing: Compare source and projection positions only within the same sequence namespace and version; expose unknown or stale state. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/discrepancy.rs`
- Input: trusted scoped evidence relevant to discrepancy.
- Output: typed discrepancy result with provenance.
- Processing: Provide service-level discrepancy within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/invalidation_contract.rs`
- Input: trusted scoped evidence relevant to invalidation contract.
- Output: typed invalidation contract result with provenance.
- Processing: Provide service-level invalidation contract within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/rebuild_contract.rs`
- Input: trusted scoped evidence relevant to rebuild contract.
- Output: typed rebuild contract result with provenance.
- Processing: Provide service-level rebuild contract within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/balance_projection.rs`
- Input: trusted scoped evidence relevant to balance projection.
- Output: typed balance projection result with provenance.
- Processing: Use exact common Money aggregation with compatible units, scope and snapshot; reuse shared balance service; propagate arithmetic errors. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/movement_projection.rs`
- Input: trusted scoped evidence relevant to movement projection.
- Output: typed movement projection result with provenance.
- Processing: Provide service-level movement projection within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/account_projection.rs`
- Input: trusted scoped evidence relevant to account projection.
- Output: typed account projection result with provenance.
- Processing: Provide service-level account projection within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/dimension_projection.rs`
- Input: trusted scoped evidence relevant to dimension projection.
- Output: typed dimension projection result with provenance.
- Processing: Provide service-level dimension projection within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/projections/verification.rs`
- Input: trusted scoped evidence relevant to verification.
- Output: typed verification result with provenance.
- Processing: Coordinate verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# ledger_views — proposed implementation contracts

Authority: `balance_integrity, temporal, reconciliation_contracts`. Compose existing service readers using a common snapshot; preserve completeness and authorization. Do not implement statutory statements or new financial formulas.

## `src/ledger_views/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/view_reference.rs`
- Input: trusted scoped evidence relevant to view reference.
- Output: typed view reference result with provenance.
- Processing: Provide service-level view reference within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/view_definition.rs`
- Input: trusted scoped evidence relevant to view definition.
- Output: typed view definition result with provenance.
- Processing: Provide service-level view definition within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/view_request.rs`
- Input: trusted scoped evidence relevant to view request.
- Output: typed view request result with provenance.
- Processing: Provide service-level view request within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/view_result.rs`
- Input: trusted scoped evidence relevant to view result.
- Output: typed view result result with provenance.
- Processing: Provide service-level view result within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/general_ledger_view.rs`
- Input: trusted scoped evidence relevant to general ledger view.
- Output: typed general ledger view result with provenance.
- Processing: Compose general ledger view from existing readers and exact aggregation; preserve scope, provenance and completeness. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/account_statement_view.rs`
- Input: trusted scoped evidence relevant to account statement view.
- Output: typed account statement view result with provenance.
- Processing: Compose account statement view from existing readers and exact aggregation; preserve scope, provenance and completeness. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/journal_view.rs`
- Input: trusted scoped evidence relevant to journal view.
- Output: typed journal view result with provenance.
- Processing: Compose journal view from existing readers and exact aggregation; preserve scope, provenance and completeness. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/movement_view.rs`
- Input: trusted scoped evidence relevant to movement view.
- Output: typed movement view result with provenance.
- Processing: Compose movement view from existing readers and exact aggregation; preserve scope, provenance and completeness. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/balance_view.rs`
- Input: trusted scoped evidence relevant to balance view.
- Output: typed balance view result with provenance.
- Processing: Compose balance view from existing readers and exact aggregation; preserve scope, provenance and completeness. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/trial_balance_view.rs`
- Input: trusted scoped evidence relevant to trial balance view.
- Output: typed trial balance view result with provenance.
- Processing: Compose trial balance view from existing readers and exact aggregation; preserve scope, provenance and completeness. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/subsidiary_view.rs`
- Input: trusted scoped evidence relevant to subsidiary view.
- Output: typed subsidiary view result with provenance.
- Processing: Compose subsidiary view from existing readers and exact aggregation; preserve scope, provenance and completeness. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/dimension_view.rs`
- Input: trusted scoped evidence relevant to dimension view.
- Output: typed dimension view result with provenance.
- Processing: Compose dimension view from existing readers and exact aggregation; preserve scope, provenance and completeness. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/currency_view.rs`
- Input: trusted scoped evidence relevant to currency view.
- Output: typed currency view result with provenance.
- Processing: Compose currency view from existing readers and exact aggregation; preserve scope, provenance and completeness. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/comparative_view.rs`
- Input: trusted scoped evidence relevant to comparative view.
- Output: typed comparative view result with provenance.
- Processing: Compose comparative view from existing readers and exact aggregation; preserve scope, provenance and completeness. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/historical_view.rs`
- Input: trusted scoped evidence relevant to historical view.
- Output: typed historical view result with provenance.
- Processing: Compose historical view from existing readers and exact aggregation; preserve scope, provenance and completeness. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/reconciliation_view.rs`
- Input: trusted scoped evidence relevant to reconciliation view.
- Output: typed reconciliation view result with provenance.
- Processing: Compose reconciliation view from existing readers and exact aggregation; preserve scope, provenance and completeness. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/integrity_view.rs`
- Input: trusted scoped evidence relevant to integrity view.
- Output: typed integrity view result with provenance.
- Processing: Compose integrity view from existing readers and exact aggregation; preserve scope, provenance and completeness. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/provenance_view.rs`
- Input: trusted scoped evidence relevant to provenance view.
- Output: typed provenance view result with provenance.
- Processing: Compose provenance view from existing readers and exact aggregation; preserve scope, provenance and completeness. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/ledger_views/completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# queries — proposed implementation contracts

Authority: `persistence_contracts, concurrency_contracts, monetary, resource_management`. Use adapter-backed stable ordering and snapshot-bound cursors; aggregate exact Money by compatible currency and scope. Partial results cannot masquerade as totals.

## `src/queries/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/request.rs`
- Input: trusted scoped evidence relevant to request.
- Output: typed request result with provenance.
- Processing: Provide service-level request within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/query_plan.rs`
- Input: trusted scoped evidence relevant to query plan.
- Output: typed query plan result with provenance.
- Processing: Provide service-level query plan within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/result.rs`
- Input: trusted scoped evidence relevant to result.
- Output: typed result result with provenance.
- Processing: Provide service-level result within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/scope.rs`
- Input: trusted scoped evidence relevant to scope.
- Output: typed scope result with provenance.
- Processing: Provide service-level scope within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/consistency.rs`
- Input: trusted scoped evidence relevant to consistency.
- Output: typed consistency result with provenance.
- Processing: Provide service-level consistency within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/filters/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/filters/account.rs`
- Input: trusted scoped evidence relevant to account.
- Output: typed account result with provenance.
- Processing: Provide service-level account within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/filters/journal.rs`
- Input: trusted scoped evidence relevant to journal.
- Output: typed journal result with provenance.
- Processing: Provide service-level journal within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/filters/transaction.rs`
- Input: trusted scoped evidence relevant to transaction.
- Output: typed transaction result with provenance.
- Processing: Provide service-level transaction within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/filters/date.rs`
- Input: trusted scoped evidence relevant to date.
- Output: typed date result with provenance.
- Processing: Provide service-level date within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/filters/currency.rs`
- Input: trusted scoped evidence relevant to currency.
- Output: typed currency result with provenance.
- Processing: Provide service-level currency within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/filters/dimension.rs`
- Input: trusted scoped evidence relevant to dimension.
- Output: typed dimension result with provenance.
- Processing: Provide service-level dimension within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/filters/source.rs`
- Input: trusted scoped evidence relevant to source.
- Output: typed source result with provenance.
- Processing: Provide service-level source within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/filters/classification.rs`
- Input: trusted scoped evidence relevant to classification.
- Output: typed classification result with provenance.
- Processing: Provide service-level classification within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/pagination/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/pagination/cursor.rs`
- Input: authorized query fingerprint, snapshot and last ordering key.
- Output: opaque continuation bound to scope.
- Processing: validate binding and resume strictly after last key; reject expired snapshot.
- Acceptance: changed filter or Book rejects cursor.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/pagination/page.rs`
- Input: trusted scoped evidence relevant to page.
- Output: typed page result with provenance.
- Processing: Carry stable ordered continuation and snapshot identity; enforce resource policy without losing or duplicating records. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/pagination/continuation.rs`
- Input: trusted scoped evidence relevant to continuation.
- Output: typed continuation result with provenance.
- Processing: Carry stable ordered continuation and snapshot identity; enforce resource policy without losing or duplicating records. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/pagination/snapshot_binding.rs`
- Input: trusted adapter snapshot and requested scope.
- Output: bound snapshot reference.
- Processing: check scope, revision and cutoff compatibility; reject mismatch.
- Acceptance: mixed snapshots refused.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/pagination/completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/aggregation/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/aggregation/exact_totals.rs`
- Input: trusted scoped evidence relevant to exact totals.
- Output: typed exact totals result with provenance.
- Processing: Use exact common Money aggregation with compatible units, scope and snapshot; reuse shared balance service; propagate arithmetic errors. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/aggregation/grouped_movements.rs`
- Input: trusted scoped evidence relevant to grouped movements.
- Output: typed grouped movements result with provenance.
- Processing: Use exact common Money aggregation with compatible units, scope and snapshot; reuse shared balance service; propagate arithmetic errors. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/aggregation/account_totals.rs`
- Input: trusted scoped evidence relevant to account totals.
- Output: typed account totals result with provenance.
- Processing: Use exact common Money aggregation with compatible units, scope and snapshot; reuse shared balance service; propagate arithmetic errors. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/aggregation/dimension_totals.rs`
- Input: trusted scoped evidence relevant to dimension totals.
- Output: typed dimension totals result with provenance.
- Processing: Use exact common Money aggregation with compatible units, scope and snapshot; reuse shared balance service; propagate arithmetic errors. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/aggregation/temporal_totals.rs`
- Input: trusted scoped evidence relevant to temporal totals.
- Output: typed temporal totals result with provenance.
- Processing: Use exact common Money aggregation with compatible units, scope and snapshot; reuse shared balance service; propagate arithmetic errors. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/streaming/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/streaming/reader.rs`
- Input: authorized query and stable cursor.
- Output: records and continuation evidence.
- Processing: read through existing adapter using stable ordering and bounded pages.
- Acceptance: page boundaries do not omit or duplicate records.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/streaming/batch.rs`
- Input: trusted scoped evidence relevant to batch.
- Output: typed batch result with provenance.
- Processing: Carry stable ordered continuation and snapshot identity; enforce resource policy without losing or duplicating records. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/streaming/continuation.rs`
- Input: trusted scoped evidence relevant to continuation.
- Output: typed continuation result with provenance.
- Processing: Carry stable ordered continuation and snapshot identity; enforce resource policy without losing or duplicating records. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/streaming/checkpoint.rs`
- Input: trusted checkpoint reference and observed history.
- Output: verified checkpoint coverage.
- Processing: delegate commitment verification to Core; distinguish missing checkpoint from invalid evidence.
- Acceptance: tampered checkpoint fails.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/queries/streaming/completion.rs`
- Input: trusted scoped evidence relevant to completion.
- Output: typed completion result with provenance.
- Processing: Record examined and missing ranges; distinguish complete, partial and unknown evidence; never silently certify partial data. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# snapshots — proposed implementation contracts

Authority: `persistence_contracts, concurrency_contracts, temporal`. Bind all dependent queries to one authorized adapter snapshot with sequence and temporal boundaries. Do not implement isolation or invent snapshot identities.

## `src/snapshots/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/snapshots/snapshot_reference.rs`
- Input: trusted adapter snapshot and requested scope.
- Output: bound snapshot reference.
- Processing: check scope, revision and cutoff compatibility; reject mismatch.
- Acceptance: mixed snapshots refused.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/snapshots/descriptor.rs`
- Input: trusted scoped evidence relevant to descriptor.
- Output: typed descriptor result with provenance.
- Processing: Provide service-level descriptor within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/snapshots/request.rs`
- Input: trusted scoped evidence relevant to request.
- Output: typed request result with provenance.
- Processing: Provide service-level request within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/snapshots/reader.rs`
- Input: authorized query and stable cursor.
- Output: records and continuation evidence.
- Processing: read through existing adapter using stable ordering and bounded pages.
- Acceptance: page boundaries do not omit or duplicate records.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/snapshots/sequence_boundary.rs`
- Input: trusted scoped evidence relevant to sequence boundary.
- Output: typed sequence boundary result with provenance.
- Processing: Provide service-level sequence boundary within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/snapshots/temporal_boundary.rs`
- Input: trusted scoped evidence relevant to temporal boundary.
- Output: typed temporal boundary result with provenance.
- Processing: Provide service-level temporal boundary within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/snapshots/consistency_level.rs`
- Input: trusted scoped evidence relevant to consistency level.
- Output: typed consistency level result with provenance.
- Processing: Provide service-level consistency level within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/snapshots/scope_binding.rs`
- Input: trusted scoped evidence relevant to scope binding.
- Output: typed scope binding result with provenance.
- Processing: Bind scope identity/version to authorized scope and snapshot; reject mismatch or missing evidence. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/snapshots/balance_snapshot.rs`
- Input: trusted adapter snapshot and requested scope.
- Output: bound snapshot reference.
- Processing: check scope, revision and cutoff compatibility; reject mismatch.
- Acceptance: mixed snapshots refused.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/snapshots/reconciliation_snapshot.rs`
- Input: trusted adapter snapshot and requested scope.
- Output: bound snapshot reference.
- Processing: check scope, revision and cutoff compatibility; reject mismatch.
- Acceptance: mixed snapshots refused.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/snapshots/integrity_snapshot.rs`
- Input: trusted adapter snapshot and requested scope.
- Output: bound snapshot reference.
- Processing: check scope, revision and cutoff compatibility; reject mismatch.
- Acceptance: mixed snapshots refused.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/snapshots/historical_snapshot.rs`
- Input: trusted adapter snapshot and requested scope.
- Output: bound snapshot reference.
- Processing: check scope, revision and cutoff compatibility; reject mismatch.
- Acceptance: mixed snapshots refused.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/snapshots/projection_snapshot.rs`
- Input: trusted adapter snapshot and requested scope.
- Output: bound snapshot reference.
- Processing: check scope, revision and cutoff compatibility; reject mismatch.
- Acceptance: mixed snapshots refused.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/snapshots/completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/snapshots/verification.rs`
- Input: trusted scoped evidence relevant to verification.
- Output: typed verification result with provenance.
- Processing: Coordinate verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# verification — proposed implementation contracts

Authority: `verification, integrity, corrections, reconciliation_contracts`. Acquire evidence and invoke Core checks; report each check, coverage, trusted reference and limitations. Missing evidence or failed critical checks cannot be reported as verified.

## `src/verification/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/request.rs`
- Input: trusted scoped evidence relevant to request.
- Output: typed request result with provenance.
- Processing: Provide service-level request within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/result.rs`
- Input: trusted scoped evidence relevant to result.
- Output: typed result result with provenance.
- Processing: Provide service-level result within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/verification_plan.rs`
- Input: trusted scoped evidence relevant to verification plan.
- Output: typed verification plan result with provenance.
- Processing: Coordinate verification plan; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/assurance_level.rs`
- Input: trusted scoped evidence relevant to assurance level.
- Output: typed assurance level result with provenance.
- Processing: Provide service-level assurance level within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/evidence_reader.rs`
- Input: authorized query and stable cursor.
- Output: records and continuation evidence.
- Processing: read through existing adapter using stable ordering and bounded pages.
- Acceptance: page boundaries do not omit or duplicate records.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/coverage.rs`
- Input: trusted scoped evidence relevant to coverage.
- Output: typed coverage result with provenance.
- Processing: Record examined and missing ranges; distinguish complete, partial and unknown evidence; never silently certify partial data. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/limitations.rs`
- Input: trusted scoped evidence relevant to limitations.
- Output: typed limitations result with provenance.
- Processing: Record examined and missing ranges; distinguish complete, partial and unknown evidence; never silently certify partial data. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/journal_verification.rs`
- Input: trusted scoped evidence relevant to journal verification.
- Output: typed journal verification result with provenance.
- Processing: Coordinate journal verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/transaction_verification.rs`
- Input: trusted scoped evidence relevant to transaction verification.
- Output: typed transaction verification result with provenance.
- Processing: Coordinate transaction verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/account_verification.rs`
- Input: trusted scoped evidence relevant to account verification.
- Output: typed account verification result with provenance.
- Processing: Coordinate account verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/balance_verification.rs`
- Input: trusted scoped evidence relevant to balance verification.
- Output: typed balance verification result with provenance.
- Processing: Coordinate balance verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/reversal_verification.rs`
- Input: original and reversal records.
- Output: Core verification outcome.
- Processing: invoke Core reversal verifier preserving line multiplicity.
- Acceptance: duplicate-line mismatch fails.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/history_verification.rs`
- Input: trusted scoped evidence relevant to history verification.
- Output: typed history verification result with provenance.
- Processing: Coordinate history verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/checkpoint_verification.rs`
- Input: trusted checkpoint reference and observed history.
- Output: verified checkpoint coverage.
- Processing: delegate commitment verification to Core; distinguish missing checkpoint from invalid evidence.
- Acceptance: tampered checkpoint fails.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/proof_verification.rs`
- Input: trusted scoped evidence relevant to proof verification.
- Output: typed proof verification result with provenance.
- Processing: Coordinate proof verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/reconciliation_verification.rs`
- Input: trusted scoped evidence relevant to reconciliation verification.
- Output: typed reconciliation verification result with provenance.
- Processing: Coordinate reconciliation verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/snapshot_verification.rs`
- Input: trusted adapter snapshot and requested scope.
- Output: bound snapshot reference.
- Processing: check scope, revision and cutoff compatibility; reject mismatch.
- Acceptance: mixed snapshots refused.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/portable_verification.rs`
- Input: trusted scoped evidence relevant to portable verification.
- Output: typed portable verification result with provenance.
- Processing: Coordinate portable verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/verification/report.rs`
- Input: trusted scoped evidence relevant to report.
- Output: typed report result with provenance.
- Processing: Return evidence, failures and limitations; do not authorize activation or claim successful recovery without complete required checks. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# financial_diagnostics — proposed implementation contracts

Authority: `invariants, balance_integrity, reconciliation_contracts`. Identify deterministic anomalies from scoped evidence; reuse integrity findings and exact comparisons. Never execute remediation or duplicate Intelligence.

## `src/financial_diagnostics/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/diagnostic_request.rs`
- Input: trusted scoped evidence relevant to diagnostic request.
- Output: typed diagnostic request result with provenance.
- Processing: Provide service-level diagnostic request within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/diagnostic_result.rs`
- Input: trusted scoped evidence relevant to diagnostic result.
- Output: typed diagnostic result result with provenance.
- Processing: Provide service-level diagnostic result within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/finding.rs`
- Input: trusted scoped evidence relevant to finding.
- Output: typed finding result with provenance.
- Processing: Provide service-level finding within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/classification.rs`
- Input: trusted scoped evidence relevant to classification.
- Output: typed classification result with provenance.
- Processing: Provide service-level classification within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/evidence.rs`
- Input: trusted scoped evidence relevant to evidence.
- Output: typed evidence result with provenance.
- Processing: Provide service-level evidence within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/affected_scope.rs`
- Input: trusted scoped evidence relevant to affected scope.
- Output: typed affected scope result with provenance.
- Processing: Provide service-level affected scope within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/detection/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/detection/duplicate_movements.rs`
- Input: trusted scoped evidence relevant to duplicate movements.
- Output: typed duplicate movements result with provenance.
- Processing: Provide service-level duplicate movements within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/detection/missing_references.rs`
- Input: trusted scoped evidence relevant to missing references.
- Output: typed missing references result with provenance.
- Processing: Provide service-level missing references within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/detection/orphaned_records.rs`
- Input: trusted scoped evidence relevant to orphaned records.
- Output: typed orphaned records result with provenance.
- Processing: Provide service-level orphaned records within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/detection/balance_discrepancies.rs`
- Input: trusted scoped evidence relevant to balance discrepancies.
- Output: typed balance discrepancies result with provenance.
- Processing: Provide service-level balance discrepancies within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/detection/sequence_anomalies.rs`
- Input: trusted scoped evidence relevant to sequence anomalies.
- Output: typed sequence anomalies result with provenance.
- Processing: Provide service-level sequence anomalies within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/detection/correction_anomalies.rs`
- Input: trusted scoped evidence relevant to correction anomalies.
- Output: typed correction anomalies result with provenance.
- Processing: Provide service-level correction anomalies within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/detection/stale_projections.rs`
- Input: trusted scoped evidence relevant to stale projections.
- Output: typed stale projections result with provenance.
- Processing: Provide service-level stale projections within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/detection/incomplete_history.rs`
- Input: trusted scoped evidence relevant to incomplete history.
- Output: typed incomplete history result with provenance.
- Processing: Provide service-level incomplete history within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/explanation/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/explanation/financial_context.rs`
- Input: trusted scoped evidence relevant to financial context.
- Output: typed financial context result with provenance.
- Processing: Provide service-level financial context within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/explanation/contributing_records.rs`
- Input: trusted scoped evidence relevant to contributing records.
- Output: typed contributing records result with provenance.
- Processing: Provide service-level contributing records within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/explanation/discrepancy_explanation.rs`
- Input: trusted scoped evidence relevant to discrepancy explanation.
- Output: typed discrepancy explanation result with provenance.
- Processing: Provide service-level discrepancy explanation within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/explanation/remediation_reference.rs`
- Input: trusted scoped evidence relevant to remediation reference.
- Output: typed remediation reference result with provenance.
- Processing: Provide service-level remediation reference within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/financial_diagnostics/verification.rs`
- Input: trusted scoped evidence relevant to verification.
- Output: typed verification result with provenance.
- Processing: Coordinate verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# recovery_verification — proposed implementation contracts

Authority: `recovery_contracts, persistence_contracts, integrity`. Compare restored records and balances with trusted pre-recovery evidence; verify replay and projection coverage. Return activation evidence, not infrastructure activation or repair.

## `src/recovery_verification/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/recovery_reference.rs`
- Input: trusted scoped evidence relevant to recovery reference.
- Output: typed recovery reference result with provenance.
- Processing: Provide service-level recovery reference within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/recovery_context.rs`
- Input: trusted scoped evidence relevant to recovery context.
- Output: typed recovery context result with provenance.
- Processing: Provide service-level recovery context within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/restored_history.rs`
- Input: trusted scoped evidence relevant to restored history.
- Output: typed restored history result with provenance.
- Processing: Compare restored history with trusted source evidence; distinguish missing, changed and unverifiable records. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/restored_balances.rs`
- Input: trusted scoped evidence relevant to restored balances.
- Output: typed restored balances result with provenance.
- Processing: Use exact common Money aggregation with compatible units, scope and snapshot; reuse shared balance service; propagate arithmetic errors. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/restored_accounts.rs`
- Input: trusted scoped evidence relevant to restored accounts.
- Output: typed restored accounts result with provenance.
- Processing: Compare restored accounts with trusted source evidence; distinguish missing, changed and unverifiable records. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/restored_relationships.rs`
- Input: trusted scoped evidence relevant to restored relationships.
- Output: typed restored relationships result with provenance.
- Processing: Compare restored relationships with trusted source evidence; distinguish missing, changed and unverifiable records. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/restored_documents.rs`
- Input: trusted scoped evidence relevant to restored documents.
- Output: typed restored documents result with provenance.
- Processing: Compare restored documents with trusted source evidence; distinguish missing, changed and unverifiable records. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/restored_evidence.rs`
- Input: trusted scoped evidence relevant to restored evidence.
- Output: typed restored evidence result with provenance.
- Processing: Compare restored evidence with trusted source evidence; distinguish missing, changed and unverifiable records. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/checkpoint_comparison.rs`
- Input: trusted checkpoint reference and observed history.
- Output: verified checkpoint coverage.
- Processing: delegate commitment verification to Core; distinguish missing checkpoint from invalid evidence.
- Acceptance: tampered checkpoint fails.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/source_comparison.rs`
- Input: trusted scoped evidence relevant to source comparison.
- Output: typed source comparison result with provenance.
- Processing: Provide service-level source comparison within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/replay_verification.rs`
- Input: trusted scoped evidence relevant to replay verification.
- Output: typed replay verification result with provenance.
- Processing: Coordinate replay verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/missing_records.rs`
- Input: trusted scoped evidence relevant to missing records.
- Output: typed missing records result with provenance.
- Processing: Provide service-level missing records within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/duplicate_records.rs`
- Input: trusted scoped evidence relevant to duplicate records.
- Output: typed duplicate records result with provenance.
- Processing: Provide service-level duplicate records within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/divergence.rs`
- Input: trusted scoped evidence relevant to divergence.
- Output: typed divergence result with provenance.
- Processing: Provide service-level divergence within the module boundary; reuse shared context, evidence and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/projection_rebuild_verification.rs`
- Input: trusted scoped evidence relevant to projection rebuild verification.
- Output: typed projection rebuild verification result with provenance.
- Processing: Coordinate projection rebuild verification; obtain scoped evidence and delegate applicable financial invariants to Core; retain coverage and failure details. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/recovery_report.rs`
- Input: trusted scoped evidence relevant to recovery report.
- Output: typed recovery report result with provenance.
- Processing: Return evidence, failures and limitations; do not authorize activation or claim successful recovery without complete required checks. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/recovery_verification/activation_evidence.rs`
- Input: trusted scoped evidence relevant to activation evidence.
- Output: typed activation evidence result with provenance.
- Processing: Return evidence, failures and limitations; do not authorize activation or claim successful recovery without complete required checks. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# portability — proposed implementation contracts

Authority: `interoperability, integrity, persistence_contracts`. Verify identity, exact monetary values, history and commitments across source and destination; never perform transport or import writes.

## `src/portability/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/portability/portable_reference.rs`
- Input: trusted scoped evidence relevant to portable reference.
- Output: typed portable reference result with provenance.
- Processing: Resolve scoped portable reference using authoritative identifiers; reject mismatch. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/portability/financial_manifest.rs`
- Input: trusted scoped evidence relevant to financial manifest.
- Output: typed financial manifest result with provenance.
- Processing: Provide service-level financial manifest under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/portability/account_manifest.rs`
- Input: trusted scoped evidence relevant to account manifest.
- Output: typed account manifest result with provenance.
- Processing: Provide service-level account manifest under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/portability/journal_manifest.rs`
- Input: trusted scoped evidence relevant to journal manifest.
- Output: typed journal manifest result with provenance.
- Processing: Provide service-level journal manifest under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/portability/relationship_manifest.rs`
- Input: trusted scoped evidence relevant to relationship manifest.
- Output: typed relationship manifest result with provenance.
- Processing: Provide service-level relationship manifest under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/portability/history_manifest.rs`
- Input: trusted scoped evidence relevant to history manifest.
- Output: typed history manifest result with provenance.
- Processing: Provide service-level history manifest under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/portability/evidence_manifest.rs`
- Input: trusted scoped evidence relevant to evidence manifest.
- Output: typed evidence manifest result with provenance.
- Processing: Provide service-level evidence manifest under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/portability/snapshot_manifest.rs`
- Input: trusted adapter snapshot and requested scope.
- Output: bound snapshot reference.
- Processing: check scope, revision and cutoff compatibility; reject mismatch.
- Acceptance: mixed snapshots refused.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/portability/export_reader.rs`
- Input: authorized query and stable cursor.
- Output: records and continuation evidence.
- Processing: read through existing adapter using stable ordering and bounded pages.
- Acceptance: page boundaries do not omit or duplicate records.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/portability/export_completeness.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/portability/import_inspection.rs`
- Input: trusted scoped evidence relevant to import inspection.
- Output: typed import inspection result with provenance.
- Processing: Provide service-level import inspection under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/portability/identity_preservation.rs`
- Input: trusted scoped evidence relevant to identity preservation.
- Output: typed identity preservation result with provenance.
- Processing: Compare stable scoped identities, reject collisions and undocumented remapping. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/portability/source_destination_comparison.rs`
- Input: trusted scoped evidence relevant to source destination comparison.
- Output: typed source destination comparison result with provenance.
- Processing: Provide service-level source destination comparison under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/portability/migration_equivalence.rs`
- Input: source and target identity manifests and snapshots.
- Output: migration verification report.
- Processing: compare identity mappings and delegate history integrity checks; report missing coverage.
- Acceptance: missing journal identity fails verification.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/portability/verification_report.rs`
- Input: trusted scoped evidence relevant to verification report.
- Output: typed verification report result with provenance.
- Processing: Report scope, coverage, evidence, limitations and typed outcome; never conceal failure. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# offline_verification — proposed implementation contracts

Authority: `offline_contracts, integrity`. Distinguish independent local authority from shared replica confirmation; do not implement synchronization.

## `src/offline_verification/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/offline_verification/local_scope.rs`
- Input: trusted scoped evidence relevant to local scope.
- Output: typed local scope result with provenance.
- Processing: Provide service-level local scope under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/offline_verification/local_history.rs`
- Input: trusted scoped evidence relevant to local history.
- Output: typed local history result with provenance.
- Processing: Provide service-level local history under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/offline_verification/local_snapshot.rs`
- Input: trusted adapter snapshot and requested scope.
- Output: bound snapshot reference.
- Processing: check scope, revision and cutoff compatibility; reject mismatch.
- Acceptance: mixed snapshots refused.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/offline_verification/local_balance.rs`
- Input: trusted scoped evidence relevant to local balance.
- Output: typed local balance result with provenance.
- Processing: Provide service-level local balance under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/offline_verification/authority_reference.rs`
- Input: trusted scoped evidence relevant to authority reference.
- Output: typed authority reference result with provenance.
- Processing: Resolve scoped authority reference using authoritative identifiers; reject mismatch. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/offline_verification/confirmation_status.rs`
- Input: trusted scoped evidence relevant to confirmation status.
- Output: typed confirmation status result with provenance.
- Processing: Expose local durability separately from shared authority acceptance. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/offline_verification/pending_movements.rs`
- Input: trusted scoped evidence relevant to pending movements.
- Output: typed pending movements result with provenance.
- Processing: Separate pending movements from confirmed totals; label any combined view. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/offline_verification/unsynchronised_history.rs`
- Input: trusted scoped evidence relevant to unsynchronised history.
- Output: typed unsynchronised history result with provenance.
- Processing: Provide service-level unsynchronised history under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/offline_verification/rejected_movements.rs`
- Input: trusted scoped evidence relevant to rejected movements.
- Output: typed rejected movements result with provenance.
- Processing: Provide service-level rejected movements under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/offline_verification/conflicting_history.rs`
- Input: local and remote authoritative references.
- Output: explicit conflict evidence.
- Processing: compare authority and version without silently merging financial effects.
- Acceptance: divergent histories remain unresolved.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/offline_verification/reconciliation_evidence.rs`
- Input: trusted scoped evidence relevant to reconciliation evidence.
- Output: typed reconciliation evidence result with provenance.
- Processing: Provide service-level reconciliation evidence under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/offline_verification/portable_recovery_evidence.rs`
- Input: trusted scoped evidence relevant to portable recovery evidence.
- Output: typed portable recovery evidence result with provenance.
- Processing: Provide service-level portable recovery evidence under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/offline_verification/verification_report.rs`
- Input: trusted scoped evidence relevant to verification report.
- Output: typed verification report result with provenance.
- Processing: Report scope, coverage, evidence, limitations and typed outcome; never conceal failure. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# distributed_verification — proposed implementation contracts

Authority: `distributed_contracts, integrity`. Verify participant outcomes against authority evidence; never infer global finality from a partial commit or implement consensus.

## `src/distributed_verification/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/authority_reference.rs`
- Input: trusted scoped evidence relevant to authority reference.
- Output: typed authority reference result with provenance.
- Processing: Resolve scoped authority reference using authoritative identifiers; reject mismatch. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/replica_reference.rs`
- Input: trusted scoped evidence relevant to replica reference.
- Output: typed replica reference result with provenance.
- Processing: Resolve scoped replica reference using authoritative identifiers; reject mismatch. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/partition_reference.rs`
- Input: trusted scoped evidence relevant to partition reference.
- Output: typed partition reference result with provenance.
- Processing: Resolve scoped partition reference using authoritative identifiers; reject mismatch. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/replica_snapshot.rs`
- Input: trusted adapter snapshot and requested scope.
- Output: bound snapshot reference.
- Processing: check scope, revision and cutoff compatibility; reject mismatch.
- Acceptance: mixed snapshots refused.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/replica_watermark.rs`
- Input: projection and source sequence references.
- Output: freshness evidence.
- Processing: compare compatible sequence spaces; do not equate gap with record count.
- Acceptance: incompatible sequences yield unknown freshness.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/history_comparison.rs`
- Input: trusted scoped evidence relevant to history comparison.
- Output: typed history comparison result with provenance.
- Processing: Provide service-level history comparison under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/checkpoint_comparison.rs`
- Input: trusted checkpoint reference and observed history.
- Output: verified checkpoint coverage.
- Processing: delegate commitment verification to Core; distinguish missing checkpoint from invalid evidence.
- Acceptance: tampered checkpoint fails.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/replica_divergence.rs`
- Input: trusted scoped evidence relevant to replica divergence.
- Output: typed replica divergence result with provenance.
- Processing: Provide service-level replica divergence under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/missing_segments.rs`
- Input: trusted scoped evidence relevant to missing segments.
- Output: typed missing segments result with provenance.
- Processing: Provide service-level missing segments under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/conflicting_segments.rs`
- Input: local and remote authoritative references.
- Output: explicit conflict evidence.
- Processing: compare authority and version without silently merging financial effects.
- Acceptance: divergent histories remain unresolved.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/finality_evidence.rs`
- Input: authoritative participant outcomes and finality evidence.
- Output: qualified distributed outcome.
- Processing: delegate financial evidence checks; require all required commitments for global success.
- Acceptance: partial commit cannot report final success.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/cross_ledger/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/cross_ledger/participant_reference.rs`
- Input: trusted scoped evidence relevant to participant reference.
- Output: typed participant reference result with provenance.
- Processing: Resolve scoped participant reference using authoritative identifiers; reject mismatch. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/cross_ledger/transaction_reference.rs`
- Input: trusted scoped evidence relevant to transaction reference.
- Output: typed transaction reference result with provenance.
- Processing: Resolve scoped transaction reference using authoritative identifiers; reject mismatch. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/cross_ledger/participant_outcome.rs`
- Input: trusted scoped evidence relevant to participant outcome.
- Output: typed participant outcome result with provenance.
- Processing: Provide service-level participant outcome under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/cross_ledger/partial_commit.rs`
- Input: trusted scoped evidence relevant to partial commit.
- Output: typed partial commit result with provenance.
- Processing: Report partial outcome and unresolved participants; never claim atomic success. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/cross_ledger/compensation_reference.rs`
- Input: trusted scoped evidence relevant to compensation reference.
- Output: typed compensation reference result with provenance.
- Processing: Link authorized committed compensation; do not generate or post it. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/cross_ledger/outcome_verification.rs`
- Input: trusted scoped evidence relevant to outcome verification.
- Output: typed outcome verification result with provenance.
- Processing: Provide service-level outcome verification under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/distributed_verification/verification_report.rs`
- Input: trusted scoped evidence relevant to verification report.
- Output: typed verification report result with provenance.
- Processing: Report scope, coverage, evidence, limitations and typed outcome; never conceal failure. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# security_context — proposed implementation contracts

Authority: `security_contracts`. Consume trusted authorization, enforce scope and minimize disclosure; never implement policy decisions or identity.

## `src/security_context/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/security_context/caller_reference.rs`
- Input: trusted scoped evidence relevant to caller reference.
- Output: typed caller reference result with provenance.
- Processing: Resolve scoped caller reference using authoritative identifiers; reject mismatch. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/security_context/authorised_scope.rs`
- Input: trusted scoped evidence relevant to authorised scope.
- Output: typed authorised scope result with provenance.
- Processing: Provide service-level authorised scope under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/security_context/access_evidence.rs`
- Input: trusted scoped evidence relevant to access evidence.
- Output: typed access evidence result with provenance.
- Processing: Provide service-level access evidence under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/security_context/evidence_binding.rs`
- Input: trusted scoped evidence relevant to evidence binding.
- Output: typed evidence binding result with provenance.
- Processing: Provide service-level evidence binding under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/security_context/disclosure_scope.rs`
- Input: trusted scoped evidence relevant to disclosure scope.
- Output: typed disclosure scope result with provenance.
- Processing: Provide service-level disclosure scope under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/security_context/field_visibility.rs`
- Input: trusted scoped evidence relevant to field visibility.
- Output: typed field visibility result with provenance.
- Processing: Provide service-level field visibility under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/security_context/query_scope.rs`
- Input: trusted scoped evidence relevant to query scope.
- Output: typed query scope result with provenance.
- Processing: Provide service-level query scope under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/security_context/export_scope.rs`
- Input: trusted scoped evidence relevant to export scope.
- Output: typed export scope result with provenance.
- Processing: Provide service-level export scope under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/security_context/cross_book_scope.rs`
- Input: trusted scoped evidence relevant to cross book scope.
- Output: typed cross book scope result with provenance.
- Processing: Provide service-level cross book scope under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/security_context/historical_access.rs`
- Input: trusted scoped evidence relevant to historical access.
- Output: typed historical access result with provenance.
- Processing: Provide service-level historical access under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/security_context/privileged_access_reference.rs`
- Input: trusted scoped evidence relevant to privileged access reference.
- Output: typed privileged access reference result with provenance.
- Processing: Resolve scoped privileged access reference using authoritative identifiers; reject mismatch. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/security_context/redaction.rs`
- Input: diagnostic record and authorized disclosure policy.
- Output: redacted diagnostic.
- Processing: apply supplied disclosure decision before serialization; omit sensitive values.
- Acceptance: unauthorized identifiers never appear.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/security_context/verification.rs`
- Input: trusted scoped evidence relevant to verification.
- Output: typed verification result with provenance.
- Processing: Provide service-level verification under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# resource_management — proposed implementation contracts

Authority: `resource_management`. Apply external budgets and explicit incomplete results; no silent truncation or independent scheduler.

## `src/resource_management/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/resource_management/budget.rs`
- Input: requested workload and configured resource policy.
- Output: admitted budget or explicit refusal.
- Processing: account for work incrementally; stop with explicit incomplete outcome.
- Acceptance: exhaustion never reports complete.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/resource_management/query_budget.rs`
- Input: requested workload and configured resource policy.
- Output: admitted budget or explicit refusal.
- Processing: account for work incrementally; stop with explicit incomplete outcome.
- Acceptance: exhaustion never reports complete.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/resource_management/memory_budget.rs`
- Input: requested workload and configured resource policy.
- Output: admitted budget or explicit refusal.
- Processing: account for work incrementally; stop with explicit incomplete outcome.
- Acceptance: exhaustion never reports complete.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/resource_management/computation_budget.rs`
- Input: requested workload and configured resource policy.
- Output: admitted budget or explicit refusal.
- Processing: account for work incrementally; stop with explicit incomplete outcome.
- Acceptance: exhaustion never reports complete.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/resource_management/pagination_budget.rs`
- Input: requested workload and configured resource policy.
- Output: admitted budget or explicit refusal.
- Processing: account for work incrementally; stop with explicit incomplete outcome.
- Acceptance: exhaustion never reports complete.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/resource_management/streaming_budget.rs`
- Input: requested workload and configured resource policy.
- Output: admitted budget or explicit refusal.
- Processing: account for work incrementally; stop with explicit incomplete outcome.
- Acceptance: exhaustion never reports complete.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/resource_management/evidence_budget.rs`
- Input: requested workload and configured resource policy.
- Output: admitted budget or explicit refusal.
- Processing: account for work incrementally; stop with explicit incomplete outcome.
- Acceptance: exhaustion never reports complete.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/resource_management/verification_budget.rs`
- Input: requested workload and configured resource policy.
- Output: admitted budget or explicit refusal.
- Processing: account for work incrementally; stop with explicit incomplete outcome.
- Acceptance: exhaustion never reports complete.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/resource_management/result_budget.rs`
- Input: requested workload and configured resource policy.
- Output: admitted budget or explicit refusal.
- Processing: account for work incrementally; stop with explicit incomplete outcome.
- Acceptance: exhaustion never reports complete.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/resource_management/progress.rs`
- Input: trusted scoped evidence relevant to progress.
- Output: typed progress result with provenance.
- Processing: Provide service-level progress under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/resource_management/cancellation.rs`
- Input: trusted scoped evidence relevant to cancellation.
- Output: typed cancellation result with provenance.
- Processing: Provide service-level cancellation under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/resource_management/exhaustion.rs`
- Input: trusted scoped evidence relevant to exhaustion.
- Output: typed exhaustion result with provenance.
- Processing: Return typed resource exhaustion and completeness status, never a fabricated total. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/resource_management/continuation.rs`
- Input: trusted scoped evidence relevant to continuation.
- Output: typed continuation result with provenance.
- Processing: Bind continuation to scope, snapshot, query and policy; reject stale or tampered tokens. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# performance — proposed implementation contracts

Authority: `performance, persistence_contracts`. Optimize store-aware reads without changing exact results or weakening snapshot consistency.

## `src/performance/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/performance/query_cost.rs`
- Input: trusted scoped evidence relevant to query cost.
- Output: typed query cost result with provenance.
- Processing: Provide service-level query cost under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/performance/query_planning.rs`
- Input: trusted scoped evidence relevant to query planning.
- Output: typed query planning result with provenance.
- Processing: Provide service-level query planning under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/performance/indexed_lookup.rs`
- Input: trusted scoped evidence relevant to indexed lookup.
- Output: typed indexed lookup result with provenance.
- Processing: Provide service-level indexed lookup under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/performance/batch_lookup.rs`
- Input: trusted scoped evidence relevant to batch lookup.
- Output: typed batch lookup result with provenance.
- Processing: Provide service-level batch lookup under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/performance/incremental_aggregation.rs`
- Input: trusted scoped evidence relevant to incremental aggregation.
- Output: typed incremental aggregation result with provenance.
- Processing: Provide service-level incremental aggregation under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/performance/streaming_aggregation.rs`
- Input: trusted scoped evidence relevant to streaming aggregation.
- Output: typed streaming aggregation result with provenance.
- Processing: Provide service-level streaming aggregation under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/performance/reusable_snapshot.rs`
- Input: trusted adapter snapshot and requested scope.
- Output: bound snapshot reference.
- Processing: check scope, revision and cutoff compatibility; reject mismatch.
- Acceptance: mixed snapshots refused.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/performance/projection_selection.rs`
- Input: trusted scoped evidence relevant to projection selection.
- Output: typed projection selection result with provenance.
- Processing: Select only projections satisfying requested watermark and consistency. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/performance/incremental_reconciliation.rs`
- Input: trusted scoped evidence relevant to incremental reconciliation.
- Output: typed incremental reconciliation result with provenance.
- Processing: Provide service-level incremental reconciliation under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/performance/incremental_verification.rs`
- Input: trusted scoped evidence relevant to incremental verification.
- Output: typed incremental verification result with provenance.
- Processing: Provide service-level incremental verification under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/performance/memory_efficiency.rs`
- Input: trusted scoped evidence relevant to memory efficiency.
- Output: typed memory efficiency result with provenance.
- Processing: Provide service-level memory efficiency under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/performance/result_streaming.rs`
- Input: trusted scoped evidence relevant to result streaming.
- Output: typed result streaming result with provenance.
- Processing: Provide service-level result streaming under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/performance/performance_evidence.rs`
- Input: trusted scoped evidence relevant to performance evidence.
- Output: typed performance evidence result with provenance.
- Processing: Provide service-level performance evidence under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# compatibility — proposed implementation contracts

Authority: `compatibility`. Adapt existing callers to canonical service paths; never preserve false financial success or duplicate Core validators.

## `src/compatibility/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/compatibility/legacy_accounts.rs`
- Input: trusted scoped evidence relevant to legacy accounts.
- Output: typed legacy accounts result with provenance.
- Processing: Provide service-level legacy accounts under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/compatibility/legacy_control_accounts.rs`
- Input: trusted scoped evidence relevant to legacy control accounts.
- Output: typed legacy control accounts result with provenance.
- Processing: Provide service-level legacy control accounts under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/compatibility/legacy_double_entry.rs`
- Input: trusted scoped evidence relevant to legacy double entry.
- Output: typed legacy double entry result with provenance.
- Processing: Delegate authoritative validation to Core and adapt response only. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/compatibility/legacy_integrity.rs`
- Input: trusted scoped evidence relevant to legacy integrity.
- Output: typed legacy integrity result with provenance.
- Processing: Provide service-level legacy integrity under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/compatibility/legacy_state_machine.rs`
- Input: trusted scoped evidence relevant to legacy state machine.
- Output: typed legacy state machine result with provenance.
- Processing: Use revision-bound atomic transitions and verified committed receipts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/compatibility/legacy_account_types.rs`
- Input: trusted scoped evidence relevant to legacy account types.
- Output: typed legacy account types result with provenance.
- Processing: Provide service-level legacy account types under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/compatibility/legacy_templates.rs`
- Input: trusted scoped evidence relevant to legacy templates.
- Output: typed legacy templates result with provenance.
- Processing: Provide service-level legacy templates under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/compatibility/legacy_tolerances.rs`
- Input: trusted scoped evidence relevant to legacy tolerances.
- Output: typed legacy tolerances result with provenance.
- Processing: Require explicit versioned tolerance; preserve exact nonzero variance. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/compatibility/legacy_name_resolution.rs`
- Input: trusted scoped evidence relevant to legacy name resolution.
- Output: typed legacy name resolution result with provenance.
- Processing: Return ambiguity or missing assignment; do not silently choose by name. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/compatibility/legacy_error_types.rs`
- Input: trusted scoped evidence relevant to legacy error types.
- Output: typed legacy error types result with provenance.
- Processing: Provide service-level legacy error types under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/compatibility/legacy_responses.rs`
- Input: trusted scoped evidence relevant to legacy responses.
- Output: typed legacy responses result with provenance.
- Processing: Provide service-level legacy responses under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/compatibility/version_negotiation.rs`
- Input: trusted scoped evidence relevant to version negotiation.
- Output: typed version negotiation result with provenance.
- Processing: Provide service-level version negotiation under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/compatibility/migration_requirements.rs`
- Input: source and target identity manifests and snapshots.
- Output: migration verification report.
- Processing: compare identity mappings and delegate history integrity checks; report missing coverage.
- Acceptance: missing journal identity fails verification.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/compatibility/deprecation.rs`
- Input: trusted scoped evidence relevant to deprecation.
- Output: typed deprecation result with provenance.
- Processing: Provide service-level deprecation under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/compatibility/verification.rs`
- Input: trusted scoped evidence relevant to verification.
- Output: typed verification result with provenance.
- Processing: Provide service-level verification under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# diagnostics — proposed implementation contracts

Authority: `diagnostics`. Translate typed errors and expose sanitized evidence; runtime owns telemetry transport and scheduling.

## `src/diagnostics/mod.rs`
- Input: approved module interfaces.
- Output: reviewed exports.
- Processing: expose approved interfaces only.
- Acceptance: no duplicate authority exported.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/diagnostics/error_codes.rs`
- Input: trusted scoped evidence relevant to error codes.
- Output: typed error codes result with provenance.
- Processing: Provide service-level error codes under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/diagnostics/severity.rs`
- Input: trusted scoped evidence relevant to severity.
- Output: typed severity result with provenance.
- Processing: Provide service-level severity under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/diagnostics/error_context.rs`
- Input: trusted scoped evidence relevant to error context.
- Output: typed error context result with provenance.
- Processing: Provide service-level error context under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/diagnostics/correlation_reference.rs`
- Input: trusted scoped evidence relevant to correlation reference.
- Output: typed correlation reference result with provenance.
- Processing: Resolve scoped correlation reference using authoritative identifiers; reject mismatch. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/diagnostics/query_diagnostics.rs`
- Input: trusted scoped evidence relevant to query diagnostics.
- Output: typed query diagnostics result with provenance.
- Processing: Provide service-level query diagnostics under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/diagnostics/reconciliation_diagnostics.rs`
- Input: trusted scoped evidence relevant to reconciliation diagnostics.
- Output: typed reconciliation diagnostics result with provenance.
- Processing: Provide service-level reconciliation diagnostics under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/diagnostics/integrity_diagnostics.rs`
- Input: trusted scoped evidence relevant to integrity diagnostics.
- Output: typed integrity diagnostics result with provenance.
- Processing: Provide service-level integrity diagnostics under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/diagnostics/lifecycle_diagnostics.rs`
- Input: trusted scoped evidence relevant to lifecycle diagnostics.
- Output: typed lifecycle diagnostics result with provenance.
- Processing: Provide service-level lifecycle diagnostics under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/diagnostics/completeness_diagnostics.rs`
- Input: coverage boundaries and source evidence.
- Output: complete or explicit incomplete status.
- Processing: compare expected coverage with observed coverage; do not infer missing records are zero.
- Acceptance: truncated source cannot pass.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/diagnostics/resource_diagnostics.rs`
- Input: trusted scoped evidence relevant to resource diagnostics.
- Output: typed resource diagnostics result with provenance.
- Processing: Provide service-level resource diagnostics under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/diagnostics/performance_metrics.rs`
- Input: trusted scoped evidence relevant to performance metrics.
- Output: typed performance metrics result with provenance.
- Processing: Emit bounded sanitized metrics through runtime interfaces. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/diagnostics/redaction.rs`
- Input: diagnostic record and authorized disclosure policy.
- Output: redacted diagnostic.
- Processing: apply supplied disclosure decision before serialization; omit sensitive values.
- Acceptance: unauthorized identifiers never appear.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.

## `src/diagnostics/remediation.rs`
- Input: trusted scoped evidence relevant to remediation.
- Output: typed remediation result with provenance.
- Processing: Provide service-level remediation under this module boundary; reuse shared scope, snapshot and error contracts. Apply module authority above; preserve source identities and explicit incomplete outcomes..
- Acceptance: reject mismatched Book or snapshot; preserve missing evidence.
- Failure and integration: propagate typed authorization, evidence, cancellation and resource errors; use existing adapter and Core contracts; no independent posting, cryptography or Money implementation.


# Proposed internal dependency ordering

This is a candidate design graph, not a measured Rust import graph. Dependencies point from consumer to provider; same-level calls must use lower-level contracts or be orchestrated above both modules. External authority remains unchanged.

| Level | Module | Proposed direct providers |
|---|---|---|
| 0 | `foundation` |  |
| 1 | `context` | foundation |
| 1 | `security_context` | foundation |
| 1 | `resource_management` | foundation |
| 1 | `diagnostics` | foundation |
| 2 | `snapshots` | context, security_context |
| 2 | `account_reference` | context |
| 2 | `principles` | foundation |
| 2 | `journal_read` | context, resource_management |
| 2 | `financial_evidence` | context |
| 3 | `account_resolution` | account_reference, snapshots |
| 3 | `ledger_read` | journal_read, snapshots |
| 3 | `history` | journal_read, snapshots |
| 3 | `projections` | snapshots, financial_evidence |
| 3 | `subsidiary_ledgers` | financial_evidence, snapshots |
| 3 | `lifecycle` | financial_evidence, security_context |
| 4 | `balances` | ledger_read, projections |
| 4 | `temporal` | history, snapshots |
| 4 | `transaction_trace` | history, financial_evidence |
| 4 | `corrections` | history, financial_evidence |
| 4 | `financial_integrity` | history, financial_evidence |
| 5 | `trial_balance` | balances |
| 5 | `control_accounts` | balances, subsidiary_ledgers |
| 5 | `verification` | financial_integrity |
| 5 | `ledger_views` | balances, temporal |
| 6 | `reconciliation` | control_accounts, verification |
| 6 | `recovery_verification` | verification |
| 6 | `portability` | verification |
| 6 | `offline_verification` | verification |
| 6 | `distributed_verification` | verification |
| 6 | `financial_diagnostics` | verification, control_accounts |
| 7 | `queries` | ledger_views, reconciliation |
| 7 | `performance` | resource_management, ledger_views |
| 7 | `compatibility` | reconciliation, lifecycle, trial_balance, financial_diagnostics |

The graph is mechanically checked for strictly descending edges. Actual imports, feature flags, public reexports and workspace boundary checks remain mandatory. Do not introduce a dependency merely because it appears here; review actual callers.


# Cross-module consistency protocols

| Protocol | Required sequence | Failure outcome |
|---|---|---|
| Read | Authorize scope; acquire adapter snapshot; bind filters and denomination; stream committed records; verify terminal completeness | Return incomplete or denied; never a complete total |
| Balance | Read opening at same recording cutoff; stream nonoverlapping movements; aggregate Common Money; invoke Core integrity checks | Preserve discrepancy and evidence |
| Trial balance | Enumerate complete account scope; obtain balances at same snapshot; split signed balances into debit and credit columns; verify applicable whole-Book constraint | Filtered result cannot certify whole Book |
| Reconciliation | Bind relationship version; obtain both authoritative snapshots; normalize compatible sign and currency; subtract actual minus expected; evaluate explicit tolerance | Missing, stale or invalid evidence remains distinct |
| Lifecycle | Verify actor and revision; validate transition; atomically compare revision and append transition; confirm posted only from bound committed receipt | Conflict or uncertain outcome; recover original operation identity |
| Verification | Obtain trusted reference independently; stream history; delegate to Core; bind report to covered range and reference | Limited assurance if reference absent; incomplete if interrupted |
| Recovery | Adapter restores; obtain restored snapshot; verify identity, completeness and Core integrity; publish qualification evidence | Quarantine or report unverified, never silently repair history |
| Offline/distributed | Bind authority and epoch; distinguish local committed, provisional and global finality; verify evidence through Core | Explicit partial or conflicting outcome |

## Cross-module acceptance scenarios

1. Concurrent backdated posting cannot change a pinned historical query mid-stream.
2. Expired continuation cannot resume against a new snapshot without explicit restart.
3. Reconciliation must not compare a stale projection with a current subsidiary total as exact evidence.
4. A receipt for another Book, revision or operation cannot mark a document posted.
5. A valid hash chain with missing trusted terminal reference cannot certify completeness.
6. Resource exhaustion preserves continuation or explicitly reports incompleteness.
7. A revoked authorization cannot be bypassed by a cached query token.
8. Legacy callers must receive typed failure or documented compatibility error rather than fabricated success.

These are design protocols and proposed tests, not executed Rust behavior.


# Archive inventory and preservation audit

723 unique draft paths; 34 modules; zero duplicate paths. This verifies the archive inventory only, not equivalence to the repository tree.

| Module | Drafts |
|---|---:|
| `account_reference` | 13 |
| `account_resolution` | 27 |
| `balances` | 21 |
| `compatibility` | 16 |
| `context` | 14 |
| `control_accounts` | 38 |
| `corrections` | 14 |
| `diagnostics` | 14 |
| `distributed_verification` | 20 |
| `financial_diagnostics` | 22 |
| `financial_evidence` | 17 |
| `financial_integrity` | 49 |
| `foundation` | 13 |
| `history` | 19 |
| `journal_read` | 27 |
| `ledger_read` | 19 |
| `ledger_views` | 20 |
| `lifecycle` | 40 |
| `offline_verification` | 14 |
| `performance` | 14 |
| `portability` | 16 |
| `principles` | 26 |
| `projections` | 19 |
| `queries` | 34 |
| `reconciliation` | 38 |
| `recovery_verification` | 18 |
| `resource_management` | 14 |
| `security_context` | 14 |
| `snapshots` | 16 |
| `subsidiary_ledgers` | 20 |
| `temporal` | 24 |
| `transaction_trace` | 18 |
| `trial_balance` | 15 |
| `verification` | 20 |

## Remaining preservation gates

Compare every original section and tree entry against the final amendment; inspect actual callers of accounts.rs, control_account.rs, double_entry.rs, integrity.rs and state_machine.rs; retain public behavior or document migration; never preserve false success. Original design bytes must remain intact around insertion. Core blob must remain unchanged. Generic per-file drafts are not implementation-ready.


# File-specific financial algorithm refinement

Baseline: 77fab4aae4704665ce848f2b9cacdaf500b8b285; derived from Services §§15–16, 18, 42 and Core §§15–19. These are proposed refinements, not verified Rust implementations. All operations use Common Money and Core integrity contracts; unsupported operations fail explicitly.

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| balances/opening_balance.rs | Select committed effects strictly before window start, at pinned recorded-time cutoff; use verified checkpoint only if its coverage matches; otherwise replay. | Effect exactly at start excluded. |
| balances/closing_balance.rs | Combine verified opening and complete window delta in identical scope and denomination. | Opening 100, debit 25, credit 40 yields debit-signed 85. |
| balances/running_balance.rs | Fold committed effects in stable authoritative order; bind continuation to snapshot and previous accumulator. | Split stream at any page yields same final position. |
| balances/debit_total.rs | Aggregate debit-side amounts only, without converting to floating point. | Debit 2 and credit 3 produce debit total 2. |
| balances/credit_total.rs | Aggregate credit-side amounts only. | Same input produces credit total 3. |
| balances/net_movement.rs | Consume Core signed movement semantics; do not apply normal-side conversion twice. | Debit 2 and credit 3 yield debit-signed -1. |
| balances/normal_balance.rs | Convert canonical signed position to presentation convention once using versioned account model. | Debit-signed -10 on credit-normal account displays +10 normal-side. |
| balances/currency_balance.rs | Partition by authoritative denomination; never infer FX rate. | USD 10 and EUR 10 remain two totals. |
| balances/dimension_balance.rs | Bind dimension schema revision and membership; prevent duplicate line contribution to same bucket. | Repeated dimension match counts once. |
| balances/derived_balance.rs | Compare projection coverage and provenance before using cached amount. | Stale projection never marked current. |
| trial_balance/account_rows.rs | Map canonical signed closing positions to debit or credit column by sign, not account category. | Negative asset balance appears in credit column. |
| trial_balance/builder.rs | Aggregate complete account rows by denomination; preserve completeness independently of equality. | Equal totals with missing page are incomplete. |
| trial_balance/movement_trial_balance.rs | Aggregate gross debit and credit movement, not net closing positions. | Debit 10 and credit 10 retain both totals. |
| trial_balance/adjusted_trial_balance.rs | Include only committed adjustments eligible at pinned cutoff; never synthesize postings. | Uncommitted adjustment excluded. |
| ledger_read/ordering.rs | Use authoritative stable ordering key with unique tie-breaker, bound to snapshot. | Equal timestamps do not skip or repeat entries. |
| ledger_read/pagination.rs | Resume strictly after last key; validate scope, filter and snapshot binding. | Cursor from another Book rejected. |
| ledger_read/completeness.rs | Distinguish exhausted source from cancellation, budget stop and missing partition. | Interrupted scan cannot report complete. |
| account_resolution/resolver.rs | Enumerate eligible assignments at requested date; distinguish missing, unique, ambiguous and incomplete. | Two eligible accounts never resolve by first match. |
| account_resolution/resolution_policy.rs | Consume authorized versioned policy; no implicit name fallback. | Renaming account does not change stable purpose assignment. |


# Legacy interface migration and authoritative type reuse

Based on previously inspected Services §§3–4, 46, 51 and Core §§41–42. Existing source signatures and callers must be rechecked before editing; no invented replacement symbols are treated as existing APIs.

| Existing source | Migration rule | Release gate |
|---|---|---|
| accounts.rs | Preserve Graph/BookScope/StoreError compatibility through reviewed adapters; replace fixed retrieval cap with complete scoped enumeration; replace name fallback with explicit policy. | Caller inventory, >2000 account regression, ambiguity and historical rename tests. |
| control_account.rs | Replace fixed catalogue and implicit tolerance with authorized versioned relationships; malformed amounts fail; distinguish supplied diagnostic figures from authoritative evidence. | Exact variance, missing evidence and nonzero tolerance tests. |
| double_entry.rs | Preserve reference/presentation functions; delegate financial validation to reserved Core APIs; isolate legacy float diagnostics from authoritative paths. | Existing callers compile; no competing validator; exact amount regression. |
| integrity.rs | Separate caller diagnostic inputs from independently sourced evidence; delegate hash and reversal verification. | Fabricated matching totals cannot yield authoritative pass. |
| state_machine.rs | Preserve supported lifecycle meanings; bind actor and document revision; adapter performs atomic compare-and-transition with durable history; posted requires committed receipt. | Concurrent approval, stale revision, uncertain commit and missing receipt tests. |
| lib.rs | Keep published exports until caller migration verified; prohibit unsafe code; no new dependency exception. | Workspace checks and boundary gate. |

Migration sequence: inventory public exports and callers at target commit; classify exact vs legacy types; add compatible adapters; test both paths against identical fixtures; migrate callers; remove deprecated paths only after explicit approval and evidence. Do not change persisted financial identity or silently reinterpret historical amounts. Common owns Money; Core owns validated effects and integrity results; store owns transaction and snapshot implementation; Services owns query and reconciliation envelopes. No new concrete type names are asserted here.


# Feature preservation audit gates

This is a targeted audit plan, not exhaustive proof of feature equivalence. Preserve original design bytes via guarded insertion. Resolve contradictions through explicit amendment precedence, not silent deletion.

| Original Services area | Required preservation evidence |
|---|---|
| §§10–12 accounts and principles | Existing reference helpers and account resolution callers inventoried; Core delegation verified. |
| §§13–19 financial reads and reconciliation | Complete query, exact totals, subsidiary evidence and tolerance behavior tested. |
| §§20–26 integrity, history, lifecycle and evidence | Historical format compatibility, receipt binding, immutable correction and provenance tests. |
| §§27–33 projections, queries and recovery | Snapshot consistency, stale projection, interrupted verification and restoration tests. |
| §§34–41 portability and operational concerns | Identity-preserving migration, offline reads, distributed partial outcomes, isolation and bounded resources. |
| §§42–58 contracts and qualification | All 50 invariants, 18 regression scenarios, 25 checklist items and original acceptance gates retained. |

Before final consolidation: compare every original numbered section and proposed path against amendment; record retained, clarified, delegated or unresolved status; inspect actual source and callers; verify both pinned Git blobs; run guarded insertion in disposable checkout; compare original bytes and Core hash; run repository boundary and preflight checks when implementation exists. Any unresolved contradiction blocks design freeze. No Rust tests executed in this revision.


# Advanced integrity and resilience algorithm refinements

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285. Refinements of prior repository-derived inventory and contracts; proposed algorithms, not implemented Rust. Core remains unchanged. All reads require authorized scope, explicit completeness and resource budgets.

## reconciliation

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| reconciliation/variance.rs | Subtract expected from actual only after scope, denomination and snapshot validation; reuse exact Money. | Actual 99 expected 100 returns -1. |
| reconciliation/tolerance_policy.rs | Resolve versioned authorized nonnegative threshold in same denomination; exact zero remains distinct from tolerated nonzero. | Difference 0.01 with threshold 0.01 is tolerated, not exact. |
| reconciliation/matching/identity_match.rs | Index stable source identities and retain multiplicity; reject ambiguous candidates instead of choosing first. | Two records with same identity produce ambiguity. |
| reconciliation/matching/exact_amount_match.rs | Filter by denomination and exact amount, then retain all eligible candidates; amount alone is not identity. | Two equal amounts remain candidates. |
| reconciliation/sessions/checkpoint.rs | Bind cursor, evidence revisions, accumulated matches and policy version; resume only on identical binding. | Changed snapshot invalidates resume. |
| reconciliation/sessions/completion.rs | Require exhausted inputs and resolved coverage; report unmatched and ambiguous records separately. | Cancelled scan is incomplete. |

## temporal

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| temporal/financial_window.rs | Normalize authorized calendar boundaries to half-open effective interval; separately bind recorded cutoff. | Entry at end excluded. |
| temporal/bitemporal/as_known_at.rs | Select committed records visible at recorded cutoff and effective window; retain later adjustments outside result. | Backdated entry recorded tomorrow excluded today. |
| temporal/bitemporal/subsequent_adjustments.rs | Compare identical effective scope at two ordered recorded cutoffs by stable identity; report additions and corrections. | Later reversal appears as separate effect. |
| temporal/historical_classification.rs | Resolve classification version effective for requested view, never substitute current classification silently. | Renamed classification preserves historical identity. |

## lifecycle

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| lifecycle/revision_binding.rs | Bind approval evidence to document identity, revision and effect commitment supplied by authority. | Edited document invalidates approval. |
| lifecycle/concurrency.rs | Submit expected revision and transition evidence to atomic adapter; on conflict reread and reauthorize. | Two competing approvals cannot overwrite history. |
| lifecycle/idempotency.rs | Bind request identity to canonical transition intent; retrieve committed outcome on retry; reject changed intent. | Same key with changed target fails. |
| lifecycle/posting_receipt.rs | Verify authoritative committed receipt scope, document revision and effect binding; reject provisional validation results. | Validated but uncommitted intent cannot mark posted. |
| lifecycle/transitions/confirm_posting.rs | Use receipt verification then atomic state/history update or recoverable adapter protocol; uncertain outcome stays unresolved. | Crash after commit permits receipt-based retry without reposting. |

## verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| verification/history_verification.rs | Stream ordered records into Core verifier with trusted reference and budget; preserve failure and incomplete coverage. | Truncated history cannot pass full verification. |
| verification/reversal_verification.rs | Resolve original and reversal from authoritative snapshot and delegate exact multiplicity checks to Core. | Duplicate reversal line rejected by Core. |
| verification/checkpoint_verification.rs | Resolve trusted checkpoint provenance and delegate commitment validation to Core. | Self-consistent untrusted checkpoint cannot establish assurance. |
| verification/coverage.rs | Record verified ranges and missing segments independently of individual check success. | Passing subset does not imply full coverage. |

## recovery_verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| recovery_verification/replay_verification.rs | Replay verified committed effects using authoritative semantics; compare resulting balances and identity coverage with trusted source. | Missing offsetting entries detected even if net balance agrees. |
| recovery_verification/projection_rebuild_verification.rs | Compare rebuilt projection against authoritative history at same watermark and scope. | Matching balance with stale watermark is not current. |
| recovery_verification/activation_evidence.rs | Emit verification evidence only; activation remains with recovery authority and requires applicable approvals. | Failed verification cannot authorize activation. |

## offline_verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| offline_verification/authority_reference.rs | Resolve local Book authority versus replica authority from trusted configuration; do not infer from connectivity. | Disconnected replica cannot claim global finality. |
| offline_verification/pending_movements.rs | Separate pending intents from committed effects; expose provisional totals separately if authorized. | Pending 10 does not alter committed balance. |
| offline_verification/conflicting_history.rs | Identify conflicting identities and commitments through Core evidence; report to sync authority without rewriting history. | Same identity different commitment flagged. |

## distributed_verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| distributed_verification/replica_watermark.rs | Compare watermarks only within identical authority, epoch and sequence semantics. | Different epochs are incomparable. |
| distributed_verification/finality_evidence.rs | Validate authoritative finality evidence through Core contracts; transport acknowledgement is insufficient. | Delivered message alone not final. |
| distributed_verification/cross_ledger/partial_commit.rs | Compare expected participant set against verified outcomes; preserve unknown and partial states. | One committed and one unknown is not globally committed. |
| distributed_verification/cross_ledger/outcome_verification.rs | Require compatible transaction identity and authoritative outcome evidence for all required participants; do not execute compensation. | Compensation request alone does not prove reversal. |


# Operational financial service refinements

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed contracts based on archived inventory, not executed Rust. All operations inherit trusted scope, exact Money, typed failures and resource budgets. No new Core authority.

## account_resolution

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| account_resolution/eligibility.rs | Filter candidates by authoritative effective status and requested purpose; distinguish inactive from absent. | Inactive matching account is not silently selected. |
| account_resolution/compatibility/legacy_name_lookup.rs | Resolve legacy name only under explicit migration policy; return all matches and record mapping evidence. | Two identical names yield ambiguity. |
| account_resolution/batch_resolution.rs | Deduplicate identical scoped requests for execution but restore original request order and individual outcomes. | Repeated request returns two correlated results. |

## journal_read

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| journal_read/ordering.rs | Use adapter-supported stable committed ordering with unique identity tie-breaker; bind order to snapshot. | Equal timestamps never omit records. |
| journal_read/line_reader.rs | Read lines by committed journal identity and stable line ordinal; preserve multiplicity. | Two equal lines remain two lines. |
| journal_read/verification/completeness.rs | Compare authoritative coverage and terminal cursor evidence; reject gaps or interrupted scans. | Missing page cannot produce complete status. |

## subsidiary_ledgers

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| subsidiary_ledgers/relationship.rs | Resolve authorized relationship revision effective at cutoff; retain domain source and control identity. | Changed relationship does not rewrite historical view. |
| subsidiary_ledgers/movements.rs | Read domain-owned movements with stable source identities and exact amounts; distinguish duplicates from legitimate repeated values. | Equal amounts with distinct identities both count. |
| subsidiary_ledgers/completeness.rs | Require source coverage for every requested relationship and cutoff; propagate unavailable partitions. | Unavailable supplier partition yields incomplete. |

## control_accounts

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| control_accounts/expected_balance.rs | Aggregate eligible subsidiary evidence in configured sign convention and denomination; reject missing coverage. | Missing subsidiary is not zero. |
| control_accounts/actual_balance.rs | Read authoritative control balance using same cutoff, scope and compatible snapshot evidence. | Different cutoff refuses comparison. |
| control_accounts/errors/resolution.rs | Append authorized resolution referencing original discrepancy and evidence; never edit committed journal. | Resolution without adjustment receipt cannot claim posting. |
| control_accounts/reports/summary.rs | Group results by status and denomination; count unresolved separately from tolerated differences. | Nonzero tolerated variance remains visible. |

## financial_evidence

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_evidence/evidence_manifest.rs | Enumerate stable evidence identities, versions and required coverage; delegate commitment verification to Core. | Missing required item fails completeness. |
| financial_evidence/source_binding.rs | Compare authoritative source identity, revision and Book against evidence reference. | Same source ID in another Book is rejected. |
| financial_evidence/approval_binding.rs | Require trusted approval reference bound to exact document revision and applicable effect evidence. | Edited document cannot reuse approval. |
| financial_evidence/completeness.rs | Evaluate required evidence set against verified manifest; distinguish missing, inaccessible and invalid. | Redacted required evidence cannot be declared verified. |

## projections

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| projections/watermark.rs | Bind source stream identity, revision and verified processed boundary; do not infer count from sequence difference. | Sparse sequence does not imply missing count. |
| projections/freshness.rs | Compare projection boundary with requested authoritative snapshot; return stale or unknown when not provable. | Unknown watermark never current. |
| projections/rebuild_contract.rs | Request rebuild from authoritative history under versioned configuration; publish only verified complete result via adapter. | Interrupted rebuild leaves old version explicitly stale. |
| projections/discrepancy.rs | Compare exact derived and authoritative totals with compatible scope; report difference without posting. | Mismatch triggers investigation not journal adjustment. |

## security_context

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| security_context/field_visibility.rs | Apply authoritative field disclosure decisions before serialization or aggregation that could reveal restricted data. | Restricted field absent from output and errors. |
| security_context/cross_book_scope.rs | Require explicit authorization for each Book and permitted combined disclosure; deny unauthorized partial leakage. | One denied Book cannot appear in combined totals. |
| security_context/redaction.rs | Redact sensitive values using authoritative disclosure policy; retain safe correlation identifiers. | Error message contains no confidential amount. |

## resource_management

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| resource_management/continuation.rs | Bind resumable state to scope, snapshot, policy and cursor; reauthorize on resume. | Revoked access refuses continuation. |
| resource_management/exhaustion.rs | Stop before exceeding budget; return typed exhaustion and explicit partial coverage if permitted. | Budget exhaustion never reports complete. |
| resource_management/cancellation.rs | Check cancellation at bounded work boundaries; release read resources and preserve only safe checkpoint. | Cancelled stream closes adapter cursor. |

## performance

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| performance/incremental_aggregation.rs | Apply verified nonoverlapping movement range to compatible prior aggregate; rebuild on gap or revision mismatch. | Overlapping range cannot double count. |
| performance/projection_selection.rs | Choose projection only if scope, semantics, freshness and coverage satisfy request; otherwise authoritative read or explicit failure. | Stale projection not used for current result. |
| performance/performance_evidence.rs | Record workload, backend, configuration, correctness result and measured latency and memory; distinguish incomplete runs. | Fast incomplete query cannot qualify throughput. |


# Cross-cutting algorithm refinement

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285; archived inventory, proposed contracts only. All paths inherit exact Money, trusted scope, typed failures and resource budgets. No new Core authority.

## account_reference

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| account_reference/historical_descriptor.rs | Select descriptor effective at requested financial time and visible at recording cutoff. | Later rename does not alter earlier known descriptor. |
| account_reference/reference_validation.rs | Resolve typed reference against owner and scope; distinguish missing from forbidden without leakage. | Foreign reference reveals no descriptor. |

## compatibility

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| compatibility/legacy_tolerances.rs | Translate legacy tolerance into explicit versioned policy; preserve nonzero variance. | Within tolerance never becomes exact. |
| compatibility/version_negotiation.rs | Select mutually supported contract version without silently weakening guarantees. | Unsupported version returns typed failure. |

## context

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| context/snapshot_context.rs | Bind adapter snapshot token to Book and request; reject token substitution. | Token from another Book fails. |
| context/validation.rs | Validate scope, evidence expiry and policy revision before store access; delegate authorization decisions. | Expired evidence prevents read. |

## diagnostics

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| diagnostics/redaction.rs | Apply disclosure policy before emitting structured diagnostics; omit financial payload by default. | Secret amount absent from unauthorized log. |
| diagnostics/correlation_reference.rs | Propagate opaque correlation reference across calls without encoding financial identity. | Correlation value contains no account details. |

## financial_integrity

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_integrity/check_status.rs | Keep failure, incomplete and not-applicable distinct; never average away critical failure. | One critical failure remains visible among passes. |
| financial_integrity/assurance.rs | Derive assurance from verified evidence coverage and trusted reference; report limitations. | Self-supplied reference cannot establish independent assurance. |

## foundation

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| foundation/completeness.rs | Combine coverage by requested partitions and terminal evidence; unknown coverage cannot become complete. | One missing partition yields incomplete. |
| foundation/provenance.rs | Bind source identity, revision and snapshot to each result; retain provenance through transformations. | Two sources with equal amounts retain distinct identities. |

## ledger_read

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| ledger_read/ledger_window.rs | Normalize explicit inclusive/exclusive boundaries and bind snapshot before fetching. | Adjacent half-open windows have no overlap. |
| ledger_read/ledger_reference.rs | Bind ledger identity to authoritative Book and ledger type; resolve through adapter. | Foreign ledger identity cannot be substituted. |

## ledger_views

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| ledger_views/comparative_view.rs | Bind each column to its own cutoff and compatible denomination and basis; expose differences in coverage. | Incompatible currencies cannot yield a combined variance. |
| ledger_views/provenance_view.rs | Project authorized evidence references without exposing restricted payloads. | Restricted source contents absent from view. |

## portability

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| portability/identity_preservation.rs | Compare stable source and destination identities with explicit approved mapping; flag collisions. | Two source IDs mapped to one destination fail. |
| portability/migration_equivalence.rs | Compare complete scoped histories, exact balances and Core verification outcomes; report unsupported formats. | Equal totals with missing journal fail equivalence. |

## principles

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| principles/templates/rendering.rs | Bind template revision and typed parameters; produce draft only; delegate validation. | Rendered draft cannot be treated as posted. |
| principles/suggestions/ambiguity.rs | Retain equally eligible candidates with explanations; do not select by incidental order. | Reordered candidates preserve ambiguity. |

## queries

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| queries/filters/date.rs | Distinguish effective and recorded time predicates; preserve explicit boundary semantics. | Backdated entry excluded by earlier recorded cutoff. |
| queries/streaming/checkpoint.rs | Bind continuation to snapshot, scope, filter and last stable key; revalidate access on resume. | Changed filter invalidates checkpoint. |

## snapshots

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| snapshots/scope_binding.rs | Validate adapter-issued snapshot scope against trusted request; prohibit widening. | Single-Book token cannot read another Book. |
| snapshots/sequence_boundary.rs | Record authoritative sequence boundary without inferring count from numeric distance. | Sparse sequence 10 to 20 does not imply ten records. |


# Historical integrity and corrections refinement

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285; archived inventory, proposed contracts only. All paths inherit exact Money, trusted scope, typed failures and resource budgets. No new Core authority.

## corrections

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| corrections/correction_chain.rs | Follow authoritative correction links, detect cycles and retain original identities; never infer linkage from amount alone. | Equal unrelated amounts do not form correction chain. |
| corrections/cumulative_effect.rs | Aggregate unique committed correction lines in compatible denominations using Common Money. | Repeated link does not duplicate effect. |
| corrections/remaining_effect.rs | Combine original and committed correction effects under same snapshot; delegate exact reversal validation. | Full verified reversal yields zero remaining effect. |
| corrections/historical_impact.rs | Compare effective and recorded cutoffs before and after correction; preserve original history. | Backdated correction changes later-known view only. |
| corrections/verification.rs | Pass original and reversal records to Core and bind returned evidence to correction identity. | Invalid reversal cannot be certified. |

## financial_diagnostics

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_diagnostics/detection/duplicate_movements.rs | Compare authoritative movement identities and payload evidence; distinguish repeated retrieval from conflicting records. | Same identity with different payload raises conflict. |
| financial_diagnostics/detection/missing_references.rs | Resolve required references at compatible snapshot; distinguish inaccessible from absent without leaking scope. | Restricted reference does not expose contents. |
| financial_diagnostics/detection/sequence_anomalies.rs | Check sequence constraints from authoritative stream contract; do not infer missing count from sparse numbering. | Permitted sparse sequence is not corruption. |
| financial_diagnostics/detection/correction_anomalies.rs | Inspect correction links and delegate reversal integrity to Core; emit evidence-bound findings. | Invalid reversal yields finding not automatic repair. |
| financial_diagnostics/detection/incomplete_history.rs | Compare coverage evidence against requested boundaries; retain unknown partitions. | Missing partition produces incomplete finding. |

## history

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| history/continuity.rs | Compare predecessor references across adjacent segments using Core verification; distinguish missing segment from invalid linkage. | Missing middle segment cannot pass continuity. |
| history/ordering.rs | Order by authoritative sequence with stable identity tie-break only where permitted; reject conflicting sequence identities. | Input permutation preserves output or explicit conflict. |
| history/completeness.rs | Compare requested boundaries with adapter coverage evidence and terminal marker. | Early stream termination yields incomplete. |
| history/correction_history.rs | Retrieve correction links visible at recorded cutoff without rewriting original entries. | Later correction absent from earlier known history. |

## lifecycle

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| lifecycle/document_revision.rs | Bind approval and transition to immutable document revision evidence. | Edited document invalidates prior approval. |
| lifecycle/preconditions.rs | Check authorized state and revision against adapter transaction preconditions; reject stale evidence. | Concurrent state change blocks stale transition. |
| lifecycle/postconditions.rs | Verify committed transition event and resulting revision before reporting success. | Unknown commit outcome remains uncertain. |
| lifecycle/history/ordering.rs | Read committed transition sequence from adapter and reject conflicting revisions. | Concurrent transitions retain distinct ordered evidence. |
| lifecycle/verification/history.rs | Compare state transitions against versioned lifecycle policy and committed event evidence. | Missing transition cannot certify lifecycle history. |

## queries

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| queries/aggregation/exact_totals.rs | Fold unique authorized movements by denomination with Common Money and propagate arithmetic failure. | Mixed currencies never become one total. |
| queries/aggregation/grouped_movements.rs | Group by canonical dimension keys and explicit allocation policy; retain unassigned group. | Multi-valued dimension cannot silently inflate total. |
| queries/pagination/cursor.rs | Bind stable last key to query fingerprint, snapshot and scope; reject altered cursor. | Changed filter cannot resume old cursor. |
| queries/streaming/completion.rs | Require terminal adapter evidence and successful aggregation before complete status. | Cancelled stream returns incomplete. |

## snapshots

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| snapshots/temporal_boundary.rs | Bind effective and recorded cutoffs independently to adapter snapshot. | Later recorded backdated entry excluded from earlier view. |
| snapshots/consistency_level.rs | Expose actual adapter guarantee and reject requests requiring stronger unsupported consistency. | Weak snapshot cannot be labeled repeatable. |
| snapshots/completeness.rs | Track required partitions and authoritative terminal evidence within snapshot. | Missing partition prevents complete status. |

## transaction_trace

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| transaction_trace/trace_graph.rs | Traverse authorized typed links with visited identities and resource budget; preserve edges and unresolved references. | Cyclic links terminate without losing edge evidence. |
| transaction_trace/financial_effects.rs | Collect committed effects by unique journal-line identity and denomination; delegate integrity checks. | Two paths to same line count once. |
| transaction_trace/cross_book_references.rs | Resolve each external reference under independently authorized scope; expose only permitted metadata. | Foreign Book payload remains undisclosed. |
| transaction_trace/completeness.rs | Track unresolved required edges and traversal termination separately from optional links. | Budget exhaustion cannot yield complete trace. |


# Evidence, reconciliation and distributed refinement

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285; archived inventory, proposed contracts only. All paths inherit exact Money, trusted scope, typed failures and resource budgets. No new Core authority.

## account_resolution

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| account_resolution/lookup/by_identifier.rs | Resolve stable account identity under scope and snapshot; verify eligibility separately. | Foreign Book identifier cannot resolve. |
| account_resolution/lookup/by_purpose.rs | Retrieve all eligible purpose mappings with complete pagination; return ambiguity if multiple remain. | Candidate beyond page boundary detected. |
| account_resolution/compatibility/legacy_role_mapping.rs | Translate legacy role through explicit versioned mapping; reject unknown or ambiguous mappings. | Unknown role does not fall back to name. |

## control_accounts

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| control_accounts/relationship_version.rs | Select effective relationship revision at recorded cutoff; reject overlapping ambiguous versions. | Two applicable versions yield ambiguity. |
| control_accounts/relationship_reader.rs | Retrieve all authorized relationship members at common snapshot, retaining missing references. | Missing member prevents complete reconciliation. |
| control_accounts/reconciliation_policy.rs | Resolve explicit denomination-bound tolerance and version; compare absolute exact variance without altering it. | Nonzero within tolerance never exact. |
| control_accounts/reports/completeness.rs | Combine required relationship coverage and evidence status; retain missing members. | Missing subsidiary prevents complete report. |

## distributed_verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| distributed_verification/checkpoint_comparison.rs | Compare compatible authority and commitment versions via Core verification. | Incompatible versions yield indeterminate, not equal. |
| distributed_verification/missing_segments.rs | Compare required coverage against authoritative partition boundaries. | Sparse permitted sequence does not imply missing records. |
| distributed_verification/cross_ledger/participant_outcome.rs | Bind each participant outcome to authoritative receipt and transaction identity. | Missing participant receipt prevents global success. |
| distributed_verification/cross_ledger/compensation_reference.rs | Inspect committed compensation links without erasing original effects. | Pending compensation cannot certify resolved outcome. |

## financial_evidence

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_evidence/journal_binding.rs | Resolve committed journal identity and revision at requested snapshot; bind evidence to Core verification result. | Evidence for another journal rejected. |
| financial_evidence/policy_binding.rs | Resolve policy version applicable to effect; retain historical reference without reevaluation under current policy. | Policy update does not rewrite historical evidence. |
| financial_evidence/correction_binding.rs | Bind original and correction identities using authoritative links and Core verification. | Unrelated equal amount rejected. |
| financial_evidence/reader.rs | Stream authorized evidence with stable cursor and explicit terminal coverage. | Interrupted read is incomplete. |

## offline_verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| offline_verification/local_snapshot.rs | Bind local snapshot to Book authority and known synchronization checkpoint. | Replica checkpoint not labeled global current. |
| offline_verification/confirmation_status.rs | Distinguish local authoritative commit, pending replica effect and remote confirmation using evidence. | Transport success alone not confirmation. |
| offline_verification/rejected_movements.rs | Retrieve rejected movement identities and reasons without incorporating them into committed totals. | Rejected movement excluded from authoritative balance. |

## portability

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| portability/financial_manifest.rs | Collect authoritative identity, denomination and snapshot references; delegate commitments to approved authority. | Missing required partition marks manifest incomplete. |
| portability/journal_manifest.rs | Enumerate committed journal identities and versions at export snapshot; retain verification references. | Duplicate identity with conflicting payload rejected. |
| portability/source_destination_comparison.rs | Compare identities, exact amounts and supported commitment versions across compatible snapshots. | Equal totals with missing journal fail equivalence. |
| portability/import_inspection.rs | Inspect imported evidence without granting authority; delegate validation and commit to owners. | Successful parsing does not authorize posting. |

## projections

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| projections/source_boundary.rs | Bind projection to authoritative source checkpoint and coverage contract. | Checkpoint from different Book rejected. |
| projections/invalidation_contract.rs | Identify affected projection keys from committed change evidence; delegate rebuild scheduling. | Backdated change invalidates affected historical windows. |
| projections/balance_projection.rs | Aggregate unique committed movements using Common Money; compare with authoritative read. | Repeated event does not inflate balance. |
| projections/dimension_projection.rs | Apply versioned dimension grouping and allocation evidence; retain unassigned amounts. | Multi-valued dimension does not silently duplicate totals. |

## reconciliation

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| reconciliation/matching/reference_match.rs | Match stable authoritative references within scope; retain multiple candidates without selecting first. | Duplicate reference yields ambiguity. |
| reconciliation/matching/date_constraints.rs | Apply versioned effective-date window independently of recorded cutoff. | Out-of-window candidate excluded. |
| reconciliation/discrepancies/currency_mismatch.rs | Compare denomination identities before amounts; retain both original values. | Equal numeric USD and EUR remain incompatible. |
| reconciliation/sessions/progress.rs | Persist adapter-owned cursor and evidence boundary; resume only with compatible scope and snapshot. | Changed snapshot requires restart or explicit new session. |


# Foundational and financial refinement

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285; archived inventory, proposed contracts only. Exact Common Money, trusted scope, typed failures and Core authority apply throughout.

## balances

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| balances/historical_balance.rs | Read complete opening and movement evidence at same recorded cutoff; aggregate exact signed values. | Late correction changes only later recorded view. |
| balances/account_group_balance.rs | Resolve versioned group membership; deduplicate stable account IDs before summing by denomination. | Overlapping groups do not double count within union. |
| balances/batch_balances.rs | Resolve all requested accounts at one snapshot; return per-account errors and overall completeness. | One missing account prevents complete batch. |
| balances/discrepancy.rs | Compare compatible derived and authoritative balances; retain exact difference and provenance. | Nonzero difference never suppressed. |

## context

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| context/book_context.rs | Obtain trusted Book identity and denomination from owner; reject conflicting request fields. | Caller cannot override Book currency. |
| context/financial_context.rs | Bind financial model and policy revisions to snapshot; reject incompatible revisions. | Changed account convention cannot silently alter historical result. |
| context/temporal_context.rs | Normalize effective interval and recorded cutoff separately; reject reversed interval. | Late recorded backdated entry excluded from earlier recorded cutoff. |
| context/execution_context.rs | Carry cancellation and budget across child operations; check before I/O and publication. | Cancelled child cannot publish complete parent result. |

## foundation

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| foundation/identifiers.rs | Decode using owner type; bind Book and entity kind before lookup; retain canonical identity unchanged. | Same textual ID in two Books cannot alias. |
| foundation/references.rs | Resolve owner and revision at pinned snapshot; distinguish missing from inaccessible without leaking existence. | Deleted historical reference resolves only when authorized at requested cutoff. |
| foundation/errors.rs | Map typed source errors with retryability and safe correlation ID; preserve unknown commit outcome. | Timeout after write is not classified as rollback. |
| foundation/results.rs | Bind completeness and evidence status to value; prohibit complete result when required coverage missing. | Empty incomplete result differs from verified zero. |

## journal_read

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| journal_read/readers/by_account.rs | Filter authoritative lines by stable account identity at snapshot; retain journal and line IDs. | Two lines in same journal remain distinct. |
| journal_read/readers/by_effective_date.rs | Apply explicit half-open effective interval with independent recorded cutoff. | Boundary entry appears in exactly one adjacent interval. |
| journal_read/readers/by_recording_time.rs | Use authoritative recording order and cutoff; never substitute device clock. | Backdated entry appears in its actual recording window. |
| journal_read/verification/evidence.rs | Bind journal identity, snapshot and Core verification outcome; distinguish absent proof. | Missing proof cannot yield verified status. |

## performance

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| performance/indexed_lookup.rs | Use adapter index only as acceleration; validate scope and snapshot against authoritative records. | Stale index cannot return wrong Book record. |
| performance/streaming_aggregation.rs | Fold exact amounts per denomination and stable identity; checkpoint only complete consumed prefix. | Resumed stream matches uninterrupted total. |
| performance/incremental_reconciliation.rs | Reuse prior result only with proven compatible policy and contiguous authoritative coverage; otherwise rebuild. | Backdated change invalidates affected baseline. |

## principles

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| principles/normal_balance.rs | Resolve versioned convention from financial model; expose sign metadata without changing stored amounts. | Contra account follows explicit convention. |
| principles/validation_service.rs | Forward exact proposed lines to Core validator; preserve errors and noncommit status. | Balanced preview cannot imply posting. |
| principles/templates/parameters.rs | Resolve required parameter schema by template revision; reject missing or incompatible values before delegation. | Missing currency parameter rejected. |
| principles/suggestions/explanation.rs | Attach source rule and uncertainty to each candidate; never assert approval. | Ambiguous suggestion remains advisory. |

## resource_management

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| resource_management/memory_budget.rs | Reserve before buffering; release on drop; spill only through approved protected storage or return incomplete. | Oversized record cannot bypass budget. |
| resource_management/computation_budget.rs | Charge work across nested operations with checked counters; stop at policy limit. | Nested query cannot reset budget. |
| resource_management/result_budget.rs | Bound serialized output; issue authorized continuation only at stable boundary. | Truncated result never labeled complete. |

## security_context

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| security_context/access_evidence.rs | Consume trusted decision bound to actor, action, scope and revision; revalidate on resume. | Replayed evidence for another action denied. |
| security_context/disclosure_scope.rs | Intersect permitted fields with requested projection before serialization. | Restricted memo absent from output and errors. |
| security_context/historical_access.rs | Evaluate authorized historical access through owner, not historical membership alone. | Former membership does not grant present access. |

## trial_balance

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| trial_balance/opening_trial_balance.rs | Aggregate account positions immediately before effective start at pinned recorded cutoff; split signed debit-credit positions consistently. | Opening plus movement equals closing for same account basis. |
| trial_balance/closing_trial_balance.rs | Derive closing rows from complete authoritative balances; delegate integrity checks to Core. | Missing account cannot yield balanced certification. |
| trial_balance/dimension_trial_balance.rs | Group by versioned dimension membership and denomination; mark filtered subset as such. | Unbalanced subset not automatically corrupt ledger. |
| trial_balance/completeness.rs | Compare required account and movement coverage against authoritative snapshot manifest. | Omitted zero-balance account disclosed when required. |


# Integrity, history and recovery refinement

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285; archived inventory, proposed contracts only. All paths inherit exact Money, trusted scope, typed failures and resource budgets. No new Core authority.

## distributed_verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| distributed_verification/replica_snapshot.rs | Bind replica checkpoint to authority, partition and commitment version. | Foreign authority checkpoint rejected. |
| distributed_verification/conflicting_segments.rs | Compare overlapping segment identities and delegate commitment checks to Core. | Divergent overlap reported explicitly. |
| distributed_verification/cross_ledger/participant_reference.rs | Resolve required participants from authoritative transaction contract rather than observed responses. | Missing participant remains required. |
| distributed_verification/verification_report.rs | Report per-participant evidence and finality separately; require all applicable authoritative outcomes. | Partial success not global commitment. |

## financial_integrity

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_integrity/checks/journal_balance.rs | Stream complete journal lines to Core exact validator; retain verdict and journal identity. | Missing line cannot pass. |
| financial_integrity/checks/hash_integrity.rs | Select historical commitment version and trusted checkpoint; delegate verification to Core. | Unsupported version is indeterminate. |
| financial_integrity/checks/duplicate_identity.rs | Index scoped identities and distinguish identical replay from conflicting payload using authoritative evidence. | Conflicting duplicate fails. |
| financial_integrity/checks/currency_integrity.rs | Pass denomination bindings and conversion evidence to Core; preserve failure details. | Mixed denomination without evidence fails. |
| financial_integrity/checks/projection_integrity.rs | Compare projection and authoritative totals only at identical coverage and snapshot. | Stale projection not certified current. |
| financial_integrity/reports/summary.rs | Aggregate check outcomes retaining critical failures and unknown coverage separately. | One critical failure cannot be hidden by passes. |

## history

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| history/sequence.rs | Use authoritative ordering and coverage semantics rather than assuming contiguous integers. | Permitted sparse sequence not flagged missing. |
| history/history_segment.rs | Bind segment endpoints and snapshot; verify continuity through Core evidence. | Overlapping conflicting segment fails. |
| history/account_history.rs | Read stable account identity and historical metadata versions at requested cutoff. | Rename does not erase earlier history. |
| history/streaming.rs | Stream ordered records with snapshot-bound continuation and explicit terminal marker. | Cancellation cannot certify complete history. |

## lifecycle

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| lifecycle/transitions/approve.rs | Require trusted actor evidence and current revision; atomically append approval event through adapter. | Concurrent revision change rejects approval. |
| lifecycle/transitions/cancel.rs | Check versioned policy and committed receipt status before atomic transition; never erase posted effects. | Posted journal cannot be cancelled destructively. |
| lifecycle/verification/approval.rs | Match approval actor, policy and content revision to current document evidence. | Approval of prior revision insufficient. |
| lifecycle/history/verification.rs | Verify ordered transition events against policy versions and adapter evidence. | Missing transition prevents verified history. |

## reconciliation

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| reconciliation/matching/ambiguity.rs | Retain all eligible candidates and require explicit authorized resolution before final matching. | Two equal candidates remain ambiguous. |
| reconciliation/discrepancies/amount_mismatch.rs | Subtract expected from actual using exact compatible denomination values. | Fractional nonzero difference preserved. |
| reconciliation/discrepancies/timing_difference.rs | Compare effective and recorded cutoffs separately using applicable policy. | Late recording not automatically missing. |
| reconciliation/verification/completeness.rs | Verify terminal coverage for both sources and unresolved candidate sets. | Interrupted source prevents complete result. |

## recovery_verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| recovery_verification/restored_balances.rs | Recompute exact balances from verified restored journals and compare compatible source snapshot. | Matching cache alone insufficient. |
| recovery_verification/restored_accounts.rs | Compare stable account identities and historical versions against source manifest. | Missing inactive account detected. |
| recovery_verification/missing_records.rs | Compare authoritative required identity sets with restored coverage. | Equal aggregate totals cannot conceal missing record. |
| recovery_verification/duplicate_records.rs | Detect repeated identities and distinguish replay from conflicting restored records. | Conflicting duplicate blocks certification. |

## subsidiary_ledgers

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| subsidiary_ledgers/snapshot_binding.rs | Bind domain evidence and control journal to compatible Book, cutoff and snapshot references. | Different cutoffs reject comparison. |
| subsidiary_ledgers/verification/completeness.rs | Compare required entity coverage against terminal source evidence. | Missing entity yields incomplete. |
| subsidiary_ledgers/views/entity_view.rs | Group unique committed movement identities by versioned entity mapping; retain unassigned records. | Repeated movement counted once. |
| subsidiary_ledgers/verification/balance.rs | Compare exact scoped subsidiary totals against authoritative control evidence using Common Money. | Nonzero variance remains visible. |


# Operational consistency and interoperability refinement

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed design only; exact Money, trusted scope, typed failures and shared resource budgets apply.

## compatibility

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| compatibility/legacy_accounts.rs | Adapt legacy requests to scoped account resolution; preserve ambiguity and pagination failures in documented error mapping. | Duplicate purpose never silently selects first. |
| compatibility/legacy_double_entry.rs | Route legacy validation to Core exact interface; reject lossy monetary conversion. | Unrepresentable legacy amount fails explicitly. |
| compatibility/legacy_state_machine.rs | Translate legacy transitions to revision-bound service requests; require committed receipt for posted state. | Legacy posted request without receipt fails. |
| compatibility/legacy_error_types.rs | Map typed errors to legacy categories while preserving failure and incomplete semantics. | Incomplete result cannot map to success. |

## diagnostics

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| diagnostics/query_diagnostics.rs | Record query fingerprint, timing and coverage without raw confidential filters. | Sensitive account name absent from logs. |
| diagnostics/resource_diagnostics.rs | Report budget category, consumption and resumability without exposing protected records. | Exhaustion identifies budget and incomplete status. |
| diagnostics/remediation.rs | Return authorized remediation references and required owner; never execute financial corrections from diagnostics. | Finding cannot mutate posted journal. |

## financial_integrity

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_integrity/execution/plan.rs | Resolve enabled check versions and prerequisites; bind scope and snapshot before scheduling; reject missing mandatory checks. | Disabled mandatory check prevents complete certification. |
| financial_integrity/execution/runner.rs | Execute plan against pinned evidence; delegate financial checks to Core; retain individual verdicts and stop on cancellation. | Cancelled run retains completed verdicts but is incomplete. |
| financial_integrity/execution/checkpoint.rs | Persist completed check identities, evidence revision and cursor atomically through adapter; resume only on matching context. | Changed snapshot invalidates checkpoint. |
| financial_integrity/reports/coverage.rs | Compare required check and record coverage with observed coverage; report missing intervals separately. | All observed checks pass but missing interval remains incomplete. |
| financial_integrity/reports/limitations.rs | Collect unsupported versions, inaccessible evidence and exhausted budgets without suppressing failures. | Unsupported historical format appears explicitly. |

## portability

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| portability/account_manifest.rs | Enumerate stable account identities and historical metadata versions with explicit coverage. | Rename preserves identity in export. |
| portability/history_manifest.rs | Record ordered history segments, commitment versions and trusted references; delegate verification to Core. | Missing segment prevents complete export claim. |
| portability/evidence_manifest.rs | Enumerate evidence references with disclosure authorization and provenance; mark redactions and omissions. | Redacted required evidence prevents full verification. |
| portability/export_completeness.rs | Compare exported identity coverage against authorized snapshot inventory; distinguish partial export from complete. | Interrupted export is partial. |

## queries

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| queries/query_plan.rs | Normalize authorized filters, select adapter access path and bind stable ordering and snapshot; charge shared budget. | Optimization cannot remove scope predicate. |
| queries/filters/currency.rs | Resolve denomination identity and basis; filter exact bindings without converting amounts. | USD and EUR remain distinct. |
| queries/filters/dimension.rs | Resolve versioned dimension references and explicit any/all semantics; deduplicate record identities. | Two matching tags do not duplicate movement. |
| queries/pagination/snapshot_binding.rs | Bind continuation to snapshot, query fingerprint, scope and ordering; reauthorize on resume. | Token from another query rejected. |
| queries/streaming/batch.rs | Emit ordered nonoverlapping records and cursor only after successful batch assembly; disclose terminal completeness. | Retry of batch does not advance cursor twice. |

## reconciliation

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| reconciliation/session.rs | Bind session identity to scope, evidence versions and policy; use revision checks for updates. | Concurrent stale update rejected. |
| reconciliation/sessions/initiation.rs | Authorize both evidence sources, resolve relationship version and pin compatible snapshots before creating session. | Mismatched currency basis prevents initiation. |
| reconciliation/sessions/history.rs | Read immutable session revisions in stable order with authorization and completeness markers. | Earlier unresolved variance remains visible after resolution. |
| reconciliation/matching/candidate.rs | Index eligible records by policy-approved keys; preserve all equal candidates rather than selecting arbitrarily. | Two equal candidates produce ambiguity. |
| reconciliation/matching/unmatched.rs | Subtract verified matched identities from complete eligible sets; mark unknown coverage separately. | Missing source page cannot certify unmatched population. |

## snapshots

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| snapshots/descriptor.rs | Represent authoritative snapshot identity, coverage, effective and recorded cutoffs and source revision. | Different recorded cutoff yields distinct descriptor. |
| snapshots/reader.rs | Resolve adapter snapshot under authorized scope; reject unavailable historical version rather than substitute latest. | Expired snapshot yields explicit unavailable result. |
| snapshots/reconciliation_snapshot.rs | Bind both evidence snapshots and relationship policy; require compatible scope and financial basis. | Different cutoffs cannot certify exact reconciliation. |
| snapshots/projection_snapshot.rs | Bind projection generation to source watermark and coverage; expose stale status. | Rebuilt projection cannot reuse old generation identity. |



# Service integration refinement

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed design only. Use authoritative Money, trusted scope, typed errors and shared budgets; Core retains financial validation.

## account_reference

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| account_reference/classification.rs | Resolve classification by stable account ID and effective model revision; preserve unknown classification rather than infer from name. | Renaming account does not change classification. |
| account_reference/effective_assignment.rs | Select assignments valid at effective cutoff and visible at recorded cutoff; reject overlapping incompatible assignments. | Backdated assignment recorded later is excluded from earlier knowledge view. |
| account_reference/normal_balance.rs | Read normal side from authoritative account model; expose missing or conflicting convention; never infer from current balance. | Overdrawn debit-normal account retains debit convention. |
| account_reference/hierarchy_reference.rs | Resolve parent links within scoped model revision; detect cycles and missing ancestors before grouping. | Cycle blocks complete hierarchy result. |

## distributed_verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| distributed_verification/authority_reference.rs | Resolve trusted authority and epoch for participant Book; reject stale fencing evidence. | Receipt from superseded authority cannot prove current finality. |
| distributed_verification/history_comparison.rs | Compare compatible checkpoints and ordered identities through Core verification; distinguish divergence from missing coverage. | Equal totals with different commitments do not prove equivalence. |
| distributed_verification/replica_divergence.rs | Identify first evidenced divergent boundary; retain both histories and refer resolution to synchronization authority. | Divergence never triggers destructive overwrite. |

## financial_integrity

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_integrity/checks/account_balance.rs | Retrieve opening and movements from same snapshot; invoke Core balance integrity and compare projection separately. | Equal projection with missing movements cannot pass completeness. |
| financial_integrity/checks/journal_structure.rs | Stream complete journal groups to Core validator; preserve exact line multiplicity and report unsupported versions. | Repeated identical line remains distinct in validation input. |
| financial_integrity/checks/history_continuity.rs | Supply ordered records and trusted checkpoint to Core verifier; retain gaps and unknown commitment versions. | Missing middle record fails or is incomplete. |
| financial_integrity/checks/period_integrity.rs | Read historical period evidence bound to posting and delegate applicable constraint verification; do not apply current closure retroactively. | Valid historical posting remains valid after later closure. |
| financial_integrity/checks/trial_balance.rs | Collect complete account rows by denomination and invoke Core conservation checks; distinguish equality from full correctness. | Equal totals with missing account coverage are incomplete. |

## ledger_views

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| ledger_views/general_ledger_view.rs | Compose authorized ledger rows and opening balance from same snapshot; preserve source IDs and completeness. | Different snapshot opening balance rejected. |
| ledger_views/currency_view.rs | Partition exact values by denomination and basis; display conversion only with authoritative evidence. | Mixed USD and EUR never become one unqualified total. |
| ledger_views/dimension_view.rs | Apply versioned dimension filters and deduplicate movement IDs within each requested aggregate. | Multiple matching tags do not inflate totals. |
| ledger_views/trial_balance_view.rs | Consume trial balance service result without recomputation; preserve scope, cutoff and completeness. | Incomplete upstream result remains incomplete in view. |

## lifecycle

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| lifecycle/transitions/create_draft.rs | Authorize creation and persist unique document identity and initial revision atomically; retry by request identity. | Repeated identical request creates one draft. |
| lifecycle/transitions/submit.rs | Bind submitted content revision and applicable lifecycle policy; compare expected state in atomic adapter transition. | Concurrent edit invalidates submission. |
| lifecycle/transitions/return_for_revision.rs | Authorize return under policy, record reason and new state revision, invalidate approvals tied to superseded content. | Old approval cannot authorize revised document. |
| lifecycle/transitions/archive.rs | Check policy and expected revision; preserve journal links and immutable history; archive metadata only. | Archived posted document retains financial receipt. |

## resource_management

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| resource_management/budget.rs | Allocate shared parent budget across nested operations with checked accounting; fail closed on exhaustion. | Two children cannot each spend entire parent budget. |
| resource_management/streaming_budget.rs | Charge bytes and records before emitting batch; return last safe cursor on exhaustion. | Resume does not skip un-emitted batch. |
| resource_management/verification_budget.rs | Charge verification work per record and delegated check; preserve incomplete status on exhaustion. | Partial successful checks cannot certify full history. |

## security_context

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| security_context/authorised_scope.rs | Intersect trusted grant scope with requested Book and operation; deny absent or expired evidence. | Caller cannot widen scope by supplying another Book ID. |
| security_context/export_scope.rs | Authorize export purpose and field disclosure separately from ordinary read; mark redacted required evidence. | Read permission alone does not authorize export. |
| security_context/evidence_binding.rs | Bind verified authorization evidence to operation fingerprint, scope and revision; revalidate at resume. | Modified request cannot reuse prior approval evidence. |

## subsidiary_ledgers

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| subsidiary_ledgers/balances.rs | Aggregate exact eligible movements by subsidiary identity and denomination at pinned cutoff; delegate integrity checks to Core. | Missing page produces incomplete balance, not zero. |
| subsidiary_ledgers/reader.rs | Read authorized source records in stable identity order with snapshot-bound continuation; reject changed snapshot on resume. | Concurrent insertion does not duplicate records in pinned read. |
| subsidiary_ledgers/verification/relationship.rs | Check relationship version, control account identity and subsidiary source against authorized model. | Expired relationship cannot certify current reconciliation. |
| subsidiary_ledgers/verification/scope.rs | Compare Book, basis, currency and both temporal cutoffs before comparison. | Cross-Book evidence rejected even if totals agree. |


# Verification and historical consistency refinement

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed design only. Use authoritative Money, trusted scope, typed errors and shared budgets; Core retains financial validation.

## diagnostics

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| diagnostics/completeness_diagnostics.rs | Report missing coverage category and safe continuation reference without exposing restricted identities. | Incomplete result remains distinguishable from empty result. |
| diagnostics/error_codes.rs | Map typed upstream failures to stable service codes while retaining retryability and redacted cause. | Unknown upstream error never maps to success. |
| diagnostics/integrity_diagnostics.rs | Expose severity and authorized finding references without averaging away critical failures. | One critical failure prevents overall pass. |

## financial_integrity

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_integrity/check_catalogue.rs | Resolve required check IDs from versioned policy; reject unknown mandatory checks rather than silently omit them. | Unknown mandatory check prevents complete certification. |
| financial_integrity/checks/correction_integrity.rs | Resolve original and correcting records at the same snapshot; delegate reversal validation to Core and preserve multiplicity. | Duplicate reversal line is not silently collapsed. |
| financial_integrity/checks/record_completeness.rs | Compare observed record identities with trusted coverage evidence; distinguish missing evidence from proven absence. | Balanced totals with missing records cannot pass. |
| financial_integrity/execution/incremental.rs | Reuse prior findings only when snapshot ancestry and affected ranges are proven; invalidate on backdated changes. | Backdated posting triggers recheck of affected range. |

## lifecycle

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| lifecycle/verification/actor.rs | Resolve trusted actor evidence for operation and document revision; reject caller assertions alone. | Supplied actor name cannot authorize approval. |
| lifecycle/verification/posting.rs | Check committed receipt identity, Book and document revision against authoritative adapter evidence. | Receipt for another revision cannot mark document posted. |
| lifecycle/verification/revision.rs | Compare expected content and state revisions with current authoritative state inside transition boundary. | Concurrent edit prevents stale approval. |
| lifecycle/history/reader.rs | Stream immutable transition events by stable order and pinned revision; expose gaps. | Missing intermediate event prevents complete history. |

## portability

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| portability/relationship_manifest.rs | Enumerate scoped relationship identities and versions with completeness evidence; preserve historical links. | Export omitting required relationship is incomplete. |
| portability/snapshot_manifest.rs | Bind exported records to snapshot, scope, temporal bounds and format version. | Mixed snapshot export fails verification. |
| portability/verification_report.rs | Report Core verification outcomes and manifest coverage separately; preserve unsupported format status. | Unsupported commitment version cannot pass. |

## reconciliation

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| reconciliation/discrepancies/duplicate_record.rs | Group by authoritative source identity; distinguish identical retry from conflicting payload without deleting either observation. | Conflicting same-ID records produce a finding. |
| reconciliation/discrepancies/missing_record.rs | Compare complete scoped identity sets; mark absence provisional when either source lacks coverage. | Missing page cannot prove missing transaction. |
| reconciliation/verification/matching.rs | Verify each match references eligible records and allocation totals do not exceed available exact amounts. | One receipt cannot be allocated twice beyond its amount. |
| reconciliation/verification/result.rs | Bind variance and match findings to snapshot, policy and coverage; refuse exact status if any required evidence is missing. | Zero variance with incomplete evidence is incomplete. |

## recovery_verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| recovery_verification/checkpoint_comparison.rs | Compare trusted source and restored checkpoints through Core verifier using compatible versions. | Equal totals with different commitments do not prove recovery. |
| recovery_verification/restored_documents.rs | Compare restored document identities, revisions and receipt references with trusted manifest. | Missing posted receipt link prevents certification. |
| recovery_verification/restored_relationships.rs | Verify restored relationship identities and versions against source evidence. | Missing historical control relationship is reported. |
| recovery_verification/source_comparison.rs | Compare source and restored coverage, identities and commitments; expose unavailable source evidence. | Unavailable source cannot yield verified equivalence. |

## temporal

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| temporal/bitemporal/as_effective_at.rs | Select records effective at requested cutoff and visible at recorded cutoff; retain corrections as distinct events. | Later-recorded backdating is excluded from earlier knowledge view. |
| temporal/historical_currency.rs | Resolve denomination and conversion evidence applicable to historical record; never substitute current exchange rate. | Historical balance unchanged by current FX movement. |
| temporal/historical_policy.rs | Resolve policy version bound to historical effects; report unavailable policy as incomplete. | Current policy cannot retroactively replace historical evidence. |
| temporal/verification/historical_completeness.rs | Check coverage for both temporal axes and required opening boundary. | Missing opening history prevents complete position. |

## transaction_trace

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| transaction_trace/correction_links.rs | Traverse authoritative correction references with visited identities; preserve direction and detect cycles. | Cyclic links produce finding without infinite traversal. |
| transaction_trace/approval_references.rs | Resolve approval evidence bound to document revision and scope; redact unauthorized fields. | Approval of superseded content is not presented as current. |
| transaction_trace/settlement_links.rs | Resolve settlement references and exact allocation evidence without inventing payment status. | Partial settlement remains partial. |
| transaction_trace/trace_reader.rs | Traverse authorized graph with snapshot-bound cursor and shared budget; distinguish inaccessible edges from absent edges. | Budget exhaustion returns incomplete trace. |


# Execution and evidence consistency refinement

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed design only. Use authoritative Money, trusted scope, typed errors and shared budgets; Core retains financial validation.

## compatibility

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| compatibility/legacy_name_resolution.rs | Resolve names only through explicit scoped lookup and reject ambiguity. | Two matching account names do not select arbitrary first result. |
| compatibility/legacy_responses.rs | Map typed outcomes to legacy response only when semantics remain intact. | Incomplete result cannot become legacy success with zero balance. |
| compatibility/migration_requirements.rs | Inventory legacy callers and require parity evidence before removing adapters. | Unmigrated caller blocks removal of its compatibility surface. |

## financial_evidence

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_evidence/transaction_binding.rs | Bind evidence to Book, immutable transaction identity and revision or receipt. | Evidence from another revision fails binding. |
| financial_evidence/account_binding.rs | Bind account identity and historical classification version rather than display name. | Renaming account preserves evidence association. |
| financial_evidence/snapshot_binding.rs | Record snapshot identity and coverage boundary with each derived assertion. | Evidence from a newer snapshot cannot certify an older query. |
| financial_evidence/integrity_binding.rs | Associate evidence with Core verification result and algorithm version without recomputing a competing hash. | Unsupported algorithm yields unverifiable evidence. |

## financial_integrity

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_integrity/engine.rs | Execute required checks against one pinned snapshot; combine outcomes without masking failed or unavailable checks. | One unavailable mandatory check prevents verified status. |
| financial_integrity/execution/batch.rs | Partition snapshot records by stable key ranges and merge check findings by deterministic identity. | Overlapping retry batches yield one finding per identity. |
| financial_integrity/execution/progress.rs | Track completed ranges separately from attempted ranges and bind checkpoint to check version. | A failed range cannot advance verified coverage. |
| financial_integrity/execution/cancellation.rs | Stop at safe checkpoint boundaries and return partial coverage without certification. | Cancellation halfway through leaves remaining ranges unverified. |
| financial_integrity/findings/severity.rs | Resolve severity from versioned policy without changing underlying check outcome. | Downgrading severity cannot convert failure into success. |

## lifecycle

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| lifecycle/lifecycle_policy.rs | Resolve versioned allowed transitions and evidence requirements for document type and Book. | Policy change does not silently authorize an old request. |
| lifecycle/lifecycle_version.rs | Bind state revision and policy revision independently to transition evidence. | Matching state revision with stale policy requires reevaluation. |
| lifecycle/actor_evidence.rs | Consume authenticated actor and delegated authority references from trusted context. | Caller-supplied actor name alone cannot authorize transition. |
| lifecycle/verification/allowed_transition.rs | Evaluate source state, target state, policy and receipt requirements without mutating state. | Approved to posted without authoritative receipt is rejected. |

## performance

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| performance/query_cost.rs | Estimate work from available cardinality and requested operations without treating estimates as hard limits. | Underestimate triggers runtime budget handling rather than truncated success. |
| performance/batch_lookup.rs | Deduplicate lookup keys within scope and preserve original result associations. | Same identifier in two Books never shares cached result. |
| performance/result_streaming.rs | Emit snapshot-bound ordered chunks with explicit terminal completeness marker. | Interrupted stream cannot be interpreted as complete report. |

## reconciliation

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| reconciliation/discrepancies/classification_mismatch.rs | Compare historical classification identifiers under the same effective date and mapping version. | Renamed account with unchanged identity is not a mismatch. |
| reconciliation/discrepancies/scope_mismatch.rs | Compare Book and account scope before monetary matching; quarantine incompatible evidence. | Equal amounts in different Books cannot reconcile. |
| reconciliation/completeness.rs | Compare observed source coverage against required partitions and declared snapshot boundaries. | Missing zero-value partition still prevents completeness. |
| reconciliation/consistency.rs | Recompute exact totals from accepted match allocations and compare to source totals per currency. | Repeated allocation of one line is rejected. |

## security_context

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| security_context/query_scope.rs | Intersect requested query scope with authoritative permitted scope before store access. | Unauthorized account cannot leak through aggregate totals. |
| security_context/privileged_access_reference.rs | Require trusted purpose-bound privileged authorization reference and audit correlation. | Expired elevation cannot authorize resumed export. |
| security_context/verification.rs | Validate context provenance, scope and freshness at operation boundary. | Revoked authorization blocks subsequent page retrieval. |

## temporal

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| temporal/effective_time.rs | Represent economic effective boundary independently of ingestion timestamp. | Backdated posting is included only when effective and recorded cutoffs permit. |
| temporal/recorded_time.rs | Use authoritative commit ordering for visibility; do not substitute device clock. | Clock rollback cannot reorder committed history. |
| temporal/bitemporal/comparison.rs | Compare two explicit effective and recorded cutoff pairs using stable movement identities. | Late posting appears as a difference rather than rewriting prior view. |
| temporal/verification/temporal_scope.rs | Validate cutoff semantics and snapshot availability before reconstruction. | Unavailable historical snapshot yields incomplete not empty result. |


# Reporting, provenance and historical query refinement

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285; archived inventory, proposed contracts only. All paths inherit exact Money, trusted scope, typed failures and resource budgets. No new Core authority.

## financial_evidence

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_evidence/provenance.rs | Track source authority, revision and derivation links; reject cycles in derivation graph. | Self-referential evidence fails validation. |
| financial_evidence/verification.rs | Delegate cryptographic ledger checks to Core and validate scope and coverage separately. | Valid hash for wrong book fails scope check. |
| financial_evidence/evidence_reference.rs | Bind evidence reference to type, book and immutable version. | Reference cannot resolve to different revision silently. |
| financial_evidence/evidence_type.rs | Use versioned type identifiers; preserve unknown types without granting verification. | Unknown evidence cannot satisfy mandatory proof. |

## financial_integrity

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_integrity/reports/report.rs | Bind findings and mandatory check coverage to one snapshot; derive status from worst unresolved mandatory outcome. | One skipped mandatory check prevents verified status. |
| financial_integrity/reports/historical_report.rs | Retain original policy and snapshot identifiers; distinguish historical report from rerun. | Policy change does not alter archived report. |
| financial_integrity/reports/reader.rs | Authorize report scope before loading findings and paginate by immutable finding key. | Cross-book report reference denied. |
| financial_integrity/findings/classification.rs | Map typed check failures using versioned severity policy without changing underlying facts. | Unknown failure remains unclassified and visible. |
| financial_integrity/findings/affected_records.rs | Deduplicate by scoped record identity while retaining every finding association. | Two findings on one entry retain both associations. |

## history

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| history/entry_history.rs | Read immutable entry revisions and correction links without replacing original entry. | Reversal retains original and reversal records. |
| history/transaction_history.rs | Group by authoritative transaction reference and preserve unresolved links. | Missing linked journal yields incomplete history. |
| history/lifecycle_history.rs | Order transitions by authoritative revision and expose gaps. | Missing intermediate revision is reported. |
| history/source_history.rs | Resolve historical source revisions without substituting latest source metadata. | Deleted current source does not erase historical reference. |
| history/historical_metadata.rs | Select metadata effective at requested cutoff and recorded by snapshot. | Late metadata update does not leak into earlier recorded view. |
| history/pagination.rs | Bind continuation to snapshot, filters and unique ordering key. | Concurrent append cannot duplicate prior page. |

## lifecycle

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| lifecycle/history/event.rs | Record transition identity, previous and next revisions and authenticated actor evidence. | Retry of same committed transition does not add event. |
| lifecycle/history/evidence.rs | Bind approval and receipt references to exact document revision. | Approval of revision one cannot authorize revision two. |
| lifecycle/transition_result.rs | Distinguish committed, rejected and uncertain outcomes; require authoritative lookup for uncertainty. | Timeout after commit is not reported as rejection. |
| lifecycle/transition_context.rs | Resolve actor, policy version and expected revision from trusted authorities. | Revoked authorization prevents transition. |

## queries

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| queries/consistency.rs | Require requested consistency level from adapter and expose unsupported guarantees. | Replica unable to supply requested snapshot returns typed failure. |
| queries/completeness.rs | Track source coverage and truncation independently of result count. | Empty partial result cannot certify zero activity. |
| queries/aggregation/account_totals.rs | Aggregate exact Money by scoped account and currency, deduplicating movement identities. | Duplicate join row does not double balance. |
| queries/aggregation/dimension_totals.rs | Apply declared dimension allocation semantics and reconcile allocated totals. | Multi-valued tags cannot silently multiply financial totals. |
| queries/aggregation/temporal_totals.rs | Use half-open effective-time buckets with fixed recorded snapshot. | Boundary movement belongs to exactly one bucket. |
| queries/streaming/continuation.rs | Bind cursor to authorization scope, snapshot and last committed output key. | Resume after revocation fails without exposing next record. |

## reconciliation

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| reconciliation/result.rs | Return exact matched and unmatched totals by currency with coverage status separately. | Zero variance with missing source is incomplete. |
| reconciliation/evidence.rs | Bind each match to source record revisions and allocation identifiers. | Changed source revision invalidates evidence reuse. |
| reconciliation/context.rs | Resolve book, snapshot and tolerance policy from trusted context before matching. | Caller supplied tolerance cannot override policy. |
| reconciliation/verification/evidence.rs | Re-read referenced evidence at pinned revision and verify allocation conservation. | Allocation exceeding source amount fails. |
| reconciliation/reconciliation_reference.rs | Use opaque scoped session reference distinct from source transaction identifiers. | Same local ID in two books never aliases. |


# Account, balance and distributed consistency refinement

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285; archived inventory, proposed contracts only. All paths inherit exact Money, trusted scope, typed failures and resource budgets. No new Core authority.

## account_resolution

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| account_resolution/candidates.rs | Collect candidates by immutable scoped identity and retain matching rule provenance. | Two aliases of one account produce one candidate. |
| account_resolution/ambiguity.rs | Return all eligible conflicting identities without choosing by display name. | Two equally eligible accounts require explicit resolution. |
| account_resolution/historical_resolution.rs | Resolve mapping effective at requested date and visible at recorded cutoff. | Later mapping does not alter historical resolution. |
| account_resolution/lookup/paginated.rs | Scan stable cursor pages until exhaustion or explicit budget failure. | Eligible account on page three is not missed. |

## balances

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| balances/balance_basis.rs | Declare normal side, currency, effective interval and recorded cutoff before aggregation. | Credit-normal liability increases on credit movement. |
| balances/snapshot_binding.rs | Require opening balance and movements to share compatible snapshot lineage. | Opening from unrelated snapshot rejected. |
| balances/verification.rs | Reconstruct closing balance independently and compare exact values and coverage. | Equal totals with missing movement remain unverified. |

## control_accounts

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| control_accounts/relationship.rs | Resolve effective control-to-subsidiary mapping and reject overlapping exclusive assignments. | One subsidiary mapped twice cannot be double counted. |
| control_accounts/variance.rs | Compute actual minus expected per currency and distinguish exact equality from policy tolerance. | Nonzero tolerated variance is not exact equality. |
| control_accounts/reconciliation_result.rs | Carry both balances, variance, policy and coverage in typed result. | Missing subsidiary data prevents reconciled status. |
| control_accounts/errors/write_off_reference.rs | Link to authoritative correction receipt without creating financial posting. | Uncommitted write-off reference cannot close discrepancy. |

## distributed_verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| distributed_verification/replica_reference.rs | Bind replica identity to authoritative book and topology epoch. | Reused replica identifier in new epoch is distinct. |
| distributed_verification/partition_reference.rs | Identify partition coverage and epoch without inferring global completeness. | Unavailable partition prevents global certification. |
| distributed_verification/cross_ledger/transaction_reference.rs | Correlate participant receipts by authoritative transaction reference and retain missing participants. | One committed participant does not establish global finality. |

## journal_read

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| journal_read/journal_detail.rs | Read header and lines at same snapshot and preserve line order and multiplicity. | Missing line produces incomplete detail. |
| journal_read/journal_summary.rs | Derive debit and credit totals from complete exact lines grouped by currency. | Duplicate join row does not inflate totals. |
| journal_read/readers/by_source.rs | Resolve scoped source reference and enumerate all linked journal entries. | Same source identifier in another book excluded. |
| journal_read/completeness.rs | Compare observed coverage against authoritative manifest or adapter guarantee. | Empty page without exhaustion proof remains incomplete. |

## offline_verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| offline_verification/local_scope.rs | Identify local authoritative book versus disconnected replica and expose verification boundary. | Replica verification cannot claim remote completeness. |
| offline_verification/local_history.rs | Verify local history through Core and record local snapshot coverage. | Missing remote history remains unknown. |
| offline_verification/unsynchronised_history.rs | Separate committed local history from pending synchronization observations. | Pending remote acknowledgement does not erase local commitment. |
| offline_verification/verification_report.rs | Bind report to local snapshot and synchronization knowledge without claiming global finality. | Disconnected replica reports local-only status. |

## principles

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| principles/accounting_equation.rs | Compute assets minus liabilities minus equity using exact Money per currency and declared classifications. | Mixed currencies cannot yield a single residual. |
| principles/account_rules.rs | Read versioned normal-side guidance without granting posting permission. | Reference rule cannot override Core rejection. |
| principles/templates/version.rs | Bind template identity to immutable version and effective interval. | Edited template leaves prior suggestions reproducible. |
| principles/templates/validation.rs | Check reference structure and delegate financial line validation to Core. | Unbalanced template cannot be presented as validated. |

## projections

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| projections/completeness.rs | Track covered source range and explicit gaps independently of watermark. | High watermark with earlier gap remains incomplete. |
| projections/lag.rs | Report sequence distance separately from record count unless contiguous semantics proven. | Sparse sequence IDs do not imply missing record count. |
| projections/movement_projection.rs | Apply each authoritative movement identity once and invalidate affected historical ranges on backdating. | Replay does not change totals. |
| projections/verification.rs | Compare projection with independent authoritative reconstruction at common cutoff. | Stale projection cannot certify current balance. |


# Reader, projection and assurance refinement

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed contracts only; all inherit exact Money, trusted scope, typed failures and resource budgets. No new Core authority.

## account_resolution

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| account_resolution/lookup/by_role.rs | Resolve versioned role within Book and effective date; reject ambiguous active mappings. | Two active mappings return ambiguity, not first match. |
| account_resolution/lookup/by_reference.rs | Resolve stable identifier with scoped historical revision; never fall back to name. | Renamed account retains identity. |
| account_resolution/inactive_account.rs | Distinguish historical read eligibility from new posting eligibility using authoritative status. | Closed account remains readable but not eligible for new intent. |
| account_resolution/missing_account.rs | Return typed missing or inaccessible result without leaking cross-scope existence. | Foreign Book identifier reveals no metadata. |

## compatibility

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| compatibility/legacy_control_accounts.rs | Translate legacy request into scoped exact reconciliation; reject ambiguous tolerance semantics. | Float tolerance cannot silently become exact Money. |
| compatibility/legacy_integrity.rs | Translate legacy checks without promoting caller assertions to verified evidence. | Caller success flag cannot certify integrity. |
| compatibility/verification.rs | Compare legacy and current outputs against canonical evidence and typed status mapping. | Legacy boolean cannot hide incomplete verification. |

## control_accounts

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| control_accounts/reports/builder.rs | Join control and subsidiary evidence at identical snapshot and currency; preserve incomplete status. | Missing subsidiary prevents certified agreement. |
| control_accounts/reports/snapshot.rs | Bind report to source revisions, cutoff and relationship version. | Changed relationship cannot silently alter saved report. |
| control_accounts/reports/reader.rs | Authorize retrieval and verify report identity before returning immutable revision. | Foreign scope report denied. |
| control_accounts/verification/balance.rs | Compare exact actual minus expected per currency; report tolerance separately. | Nonzero tolerated variance never marked exact. |

## journal_read

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| journal_read/readers/by_identifier.rs | Fetch scoped journal and complete line set at one snapshot; bind receipt reference. | Missing line prevents complete result. |
| journal_read/readers/by_transaction.rs | Enumerate all linked journals using stable ordering and deduplicate by journal identity. | Repeated link does not duplicate journal. |
| journal_read/readers/by_period.rs | Apply half-open effective interval and recorded cutoff independently. | Backdated later-recorded entry excluded from earlier recorded view. |
| journal_read/verification/structure.rs | Check line identity and ordinal completeness; delegate financial validity to Core. | Duplicate ordinal fails structure even when totals balance. |

## principles

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| principles/templates/reference.rs | Bind template identifier to immutable revision and applicable context. | Old draft resolves original template revision. |
| principles/templates/catalogue.rs | Enumerate applicable templates by policy version and scope without fixed catalogue ceiling. | Unknown policy returns unsupported rather than default template. |
| principles/suggestions/candidate.rs | Attach rationale and source evidence to non-authoritative suggestion. | Candidate cannot authorize posting. |
| principles/validation_response.rs | Map Core outcome losslessly with typed errors and no success fallback. | Indeterminate validation remains indeterminate. |

## projections

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| projections/reader.rs | Read projection only with explicit source watermark and freshness requirement. | Stale projection cannot satisfy current request. |
| projections/consistency.rs | Verify coverage of required source identities rather than subtracting sequence numbers. | Sparse sequence does not imply missing count. |
| projections/account_projection.rs | Aggregate unique committed movements per account and currency; invalidate affected historical ranges. | Replay does not increase balance. |
| projections/version.rs | Bind projection schema and algorithm revision to checkpoint; require rebuild on incompatibility. | Old incompatible checkpoint rejected. |

## recovery_verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| recovery_verification/restored_history.rs | Compare restored identity and commitment coverage against trusted recovery manifest. | Equal totals with omitted offsetting entries fail. |
| recovery_verification/restored_evidence.rs | Resolve evidence references at restored snapshot and verify authoritative digests. | Missing attachment reported separately from ledger validity. |
| recovery_verification/divergence.rs | Classify missing, extra and conflicting records without automatic overwrite. | Conflicting committed identity quarantined for review. |

## verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| verification/journal_verification.rs | Retrieve complete journal evidence and invoke Core validation and commitment verification. | Balanced but altered journal fails commitment check. |
| verification/balance_verification.rs | Reconstruct opening plus signed movements independently of cached balance. | Corrupted cache detected despite valid journals. |
| verification/proof_verification.rs | Delegate cryptographic proof verification to Core or authoritative verifier and preserve unknown algorithms. | Unsupported proof cannot pass. |
| verification/limitations.rs | Record missing evidence, unavailable authority and scope exclusions explicitly. | Partial coverage cannot produce full assurance. |


# Financial reconstruction and correction assurance

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed design contracts only. All paths inherit exact Money, trusted scope, typed failures and resource budgets. No new Core authority.

## balances

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| balances/request.rs | Bind account, currency, effective cutoff and recorded cutoff before reading; reject incompatible scope. | A request for another Book fails before storage access. |
| balances/balance_reader.rs | Fold committed movements from a verified opening checkpoint in stable order using exact Money; return incomplete on missing coverage. | Opening debit 10 plus debit 3 minus credit 2 yields 11; missing page prevents certification. |
| balances/balance_result.rs | Return normal-side signed balance with currency, snapshot and completeness; distinguish zero from unavailable. | An empty verified account returns zero; inaccessible account does not. |

## corrections

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| corrections/correction_reference.rs | Bind correction identity to original and correcting journal references plus correction kind. | Same correction ID with conflicting original fails. |
| corrections/reader.rs | Read correction chain at fixed snapshot without modifying journals; detect missing links. | Missing original yields incomplete evidence. |
| corrections/original_journal.rs | Retrieve original committed journal and immutable receipt regardless of later correction. | Reversed original remains readable subject to authorization. |
| corrections/reversal_journal.rs | Delegate exact reversal verification to Core using original and reversal evidence. | Partial offset cannot be certified as exact reversal. |
| corrections/adjustment_journal.rs | Inspect committed adjustment and accounting-owned reason reference without asserting exact reversal. | Valid adjustment is not mislabeled reversal. |
| corrections/reclassification_journal.rs | Inspect source and destination classification references and Core validation receipt. | Missing destination classification evidence prevents certification. |

## diagnostics

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| diagnostics/severity.rs | Classify missing mandatory evidence as certification-blocking independent of aggregate success. | One critical failure prevents pass despite many successes. |
| diagnostics/error_context.rs | Attach scoped correlation and typed failure without leaking confidential values. | Unauthorized diagnostic consumer sees no financial payload. |
| diagnostics/reconciliation_diagnostics.rs | Report discrepancy category, currency and evidence status without generating correction. | Nonzero variance remains visible even if tolerated. |
| diagnostics/lifecycle_diagnostics.rs | Report transition failure with revision and policy references; redact actor details by authorization. | Stale approval produces conflict rather than generic success. |

## ledger_views

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| ledger_views/account_statement_view.rs | Build statement from verified opening and ordered movements with exact running balances. | Page continuation preserves preceding closing balance. |
| ledger_views/journal_view.rs | Expose committed journal lines in stable order with explicit redaction status. | Redacted line prevents full-journal certification. |
| ledger_views/movement_view.rs | Select movements by immutable line identity and snapshot; preserve repeated equal amounts. | Two separate 5-unit lines total 10. |
| ledger_views/balance_view.rs | Render verified balances by currency and normal side without silently netting currencies. | USD 5 and EUR 5 remain separate. |
| ledger_views/subsidiary_view.rs | Join subsidiary evidence and control relationship at matching historical version. | Current mapping cannot overwrite historical mapping. |
| ledger_views/historical_view.rs | Bind effective and recorded cutoffs independently and expose both in result. | Backdated entry recorded tomorrow excluded from today's recorded cutoff. |

## performance

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| performance/query_planning.rs | Select authorized snapshot-compatible access path without changing result semantics. | Indexed and full scan return identical ordered identities. |
| performance/reusable_snapshot.rs | Reuse only when scope, cutoffs, source version and policy match. | Revoked access prevents cached result reuse. |
| performance/incremental_verification.rs | Invalidate affected checkpoints on backdated changes and reverify dependent ranges. | Backdated movement changes downstream balance certification. |
| performance/memory_efficiency.rs | Stream exact aggregation with bounded working state and explicit spill policy. | Small memory budget produces same exact result or typed exhaustion. |

## resource_management

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| resource_management/query_budget.rs | Charge shared budget for scanned records and nested reads; return explicit continuation or exhaustion. | Parallel workers cannot each spend the full parent budget. |
| resource_management/pagination_budget.rs | Bound page work by policy and preserve stable cursor on exhaustion. | Resumed pages contain neither duplicate nor skipped records. |
| resource_management/evidence_budget.rs | Account for evidence bytes and references before materialization; never silently omit mandatory evidence. | Oversized proof returns incomplete or resumable result. |

## snapshots

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| snapshots/snapshot_reference.rs | Bind opaque snapshot identity to Book, source version and coverage metadata. | Foreign Book snapshot rejected. |
| snapshots/request.rs | Validate requested consistency and scope before acquiring adapter snapshot. | Unsupported consistency returns typed failure. |
| snapshots/balance_snapshot.rs | Store derived exact balances with source watermark and coverage proof, never as posting authority. | Stale checkpoint cannot certify current balance. |
| snapshots/integrity_snapshot.rs | Bind check results to source commitment and check-set version. | Changed check-set invalidates reuse of certification. |
| snapshots/historical_snapshot.rs | Preserve both temporal boundaries and historical reference versions. | Later source edits cannot alter frozen historical view. |
| snapshots/verification.rs | Compare snapshot provenance and independently reconstructed totals before reuse. | Matching totals with mismatched source commitment fail. |

## subsidiary_ledgers

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| subsidiary_ledgers/reference.rs | Resolve immutable subsidiary identity under Book scope and historical version. | Reused display name cannot redirect historical lookup. |
| subsidiary_ledgers/control_relationship.rs | Resolve effective relationship version and reject overlapping ambiguous control assignments. | Two active exclusive mappings yield ambiguity. |
| subsidiary_ledgers/discrepancy.rs | Compare exact subsidiary sum with control balance at identical cutoff and currency. | Control 100 and subsidiary 99.99 yield signed difference 0.01. |
| subsidiary_ledgers/views/account_view.rs | Group authorized movements by immutable subsidiary account identity with stable ordering. | Renamed account retains historical movements. |
| subsidiary_ledgers/views/transaction_view.rs | Preserve each committed line identity while linking transactions; deduplicate only identical references. | Two equal-valued distinct lines both appear. |
| subsidiary_ledgers/views/dimension_view.rs | Group by historical dimension membership and disclose overlapping groups as nonadditive. | A movement in two tags cannot inflate grand total. |

## transaction_trace

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| transaction_trace/request.rs | Validate root identity, direction, scope and traversal budget before graph access. | Foreign Book root denied. |
| transaction_trace/transaction_reference.rs | Bind transaction reference to authoritative namespace and immutable identity. | Identical local IDs in separate Books never collide. |
| transaction_trace/source_reference.rs | Resolve source version and provenance without treating mutable labels as identity. | Updated source retains original version link. |
| transaction_trace/journal_reference.rs | Resolve committed journal and receipt together; distinguish pending reference. | Uncommitted intent cannot be represented as posted journal. |
| transaction_trace/source_documents.rs | Retrieve authorized document metadata and preserve missing or redacted link status. | Restricted attachment content never appears in trace. |
| transaction_trace/related_transactions.rs | Traverse typed edges with visited identity set and explicit truncation status. | Cycle A to B to A terminates without losing edge evidence. |

## trial_balance

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| trial_balance/request.rs | Normalize account selection and cutoffs against one authorized snapshot. | Mixed snapshot requests fail explicitly. |
| trial_balance/result.rs | Expose debit and credit totals separately by currency and report coverage independently of equality. | Equal totals with missing accounts remain incomplete. |
| trial_balance/historical_trial_balance.rs | Resolve account classification at requested historical boundary and fold only visible committed movements. | A later reclassification cannot change an earlier recorded-time report. |
| trial_balance/discrepancy.rs | Compute exact debit minus credit by currency and retain contributing references without inventing adjustments. | Debit 10.01 and credit 10 produce 0.01 discrepancy. |
| trial_balance/snapshot_binding.rs | Require identical snapshot identity for opening balances and movements or verified compatible checkpoint ancestry. | Unrelated checkpoint rejected. |
| trial_balance/verification.rs | Compare independently reconstructed account totals with reported totals and verify coverage. | Offsetting errors in two accounts fail even when grand totals agree. |


# Foundation and ledger reader refinement

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed contracts only; exact Common Money, trusted scope, typed failures and resource budgets apply. No new Core authority.

## account_reference

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| account_reference/mod.rs | Export immutable reference descriptors and scoped readers | No mutation interface exposed |
| account_reference/descriptor.rs | Bind descriptor to account ID, scope and metadata revision | Renamed account retains stable identity |
| account_reference/parent_reference.rs | Traverse historical parent edges with visited set | Cycle yields integrity failure |
| account_reference/control_reference.rs | Resolve effective control relationship from authoritative metadata | Overlapping incompatible relationships flagged |
| account_reference/subsidiary_reference.rs | Validate subsidiary relationship scope and effective interval | Cross Book relationship rejected |
| account_reference/status.rs | Separate historical visibility from current posting eligibility | Closed account remains historically readable |
| account_reference/lookup.rs | Retrieve by stable ID at pinned snapshot | Missing record distinguished from unavailable store |

## account_resolution

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| account_resolution/mod.rs | Expose resolution interfaces without exporting unchecked lookup helpers | Public callers cannot bypass scope checks |
| account_resolution/request.rs | Require purpose or stable reference with effective date and scope | Ambiguous empty selector rejected |
| account_resolution/result.rs | Represent resolved, ambiguous, missing and unavailable distinctly | Two candidates never silently select first |
| account_resolution/purpose.rs | Resolve purpose against versioned configured catalogue | Unknown purpose does not create account |
| account_resolution/purpose_reference.rs | Preserve purpose identifier and mapping revision | Historical mapping survives rename |
| account_resolution/role_reference.rs | Validate role mapping against Book and effective date | Expired mapping rejected for current use |
| account_resolution/resolution_evidence.rs | Record candidate identifiers, mapping revision and decision provenance | Resolution can be reproduced from pinned evidence |
| account_resolution/lookup/mod.rs | Route lookup by explicit selector type without name fallback | Missing ID never resolves similarly named account |
| account_resolution/compatibility/mod.rs | Isolate legacy translation from canonical resolver | Legacy calls still enforce scope |
| account_resolution/compatibility/migration_evidence.rs | Record original selector and verified canonical mapping | Ambiguous migration remains unresolved |
| account_resolution/compatibility/deprecation.rs | Advertise replacement and version policy without silent semantic changes | Deprecated selector returns documented warning |

## context

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| context/mod.rs | Export context construction interfaces without exposing unchecked constructors | Consumer cannot fabricate trusted context |
| context/request.rs | Validate request shape before acquiring storage resources | Malformed range triggers no store access |
| context/organisation_context.rs | Resolve organisation membership from trusted scope evidence | Foreign organisation request denied |
| context/caller_context.rs | Bind caller identity to authenticated evidence rather than request fields | Spoofed actor rejected |
| context/currency_context.rs | Resolve historical Book currency and applicable precision from authoritative metadata | Currency mismatch returns typed error |
| context/policy_context.rs | Pin policy revision and revalidate before privileged continuation | Revoked permission blocks resume |
| context/consistency_context.rs | Acquire snapshot token once and propagate to all readers | Concurrent posting cannot change a pinned result |
| context/evidence_context.rs | Bind evidence references to scope and snapshot before use | Foreign snapshot evidence rejected |

## foundation

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| foundation/mod.rs | Expose only stable service contracts; keep adapter internals private | External consumer cannot import adapter internals |
| foundation/types.rs | Use distinct typed identifiers and Common Money without implicit conversions | Account identifier cannot substitute for Book identifier |
| foundation/scope.rs | Bind every operation to authenticated Book and organisation scope | Reject same account ID from another Book |
| foundation/versions.rs | Resolve supported contract versions before decoding payloads | Unknown major version returns unsupported |
| foundation/capabilities.rs | Intersect requested capabilities with adapter advertised capabilities | Missing snapshot support prevents consistent read certification |
| foundation/consistency.rs | Carry explicit snapshot and completeness state through aggregation | Mixed snapshots cannot produce verified total |
| foundation/contracts.rs | Require typed success, incomplete and failure outcomes at boundaries | Timeout never becomes empty success |

## journal_read

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| journal_read/request.rs | Validate journal selector, range and requested evidence level | Invalid selector rejected before store read |
| journal_read/descriptor.rs | Bind journal metadata to immutable identity and revision | Metadata rename does not change journal identity |
| journal_read/pagination.rs | Use stable composite cursor bound to filters and snapshot | Changed filters invalidate cursor |
| journal_read/streaming.rs | Preserve line ordering and explicit completion across pages | Cancellation yields incomplete status |

## ledger_read

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| ledger_read/mod.rs | Expose scoped read contracts only | No posting or balance mutation API exported |
| ledger_read/request.rs | Validate account filters and temporal bounds before snapshot acquisition | Inverted interval rejected |
| ledger_read/reader.rs | Read committed movements through adapter with consistent snapshot | Uncommitted draft excluded |
| ledger_read/account_ledger.rs | Filter by stable account identity and currency then accumulate exact signed movements | Rename does not split ledger |
| ledger_read/general_ledger.rs | Merge account streams by deterministic ordering preserving line multiplicity | Equal amounts on distinct lines both retained |
| ledger_read/ledger_entry.rs | Carry original entry and line identity with receipt reference | Missing receipt marked unverified |
| ledger_read/opening_position.rs | Aggregate eligible movements strictly before lower effective bound at recorded cutoff | Movement exactly at bound excluded |
| ledger_read/closing_position.rs | Combine opening and interval movements using exact Money by currency | Independent full scan agrees |
| ledger_read/movements.rs | Enumerate committed lines in stable order without deduplication by amount | Identical amounts with distinct IDs both counted |
| ledger_read/running_position.rs | Apply signed movement once per line using pinned opening position | Page boundaries do not reset balance |
| ledger_read/filters.rs | Separate effective and recorded predicates and apply before aggregation | Late recorded backdated entry excluded by earlier cutoff |
| ledger_read/streaming.rs | Emit bounded pages with snapshot-bound continuation and explicit terminal status | Interrupted stream cannot claim completeness |
| ledger_read/historical_reader.rs | Resolve historical metadata and committed entries at requested cutoffs | Current classification cannot replace historical classification |
| ledger_read/consistency.rs | Check scope, snapshot and coverage across all input streams | Missing partition yields incomplete result |


# Control and diagnostic assurance refinement

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed contracts only; exact Common Money, trusted scope, typed failures and resource budgets apply. Core authority unchanged.

## control_accounts

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| control_accounts/classifications/catalogue.rs | Resolve versioned catalogue at snapshot; reject duplicate codes | Two definitions of same code fail |
| control_accounts/classifications/control_type.rs | Resolve control type by stable identifier not label | Renamed type retains identity |
| control_accounts/classifications/error_type.rs | Map observed discrepancy to versioned error code; preserve unknown | Unknown code is not silently mapped to zero |
| control_accounts/classifications/severity.rs | Evaluate severity policy independently of monetary tolerance | Missing evidence remains severe even at zero variance |
| control_accounts/control_balance.rs | Fold committed movements by currency and normal side | Debit 12 credit 5 yields debit 7 |
| control_accounts/descriptor.rs | Bind descriptor to account and catalogue revision | Cross-book descriptor rejected |
| control_accounts/errors/assignment.rs | Assign finding to authorized actor using revision compare-and-set | Concurrent reassignment returns conflict |
| control_accounts/errors/history.rs | Read append-only finding transitions in stable order | Reopened finding retains prior resolution |
| control_accounts/errors/reader.rs | Filter findings within authorized snapshot | Other-book finding never returned |
| control_accounts/errors/record.rs | Record immutable observed and expected amounts with source references | Missing expected amount remains unknown |
| control_accounts/errors/registration.rs | Deduplicate registration by scope and evidence identity | Retry returns original finding |
| control_accounts/reference.rs | Resolve control reference at effective and recorded cutoffs | Retired control resolves historically |
| control_accounts/reports/report.rs | Group discrepancies by currency and status with coverage | Incomplete group cannot certify reconciliation |
| control_accounts/subsidiary_balance.rs | Fold distinct subsidiary movements under historical relationship | Repeated movement counted once |
| control_accounts/verification/evidence.rs | Bind both balance sources to same snapshot | Mismatched watermark fails |
| control_accounts/verification/relationship.rs | Check relationship validity at movement effective time | Expired assignment rejected |
| control_accounts/verification/result.rs | Return exact match, tolerated, mismatch or incomplete distinctly | Nonzero tolerated variance never exact match |

## financial_diagnostics

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_diagnostics/affected_scope.rs | Intersect finding scope with authorized book partitions | Unauthorized partition omitted without leaking count |
| financial_diagnostics/classification.rs | Classify by violated invariant and evidence completeness | Unknown invariant remains unclassified |
| financial_diagnostics/detection/balance_discrepancies.rs | Compare independently reconstructed balances per currency | Offsetting currency errors remain separate |
| financial_diagnostics/detection/orphaned_records.rs | Resolve references against same snapshot; distinguish inaccessible from absent | Denied lookup not classified as orphan |
| financial_diagnostics/detection/stale_projections.rs | Compare source coverage and projection watermark without assuming contiguous sequence | Sparse sequence does not imply missing count |
| financial_diagnostics/diagnostic_request.rs | Validate requested checks and scope before execution | Empty scope rejected |
| financial_diagnostics/diagnostic_result.rs | Aggregate findings with explicit skipped and failed checks | Skipped mandatory check prevents clean result |
| financial_diagnostics/evidence.rs | Bind evidence to finding and source version | Changed source invalidates evidence reuse |
| financial_diagnostics/explanation/contributing_records.rs | Trace contributing record identities with deduplication | Shared source appears once |
| financial_diagnostics/explanation/discrepancy_explanation.rs | Compute exact residual after attributed contributions | Unexplained remainder stays explicit |
| financial_diagnostics/explanation/financial_context.rs | Resolve historical currency and classification context | Current classification cannot overwrite historical context |
| financial_diagnostics/explanation/remediation_reference.rs | Link authorized remediation workflow without executing posting | Diagnostic cannot mutate journal |
| financial_diagnostics/finding.rs | Derive stable finding identity from scope invariant and evidence | Same observation deduplicates |
| financial_diagnostics/verification.rs | Recheck finding against independent evidence at new snapshot | Resolved finding retains original evidence |

## financial_integrity

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_integrity/check_reference.rs | Resolve check identifier and implementation version | Unknown version yields unsupported |
| financial_integrity/check_scope.rs | Intersect requested and authorized scope and declare coverage | Partial scope cannot certify whole book |
| financial_integrity/checks/reference_integrity.rs | Verify referenced identities and revisions at snapshot | Missing target flagged separately from denied target |
| financial_integrity/checks/scope_integrity.rs | Verify every evidence record belongs to trusted scope | Foreign book record fails |
| financial_integrity/completeness.rs | Compare required check set to completed check set | Missing mandatory check yields incomplete |
| financial_integrity/context.rs | Bind policy snapshot and trusted actor to verification run | Policy revision mismatch prevents resume |
| financial_integrity/evidence.rs | Retain source references and Core verification outcomes | Unverified digest not accepted as proof |
| financial_integrity/findings/evidence.rs | Bind finding to exact observed record revisions | Later mutation cannot replace evidence |
| financial_integrity/findings/finding.rs | Record invariant violation and typed outcome | Indeterminate check not reported as pass |
| financial_integrity/findings/remediation_reference.rs | Resolve remediation reference through owning workflow | No direct journal mutation |
| financial_integrity/request.rs | Validate requested checks against versioned registry | Unsupported check reported explicitly |
| financial_integrity/result.rs | Combine check outcomes with failure and incompleteness precedence | One failed mandatory check prevents pass |

## verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| verification/account_verification.rs | Resolve account identity and historical scope then verify movements | Ambiguous account cannot pass |
| verification/assurance_level.rs | Derive assurance from completed evidence requirements not caller label | Missing independent evidence lowers assurance |
| verification/evidence_reader.rs | Read evidence under snapshot and authorization | Revoked access blocks resumed read |
| verification/portable_verification.rs | Verify manifest coverage and Core commitments without importing | Missing manifest member fails |
| verification/reconciliation_verification.rs | Recompute both sides independently per currency | Equal aggregate with missing record remains incomplete |
| verification/report.rs | Report scope, checks, findings and limitations | Partial report cannot claim global assurance |
| verification/request.rs | Bind requested assurance and scope to trusted context | Unsupported assurance rejected |
| verification/snapshot_verification.rs | Verify snapshot identity and source coverage | Mixed snapshot evidence fails |
| verification/transaction_verification.rs | Delegate journal and receipt validation to Core | Invalid Core result cannot be overridden |
| verification/verification_plan.rs | Topologically order required checks and reject dependency cycles | Cyclic plan rejected before execution |


# Temporal, lifecycle and query refinement

Pinned repository baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed contracts only; all inherit exact Money, trusted scope, typed failures and resource budgets. Ledger Core authority unchanged.

## corrections

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| corrections/policy_reference.rs | Resolve historical correction policy without applying latest retroactively. | Policy change leaves prior evidence interpretable. |
| corrections/approval_reference.rs | Verify approval binds correction intent revision and authorized actor. | Changed intent invalidates approval reference. |

## history

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| history/history_reference.rs | Bind immutable record revision and snapshot; never redirect to latest. | Old reference survives subsequent correction. |
| history/request.rs | Validate time axes and authorized scope before selecting revisions. | Inverted range rejected. |

## journal_read

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| journal_read/journal_reader.rs | Read header and all lines at one snapshot, checking receipt linkage and multiplicity. | Concurrent append cannot alter returned journal. |
| journal_read/journal_reference.rs | Bind journal identity to Book and committed revision. | Same identifier in another Book cannot resolve. |
| journal_read/source_reference.rs | Resolve source links with independent authorization and preserve missing-link status. | Denied source does not expose metadata. |
| journal_read/filters.rs | Intersect authorized scope with normalized filters and explicit time axes. | Empty intersection returns no rows, not all rows. |
| journal_read/verification/scope.rs | Compare requested coverage against actual snapshot partitions. | Missing partition yields incomplete. |

## ledger_views

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| ledger_views/view_reference.rs | Bind view definition revision and Book scope. | Changed definition requires new reference. |
| ledger_views/view_definition.rs | Validate dimension grouping and currency partition rules. | Unrelated currencies cannot aggregate into one total. |
| ledger_views/view_request.rs | Intersect requested filters with authorized scope and snapshot. | Unauthorized account excluded without disclosure. |
| ledger_views/view_result.rs | Return rows with coverage and freshness metadata separately. | Empty incomplete result is not verified zero. |
| ledger_views/reconciliation_view.rs | Present exact variance and tolerance status from authoritative reconciliation. | Nonzero tolerated variance remains visible. |
| ledger_views/integrity_view.rs | Preserve mandatory failures when grouping findings. | One critical failure prevents clean summary. |
| ledger_views/completeness.rs | Compare expected and observed partitions, not row counts alone. | Equal counts with wrong partition fail. |

## lifecycle

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| lifecycle/document_reference.rs | Bind document ID, Book and revision before lookup. | Cross-Book reference denied. |
| lifecycle/state.rs | Represent state separately from posting receipt status. | Approved state cannot imply posted. |
| lifecycle/state_reference.rs | Bind state to document revision and policy version. | Stale state reference fails compare-and-set. |
| lifecycle/state_catalogue.rs | Resolve versioned allowed states; reject unknown values without fallback. | Unknown state cannot become draft. |
| lifecycle/transition.rs | Evaluate allowed edge against policy and authoritative receipt requirements. | Posted transition without receipt rejected. |
| lifecycle/transition_request.rs | Bind expected revision, actor evidence and idempotency key to request. | Same key with changed target conflicts. |

## principles

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| principles/catalogue.rs | Resolve versioned catalogue by effective date and jurisdiction; reject overlapping active versions. | Two overlapping versions return ambiguity. |
| principles/account_types.rs | Resolve account type from authoritative classification revision, not name. | Renamed account retains historical type. |
| principles/reference_examples.rs | Label examples non-postable and bind to catalogue version. | Example cannot produce commitment receipt. |
| principles/suggestions/request.rs | Bind suggestion input to Book and classification revision; reject foreign references. | Foreign account rejected before evaluation. |
| principles/suggestions/result.rs | Return rationale and unresolved assumptions separately from candidate classifications. | Unknown classification never becomes a confirmed type. |
| principles/compatibility/legacy_account_types.rs | Map legacy codes through explicit versioned mapping; preserve unmapped code as error. | Unknown code never defaults to asset. |
| principles/compatibility/legacy_templates.rs | Translate template identifiers without creating journal entries. | Retired template returns unsupported version. |
| principles/compatibility/legacy_responses.rs | Translate typed failures without converting incomplete to success. | Partial result stays partial. |

## projections

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| projections/projection_reference.rs | Bind projection ID, source snapshot and generation. | Old generation cannot masquerade as current. |
| projections/descriptor.rs | Declare source partitions, dimensions, currency and freshness requirements. | Missing partition prevents complete status. |

## queries

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| queries/request.rs | Normalize filters, time axes and snapshot before execution. | Invalid range fails before store read. |
| queries/result.rs | Return typed completeness, continuation and currency-separated totals. | Truncated response cannot claim complete. |
| queries/scope.rs | Intersect caller grants and requested Book scope before planning. | Foreign Book denied. |
| queries/filters/account.rs | Resolve immutable account IDs at snapshot; reject ambiguous aliases. | Duplicate alias cannot select arbitrary account. |
| queries/filters/journal.rs | Match journal identity and revision without collapsing lines. | Two equal-valued lines both retained. |
| queries/filters/transaction.rs | Match authoritative transaction reference within Book. | Same external ID in another Book excluded. |
| queries/filters/source.rs | Apply authorized source reference predicate without revealing denied sources. | Denied source produces no metadata. |
| queries/filters/classification.rs | Resolve historical classification revision before filtering. | Reclassification does not alter earlier query. |
| queries/pagination/page.rs | Return stable ordered slice and snapshot-bound cursor. | Concurrent insert cannot duplicate page rows. |
| queries/pagination/continuation.rs | Validate cursor scope, filter digest and snapshot before resume. | Changed filter invalidates cursor. |
| queries/pagination/completeness.rs | Mark complete only when source exhaustion and coverage proven. | Budget stop remains partial. |
| queries/streaming/reader.rs | Stream stable chunks with backpressure and resumable cursor; reauthorize resume. | Revoked caller cannot resume. |

## reconciliation

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| reconciliation/request.rs | Bind both populations, currency, snapshot and tolerance policy before matching. | Different currencies rejected absent explicit conversion evidence. |

## temporal

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| temporal/request.rs | Require explicit effective and recorded cutoffs and boundary semantics. | Missing recorded cutoff cannot silently use now. |
| temporal/transaction_time.rs | Read committed transaction timestamp from authoritative receipt. | Caller timestamp cannot replace receipt timestamp. |
| temporal/approval_time.rs | Resolve approval event timestamp and approved revision independently. | Approval of revision one cannot date revision two. |
| temporal/synchronisation_time.rs | Keep replica arrival time separate from recorded and effective time. | Late sync does not change effective date. |
| temporal/historical_position.rs | Reconstruct position from visible movements at both cutoffs using exact Money. | Backdated later-recorded movement excluded from earlier recorded view. |
| temporal/bitemporal/query.rs | Intersect effective and recorded predicates at one snapshot. | Later correction absent from earlier recorded view. |
| temporal/bitemporal/effective_view.rs | Select effective intervals visible at recorded cutoff, preserving supersession links. | Boundary event appears once. |
| temporal/bitemporal/recorded_view.rs | Order recorded revisions by authoritative sequence and stable identity. | Equal timestamps retain deterministic order. |
| temporal/verification/evidence.rs | Bind both cutoffs, source coverage and receipt references to evidence. | Evidence from different cutoff rejected. |

## transaction_trace

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| transaction_trace/lifecycle_links.rs | Traverse revision-bound lifecycle edges with visited set and scope checks. | Cycle reported without infinite traversal. |
| transaction_trace/integrity_links.rs | Attach integrity findings by exact record revision and evidence scope. | Finding for old revision not applied to new one. |
| transaction_trace/verification.rs | Verify edge endpoints and coverage independently; distinguish missing from denied. | Missing endpoint prevents complete certification. |


# Final module integration and remaining operational contracts

Pinned baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285. Proposed design contracts only. Module visibility must be checked against existing public API before implementation; preserve compatibility. All operations inherit exact Money and trusted scope.

## balances

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| balances/mod.rs | Declare the inventoried children (account_group_balance, balance_basis, balance_reader, balance_result, batch_balances, closing_balance, credit_total, currency_balance, debit_total, derived_balance, dimension_balance, discrepancy, historical_balance, net_movement, normal_balance, opening_balance, request, running_balance, snapshot_binding, verification); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for balances; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## control_accounts

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| control_accounts/classifications/mod.rs | Declare the inventoried children (catalogue, control_type, error_type, severity); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for control_accounts/classifications; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| control_accounts/errors/mod.rs | Declare the inventoried children (assignment, history, reader, record, registration, resolution, write_off_reference); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for control_accounts/errors; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| control_accounts/mod.rs | Declare the inventoried children (actual_balance, classifications, control_balance, descriptor, errors, expected_balance, reconciliation_policy, reconciliation_result, reference, relationship, relationship_reader, relationship_version, reports, subsidiary_balance, variance, verification); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for control_accounts; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| control_accounts/reports/mod.rs | Declare the inventoried children (builder, completeness, reader, report, snapshot, summary); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for control_accounts/reports; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| control_accounts/verification/mod.rs | Declare the inventoried children (balance, evidence, relationship, result); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for control_accounts/verification; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## corrections

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| corrections/mod.rs | Declare the inventoried children (adjustment_journal, approval_reference, correction_chain, correction_reference, cumulative_effect, historical_impact, original_journal, policy_reference, reader, reclassification_journal, remaining_effect, reversal_journal, verification); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for corrections; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## diagnostics

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| diagnostics/mod.rs | Declare the inventoried children (completeness_diagnostics, correlation_reference, error_codes, error_context, integrity_diagnostics, lifecycle_diagnostics, performance_metrics, query_diagnostics, reconciliation_diagnostics, redaction, remediation, resource_diagnostics, severity); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for diagnostics; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| diagnostics/performance_metrics.rs | Record bounded operation duration, rows examined and budget exhaustion by operation class; exclude financial values and Book identifiers from metric labels. | Two Books executing identical queries produce the same label set; cancellation increments exhaustion without reporting success. |

## distributed_verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| distributed_verification/cross_ledger/mod.rs | Declare the inventoried children (compensation_reference, outcome_verification, partial_commit, participant_outcome, participant_reference, transaction_reference); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for distributed_verification/cross_ledger; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| distributed_verification/mod.rs | Declare the inventoried children (authority_reference, checkpoint_comparison, conflicting_segments, cross_ledger, finality_evidence, history_comparison, missing_segments, partition_reference, replica_divergence, replica_reference, replica_snapshot, replica_watermark, verification_report); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for distributed_verification; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## financial_diagnostics

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_diagnostics/detection/mod.rs | Declare the inventoried children (balance_discrepancies, correction_anomalies, duplicate_movements, incomplete_history, missing_references, orphaned_records, sequence_anomalies, stale_projections); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for financial_diagnostics/detection; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| financial_diagnostics/explanation/mod.rs | Declare the inventoried children (contributing_records, discrepancy_explanation, financial_context, remediation_reference); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for financial_diagnostics/explanation; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| financial_diagnostics/mod.rs | Declare the inventoried children (affected_scope, classification, detection, diagnostic_request, diagnostic_result, evidence, explanation, finding, verification); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for financial_diagnostics; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## financial_evidence

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_evidence/mod.rs | Declare the inventoried children (account_binding, approval_binding, completeness, correction_binding, evidence_manifest, evidence_reference, evidence_type, integrity_binding, journal_binding, policy_binding, provenance, reader, snapshot_binding, source_binding, transaction_binding, verification); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for financial_evidence; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## financial_integrity

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| financial_integrity/checks/mod.rs | Declare the inventoried children (account_balance, correction_integrity, currency_integrity, duplicate_identity, hash_integrity, history_continuity, journal_balance, journal_structure, period_integrity, projection_integrity, record_completeness, reference_integrity, scope_integrity, trial_balance); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for financial_integrity/checks; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| financial_integrity/execution/mod.rs | Declare the inventoried children (batch, cancellation, checkpoint, incremental, plan, progress, runner); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for financial_integrity/execution; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| financial_integrity/findings/mod.rs | Declare the inventoried children (affected_records, classification, evidence, finding, remediation_reference, severity); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for financial_integrity/findings; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| financial_integrity/mod.rs | Declare the inventoried children (assurance, check_catalogue, check_reference, check_scope, check_status, checks, completeness, context, engine, evidence, execution, findings, reports, request, result); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for financial_integrity; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| financial_integrity/reports/mod.rs | Declare the inventoried children (coverage, historical_report, limitations, reader, report, summary); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for financial_integrity/reports; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## history

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| history/mod.rs | Declare the inventoried children (account_history, completeness, continuity, correction_history, entry_history, historical_metadata, history_reference, history_segment, lifecycle_history, ordering, pagination, reader, request, sequence, source_history, streaming, transaction_history, verification); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for history; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## journal_read

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| journal_read/mod.rs | Declare the inventoried children (completeness, descriptor, filters, journal_detail, journal_reader, journal_reference, journal_summary, line_reader, ordering, pagination, readers, request, source_reference, streaming, verification); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for journal_read; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| journal_read/readers/mod.rs | Declare the inventoried children (by_account, by_effective_date, by_identifier, by_period, by_recording_time, by_source, by_transaction); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for journal_read/readers; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| journal_read/verification/mod.rs | Declare the inventoried children (completeness, evidence, scope, structure); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for journal_read/verification; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## ledger_views

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| ledger_views/mod.rs | Declare the inventoried children (account_statement_view, balance_view, comparative_view, completeness, currency_view, dimension_view, general_ledger_view, historical_view, integrity_view, journal_view, movement_view, provenance_view, reconciliation_view, subsidiary_view, trial_balance_view, view_definition, view_reference, view_request, view_result); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for ledger_views; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## lifecycle

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| lifecycle/history/mod.rs | Declare the inventoried children (event, evidence, ordering, reader, verification); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for lifecycle/history; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| lifecycle/mod.rs | Declare the inventoried children (actor_evidence, concurrency, document_reference, document_revision, history, idempotency, lifecycle_policy, lifecycle_version, postconditions, posting_receipt, preconditions, revision_binding, state, state_catalogue, state_reference, transition, transition_context, transition_request, transition_result, transitions, verification); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for lifecycle; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| lifecycle/transitions/mod.rs | Declare the inventoried children (approve, archive, cancel, confirm_posting, create_draft, return_for_revision, submit); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for lifecycle/transitions; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| lifecycle/verification/mod.rs | Declare the inventoried children (actor, allowed_transition, approval, history, posting, revision); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for lifecycle/verification; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## offline_verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| offline_verification/local_balance.rs | Reconstruct exact currency-separated balances from locally committed receipts at a pinned local watermark; distinguish replica completeness from local correctness. | Missing remote partition yields locally verified but globally incomplete result. |
| offline_verification/mod.rs | Declare the inventoried children (authority_reference, confirmation_status, conflicting_history, local_balance, local_history, local_scope, local_snapshot, pending_movements, portable_recovery_evidence, reconciliation_evidence, rejected_movements, unsynchronised_history, verification_report); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for offline_verification; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| offline_verification/portable_recovery_evidence.rs | Bind recovery evidence to Book, source snapshot, manifest and Core verification outcome; reject mismatched evidence before reporting restoration. | Evidence from another Book cannot certify an otherwise identical balance. |
| offline_verification/reconciliation_evidence.rs | Bind local reconciliation inputs and exact variances to local snapshot and remote coverage status; retain unresolved remote dependencies. | Zero local variance with missing remote evidence remains incomplete. |

## performance

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| performance/mod.rs | Declare the inventoried children (batch_lookup, incremental_aggregation, incremental_reconciliation, incremental_verification, indexed_lookup, memory_efficiency, performance_evidence, projection_selection, query_cost, query_planning, result_streaming, reusable_snapshot, streaming_aggregation); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for performance; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## portability

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| portability/export_reader.rs | Stream manifest-declared records in canonical order, checking scope, schema, multiplicity and integrity before marking export complete; never post imported records. | Truncated final chunk returns incomplete even if earlier totals balance. |
| portability/mod.rs | Declare the inventoried children (account_manifest, evidence_manifest, export_completeness, export_reader, financial_manifest, history_manifest, identity_preservation, import_inspection, journal_manifest, migration_equivalence, portable_reference, relationship_manifest, snapshot_manifest, source_destination_comparison, verification_report); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for portability; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| portability/portable_reference.rs | Resolve portable references using source Book, immutable identity and version; require explicit mapping for foreign scope. | Same identifier in two Books does not resolve interchangeably. |

## principles

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| principles/compatibility/mod.rs | Declare the inventoried children (legacy_account_types, legacy_responses, legacy_templates); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for principles/compatibility; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| principles/mod.rs | Declare the inventoried children (account_rules, account_types, accounting_equation, catalogue, compatibility, normal_balance, reference_examples, suggestions, templates, validation_response, validation_service); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for principles; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| principles/suggestions/mod.rs | Declare the inventoried children (ambiguity, candidate, explanation, request, result); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for principles/suggestions; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| principles/templates/mod.rs | Declare the inventoried children (catalogue, parameters, reference, rendering, validation, version); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for principles/templates; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## projections

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| projections/mod.rs | Declare the inventoried children (account_projection, balance_projection, completeness, consistency, descriptor, dimension_projection, discrepancy, freshness, invalidation_contract, lag, movement_projection, projection_reference, reader, rebuild_contract, source_boundary, verification, version, watermark); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for projections; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## queries

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| queries/aggregation/mod.rs | Declare the inventoried children (account_totals, dimension_totals, exact_totals, grouped_movements, temporal_totals); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for queries/aggregation; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| queries/filters/mod.rs | Declare the inventoried children (account, classification, currency, date, dimension, journal, source, transaction); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for queries/filters; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| queries/mod.rs | Declare the inventoried children (aggregation, completeness, consistency, filters, pagination, query_plan, request, result, scope, streaming); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for queries; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| queries/pagination/mod.rs | Declare the inventoried children (completeness, continuation, cursor, page, snapshot_binding); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for queries/pagination; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| queries/streaming/mod.rs | Declare the inventoried children (batch, checkpoint, completion, continuation, reader); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for queries/streaming; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## reconciliation

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| reconciliation/discrepancies/mod.rs | Declare the inventoried children (amount_mismatch, classification_mismatch, currency_mismatch, duplicate_record, missing_record, scope_mismatch, timing_difference); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for reconciliation/discrepancies; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| reconciliation/matching/mod.rs | Declare the inventoried children (ambiguity, candidate, date_constraints, exact_amount_match, identity_match, reference_match, unmatched); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for reconciliation/matching; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| reconciliation/mod.rs | Declare the inventoried children (completeness, consistency, context, discrepancies, evidence, matching, reconciliation_reference, request, result, session, sessions, tolerance_policy, variance, verification); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for reconciliation; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| reconciliation/sessions/mod.rs | Declare the inventoried children (checkpoint, completion, history, initiation, progress); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for reconciliation/sessions; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| reconciliation/verification/mod.rs | Declare the inventoried children (completeness, evidence, matching, result); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for reconciliation/verification; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## recovery_verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| recovery_verification/mod.rs | Declare the inventoried children (activation_evidence, checkpoint_comparison, divergence, duplicate_records, missing_records, projection_rebuild_verification, recovery_context, recovery_reference, recovery_report, replay_verification, restored_accounts, restored_balances, restored_documents, restored_evidence, restored_history, restored_relationships, source_comparison); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for recovery_verification; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| recovery_verification/recovery_context.rs | Bind restoration attempt to trusted scope, source manifest, target snapshot and verification policy; reject context changes during verification. | Switching target generation invalidates the verification attempt. |
| recovery_verification/recovery_reference.rs | Resolve immutable restoration evidence by attempt and manifest identity; reject ambiguous or missing references. | Two attempts with the same timestamp remain independently identifiable. |
| recovery_verification/recovery_report.rs | Aggregate mandatory check outcomes and coverage, retaining failures and unknowns; certify only complete successful checks. | Matching totals with a missing receipt cannot produce a successful report. |

## resource_management

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| resource_management/mod.rs | Declare the inventoried children (budget, cancellation, computation_budget, continuation, evidence_budget, exhaustion, memory_budget, pagination_budget, progress, query_budget, result_budget, streaming_budget, verification_budget); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for resource_management; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| resource_management/progress.rs | Track completed work against known coverage using monotonic counters per attempt; represent unknown totals explicitly and persist resumable checkpoints. | Retry of an acknowledged chunk does not increment completed count twice. |

## security_context

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| security_context/caller_reference.rs | Resolve caller identity from trusted authenticated context and bind to scope and authorization evidence; never accept a caller-supplied actor as proof. | Forged actor identifier cannot replace authenticated principal. |
| security_context/mod.rs | Declare the inventoried children (access_evidence, authorised_scope, caller_reference, cross_book_scope, disclosure_scope, evidence_binding, export_scope, field_visibility, historical_access, privileged_access_reference, query_scope, redaction, verification); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for security_context; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## snapshots

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| snapshots/mod.rs | Declare the inventoried children (balance_snapshot, completeness, consistency_level, descriptor, historical_snapshot, integrity_snapshot, projection_snapshot, reader, reconciliation_snapshot, request, scope_binding, sequence_boundary, snapshot_reference, temporal_boundary, verification); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for snapshots; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## subsidiary_ledgers

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| subsidiary_ledgers/mod.rs | Declare the inventoried children (balances, completeness, control_relationship, discrepancy, movements, reader, reference, relationship, snapshot_binding, verification, views); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for subsidiary_ledgers; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| subsidiary_ledgers/verification/mod.rs | Declare the inventoried children (balance, completeness, relationship, scope); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for subsidiary_ledgers/verification; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| subsidiary_ledgers/views/mod.rs | Declare the inventoried children (account_view, dimension_view, entity_view, transaction_view); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for subsidiary_ledgers/views; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## temporal

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| temporal/bitemporal/mod.rs | Declare the inventoried children (as_effective_at, as_known_at, comparison, effective_view, query, recorded_view, subsequent_adjustments); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for temporal/bitemporal; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| temporal/mod.rs | Declare the inventoried children (approval_time, bitemporal, effective_time, financial_window, historical_classification, historical_currency, historical_policy, historical_position, recorded_time, request, synchronisation_time, transaction_time, verification); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for temporal; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |
| temporal/verification/mod.rs | Declare the inventoried children (evidence, historical_completeness, temporal_scope); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for temporal/verification; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## transaction_trace

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| transaction_trace/mod.rs | Declare the inventoried children (approval_references, completeness, correction_links, cross_book_references, financial_effects, integrity_links, journal_reference, lifecycle_links, related_transactions, request, settlement_links, source_documents, source_reference, trace_graph, trace_reader, transaction_reference, verification); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for transaction_trace; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## trial_balance

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| trial_balance/mod.rs | Declare the inventoried children (account_rows, adjusted_trial_balance, builder, closing_trial_balance, completeness, dimension_trial_balance, discrepancy, historical_trial_balance, movement_trial_balance, opening_trial_balance, request, result, snapshot_binding, verification); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for trial_balance; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |

## verification

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| verification/mod.rs | Declare the inventoried children (account_verification, assurance_level, balance_verification, checkpoint_verification, coverage, evidence_reader, history_verification, journal_verification, limitations, portable_verification, proof_verification, reconciliation_verification, report, request, result, reversal_verification, snapshot_verification, transaction_verification, verification_plan); expose only approved service interfaces through explicit re-exports, keep internal helpers private, and route calls through the parent scope, snapshot and error contracts. Do not add calculation or persistence logic to this module root. | Compile a module-local interface test for verification; verify each declared child resolves, private helpers cannot be imported externally, and public operations cannot bypass parent context validation. |


# Parallel reconciliation audit — revision 37

Baseline: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Audit of archived design only; no fresh repository scan or Rust execution.

## Mechanical inventory and dependency audit

- Preliminary headings: 723; unique: 723.
- Explicit refinement table rows: 716; unique matching paths: 716.
- Missing explicit rows: 7; repeated path rows: 0; out-of-inventory rows: 0.
- Proposed graph nodes: 34; edges: 55; non-descending or unresolved edges: 0.
- A path mentioned in prose is not counted as a dedicated refinement row. Repeated rows require semantic review, not automatic deletion.

### Missing explicit rows
- `compatibility/deprecation.rs`
- `compatibility/legacy_account_types.rs`
- `compatibility/legacy_templates.rs`
- `compatibility/mod.rs`
- `history/reader.rs`
- `history/verification.rs`
- `verification/result.rs`

### Repeated explicit rows


### Out-of-inventory rows


## Authority

Rule: Core owns financial validation; Services owns scoped reads and evidence.

Qualification vector: Reject any service fallback when Core API is absent; classify as blocked.

Outstanding evidence: Core API and import inspection.

## Money

Rule: Debit-positive internal representation; credit-normal display is sign inversion.

Qualification vector: Opening -100, debit 20, credit 30 => signed closing -110, credit display 110.

Outstanding evidence: Exact Money integration test.

## Completeness

Rule: Snapshot and scope bind every authoritative result.

Qualification vector: Equal debit and credit totals with missing balanced journal must not certify completeness.

Outstanding evidence: Store coverage proof.

## Concurrency

Rule: Receipt recovery cannot repost; metadata CAS uses revision.

Qualification vector: Commit succeeds then response lost; retry retrieves same receipt and effects once.

Outstanding evidence: Crash injection against adapter.

## Security

Rule: Scope and authorization are authoritative inputs.

Qualification vector: Revoke access between pages; continuation denied without leaking totals.

Outstanding evidence: Authorization integration test.

## Offline

Rule: Local authority differs from disconnected replica.

Qualification vector: Replica with missing remote evidence reports provisional or incomplete, never global finality.

Outstanding evidence: Partition and reconnect test.

## Recovery

Rule: Restored aggregates are insufficient evidence.

Qualification vector: Remove a balanced pair from backup; independent anchor or coverage detects omission.

Outstanding evidence: Restore drill.

## Compatibility

Rule: Existing API names and semantics require inventory comparison.

Qualification vector: Legacy name lookup ambiguity returns explicit error; migration documented.

Outstanding evidence: Public API diff and callers.

## Resources

Rule: Shared budget across nested work, no fixed catalogue cap.

Qualification vector: Budget exhaustion returns incomplete and safe continuation, not zero.

Outstanding evidence: Stress and cancellation test.

## Feature preservation

Rule: Original sections preserved by guarded insertion, not semantic proof.

Qualification vector: Compare each original capability to implementation and regression test.

Outstanding evidence: Pinned checkout and feature matrix.

## Release gate

Do not certify implementation readiness until explicit row gaps and duplicate semantics are resolved, the pinned checkout is verified, actual imports and public API are inspected, and executable tests pass. The proposed dependency graph alone cannot prove actual dependency isolation. No Ledger Core change is authorized.


# Explicit refinement gap closure

| File under src/ | Processing contract | Acceptance vector |
|---|---|---|
| compatibility/deprecation.rs | Resolve versioned deprecation metadata before dispatch; retain supported semantics and reject retired versions explicitly. | Retired version fails without silently selecting a newer contract. |
| compatibility/legacy_account_types.rs | Map legacy codes using historical versioned classification; reject ambiguous mappings and preserve original code. | Unknown code yields unresolved classification, never a default asset. |
| compatibility/legacy_templates.rs | Resolve template version and preserve line multiplicity; delegate validation to Core. | Unbalanced legacy template fails Core validation. |
| compatibility/mod.rs | Expose only supported adapters; require trusted scope and canonical service dispatch. | Legacy entry point cannot bypass authorization. |
| history/reader.rs | Pin Book snapshot and both time boundaries; stream stable ordered identities and explicit coverage. | Concurrent backdated posting cannot change a pinned page. |
| history/verification.rs | Compare complete historical identities and receipts against authoritative snapshot; delegate cryptographic verification to Core. | Missing offsetting entries fail despite unchanged totals. |
| verification/result.rs | Combine required check outcomes with scope and evidence; certify only complete passing checks. | One unavailable mandatory check prevents verified status. |


# Universal consumer contract

Normative design amendment; executable qualification pending.

## Consumer neutrality

Dispatch by capability and version, not consumer name or Book type. Configuration supplies authoritative policy. No dependency on consuming domains.

Acceptance: Add a previously unknown consumer and Book type using existing interfaces; no kernel source changes.

## Authorization and isolation

Bind trusted actor, Book, operation, policy revision and snapshot; revalidate on resume; deny unauthorized exports separately.

Acceptance: Two consumers with different permissions cannot share cached confidential results.

## Interface interoperability

Expose typed Rust contracts; external protocol adapters live outside the crate and preserve exact decimal strings, typed errors and completeness.

Acceptance: Equivalent authorized embedded and remote queries return identical canonical results for the same snapshot.

## Concurrency and resource isolation

Use adapter snapshot and atomicity guarantees; enforce configurable per-consumer and shared budgets with cancellation and backpressure.

Acceptance: A stalled stream cannot starve an unrelated consumer; cancellation never certifies partial results.

## Offline and distributed

Distinguish authoritative local Book from disconnected replica; report scope, freshness and participant coverage.

Acceptance: Missing participant cannot yield global verified status.

## Authority and compatibility

Core validates financial invariants; adapters commit; services verify receipts and read evidence. Version negotiation must not weaken these rules.

Acceptance: Legacy or unknown consumer cannot bypass Core or turn uncertain commitment into success.

## Extensibility qualification

Test synthetic consumers, multiple Book policies, read-only and privileged capabilities, schema evolution and incompatible versions.

Acceptance: New consumer requires only integration/configuration; unsupported capability returns typed error.


# Cross-module qualification audit — revision 39

Pinned archived baseline 77fab4aae4704665ce848f2b9cacdaf500b8b285. No fresh source scan.

Mechanical checks: 723 unique inventory paths, 723 explicit unique refinement rows, 34 graph nodes, 55 descending edges.

## Interface consistency

Bind scope, snapshot, policy revision and authorization evidence to every service request and result. A continuation carries the original query fingerprint, ordering and last identity; never accept a token from another consumer scope. Cross-module calls must preserve completeness and provenance, not reduce a result to a bare amount.
Gate: compare actual public signatures and compile consumer adapters; pending.

## Financial calculations

Use debit-positive signed amounts internally, invert only for credit-normal presentation. Reconcile actual minus expected by currency and distinguish zero from tolerated nonzero. Sequence watermark difference is not a movement count unless the sequence is contiguous and one-to-one with movements. Filtered trial balances do not certify whole-Book equality.
Gate: exact Money implementation tests pending; rational reference vectors below executed.

## Feature preservation

Preserve original sections 1–58 and existing accounts, control_account, double_entry, integrity, state_machine and lib entry points until migration evidence is approved. Compare behavior, not just names: account fallback must become explicit ambiguity, fixed retrieval caps become pagination, and caller-supplied integrity figures cannot certify completeness.
Gate: pinned source/API comparison and legacy regression tests pending.

## Consumer isolation

A new consumer uses published capabilities without a new domain dependency. Authorization is independent of consumer identity labels; revalidate on continuation, export and resumed work. Scope resource budgets to trusted principal and Book; do not allow a caller to reset budget by changing a consumer label.
Gate: compile two independent consumer fixtures and exercise revocation and cross-Book denial; pending.

## Concurrency and recovery

A lost commit response requires authoritative receipt lookup, never blind repost. Metadata CAS and financial commit are distinct unless adapter proves atomicity; recover pending metadata from original receipt. Unknown receipt outcome remains indeterminate.
Gate: crash injection at before commit, after commit and before metadata acknowledgement; pending.

## Offline and distributed

Distinguish authoritative local Book from disconnected replica. Bind verification to partition coverage, snapshot and authority epoch; absent remote evidence cannot imply global completeness. Reconnect must detect divergent identities and preserve immutable originals.
Gate: partition, stale epoch and duplicate replay tests; pending.

## Authority and dependencies

Core owns validation, exact reversal and cryptographic verification; Services orchestrates scoped retrieval and evidence. Missing Core target API blocks implementation, not a local substitute. Proposed graph is acyclic; actual Cargo and Rust imports are not verified.
Gate: cargo metadata, workspace boundary checks and public API inspection; pending.

## Executed rational reference checks (not Rust Money)

- Debit normal: 90 = 90; passed.
- Credit normal display: 110 = 110; passed.
- Exact fractional movement: 3/1000000 = 3/1000000; passed.
- Signed variance: -1/100 = -1/100; passed.
- Large exact amount: 1/1000000 = 1/1000000; passed.


# Fresh repository and public API audit

## Repository baseline

Fresh MRM tree at c78c0d0d4d9d1caed629ce5eb135651322d6786a: 21 entries. Core design blob 4bea505c8c096a97584d41667e71b28d9d6495eb; Services design blob 821e08feb5764c2919e597506595d4087beed377. Both match the guarded amendment. Core and Services manifests and all six Services source files were read at this commit. No repository writes.

## Direct dependency audit

Core manifest: common, serde (derive), serde_json, sha2, hex; default features empty; lib and cdylib. Services manifest: Core, common, database adapter (vimbai_store), serde_json. No direct consumer-domain dependency declared. Transitive graph, workspace resolution and feature combinations require cargo metadata and compilation; not verified. Preserve the existing store exception only in Services. Existing lib forbids unsafe code.

## Public API preservation matrix

Each row lists observed public symbols and mandatory migration checks. Retain module paths and signatures until an explicit versioned migration; compare actual downstream callers before changing behavior.

| Existing module | Public symbols | Qualification |
|---|---|---|
| accounts | account_named, account_for_purpose, account_name | Preserve successful unambiguous lookup; reject ambiguity and missing scope explicitly. |
| control_account | CONTROL_ACCOUNTS, ERROR_TYPES, report_error, list_errors, resolve_error, reconcile_control_account, list_reports, reconciliation_summary | Preserve legacy catalog views; extensible policy behind them; exact variance and complete pagination; concurrent resolution conflict test. |
| double_entry | ACCOUNT_TYPES, FINANCIAL_EXPENSE, normal_balance, category, validate_entry, calculate_entry, account_rules, account_types, journal_template, analyze_transaction, accounting_equation, balance_type | Preserve reference outputs for valid legacy inputs; Core validates posting; unknown classification and malformed money fail explicitly. |
| integrity | check_balance, check_hash, check_completeness, integrity_report | Distinguish caller-supplied checks from authoritative verification; missing evidence cannot certify success. |
| state_machine | STATES, allowed_from, create_document, get_document, transition, history, catalogue | Preserve six legacy states and valid transitions; enforce revision CAS and receipt-bound posting. |
| lib | accounts, control_account, double_entry, integrity, state_machine | Keep public module paths and forbid unsafe code; remove HTTP ownership claim from target architecture, not existing transport compatibility. |

## Consumer and precision qualification

Existing lib documentation mentions f64 conversion to ten places and claims no tolerance; this is not evidence of exact input semantics. New native interfaces must accept authoritative Money or exact decimal strings, never silently round floating inputs. Legacy compatibility must explicitly distinguish lossy inputs and reject values that cannot be represented under policy. Control reconciliation tolerance is not posting tolerance. Test unknown future consumer using only published capabilities, cross-Book denial, same snapshot equivalence, cancellation and shared budget. No consumer-specific dependency or network protocol in core service logic.

## Release gates

Run cargo metadata, workspace boundary checks, compile all supported features and consumer fixtures; capture downstream symbol usages and signature snapshots; execute legacy golden fixtures and new adversarial tests; verify original Core design blob before and after guarded application. These gates remain pending. This audit checks direct manifests and observed public declarations, not transitive dependencies, actual caller compatibility or executable behavior.


# Downstream consumer reconciliation — revision 41

## Observed downstream references

Repository code index, commit c78c0d0d4d9d1caed629ce5eb135651322d6786a, returned 14 hits for vimbai_ledger_services and 12 for vimbai-ledger-core, both marked incomplete=false. Index coverage is not proof of exhaustive source coverage. Four consumer manifest hits: rust/crates/domains/{accounting,banking,equity}/Cargo.toml and rust/apps/api-server/Cargo.toml. Source hits: accounting/src/subsidiary_journals.rs; banking/src/reconciliation.rs; equity/src/issued_share_capital.rs and capital_reconstruction.rs. Boundary checker rust/xtask/src/boundaries.rs also references both crates. Core manifest hits additionally include adapters/database and tests/{scale,financial-integrity}. The actual call signatures and feature flags remain to be read; no inferred function usage is certified.

## Accounting migration gate

Capture existing subsidiary journal call signatures and results before migration. Preserve BookScope, exact currency amounts and original journal identities. Accounting constructs business intent; Services reads and verifies; Core validates posting. Test repeated request and failed commit; no duplicate entry and no fabricated receipt. Do not replace accounting business rules with ledger query logic.

## Banking migration gate

Capture reconciliation caller inputs and outputs. Preserve external statement identity and matching evidence; distinguish exact match, tolerated variance and incomplete coverage. Test duplicate statement import and stale snapshot; neither may certify a new match without evidence. Banking retains statement ingestion and matching business policy.

## Equity migration gate

Capture issued share capital and capital reconstruction callers independently. Preserve legal ownership events and journal references. Verify historical account resolution at the event date; reject ambiguous accounts rather than choose by name. Equity retains capital policy and recognition decisions; no reverse dependency.

## API server migration gate

Inventory routes, response schemas and error mappings before changing public interfaces. Bind authenticated caller and Book scope server-side; reject cross-Book identifiers. Preserve legacy wire shape where safe, explicitly version breaking changes. Test identical authorized requests via native and HTTP adapters against the same snapshot. Do not expose raw persistence or privileged methods.

## Dependency and qualification gate

Run cargo metadata --locked --format-version 1 and cargo tree -p vimbai_ledger_services --locked on a real checkout. Inspect normal, build and dev edges separately and all supported feature/target combinations. Run cargo run -p xtask -- boundaries; compile and test each observed consumer and the financial-integrity and scale suites. Add a synthetic consumer using only published APIs without editing Services. These commands are proposed, not executed. Search results do not prove transitive closure, actual call signatures, or successful compilation.


# Actual consumer interfaces and dependency boundaries

Repository evidence pinned to c78c0d0d4d9d1caed629ce5eb135651322d6786a. Eight files inspected; qualification scenarios are proposed, not executed.

## Accounting

Observed in domains/accounting/src/subsidiary_journals.rs: crate-private re-export of account_for_purpose, account_name, account_named. Calls resolve receivable, sales, inventory, payable, sales_returns, purchases_returns and explicit cost accounts. Preserve signatures and Book scope through compatibility adapters; explicit named account failures must not silently fall back. Qualification: sales, purchases, returns, debt settlement and cost posting with nonstandard chart numbers; ambiguous and cross-Book accounts refused before posting. Accounting retains intent construction.

## Banking

Observed in domains/banking/src/reconciliation.rs: account_for_purpose(graph, scope, "", "bank", "asset") and equivalent suspense lookup. Preserve both lookups and signed movement handling. Qualification: positive and negative statement adjustments with missing or ambiguous suspense account; no partial journal or duplicate posting on retry. Banking owns statement evidence.

## Equity

Observed in domains/equity/src/issued_share_capital.rs and capital_reconstruction.rs: account_for_purpose resolves bank, share capital, share premium and retained earnings from supplied account references. Qualification: custom chart, missing premium account, wrong classification and cross-Book reference; preserve capital recognition in Equity and reject invalid resolution before commitment.

## API server

Observed apps/api-server/Cargo.toml aliases vimbai_ledger_services as ledger. Preserve alias and existing public module paths; actual route call sites remain to be inspected. New transport-neutral contracts must not depend on axum or tokio. Qualification: native and HTTP queries with same scope, snapshot and permissions return equivalent exact amounts and completeness status.

## Dependency boundaries

Observed common manifest: serde, serde_json, bigdecimal. Database manifest: neo4j, common, ledger-core, serde, serde_json, rusqlite bundled, postgres; dev dependencies tempfile and test support. xtask/src/boundaries.rs explicitly exempts ledger-services -> store under R2/ADR-009, not ledger-core -> store. Preserve this direction; no new dependency on consumer domains. These are inspected manifest edges, not a resolved transitive graph. Run cargo metadata --locked, cargo tree -p vimbai_ledger_services, cargo run -p xtask -- boundaries from rust workspace; inspect normal/build/dev edges separately and record failures.

## Consumer regression gates

Before replacing legacy APIs, capture existing signatures and compile downstream crates unchanged. Run cargo test -p vimbai_ledger_services --locked, then consumer package tests using actual manifest package names and API server tests. Add independent consumer fixture using only public interfaces; compare authorized native and transport results, deny cross-Book requests, test cancellation and shared budgets. No test may claim pass until executed. No Core changes authorized. If an adapter cannot preserve safe legacy semantics, document migration and require explicit approval rather than silently weakening checks.


# Account resolution and compatibility qualification

Repository evidence: c78c0d0d4d9d1caed629ce5eb135651322d6786a, rust/crates/kernel/ledger-services/src/accounts.rs (full source inspected). API server indexed search returned 11 candidate files; direct route mapping remains unresolved: lib.rs yielded no matching route lines. Do not infer route coverage.

## Existing signatures (preserve during migration)

```rust
pub fn account_named<G: Graph + ?Sized>(graph: &G, scope: &BookScope, payload: &Value, key: &str, purpose: &str, kind: &str) -> Result<String, StoreError>;
pub fn account_for_purpose<G: Graph + ?Sized>(graph: &G, scope: &BookScope, named: &str, purpose: &str, kind: &str) -> Result<String, StoreError>;
pub fn account_name(account: &Value) -> String;
```

These are signature sketches, not standalone compilable Rust. Preserve the existing account_name preference for account_name over name. Preserve account_named delegation, but reject malformed payload values rather than silently treating them as absent. Empty kind is a legacy unconstrained request, not an authorization bypass; typed callers should express the constraint explicitly.

## Resolution algorithm

1. Bind trusted Book scope, authorization, chart snapshot and resource policy. Reject inaccessible scope without leaking account existence.
2. Explicit account number: resolve uniquely in that snapshot, check requested classification when nonempty, eligibility and authorization; never fall back to purpose on failure.
3. Purpose: match authoritative role and requested classification; reject ambiguity instead of choosing first. An ineligible authoritative role must not silently trigger legacy fallback.
4. Legacy fallback only under explicit compatibility policy for roleless accounts. Preserve whole-purpose then first-word matching as candidate discovery, not automatic ambiguous selection. Empty purpose without explicit number is invalid. Record resolution provenance and policy revision.
5. Query through indexed lookup or complete stable pagination; never interpret a truncated result as missing or unique. Return typed incomplete/resource failure if budget exhausted. Do not introduce unbounded materialization.
6. Return account reference and chart revision internally; legacy wrapper returns account number. Posting adapter must revalidate revision/eligibility at commit under existing Core contract; no posting implementation in Services.

## Parallel regression specifications (not executed)

| ID | Scenario | Expected |
|---|---|---|
| AR01 | Named liability requested as asset | Reject |
| AR02 | Named account outside Book | Reject without existence leak |
| AR03 | Two eligible accounts with same role | Ambiguous |
| AR04 | Unique account beyond row 2000 | Resolve |
| AR05 | Budget exhausted before uniqueness proven | Incomplete, not success |
| AR06 | Renamed/localized account with correct role | Resolve by role |
| AR07 | Unique roleless legacy match with policy enabled | Resolve with provenance |
| AR08 | Multiple legacy matches | Ambiguous |
| AR09 | Explicit number missing but role exists | Reject, no fallback |
| AR10 | Chart changes before posting | Adapter revalidation or conflict |
| AR11 | Empty purpose and number | Invalid request |
| AR12 | Equivalent authorized Accounting/Banking/Equity requests | Same reference at same snapshot |
| AR13 | Account name and legacy name both present | Prefer account_name |
| AR14 | Unauthorized account with correct role | No unauthorized disclosure or selection |
| AR15 | Malformed explicit payload account field | Invalid request |

## Migration and qualification

Keep public module paths and signatures until downstream compile and behavioral tests pass. Intentional safety corrections are not silent compatibility promises: document changed failure cases and provide chart diagnostics before rollout. Run workspace boundary checker, resolved Cargo dependency audit, actual Rust regression tests and independent consumer fixture. API server alias ledger requires separate route discovery and authorization checks. No Core design or code modification authorized. No tests executed in this revision.


# API integration and migration qualification

Evidence: pinned API source tree, 24 entries including two directories. File names and sizes verified; handler bodies and route mappings not inspected in this revision.

## API migration

The pinned tree at c78c0d0d4d9d1caed629ce5eb135651322d6786a contains records.rs (628951 bytes), lib.rs (99683 bytes), journal_read.rs, journal_workflow.rs, journal_delegation.rs, journal_trust.rs and accounting_book.rs. These are candidate integration surfaces, not verified route bindings. Inventory every route and handler in records.rs and lib.rs before migration; preserve method, path, authorization, status, response schema and pagination semantics. Compare old and new handlers on identical fixtures. Keep HTTP transport outside Ledger Services.

## Security and recovery

Candidate files: tenancy_gate.rs, identity.rs, device_quarantine.rs, protected_sharing.rs, idempotency.rs, offline_staging.rs, bin/ledger-recovery.rs and bin/ledger_recovery_activation/mod.rs. Application supplies trusted scope and authorization; services enforce scope and consume evidence, not authenticate credentials. Test revoked authorization on resume, cross-Book cursor replay, uncertain commit recovery, stale replica reads and duplicate idempotency keys. Recovery activation remains outside services; core verification is delegated.

## Resource and streaming

Candidate files: pagination.rs, limits.rs, sockets.rs, outbound.rs, service_bank_feed.rs. Keep transport limits and socket management in application; service budgets remain configurable. Test stable snapshot pagination under concurrent writes, cancellation, backpressure, incomplete streams and exact decimal wire round trips. Never silently truncate results.

## Release gates

Require route inventory with source locations, consumer contract tests for Accounting/Banking/Equity/API and a new independent consumer, cargo metadata resolved graph, cargo check and tests, boundary checker, and immutable core blob verification. Preserve legacy account signatures while rejecting wrong classification and ambiguous roles. No claim of passing these gates until executable evidence exists. No source changes in this revision.


# Protected API handler reconciliation

Repository evidence: c78c0d0d4d9d1caed629ce5eb135651322d6786a. Six source files read; selected handlers and routes inventoried, not exhaustive route mapping. Requirements are proposed, not executed tests.

## Protected disclosure

journal_read.rs exposes protected_response, report_response, account_report_response, integrity_response, checkpoint_candidate_response, recovery_readiness_response, reconciliation_response and closed_period_response. It imports accounting::ledger_book::SnapshotReport. Preserve native fencing and authenticated context; adapt snapshot results without transferring accounting ownership. Test expired authorization, wrong Book, stale snapshot and incomplete evidence.

## Admission and delegation

journal_workflow.rs uses security_services and workflow::protected_journal::ReviewBinding; start and advance must preserve trusted admission. journal_delegation.rs exposes challenge and post_entry; preserve delegated authority and reject replay or scope escalation. journal_trust.rs resolves deployment-pinned trust and separate offline keys. Services consumes trusted evidence, never manufactures it.

## Offline protocol

offline_staging.rs exposes POST /accounting/offline-journal-submissions, /accounting/offline-journal-outbox, /records/accounting/offline-journal-outbox, /accounting/offline-journal-receipts and /accounting/offline-journal-confirmations. Preserve encrypted provisional commands, separate receipt verification and device trust. Provisional commands never appear as committed ledger facts; duplicate receipt and confirmation must be idempotent.

## Pagination and streaming

pagination.rs guard/window/streamed implements opt-in cursor envelopes and application/x-ndjson, preserving legacy arrays. Transport cursors must not be confused with financial snapshot tokens. Offset fallback is not sufficient for consistent financial traversal; require stable snapshot, scope, ordering and expiry. Test concurrent insertion, resume, cancellation, and legacy response shape.

## Release gates

Run existing API regression suite, compare route and response schemas, verify native disclosure fences, execute independent consumer tests, resolve Cargo dependency graph and run boundary checks. Do not certify until evidence exists. Ledger Core design remains immutable.


# Dependency and release qualification

Design-only continuation of revision 45. Repository evidence is inherited from revisions 40–45; no fresh checkout or Rust execution in this revision.

## Dependency qualification

Observed manifests at c78c0d0d4d9d1caed629ce5eb135651322d6786a: Services -> Core, Common, Store, serde_json; Store -> Core, Common, neo4j, serde, serde_json, rusqlite, postgres; Common -> serde, serde_json, bigdecimal; Core -> Common, serde, serde_json, sha2, hex. These are declared direct production edges, not a resolved Cargo graph. The Store dev dependency on test support must be evaluated separately. ADR-009 permits only the Services-to-Store kernel exception. Run `cargo metadata --locked --format-version 1` from rust/ and inspect resolved normal, build and dev edges separately for each supported target and feature configuration. Run `cargo run -p xtask -- boundaries`. Reject any Core-to-Store or Services-to-consumer path in production dependencies. Archive metadata, command exit status and commit. Do not infer transitive safety from manifest names.

## Protected interface qualification

Use the existing journal_read, journal_workflow, journal_delegation, journal_trust and offline_staging handlers as integration authorities. Test revoked authority between pages, mismatched Book and cursor, changed snapshot, stale delegation, offline receipt replay and conflicting receipt. Require denial without financial disclosure or mutation. Existing pagination supports opt-in envelopes and NDJSON; preserve legacy response shapes while binding financial snapshot tokens to scope, query and authorization. Transport cursors are not proof of financial completeness. Route enumeration remains pending; inspect records.rs and router registrations before declaring coverage.

## Migration and release gates

Preserve the 29 inventoried functions, five constants and five public modules through compatibility wrappers until downstream migration is verified. Reject wrong-kind named accounts and ambiguous role matches; treat this intentional behavior change as a documented correctness fix, not silent compatibility. Test Accounting sales/purchases/returns, Banking suspense, Equity capital and API clients against both legacy and new interfaces. Add an independent consumer fixture without changing Services. Run `cargo test --locked -p vimbai_ledger_services` and downstream package tests, then workspace preflight. Run real-store concurrency, snapshot, crash/retry and offline replay qualification. Record exact commands, environment, fixtures and results. No release approval while any required gate is unexecuted or failing.


# Consolidation and implementation gate register — revision 47

## Archive audit
Pinned repository evidence: c78c0d0d4d9d1caed629ce5eb135651322d6786a (previous inspection). This revision performs archive checks only. Inventory: 723 entries, 723 unique paths, 34 top-level groups. Explicit refinement table scan: 723 matching inventory paths; 0 unmatched; 0 repeated keys across refinement tables. Literal embedding scan: 0 supporting documents not found byte-for-byte in consolidated amendment (formatting differences may account for this; retain standalone documents).

Unmatched paths: none.

Repeated refinement keys: none.

Nonliteral embedded documents: none.

## Normative precedence
Core design remains immutable and authoritative for financial validation. The service-side conflict register and this consolidation govern interpretation of earlier service amendments; supporting contracts remain traceable, not separate competing implementations. Where a conflict cannot be resolved within Services, block implementation of the affected interface and request owner review; never change Core implicitly.

| Conflict | Binding resolution | Acceptance evidence |
|---|---|---|
| Legacy signature vs stricter account classification | Preserve signature; explicitly reject wrong kind and ambiguity; migration notes identify intentional behavior changes | Old callers compile; invalid account fails before commit |
| Exact balance vs operational tolerance | Exact Money determines posting integrity; policy tolerance labels reconciliation variance only | Nonzero imbalance never posts |
| Consumer neutrality vs trusted admission | Consumers use scoped interfaces; security authority supplies evidence; no consumer self-authorization | Revoked or mismatched context denied |
| Transport cursor vs snapshot | Bind service continuation to immutable financial snapshot, query and scope; transport owns serialization | Concurrent backdated posting cannot change pinned results |
| Offline command vs commitment | Provisional commands are not committed movements; receipt proves adapter commitment | Replay does not duplicate posting |
| Sequence lag vs count | Report sequence distance separately from proven movement count | Sparse sequences do not inflate counts |
| Resource budget vs completeness | Explicit incomplete status or continuation; no false complete totals | Budget exhaustion cannot certify report |
| Compatibility vs unsafe legacy input | Reject malformed or lossy monetary inputs in canonical interfaces; legacy conversion isolated and documented | Exact decimal round-trip; no silent zero |

## Implementation waves and release gates
1. Freeze public API inventory and capture existing consumer regression fixtures before refactoring.
2. Introduce scoped typed contracts and compatibility wrappers; qualify exact account resolution and snapshot reading.
3. Implement reconciliation, history and verification using Core and Store authorities; qualify incomplete evidence and concurrent mutations.
4. Integrate offline, distributed and recovery evidence without taking ownership of execution; qualify replay and uncertain outcomes.
5. Migrate consumers individually; prove independent consumer can integrate without Services changes.
6. Run locked Cargo metadata, boundary checker, package and workspace tests, real-store concurrency and crash tests; archive results. All executable gates remain pending. No production readiness certification.

The guarded apply script is unchanged; it requires both original Git blob hashes and modifies only the Services design. No repository write or Rust execution occurred in this revision.


# Implementation handoff and failure qualification — revision 48

## Parallel archive checks
- Apply script parses as Python; both pinned hashes present: True
- 60 safe archive paths; no duplicate names.
- Existing supporting Markdown embedded: 57

## Atomic migration and rollback
Stage the design insertion on a clean checkout; verify both Git blobs before applying. Review the resulting diff and require exactly the Services design path. Do not deploy schema changes with this documentation patch. For subsequent implementation, expand schemas before migrating readers; retain old readers until compatibility evidence passes. Never roll back committed journal history. Roll back application versions only when they can read the current schema and honor current security policy; otherwise stop admission and recover forward.

## Failure qualification matrix
| Injected failure | Required observable outcome | Evidence |
|---|---|---|
| Chart revision changes between resolution and commit | Revalidate or conflict; no wrong-account commitment | concurrent real-store test |
| Adapter commits but receipt delivery fails | Resolve by idempotency identity; no second posting | crash/retry test |
| Authorization revoked during stream | Stop disclosure at next authorized boundary | protected stream test |
| Snapshot expires during continuation | Explicit expiration; never silently switch snapshot | pagination test |
| Missing partition during reconciliation | Incomplete, not reconciled | partition fault test |
| Projection checkpoint lost | Rebuild from authoritative committed history | replay comparison |
| Offline receipt for wrong Book | Reject without state mutation | adversarial receipt test |
| Resource budget exhausted | Continuation or explicit incomplete result | bounded execution test |
| Core validation fails | No adapter commit | integration test |
| Historical account renamed | Resolve historical identity at requested revision | temporal fixture |

## Independent consumer acceptance
Build a separate test consumer depending only on published Services contracts and required authoritative context providers. Use two Book types with different account roles and a third synthetic Book type without changing Services. Verify identical authorized snapshot results across direct Rust and application adapters, deny cross-Book access, exercise continuation and cancellation, and confirm no consumer-specific dependency is introduced. Keep the fixture outside production Services modules.

## Evidence and ownership
For every gate record commit, Cargo lock hash, target, feature set, adapter, test command, outcome and evidence location. Distinguish not run, failed, passed and not applicable (with justification). No gate is passed merely because its design exists. Core remains unchanged. This revision performs archive checks and defines test specifications; no checkout or Rust execution.


# Revision 49 — Application safety and qualification evidence

## Executed synthetic fixture checks

The original application script was copied into temporary directories with only the expected Git blob hashes substituted for synthetic fixtures. These tests do not establish compatibility with the actual repository baseline.

- success — passed
- core mismatch — passed
- service mismatch — passed
- Reapplication after success — rejected by baseline guard.

## Release-blocking application safeguards

The current script uses Python assertions, which are disabled under `python -O`, and writes directly to the target. Before repository application, replace assertions with explicit errors; require exactly one insertion marker; stage the new document in the same directory; preserve permissions; flush and atomically replace; verify original and final hashes; require a clean or explicitly approved working tree; and serialize concurrent writers. On failure before replacement preserve both documents. On failure after replacement report the exact resulting hash and do not overwrite concurrent edits. The repository PR must contain only the intended Services document change. Core must remain byte-identical.

## Parallel implementation qualification lanes

- Financial: exact Money, currency separation, reversal and balance conservation; compare against Core and independent reference vectors.
- Persistence: consistent snapshots, revision fences, atomic commit receipts, crash recovery and retry without duplicate posting.
- Consumer: compile existing Accounting, Banking, Equity and API call sites; exercise a new independent consumer without changing Services.
- Security: deny cross-Book access, revoked authority, forged evidence and stale authorization; verify no disclosure on failed admission.
- Release: capture pinned commit, toolchain, feature set, resolved dependencies, test logs and artifact hashes; distinguish passed, failed, blocked and not run.

No Rust tests or actual repository application were performed. The original script is retained unchanged pending hardening; do not run it with optimization enabled.


# Revision 50 — guarded application hardening

The application helper now uses explicit checks (including under Python -O), unique marker validation, cooperative exclusive locking, same-directory atomic replacement, file permission preservation, temporary-file fsync and post-replacement verification. Core is never written. Run only in an exclusively controlled checkout. The lock does not stop unrelated editors; a check-to-replace race remains with noncooperating writers. Directory durability across power loss is not guaranteed; use version control and inspect failures before retrying. A stale lock requires manual investigation. No actual repository application or Rust tests were performed.

Synthetic parallel checks passed: successful insertion with permission preservation and duplicate application rejection; wrong baseline rejection; duplicate marker rejection; existing lock rejection. All run with Python optimization enabled.


# Revision 51 — Recovery and qualification evidence

## Atomic replacement recovery

If interrupted before replacement, retain the original document and inspect the temporary file. After replacement, compare the resulting Git blob to the expected amended blob. Never automatically overwrite a divergent checkout. A stale lock requires operator confirmation that no writer remains.

## Financial acceptance matrix

Test exact zero and nonzero reconciliation, cross-currency rejection, duplicate receipts, concurrent chart changes, snapshot expiry and incomplete partitions. Record fixture, expected result, actual result and commit for every test. A missing result blocks release.

## Consumer migration

Compile existing Accounting, Banking, Equity and API consumers against unchanged legacy signatures. Add a synthetic consumer using only published interfaces; verify Book isolation and identical snapshot results. No consumer-specific branch is permitted.

## Dependency evidence

Run cargo metadata --locked --format-version 1 and cargo tree -p vimbai_ledger_services --locked in the pinned checkout. Inspect direct and transitive edges and execute xtask boundaries. Record toolchain, features and target. These commands have not been executed here.


# Reproducible handoff and evidence contract — revision 52

## Independent qualification lanes

- Design application: verify manifest, exact baseline Git blobs, unique marker, exclusive checkout and resulting Services blob. Review diff and require only the Services design path to change. Do not auto-rebase a mismatched baseline.
- Dependency lane: capture cargo metadata --locked and cargo tree for supported feature/target combinations; inspect normal, build and development edges separately. Run the existing boundary checker. Reject a store dependency in Core and reverse dependencies from Services to consumer domains.
- Financial lane: run existing consumer regressions before migration and after each increment; record exact Money inputs, expected outputs, Book and snapshot identities, and test commit. Test cross-currency rejection, exact reversal and duplicate receipt replay against real adapters.
- Security and recovery lane: test revoked authorization during pagination, crash after commit before receipt, stale chart revision and offline replay. Require explicit incomplete outcomes and verify authoritative state after restart.

## Evidence and release gates

Record each test command, source commit, environment, target, features, adapter, exit status and artifact digest. Distinguish not-run, blocked, failed and passed. A design inventory is not an executable test result. A manifest validates integrity relative to a trusted copy, not publisher authenticity. Do not release with missing mandatory evidence.

## Application recovery

If the helper is interrupted, compare the current Services blob with the original and intended output. If original, retry only after confirming no active writer and safely removing a stale lock. If intended, verify Core and inspect the diff; do not apply again. If neither, preserve the divergent file and reconcile manually. Never overwrite Core or unrelated edits. Cooperative locking is not protection against arbitrary concurrent editors.


# Revision 53 — Evidence-driven execution handoff

## Independent work lanes

| Lane | Inputs | Deliverable | Blocking condition |
|---|---|---|---|
| Baseline application | Exact Git blobs, exclusive checkout | Services-only diff and before/after Core hash | Baseline drift |
| Dependency audit | Cargo.lock and workspace | Resolved graph for supported features and targets | Forbidden edge or unresolved package |
| Consumer migration | Existing public signatures and fixtures | Compatibility test results for Accounting, Banking, Equity and API | Changed semantics without migration |
| Financial verification | Exact Money and authoritative snapshots | Executed balance, reversal, reconciliation and replay tests | Any unexplained variance |
| Security and recovery | Trusted admission and real persistence | Revocation, crash, partition and concurrent-write evidence | Unauthorized disclosure or duplicate commitment |

## Merge gate

Each lane records commit, command, environment, exit status, artifact digest and unresolved findings. Distinguish not-run, blocked, failed and passed. Design coverage is not implementation coverage. Do not merge on a missing mandatory result. A design-only PR may be reviewed separately and must not claim production readiness.

## Baseline drift protocol

If either expected Git blob changes, stop application. Compare the new Services design against all amendments; preserve new features and rebase the insertion only after review. Never rewrite Core to satisfy Services. Recompute manifest and rerun checks after any change.

## Parallel execution order

Dependency and API discovery can run independently of financial fixture preparation. Actual integration tests depend on implementation and a pinned checkout. Recovery tests require a real supported persistence backend. Merge qualification depends on all mandatory lanes; archive integrity alone is insufficient.


# Fresh baseline and application gate — revision 54

Repository Manager recursive kernel inventory at commit `c78c0d0d4d9d1caed629ce5eb135651322d6786a` returned 21 entries. Core design blob `4bea505c8c096a97584d41667e71b28d9d6495eb` (89341 bytes), Services design blob `821e08feb5764c2919e597506595d4087beed377` (103164 bytes). Both match the guarded helper. Core tree `34db9d5ceed03ba184a078e97c3bb8dc39de4570`; Services tree `a7173611e702a57e2315622e843e1652905f04ff`.

## Parallel qualification gates

- Baseline: remote Git metadata matches; raw byte checkout and actual application remain pending. Do not reconstruct raw bytes from normalized text.
- Preservation: apply in an isolated checkout at the pinned commit; record before and after Git blob IDs; require `git diff --name-only` to list only the Services design; reverse the exact insertion in memory and compare original bytes. Reject divergence rather than overriding the guard.
- Dependencies: independently execute locked Cargo metadata and boundary checks; record toolchain, target, feature set, exit status and output digest. No dependency qualification claimed from tree metadata.
- Consumer and financial testing: preserve existing fixtures before implementation; execute against actual supported stores and record snapshot identity, expected and actual Money values, and authorization outcome. Block release on missing evidence.

No remote mutation or Rust execution performed. Archive verification is independent of application qualification.


# Revision 55 — pinned baseline application evidence

Repository: Benwellonedge28/Vimbai; commit c78c0d0d4d9d1caed629ce5eb135651322d6786a. Export 2f59a835-990a-4e5f-994c-3fcc380decf5 was prepared for the two design documents. Export bytes were not accessible to the local runtime; actual application remains blocked, not passed.

## Independent execution lanes

- Baseline: extract the selected export into an isolated checkout, confirm both Git blob identifiers with git hash-object, then run apply_reconciliation.py against that checkout. Compare original and resulting Core bytes; reverse the single insertion in Services and compare original bytes. Reject any unrelated diff.
- Dependencies: run cargo metadata --locked and the boundary checker on a full pinned checkout; inspect normal, build and development edges separately. Do not infer resolved edges from manifests alone.
- Consumer migration: capture Accounting, Banking, Equity and API regression fixtures before implementation; compare error semantics and financial effects after migration. Require independent consumer integration without service source changes.
- Financial qualification: run exact Money, concurrent commitment, snapshot and replay tests on real supported stores. Record commit, toolchain, commands, exit codes and output hashes; missing evidence blocks release.

No remote writes or Rust execution occurred. The archive is a guarded design amendment, not a complete replacement document. The export is temporary and must be refreshed if expired.


# Revision 56 — Read-only baseline export verification

Run `python verify_baseline_export.py original-export.zip` before extracting or applying. The verifier requires exactly one matching entry per pinned design, rejects duplicate names, unsafe matching paths, wrong sizes and wrong Git blob hashes. It does not extract or modify any repository file. It verifies the two design files only, not the complete repository or publisher authenticity. The actual private export remains unavailable locally; a successful real-baseline run is mandatory before applying. Run the existing guarded application helper only in an exclusive checkout after verification. Record both pre/post Core hashes and the resulting Services hash. Cargo and consumer qualification remain separate release gates.


# Baseline verifier qualification — revision 57

Eight synthetic archive cases executed in parallel against the existing verifier, substituting fixture hashes in memory only. Production expected hashes and verifier bytes remain unchanged.

- valid: PASS
- missing: PASS
- duplicate: PASS
- wrong size: PASS
- wrong hash: PASS
- unsafe: PASS
- ambiguous: PASS
- prefixed: PASS

Actual private export remains unavailable. These tests do not establish actual baseline application, Rust correctness, or publisher authenticity. The verifier checks matching baseline paths, not all unrelated archive paths; do not extract untrusted archives wholesale.

---

# Revision 60 — binding consumer independence contract

## Authority and non-negotiable direction

Ledger Services is a consumer-neutral kernel service. All consumers, known or unknown, use the same published financial interfaces. No consumer is named as a required dependency, special-case branch, privileged identity, capability selector, configuration prerequisite or release condition for the service itself. Examples of current consumers are evidence of compatibility requirements, not an exhaustive approved caller list.

Production and build-time dependencies may reach the existing Core, Common and Store authority boundaries only (and approved independent general-purpose dependencies); no consumer domain, application, transport, product/book type, plugin or integration may be a dependency or indirect dependency. Store remains the execution authority and Core the validation authority. Consumer-originated commands carry trusted scope, capabilities, requested operation and validated source evidence, not a caller-specific decision rule. The service must not implement business intent, tax, payroll, billing, sales, underwriting, inventory ownership or transport workflows. A caller may supply extensible opaque identifiers for provenance, never to select privileged semantics.

## Legacy compatibility versus the canonical interface

The pinned source has six Rust modules; their manifests and direct imports have no consumer dependencies. Semantic independence is incomplete:

| Source evidence | Canonical resolution |
|---|---|
| accounts.rs:14–15, 51–96: bounded chart, first matching role/name, explicit number ignores requested kind, inherited scope cursor | Resolve a scoped, unique account using generic account role/type evidence and canonical chart revision. Caller-specific account names, fallback purposes, and eligibility come from declared chart policy, not domain branches. Never certify a partial listing. No caller-specific adapter within Services. |
| control_account.rs:31–37, 154–169: four fixed control categories, caller-supplied totals, fixed cent tolerance and bounded breaks | Generic control-reference identity, currency, snapshot, reconciliation policy and evidence; arbitrary control categories are admitted by validated configuration. Existing four strings remain legacy translation aliases, not a mandatory closed list. Core exact integrity is never weakened by operational variance tolerance. |
| integrity.rs:31–36, 45–50, 155–159: mandatory company identifier and payload-derived check data | Use Book-scoped subject reference and authoritative snapshot/evidence, with a versioned optional legacy company alias. A personal, household, community or newly defined book must not require a fictitious company. Distinguish diagnostic observation from verified integrity. |
| state_machine.rs:24–40, 54–59, 103–126: fixed states, invoice default, payload actor and read/update sequence | Canonical lifecycle evidence and approved transition policy are generic and versioned; workflow authorities own domain stages and approval rules. Require explicit document kind, trusted actor and atomic compare-and-advance; old compatibility wrapper can retain default only where the declared legacy contract requires it. Never describe a metadata state as committed posting without Core/Store receipt. |
| double_entry.rs:35–54, 301–397, 427–495: fixed catalogue, sample business templates and keyword analysis | Typed generic financial lines and Core validation remain canonical. Named templates and natural-language hints are opt-in compatibility/reference data, not consumer routing, posting authorization or proof. The current legacy catalogue is preserved while extension data belongs to authoritative classification and policy. |
| lib.rs:3–4 describes HTTP surface; API records.rs:10755–11037 calls service using handlers | Canonical interfaces are transport-neutral. HTTP and JSON compatibility sit at existing application boundary; no HTTP runtime, headers, router or endpoint authorization is implemented inside Services. |

Do not remove existing endpoints or successful valid legacy behavior on the basis of these findings. Migrate via versioned wrappers, explicitly document safety corrections, and retain evidence of real consumer compatibility. Do not change Ledger Core to satisfy a particular consumer.

## Extension protocol

An independent producer obtains Book identity and capability evidence from existing access control; resolves versioned policy and typed records through published contracts; supplies generic operation, idempotency identity and evidence; receives typed outcome, scope and snapshot identity, provenance and explicit completeness. Consumer-specific mapping happens in its own adapter. Any new producer must be able to use the same request/response contracts by configuration, without Services source, manifest, build script, deployment, enum, database schema or caller registry changes merely to recognize that producer. Genuine new financial semantics require a domain-neutral contract review, not a one-off caller branch.

## Mandatory acceptance

CI-01: independently audit declared production/build path closure; fail any unapproved internal authority or consumer path, including paths through Store/Core/Common. CI-02: inspect all production source and macros for consumer imports, identity-based dispatch, hidden feature gates and transport-specific branching; static text scanning is supplemental, not proof. CI-03: external clean consumer fixture imports only public Services APIs; no modification of Services manifest or source, compiled against pinned candidate. CI-04: two structurally different producers submit identical generic operations against the same trusted scope, policy and snapshots; financial outputs and refusals must be identical apart from permitted provenance. CI-05: inject unknown consumer id and supported generic operation; no allowlist or new branch. CI-06: unknown capability, mismatched Book and revoked authority denied regardless of consumer name. CI-07: demonstrate custom control category, non-company subject, custom document policy and chart roles without service edits. CI-08: compare all 22 legacy API routes and four current direct consumer packages against the baseline signatures and fixtures. CI-09: check no business-rule duplication, financial-state authority, or direct payment execution is introduced. CI-10: require full source and real-store testing, no inferred readiness from package graph or sample fixtures.

## Qualification state

Pinned static dependency audit and module inventory passed; semantic gaps above remain implementation work. New fixture and supplemental gate are review candidates; the Rust fixture has not been compiled in the available environment. No remote source or branch modified. This section is normative for the design, not a claim that legacy code already implements it.


### 1\. Document control

| Property                | Specification                            |
| ----------------------- | ---------------------------------------- |
| Component               | Ledger Services                          |
| Repository              | Benwellonedge28/Vimbai                   |
| Crate path              | rust/crates/kernel/ledger-services/      |
| Package                 | vimbai_ledger_services                   |
| Inspected branch        | main                                     |
| Inspected commit        | 67f8ed6d79dd7c72c1a65deb5ca514e8b0ab4f82 |
| Architecture family     | Kernel                                   |
| Language                | Safe Rust                                |
| Target design readiness | D4                                       |
| Development strategy    | Expand existing implementation           |
| Document status         | Proposed comprehensive design            |

I have retrieved the current crate inventory and actual contents of all six Rust source files and its Cargo manifest through the Mukandara Repository Manager.

The design is based on the existing implementation rather than an assumed directory structure.

### 2\. Fundamental purpose

Vimbai Ledger Services shall become the authoritative ledger-facing service layer responsible for reading, interpreting, reconciling, inspecting, tracing and independently verifying financial records using the integrity guarantees provided by `ledger-core`.

It shall serve individuals, households, communities, sole traders, companies, financial institutions, governments and international organisations across offline, self-hosted, centralised and distributed deployments.

The fundamental distinction between the two kernel crates shall remain:

### Ledger-core

Financial integrity authority

Determines whether financial effects and records satisfy authoritative financial invariants.

Pure, deterministic and store-free.

### Ledger-services

Financial record service authority

Reads authoritative financial history, resolves account references, reconciles balances, coordinates ledger verification and manages existing financial document lifecycle services.

Store-aware and Book-scoped.

Database adapter

Provides durable records, transactional execution, snapshots, concurrency and persistence.

Ledger-services must not become another posting engine, accounting domain, database engine or competing source of financial truth.

### 3\. Actual existing repository structure

The current repository contains:

```text
rust/crates/kernel/ledger-services/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── accounts.rs
    ├── control_account.rs
    ├── double_entry.rs
    ├── integrity.rs
    └── state_machine.rs
```

### 3.1 Existing dependencies

The actual Cargo manifest declares:

```toml
[dependencies]
vimbai-ledger-core = { path = "../ledger-core" }
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The existing crate description explicitly identifies double-entry rules, control-account reconciliation, financial integrity checks and document state management as its responsibilities.

Its crate root already declares:

```rust
#![forbid(unsafe_code)]
```

### 3.2 Existing source inventory

| File               | Size         | Existing responsibility                                 |
| ------------------ | ------------ | ------------------------------------------------------- |
| lib.rs             | 2,157 bytes  | Crate interfaces and boundaries                         |
| accounts.rs        | 5,202 bytes  | Account-purpose resolution                              |
| control_account.rs | 12,342 bytes | Reconciliation errors and reports                       |
| double_entry.rs    | 23,212 bytes | Accounting reference services and validation delegation |
| integrity.rs       | 10,593 bytes | Financial integrity checks and reports                  |
| state_machine.rs   | 7,958 bytes  | Financial document lifecycle                            |
| Cargo.toml         | 620 bytes    | Package and dependencies                                |
| Total              | 62,084 bytes | Existing crate contents                                 |

Repository evidence: [Ledger-services at the inspected commit](https://github.com/Benwellonedge28/Vimbai/tree/67f8ed6d79dd7c72c1a65deb5ca514e8b0ab4f82/rust/crates/kernel/ledger-services?utm_source=chatgpt.com).

### 4\. Verified existing weaknesses

The existing crate is not empty. It already provides useful functionality, but several concrete weaknesses must be addressed.

### 4.1 Account resolution

The existing `accounts.rs` provides:

* `account_named`

* `account_for_purpose`

* `account_name`

Account-purpose resolution prioritises assigned roles, with name-based compatibility for older Books.

However, its account retrieval contains:

```rust
Records::new(graph, LEDGER_ACCOUNT).list(scope, 2000)
```

This fixed retrieval limit means an account-resolution operation may not examine every eligible account in a sufficiently large Book.

Required improvements include indexed account-purpose resolution, explicit ambiguity detection, pagination, historical role assignments and removal of silent name-based fallback from authoritative paths after migration.

### 4.2 Control-account reconciliation

The existing `control_account.rs` supports reconciliation errors, error resolution, reconciliation reports and summaries.

Verified weaknesses include:

| Finding                                  | Required correction                                   |
| ---------------------------------------- | ----------------------------------------------------- |
| Fixed 2,000-record retrieval             | Complete paginated or indexed retrieval               |
| Fixed four-control-account catalogue     | Extensible control-account relationships              |
| Fixed seven-error-type catalogue         | Versioned reconciliation classifications              |
| Hardcoded 0.01 tolerance                 | Exact comparison and explicit reconciliation policies |
| Invalid stored variance can become zero  | Report invalid financial evidence explicitly          |
| Reconciliation compares supplied figures | Obtain authoritative ledger and subsidiary evidence   |

A reconciliation tolerance may be legitimate for a particular operational policy. It must never redefine the ledger's exact double-entry invariant.

### 4.3 Financial integrity

The existing `integrity.rs` exposes:

* `check_balance`

* `check_hash`

* `check_completeness`

* `integrity_report`

Its current design allows the caller to supply both sides of several integrity checks.

That is useful for diagnostic calculations, but it is insufficient for independently establishing the integrity of authoritative financial records.

A caller supplying identical debit and credit totals does not prove that the stored ledger is balanced.

The service must distinguish caller-supplied diagnostic checks from authoritative ledger verification.

### 4.4 Financial document state machine

The existing `state_machine.rs` implements six states:

```text
draft
pending_approval
approved
posted
cancelled
archived
```

It records transition history and prevents several invalid transitions.

However, the existing implementation reads the document, checks the transition, modifies the history and updates the record. The inspected function does not itself establish an atomic compare-and-swap transition contract.

It also accepts an actor identifier from the supplied request.

The following must therefore be strengthened:

* Trusted actor evidence.

* Concurrent transition protection.

* Approval binding to exact document contents.

* Posting receipt verification.

* Immutable transition evidence.

* Idempotent transitions.

* Policy-driven lifecycle extensions.

A document entering the `posted` state must correspond to an authoritative committed financial effect, not merely a successful document-status update.

### 4.5 Double-entry reference service

The existing `double_entry.rs` already delegates journal validation to `vimbai_ledger_core::validate_money_lines`.

That delegation must be preserved.

The existing service also contains a fixed account-type catalogue, journal templates, accounting equation descriptions, normal-balance classifications and transaction suggestions.

These reference capabilities require reconciliation with the accounting domain's future policy architecture. They must not become a competing implementation of accounting standards.

### 5\. Binding architectural decisions

The current repository's documentation index confirms several decisions directly relevant to this crate.

| Decision | Ledger-services requirement                                          |
| -------- | -------------------------------------------------------------------- |
| ADR-002  | Ledger-core remains the sole posting authority                       |
| ADR-007  | Respect PostgreSQL and on-device SQLite storage architecture         |
| ADR-009  | Ledger-services may read the store; ledger-core remains store-free   |
| ADR-010  | Respect organisation tenancy and Book ownership                      |
| ADR-011  | Use established numbered schema migrations                           |
| ADR-012  | A Book is kept in one money; exchange differences are reported       |
| ADR-013  | Reports are views over arbitrary financial windows                   |
| ADR-014  | Business-specific measures and labels belong to Book data            |
| ADR-015  | Ledgers are created when needed; control accounts are never invented |
| ADR-016  | Respect the existing engine and clock-driven processing model        |
| ADR-017  | Measures are Book-defined and validated against the chart            |
| ADR-018  | Resolve accounts by purpose rather than name                         |

The repository explicitly permits one dependency exception for `vimbai_ledger_services` to consume `vimbai_store`.

That exception must not be used to introduce unrelated infrastructure or a second financial posting authority.

Repository references:

[Dependency rules](https://github.com/Benwellonedge28/Vimbai/blob/67f8ed6d79dd7c72c1a65deb5ca514e8b0ab4f82/docs/architecture/dependency-rules.md?utm_source=chatgpt.com) · [Roadmap](https://github.com/Benwellonedge28/Vimbai/blob/67f8ed6d79dd7c72c1a65deb5ca514e8b0ab4f82/docs/ROADMAP.md?utm_source=chatgpt.com) · [Documentation index](https://github.com/Benwellonedge28/Vimbai/blob/67f8ed6d79dd7c72c1a65deb5ca514e8b0ab4f82/docs/README.md?utm_source=chatgpt.com)

### 6\. Comprehensive proposed directory structure

The following expands the existing crate without renaming its package or introducing a separate V2 implementation.

```text
rust/crates/kernel/ledger-services/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── accounts.rs
│   ├── control_account.rs
│   ├── double_entry.rs
│   ├── integrity.rs
│   ├── state_machine.rs
│   ├── foundation/
│   ├── context/
│   ├── account_resolution/
│   ├── account_reference/
│   ├── principles/
│   ├── journal_read/
│   ├── ledger_read/
│   ├── balances/
│   ├── trial_balance/
│   ├── subsidiary_ledgers/
│   ├── reconciliation/
│   ├── control_accounts/
│   ├── financial_integrity/
│   ├── history/
│   ├── temporal/
│   ├── lifecycle/
│   ├── transaction_trace/
│   ├── corrections/
│   ├── financial_evidence/
│   ├── projections/
│   ├── ledger_views/
│   ├── queries/
│   ├── snapshots/
│   ├── verification/
│   ├── financial_diagnostics/
│   ├── recovery_verification/
│   ├── portability/
│   ├── offline_verification/
│   ├── distributed_verification/
│   ├── security_context/
│   ├── resource_management/
│   ├── performance/
│   ├── compatibility/
│   └── diagnostics/
├── tests/
├── benches/
└── examples/
```

The five existing functional source files shall remain compatibility entry points during migration. Their implementations shall gradually delegate to the appropriate expanded modules.

The proposed modules represent logical ownership boundaries. Files shall only be introduced where they contain substantive functionality or necessary contracts, not empty placeholders.

### 7\. Responsibility separation

| Capability                         | Authoritative owner                            |
| ---------------------------------- | ---------------------------------------------- |
| Posting validation                 | Ledger-core                                    |
| Exact monetary representation      | Common                                         |
| Financial record retrieval         | Ledger-services                                |
| Account-purpose resolution         | Ledger-services                                |
| Chart-of-accounts management       | Accounting                                     |
| Control-account reconciliation     | Ledger-services                                |
| Financial integrity inspection     | Ledger-services                                |
| Cryptographic commitment semantics | Ledger-core                                    |
| Historical financial queries       | Ledger-services                                |
| Financial statement preparation    | Accounting and applicable reporting components |
| Accounting policy management       | Accounting                                     |
| Regulatory conformance             | Compliance and accounting                      |
| Independent audit engagements      | Audit                                          |
| Document storage                   | Existing document components                   |
| Financial document lifecycle       | Existing ledger-services responsibility        |
| Database transactions              | Database adapters                              |
| Synchronization execution          | Offline-sync                                   |
| Authentication                     | Identity                                       |
| Authorization                      | RBAC, ABAC and security                        |
| Cross-domain orchestration         | Application                                    |
| Runtime scheduling                 | Runtime and worker                             |
| Payment execution                  | Outside ledger-services                        |

Ledger-services shall consume these authorities through approved interfaces or caller-provided trusted context. It shall not import domain or platform crates in violation of R2.

### 8\. Foundation

```text
foundation/
├── mod.rs
├── types.rs
├── identifiers.rs
├── references.rs
├── scope.rs
├── versions.rs
├── capabilities.rs
├── errors.rs
├── results.rs
├── completeness.rs
├── consistency.rs
├── provenance.rs
└── contracts.rs
```

| File            | Responsibility                                              |
| --------------- | ----------------------------------------------------------- |
| types.rs        | Ledger-service-specific vocabulary                          |
| identifiers.rs  | Service identifier semantics using common primitives        |
| references.rs   | References to accounts, journals, transactions and evidence |
| scope.rs        | Book and organisation scope requirements                    |
| versions.rs     | Service contract versions                                   |
| capabilities.rs | Supported service capabilities                              |
| errors.rs       | Structured service failures                                 |
| results.rs      | Typed service outcomes                                      |
| completeness.rs | Distinguish complete and incomplete financial results       |
| consistency.rs  | Financial read-consistency semantics                        |
| provenance.rs   | Source and calculation provenance                           |
| contracts.rs    | Shared ledger-service interfaces                            |

The foundation shall reuse existing `vimbai_common` types.

It must not create a second monetary representation, identifier system or general-purpose error framework.

### 9\. Financial service context

```text
context/
├── mod.rs
├── request.rs
├── book_context.rs
├── organisation_context.rs
├── caller_context.rs
├── financial_context.rs
├── currency_context.rs
├── temporal_context.rs
├── policy_context.rs
├── snapshot_context.rs
├── consistency_context.rs
├── execution_context.rs
├── evidence_context.rs
└── validation.rs
```

Every financial service operation shall execute within an explicit context.

| Context      | Purpose                                           |
| ------------ | ------------------------------------------------- |
| Organisation | Establish tenant ownership                        |
| Book         | Establish financial scope                         |
| Caller       | Bind the authorised requesting principal          |
| Currency     | Establish the Book's accounting denomination      |
| Temporal     | Establish the requested financial window          |
| Policy       | Identify applicable policy revisions              |
| Snapshot     | Establish a consistent financial history boundary |
| Evidence     | Identify authoritative information sources        |
| Execution    | Establish resource and consistency requirements   |

The service must not accept arbitrary client-provided organisation, Book or actor identifiers as sufficient evidence of authority.

### 10\. Account-purpose resolution

Expansion of the existing `accounts.rs`.

```text
account_resolution/
├── mod.rs
├── request.rs
├── resolver.rs
├── result.rs
├── purpose.rs
├── purpose_reference.rs
├── role_reference.rs
├── resolution_policy.rs
├── candidates.rs
├── eligibility.rs
├── ambiguity.rs
├── missing_account.rs
├── inactive_account.rs
├── historical_resolution.rs
├── resolution_evidence.rs
├── batch_resolution.rs
├── lookup/
│   ├── mod.rs
│   ├── by_identifier.rs
│   ├── by_purpose.rs
│   ├── by_role.rs
│   ├── by_reference.rs
│   └── paginated.rs
└── compatibility/
    ├── mod.rs
    ├── legacy_name_lookup.rs
    ├── legacy_role_mapping.rs
    ├── migration_evidence.rs
    └── deprecation.rs
```

### 10.1 Resolution requirements

Account resolution shall operate according to ADR-018.

An account's purpose, not its displayed name, shall determine its financial use.

For example, an account named "Cash at Bank" could be renamed to "Operating Bank Account" without changing its financial purpose.

Financial operation

Record depreciation

Resolve required account purposes

Depreciation expense

Book-defined account reference

Accumulated depreciation

Book-defined account reference

Return resolved account identities

The accounting domain constructs the proposed journal; ledger-core validates it.

### 10.2 Resolution outcomes

| Outcome               | Meaning                                                   |
| --------------------- | --------------------------------------------------------- |
| Resolved              | An eligible account was identified                        |
| Not configured        | Required purpose has no assigned account                  |
| Ambiguous             | Multiple eligible accounts exist without a selection rule |
| Inactive              | Assigned account is no longer eligible                    |
| Scope mismatch        | Account belongs to an incompatible financial scope        |
| Historical resolution | Account resolved using an earlier applicable assignment   |
| Incomplete            | Required evidence could not be obtained                   |

No arbitrary first-match selection shall be permitted where multiple accounts satisfy the same purpose without an applicable selection policy.

### 10.3 Legacy compatibility

The existing name-based fallback shall be retained only during an explicitly managed compatibility period.

Older Books shall be migrated without losing financial history.

Ledger-services shall not silently invent missing control accounts or rewrite historical account identities.

### 11\. Account reference services

```text
account_reference/
├── mod.rs
├── descriptor.rs
├── classification.rs
├── normal_balance.rs
├── hierarchy_reference.rs
├── parent_reference.rs
├── control_reference.rs
├── subsidiary_reference.rs
├── status.rs
├── effective_assignment.rs
├── historical_descriptor.rs
├── reference_validation.rs
└── lookup.rs
```

This module shall expose financial account information needed by ledger-facing services.

It shall not independently manage the chart of accounts.

Account creation, account restructuring, account classification policies and account lifecycle administration remain with the appropriate accounting components.

### 12\. Double-entry principles service

Expansion of the existing `double_entry.rs`.

```text
principles/
├── mod.rs
├── catalogue.rs
├── account_types.rs
├── normal_balance.rs
├── accounting_equation.rs
├── account_rules.rs
├── reference_examples.rs
├── validation_service.rs
├── validation_response.rs
├── templates/
│   ├── mod.rs
│   ├── reference.rs
│   ├── catalogue.rs
│   ├── version.rs
│   ├── parameters.rs
│   ├── rendering.rs
│   └── validation.rs
├── suggestions/
│   ├── mod.rs
│   ├── request.rs
│   ├── result.rs
│   ├── candidate.rs
│   ├── ambiguity.rs
│   └── explanation.rs
└── compatibility/
    ├── mod.rs
    ├── legacy_account_types.rs
    ├── legacy_templates.rs
    └── legacy_responses.rs
```

### 12.1 Existing public interfaces

The existing service exposes functions including:

```text
normal_balance
category
validate_entry
calculate_entry
account_rules
account_types
journal_template
analyze_transaction
accounting_equation
balance_type
```

These interfaces shall be reconciled with the expanded architecture rather than independently duplicated.

### 12.2 Accounting reference capabilities

The service may explain:

* Debit and credit behaviour.

* Normal account balances.

* Accounting equations.

* Reference journal structures.

* Compound journal examples.

* Financial classification concepts.

* Reasons for journal validation failures.

For example:

Assets = Liabilities + Equity

However, applicable recognition, measurement and accounting-policy decisions must come from the authoritative accounting domain.

### 12.3 Journal validation delegation

```text
Caller
  │
  ▼
Ledger-services validation interface
  │
  ├── Obtain applicable financial context
  ├── Translate exact financial inputs
  │
  ▼
Ledger-core authoritative validator
  │
  ▼
Ledger-services response and explanation
```

Ledger-services shall never independently redefine whether an authoritative monetary journal is balanced.

Suggested journal templates shall remain proposals until validated and committed through the authorised posting workflow.

### 13\. Journal reading services

```text
journal_read/
├── mod.rs
├── request.rs
├── descriptor.rs
├── journal_reader.rs
├── line_reader.rs
├── journal_detail.rs
├── journal_summary.rs
├── journal_reference.rs
├── source_reference.rs
├── filters.rs
├── ordering.rs
├── pagination.rs
├── streaming.rs
├── completeness.rs
├── readers/
│   ├── mod.rs
│   ├── by_identifier.rs
│   ├── by_transaction.rs
│   ├── by_account.rs
│   ├── by_source.rs
│   ├── by_period.rs
│   ├── by_effective_date.rs
│   └── by_recording_time.rs
└── verification/
    ├── mod.rs
    ├── scope.rs
    ├── structure.rs
    ├── completeness.rs
    └── evidence.rs
```

Journal reading shall support both individual journal inspection and large-scale financial history retrieval.

Users shall be able to retrieve journals according to account, source, transaction, accounting date, recording time, applicable dimensions and other authorised financial classifications.

### 13.1 Journal result requirements

A journal result shall include applicable:

| Information           | Purpose                          |
| --------------------- | -------------------------------- |
| Journal identity      | Stable reference                 |
| Financial lines       | Exact debit and credit movements |
| Book identity         | Financial scope                  |
| Source reference      | Transaction origin               |
| Effective date        | Accounting interpretation        |
| Recording time        | Historical interpretation        |
| Currency              | Monetary denomination            |
| Correction references | Reversal and adjustment history  |
| Integrity evidence    | Verification                     |
| Completeness status   | Whether the result is complete   |

No incomplete journal shall be represented as a complete authoritative record.

### 14\. General ledger reading

```text
ledger_read/
├── mod.rs
├── ledger_reference.rs
├── request.rs
├── reader.rs
├── account_ledger.rs
├── general_ledger.rs
├── ledger_entry.rs
├── ledger_window.rs
├── opening_position.rs
├── closing_position.rs
├── movements.rs
├── running_position.rs
├── filters.rs
├── ordering.rs
├── pagination.rs
├── streaming.rs
├── historical_reader.rs
├── consistency.rs
└── completeness.rs
```

The general ledger service shall read authoritative posted financial effects and present consistent ledger views.

It shall not maintain a competing general ledger.

### 14.1 Continuous financial access

Users must be able to inspect financial records at any supported time without waiting for monthly or annual closing.

### Illustrative ledger window

HourDayMonthYear

Daily financial movement window

Opening balance

$850.00

Debits

$500.00

Credits

$250.00

Closing balance

### $1,100.00

Illustrative debit-normal account. All windows end at the same financial position; no period closure is required to read them.

This supports the existing ADR-013 principle that a report is a view over a financial window.

Closing a period establishes accounting controls. It must not be a prerequisite for obtaining financial information.

### 15\. Financial balance services

```text
balances/
├── mod.rs
├── request.rs
├── balance_reader.rs
├── balance_result.rs
├── balance_basis.rs
├── opening_balance.rs
├── closing_balance.rs
├── running_balance.rs
├── debit_total.rs
├── credit_total.rs
├── net_movement.rs
├── normal_balance.rs
├── historical_balance.rs
├── currency_balance.rs
├── dimension_balance.rs
├── account_group_balance.rs
├── batch_balances.rs
├── snapshot_binding.rs
├── derived_balance.rs
├── discrepancy.rs
└── verification.rs
```

### 15.1 Financial balance requirements

For a debit-normal account:

B_c=B_o+D-C

For a credit-normal account:

B_c=B_o+C-D

Where:

* is the closing balance.

* is the opening balance.

* is the total debit movement.

* is the total credit movement.

The authoritative financial calculation and integrity primitives shall be reused rather than duplicated.

Balance services shall support exact values at arbitrary financial dates and consistent snapshot boundaries.

### 15.2 Derived balance authority

A cached or projected balance shall never become an independent source of financial truth.

Where a derived balance differs from authoritative journal history, the discrepancy shall be exposed, investigated and corrected through the appropriate projection or recovery mechanism.

### 16\. Trial balance services

```text
trial_balance/
├── mod.rs
├── request.rs
├── result.rs
├── builder.rs
├── account_rows.rs
├── opening_trial_balance.rs
├── movement_trial_balance.rs
├── closing_trial_balance.rs
├── adjusted_trial_balance.rs
├── historical_trial_balance.rs
├── dimension_trial_balance.rs
├── completeness.rs
├── discrepancy.rs
├── snapshot_binding.rs
└── verification.rs
```

The trial balance service shall provide consistent ledger-level financial totals.

### Illustrative trial balance

| Account     | Debit  | Credit |
| ----------- | ------ | ------ |
| Bank        | 12,000 | —      |
| Receivables | 3,000  | —      |
| Inventory   | 5,000  | —      |
| Expenses    | 2,000  | —      |
| Payables    | —      | 4,000  |
| Capital     | —      | 10,000 |
| Revenue     | —      | 8,000  |
| Total       | 22,000 | 22,000 |

Debit and credit totals agree

Balance agreement alone does not prove that every transaction is correctly classified or authorised.

Where an existing accounting component already exposes trial balance functionality, its ledger aggregation should consume this shared service after caller reconciliation.

No competing trial balance implementation shall be introduced.

### 17\. Subsidiary ledger services

```text
subsidiary_ledgers/
├── mod.rs
├── reference.rs
├── relationship.rs
├── reader.rs
├── movements.rs
├── balances.rs
├── control_relationship.rs
├── completeness.rs
├── snapshot_binding.rs
├── discrepancy.rs
├── views/
│   ├── mod.rs
│   ├── entity_view.rs
│   ├── account_view.rs
│   ├── transaction_view.rs
│   └── dimension_view.rs
└── verification/
    ├── mod.rs
    ├── relationship.rs
    ├── scope.rs
    ├── balance.rs
    └── completeness.rs
```

The service shall support generic subsidiary ledger relationships without independently implementing accounts receivable, accounts payable, inventory, fixed assets, payroll or other business domains.

Business domains remain responsible for their source records and financial workflows.

Ledger-services shall establish whether their financial representations reconcile with the corresponding general ledger control accounts.

### 18\. Control-account reconciliation

Expansion of the existing `control_account.rs`.

```text
control_accounts/
├── mod.rs
├── reference.rs
├── descriptor.rs
├── relationship.rs
├── relationship_version.rs
├── relationship_reader.rs
├── control_balance.rs
├── subsidiary_balance.rs
├── expected_balance.rs
├── actual_balance.rs
├── variance.rs
├── reconciliation_policy.rs
├── reconciliation_result.rs
├── classifications/
│   ├── mod.rs
│   ├── control_type.rs
│   ├── error_type.rs
│   ├── severity.rs
│   └── catalogue.rs
├── errors/
│   ├── mod.rs
│   ├── record.rs
│   ├── reader.rs
│   ├── registration.rs
│   ├── assignment.rs
│   ├── resolution.rs
│   ├── write_off_reference.rs
│   └── history.rs
├── reports/
│   ├── mod.rs
│   ├── report.rs
│   ├── builder.rs
│   ├── snapshot.rs
│   ├── summary.rs
│   ├── reader.rs
│   └── completeness.rs
└── verification/
    ├── mod.rs
    ├── relationship.rs
    ├── balance.rs
    ├── evidence.rs
    └── result.rs
```

### 18.1 Extensible control relationships

The existing fixed control-account catalogue shall become extensible through authorised financial configuration.

Potential relationships include:

| Control account          | Subsidiary financial evidence  |
| ------------------------ | ------------------------------ |
| Receivables              | Customer balances              |
| Payables                 | Supplier balances              |
| Inventory                | Inventory financial movements  |
| Fixed assets             | Asset carrying values          |
| Accumulated depreciation | Asset depreciation records     |
| Payroll liabilities      | Payroll obligations            |
| Tax liabilities          | Tax obligations                |
| Loans                    | Loan balances                  |
| Funds                    | Fund-level financial balances  |
| Suspense                 | Unresolved financial movements |

These are examples of supported relationships, not a mandatory fixed catalogue.

The kernel shall never create control accounts simply because a reconciliation service expects them.

### 18.2 Reconciliation equation

Variance = Actual-Expected

Both signed and absolute variance shall be available where applicable.

### Control-account reconciliation example

General ledger control account

$50,000

Subsidiary ledger total

$49,500

Unreconciled variance

### $500

Both figures must come from compatible authoritative financial snapshots.

### 18.3 Reconciliation status

| Status                  | Meaning                                            |
| ----------------------- | -------------------------------------------------- |
| Exactly reconciled      | Exact variance is zero                             |
| Within policy tolerance | Nonzero variance falls within an explicit policy   |
| Unreconciled            | Variance requires investigation                    |
| Incomplete              | Required records are unavailable                   |
| Stale                   | Evidence does not represent the requested snapshot |
| Invalid                 | Financial evidence failed validation               |

A nonzero difference must remain visible even when an operational policy permits it.

### 19\. General reconciliation engine

```text
reconciliation/
├── mod.rs
├── request.rs
├── context.rs
├── result.rs
├── session.rs
├── reconciliation_reference.rs
├── evidence.rs
├── variance.rs
├── tolerance_policy.rs
├── completeness.rs
├── consistency.rs
├── matching/
│   ├── mod.rs
│   ├── reference_match.rs
│   ├── exact_amount_match.rs
│   ├── identity_match.rs
│   ├── date_constraints.rs
│   ├── candidate.rs
│   ├── ambiguity.rs
│   └── unmatched.rs
├── discrepancies/
│   ├── mod.rs
│   ├── missing_record.rs
│   ├── duplicate_record.rs
│   ├── amount_mismatch.rs
│   ├── currency_mismatch.rs
│   ├── classification_mismatch.rs
│   ├── timing_difference.rs
│   └── scope_mismatch.rs
├── sessions/
│   ├── mod.rs
│   ├── initiation.rs
│   ├── progress.rs
│   ├── checkpoint.rs
│   ├── completion.rs
│   └── history.rs
└── verification/
    ├── mod.rs
    ├── matching.rs
    ├── evidence.rs
    ├── completeness.rs
    └── result.rs
```

The reconciliation engine shall provide reusable ledger-level comparison capabilities.

Specialised bank reconciliation, inventory reconciliation, insurance reconciliation and other domain-specific workflows shall remain with their respective owners.

### 19.1 Reconciliation safety

The service must not automatically post an adjustment merely because a discrepancy was detected.

Retrieve authoritative financial evidence

Compare compatible financial positions

Identify and classify discrepancies

Produce reconciliation findings

Submit proposed correction to the appropriate accounting workflow

Verify the resulting committed financial effects

The final financial correction shall pass through ledger-core and the established authoritative posting path.

### 20\. Financial integrity services

Expansion of the existing `integrity.rs`.

```text
financial_integrity/
├── mod.rs
├── request.rs
├── context.rs
├── result.rs
├── engine.rs
├── check_reference.rs
├── check_catalogue.rs
├── check_scope.rs
├── check_status.rs
├── evidence.rs
├── assurance.rs
├── completeness.rs
├── checks/
│   ├── mod.rs
│   ├── journal_balance.rs
│   ├── trial_balance.rs
│   ├── account_balance.rs
│   ├── journal_structure.rs
│   ├── hash_integrity.rs
│   ├── history_continuity.rs
│   ├── record_completeness.rs
│   ├── duplicate_identity.rs
│   ├── reference_integrity.rs
│   ├── correction_integrity.rs
│   ├── currency_integrity.rs
│   ├── scope_integrity.rs
│   ├── period_integrity.rs
│   └── projection_integrity.rs
├── execution/
│   ├── mod.rs
│   ├── plan.rs
│   ├── runner.rs
│   ├── batch.rs
│   ├── incremental.rs
│   ├── checkpoint.rs
│   ├── progress.rs
│   └── cancellation.rs
├── findings/
│   ├── mod.rs
│   ├── finding.rs
│   ├── classification.rs
│   ├── severity.rs
│   ├── affected_records.rs
│   ├── evidence.rs
│   └── remediation_reference.rs
└── reports/
    ├── mod.rs
    ├── report.rs
    ├── summary.rs
    ├── coverage.rs
    ├── limitations.rs
    ├── historical_report.rs
    └── reader.rs
```

### 20.1 Authoritative versus diagnostic checks

| Check mode                             | Assurance                                       |
| -------------------------------------- | ----------------------------------------------- |
| Caller-supplied figures                | Diagnostic comparison only                      |
| Authoritative stored records           | Financial record verification                   |
| Stored records with complete snapshot  | Consistent snapshot verification                |
| Stored history with trusted checkpoint | Stronger historical integrity evidence          |
| Independently verified evidence bundle | Independent verification within stated coverage |

The existing caller-supplied integrity endpoints may remain available for diagnostic purposes.

They must not be represented as independently verified financial audits.

### 20.2 Continuous integrity monitoring

The service shall be capable of performing targeted or comprehensive checks over authorised Books.

Potential findings include:

* Unbalanced financial journals.

* Duplicate transaction identities.

* Missing journal records.

* Broken account references.

* Incorrect reversal relationships.

* Invalid hash commitments.

* Unexpected history forks.

* Currency inconsistencies.

* Financial scope mismatches.

* Projection discrepancies.

* Missing reconciliation evidence.

* Invalid historical metadata.

Ledger-core shall remain responsible for evaluating the underlying authoritative financial invariants.

The worker or runtime shall remain responsible for scheduling periodic verification.

### 21\. Financial history

```text
history/
├── mod.rs
├── history_reference.rs
├── request.rs
├── reader.rs
├── entry_history.rs
├── account_history.rs
├── transaction_history.rs
├── correction_history.rs
├── lifecycle_history.rs
├── source_history.rs
├── historical_metadata.rs
├── sequence.rs
├── ordering.rs
├── history_segment.rs
├── continuity.rs
├── pagination.rs
├── streaming.rs
├── completeness.rs
└── verification.rs
```

Financial history shall be append-oriented and independently inspectable.

The service shall support reconstruction of financial positions without silently discarding historical corrections, superseded classifications or policy revisions.

It must not permit destructive modification of posted financial history.

### 22\. Financial time machine

```text
temporal/
├── mod.rs
├── request.rs
├── effective_time.rs
├── recorded_time.rs
├── transaction_time.rs
├── approval_time.rs
├── synchronisation_time.rs
├── financial_window.rs
├── historical_position.rs
├── historical_policy.rs
├── historical_classification.rs
├── historical_currency.rs
├── bitemporal/
│   ├── mod.rs
│   ├── query.rs
│   ├── effective_view.rs
│   ├── recorded_view.rs
│   ├── as_known_at.rs
│   ├── as_effective_at.rs
│   ├── subsequent_adjustments.rs
│   └── comparison.rs
└── verification/
    ├── mod.rs
    ├── temporal_scope.rs
    ├── historical_completeness.rs
    └── evidence.rs
```

### 22.1 Bitemporal financial reporting

The service shall distinguish between:

* What was financially effective at a particular date.

* What the organisation knew or had recorded at a particular date.

### Historical financial position example

Both historical answers remain available. The subsequent adjustment does not erase the originally reported position.

This shall enable questions such as:

| Question                                  | Required query                       |
| ----------------------------------------- | ------------------------------------ |
| What was our position on 31 December?     | Effective-date view                  |
| What did we believe it was on 15 January? | Recorded-time view                   |
| What changed afterwards?                  | Subsequent adjustments               |
| Which policies applied?                   | Historical policy references         |
| Who authorised the correction?            | Historical approval evidence         |
| Can the original report be reproduced?    | Original snapshot and policy binding |

The database shall provide temporal persistence. Ledger-core shall define temporal integrity semantics. Ledger-services shall coordinate the corresponding financial queries.

### 23\. Financial document lifecycle

Expansion of the existing `state_machine.rs`.

```text
lifecycle/
├── mod.rs
├── document_reference.rs
├── document_revision.rs
├── state.rs
├── state_reference.rs
├── state_catalogue.rs
├── lifecycle_policy.rs
├── lifecycle_version.rs
├── transition.rs
├── transition_request.rs
├── transition_result.rs
├── transition_context.rs
├── preconditions.rs
├── postconditions.rs
├── actor_evidence.rs
├── revision_binding.rs
├── idempotency.rs
├── concurrency.rs
├── posting_receipt.rs
├── history/
│   ├── mod.rs
│   ├── event.rs
│   ├── reader.rs
│   ├── ordering.rs
│   ├── evidence.rs
│   └── verification.rs
├── transitions/
│   ├── mod.rs
│   ├── create_draft.rs
│   ├── submit.rs
│   ├── return_for_revision.rs
│   ├── approve.rs
│   ├── cancel.rs
│   ├── confirm_posting.rs
│   └── archive.rs
└── verification/
    ├── mod.rs
    ├── allowed_transition.rs
    ├── revision.rs
    ├── actor.rs
    ├── approval.rs
    ├── posting.rs
    └── history.rs
```

### 23.1 Existing lifecycle expanded safely

Existing six-state model. Approval and posting requirements must be strengthened without confusing document status with ledger commitment.

### 23.2 Mandatory transition conditions

| Transition          | Required evidence                                |
| ------------------- | ------------------------------------------------ |
| Create draft        | Authorised document creation                     |
| Submit              | Valid document revision                          |
| Approve             | Trusted approval evidence bound to that revision |
| Return for revision | Authorised review decision                       |
| Cancel              | Applicable cancellation policy                   |
| Confirm posting     | Authoritative committed posting receipt          |
| Archive             | Eligible document state                          |

A change to an approved financial document shall invalidate or require reconsideration of applicable approvals.

Archiving shall not delete financial records.

### 23.3 Concurrency protection

Concurrent approvals and document modifications must not overwrite one another's transition history.

The database adapter shall enforce the necessary atomic revision and transition preconditions.

Ledger-services shall define the expected transition state and verify the returned outcome.

It shall not independently implement database locking.

### 24\. Financial transaction tracing

```text
transaction_trace/
├── mod.rs
├── request.rs
├── transaction_reference.rs
├── source_reference.rs
├── journal_reference.rs
├── trace_reader.rs
├── trace_graph.rs
├── financial_effects.rs
├── source_documents.rs
├── approval_references.rs
├── related_transactions.rs
├── correction_links.rs
├── settlement_links.rs
├── lifecycle_links.rs
├── integrity_links.rs
├── cross_book_references.rs
├── completeness.rs
└── verification.rs
```

The service shall enable authorised users to trace a financial movement back to its originating evidence.

Source document

Invoice, receipt or other financial evidence

Financial transaction

Authoritative operation identity

Posted journal

Exact financial effects

General ledger

Account-level movements

Financial position

Derived balance or reporting figure

Traceability must operate in both directions.

A user inspecting a financial figure should be able to identify its contributing financial movements, subject to access permissions and available evidence.

### 25\. Corrections and reversal inspection

```text
corrections/
├── mod.rs
├── correction_reference.rs
├── reader.rs
├── original_journal.rs
├── reversal_journal.rs
├── adjustment_journal.rs
├── reclassification_journal.rs
├── correction_chain.rs
├── cumulative_effect.rs
├── remaining_effect.rs
├── historical_impact.rs
├── policy_reference.rs
├── approval_reference.rs
└── verification.rs
```

This module shall inspect and explain existing financial corrections.

It shall not implement a competing reversal validator.

Exact reversal correctness remains with ledger-core.

Business decisions to reverse, adjust, reclassify or restate financial transactions remain with the appropriate accounting workflows.

### 26\. Financial evidence services

```text
financial_evidence/
├── mod.rs
├── evidence_reference.rs
├── evidence_type.rs
├── evidence_manifest.rs
├── provenance.rs
├── source_binding.rs
├── journal_binding.rs
├── transaction_binding.rs
├── account_binding.rs
├── policy_binding.rs
├── snapshot_binding.rs
├── approval_binding.rs
├── correction_binding.rs
├── integrity_binding.rs
├── completeness.rs
├── reader.rs
└── verification.rs
```

Financial evidence shall establish the relationships between financial records and their authoritative sources.

The service shall retain references to evidence rather than unnecessarily copying confidential documents.

Document storage, digital-signature implementations, key management and formal audit evidence retention remain with their appropriate components.

### 27\. Financial projections

```text
projections/
├── mod.rs
├── projection_reference.rs
├── descriptor.rs
├── version.rs
├── reader.rs
├── source_boundary.rs
├── watermark.rs
├── freshness.rs
├── completeness.rs
├── consistency.rs
├── lag.rs
├── discrepancy.rs
├── invalidation_contract.rs
├── rebuild_contract.rs
├── balance_projection.rs
├── movement_projection.rs
├── account_projection.rs
├── dimension_projection.rs
└── verification.rs
```

Ledger-services shall expose and verify derived financial projections.

Actual materialized-view persistence, event processing and asynchronous projection execution shall remain with the existing infrastructure owners.

### 27.1 Projection consistency

### Illustrative projection freshness

Authoritative ledger sequence

10,000

Reporting projection sequence

9,850

Unprocessed movements

### 150

The projection is behind the authoritative ledger. It must not be represented as fully current.

A projection that has not incorporated the latest committed movements must disclose its financial watermark.

Where the caller requires the latest authoritative position, the service shall obtain a consistent authoritative view or explicitly report that the requested freshness cannot currently be satisfied.

### 28\. Ledger views

```text
ledger_views/
├── mod.rs
├── view_reference.rs
├── view_definition.rs
├── view_request.rs
├── view_result.rs
├── general_ledger_view.rs
├── account_statement_view.rs
├── journal_view.rs
├── movement_view.rs
├── balance_view.rs
├── trial_balance_view.rs
├── subsidiary_view.rs
├── dimension_view.rs
├── currency_view.rs
├── comparative_view.rs
├── historical_view.rs
├── reconciliation_view.rs
├── integrity_view.rs
├── provenance_view.rs
└── completeness.rs
```

These are reusable ledger-level financial views.

They shall not duplicate the accounting domain's financial statement preparation, regulatory reporting or management accounting responsibilities.

The accounting domain may consume these views to prepare financial statements.

### 29\. Financial query engine

```text
queries/
├── mod.rs
├── request.rs
├── query_plan.rs
├── result.rs
├── scope.rs
├── consistency.rs
├── completeness.rs
├── filters/
│   ├── mod.rs
│   ├── account.rs
│   ├── journal.rs
│   ├── transaction.rs
│   ├── date.rs
│   ├── currency.rs
│   ├── dimension.rs
│   ├── source.rs
│   └── classification.rs
├── pagination/
│   ├── mod.rs
│   ├── cursor.rs
│   ├── page.rs
│   ├── continuation.rs
│   ├── snapshot_binding.rs
│   └── completeness.rs
├── aggregation/
│   ├── mod.rs
│   ├── exact_totals.rs
│   ├── grouped_movements.rs
│   ├── account_totals.rs
│   ├── dimension_totals.rs
│   └── temporal_totals.rs
└── streaming/
    ├── mod.rs
    ├── reader.rs
    ├── batch.rs
    ├── continuation.rs
    ├── checkpoint.rs
    └── completion.rs
```

### 29.1 Elimination of fixed retrieval limits

The existing fixed `2000` retrieval limit must not determine the completeness of financial answers.

| Existing approach                     | Proposed approach                                 |
| ------------------------------------- | ------------------------------------------------- |
| Retrieve first 2,000 accounts         | Indexed account-purpose lookup                    |
| Retrieve first 2,000 errors           | Scoped paginated retrieval                        |
| Retrieve first 2,000 integrity checks | Complete query or bounded historical window       |
| Filter records after retrieval        | Push eligible filters into the store interface    |
| Load all records into memory          | Stream or incrementally aggregate                 |
| Return truncated totals               | Return complete totals or explicit incompleteness |

Page sizes may remain bounded by resource policies.

The number of records that can exist in a Book shall not be arbitrarily restricted by page size.

### 29.2 Stable pagination

Pagination must preserve a stable ordering and applicable snapshot boundary.

Concurrent financial posting must not cause a historical query to silently omit or count records twice.

### 30\. Financial snapshots

```text
snapshots/
├── mod.rs
├── snapshot_reference.rs
├── descriptor.rs
├── request.rs
├── reader.rs
├── sequence_boundary.rs
├── temporal_boundary.rs
├── consistency_level.rs
├── scope_binding.rs
├── balance_snapshot.rs
├── reconciliation_snapshot.rs
├── integrity_snapshot.rs
├── historical_snapshot.rs
├── projection_snapshot.rs
├── completeness.rs
└── verification.rs
```

Financial snapshots shall allow related financial queries to operate over the same authoritative record boundary.

For example, a trial balance and its supporting general ledger must not accidentally represent different commit sequences.

Snapshot persistence and transaction isolation remain database responsibilities.

### 31\. Independent financial verification

```text
verification/
├── mod.rs
├── request.rs
├── result.rs
├── verification_plan.rs
├── assurance_level.rs
├── evidence_reader.rs
├── coverage.rs
├── limitations.rs
├── journal_verification.rs
├── transaction_verification.rs
├── account_verification.rs
├── balance_verification.rs
├── reversal_verification.rs
├── history_verification.rs
├── checkpoint_verification.rs
├── proof_verification.rs
├── reconciliation_verification.rs
├── snapshot_verification.rs
├── portable_verification.rs
└── report.rs
```

The service shall coordinate verification by obtaining authoritative financial records and invoking the relevant ledger-core verification capabilities.

### 31.1 Cryptographic verification

The service shall support applicable:

* Journal commitment verification.

* Hash-chain verification.

* History-segment verification.

* Trusted checkpoint verification.

* Merkle inclusion and consistency verification.

* Signed financial evidence verification.

* Portable evidence verification.

* Historical integrity-format verification.

The underlying cryptographic financial commitment semantics remain with ledger-core.

Ledger-services shall not independently define another `compute_entry_hash` implementation.

### 31.2 Verification assurance

| Assurance             | Meaning                                     |
| --------------------- | ------------------------------------------- |
| Not verified          | No verification performed                   |
| Structurally verified | Required financial record structure checked |
| Financially verified  | Applicable financial invariants checked     |
| History verified      | Applicable history continuity checked       |
| Checkpoint verified   | History checked against trusted evidence    |
| Incomplete            | Required evidence unavailable               |
| Failed                | One or more applicable checks failed        |

A verification report shall identify the exact checks performed, their coverage and their limitations.

A high percentage of passing checks must not conceal a critical integrity failure.

### 32\. Intelligent financial diagnostics

```text
financial_diagnostics/
├── mod.rs
├── diagnostic_request.rs
├── diagnostic_result.rs
├── finding.rs
├── classification.rs
├── evidence.rs
├── affected_scope.rs
├── detection/
│   ├── mod.rs
│   ├── duplicate_movements.rs
│   ├── missing_references.rs
│   ├── orphaned_records.rs
│   ├── balance_discrepancies.rs
│   ├── sequence_anomalies.rs
│   ├── correction_anomalies.rs
│   ├── stale_projections.rs
│   └── incomplete_history.rs
├── explanation/
│   ├── mod.rs
│   ├── financial_context.rs
│   ├── contributing_records.rs
│   ├── discrepancy_explanation.rs
│   └── remediation_reference.rs
└── verification.rs
```

Ledger-services shall support deterministic diagnostics over financial records.

Vimbai Intelligence may consume these findings to provide advanced interpretation, pattern recognition and recommendations.

The service must not duplicate the Intelligence crate or introduce unrestricted AI authority over financial records.

Diagnostics may identify that an accounting correction is necessary. They shall not silently execute the correction.

### 33\. Recovery verification

```text
recovery_verification/
├── mod.rs
├── recovery_reference.rs
├── recovery_context.rs
├── restored_history.rs
├── restored_balances.rs
├── restored_accounts.rs
├── restored_relationships.rs
├── restored_documents.rs
├── restored_evidence.rs
├── checkpoint_comparison.rs
├── source_comparison.rs
├── replay_verification.rs
├── missing_records.rs
├── duplicate_records.rs
├── divergence.rs
├── projection_rebuild_verification.rs
├── recovery_report.rs
└── activation_evidence.rs
```

### 33.1 Recovery qualification

| Failure scenario        | Ledger-services responsibility                       |
| ----------------------- | ---------------------------------------------------- |
| Power outage            | Inspect recovered financial history                  |
| Application crash       | Verify committed records and derived positions       |
| Database corruption     | Identify financial inconsistencies                   |
| Failed migration        | Compare financial meaning before and after migration |
| Interrupted restoration | Report incomplete recovery                           |
| Replica divergence      | Compare authoritative financial evidence             |
| Missing transactions    | Identify incomplete financial history                |
| Invalid backup          | Refuse verified-restoration status                   |
| Ransomware recovery     | Verify restored history against trusted evidence     |

The service shall not implement backup execution, filesystem recovery, database repair or infrastructure failover.

It shall provide financial verification evidence to the components responsible for those operations.

### 34\. Financial portability

```text
portability/
├── mod.rs
├── portable_reference.rs
├── financial_manifest.rs
├── account_manifest.rs
├── journal_manifest.rs
├── relationship_manifest.rs
├── history_manifest.rs
├── evidence_manifest.rs
├── snapshot_manifest.rs
├── export_reader.rs
├── export_completeness.rs
├── import_inspection.rs
├── identity_preservation.rs
├── source_destination_comparison.rs
├── migration_equivalence.rs
└── verification_report.rs
```

An organisation shall be able to migrate its financial records between supported Vimbai deployments without losing:

| Financial property     | Preservation requirement |
| ---------------------- | ------------------------ |
| Account identities     | Stable                   |
| Journal identities     | Stable                   |
| Transaction identities | Stable                   |
| Monetary values        | Exact                    |
| Financial history      | Complete                 |
| Corrections            | Linked                   |
| Integrity commitments  | Historically verifiable  |
| Account relationships  | Preserved                |
| Financial evidence     | Traceable                |

The actual data import, export transport, file processing and storage migration mechanisms remain with their established owners.

### 35\. Offline financial verification

```text
offline_verification/
├── mod.rs
├── local_scope.rs
├── local_history.rs
├── local_snapshot.rs
├── local_balance.rs
├── authority_reference.rs
├── confirmation_status.rs
├── pending_movements.rs
├── unsynchronised_history.rs
├── rejected_movements.rs
├── conflicting_history.rs
├── reconciliation_evidence.rs
├── portable_recovery_evidence.rs
└── verification_report.rs
```

Ledger-services shall support offline financial inspection without requiring a central server for ordinary local queries.

### Financial authority states

Locally committed

Durably recorded in the local ledger

Authoritatively confirmed

Accepted under the applicable shared-ledger authority

Pending reconciliation

Requires synchronization or additional evidence

Conflicting

Requires explicit financial resolution

Rejected

Not accepted by the applicable authority

An independent offline Book may have its own authoritative local ledger.

A disconnected replica of a shared Book shall expose its applicable confirmation and reconciliation state.

Ledger-services must not confuse the two deployment models.

The synchronization protocol remains the responsibility of offline-sync and the associated runtime infrastructure.

### 36\. Distributed financial verification

```text
distributed_verification/
├── mod.rs
├── authority_reference.rs
├── replica_reference.rs
├── partition_reference.rs
├── replica_snapshot.rs
├── replica_watermark.rs
├── history_comparison.rs
├── checkpoint_comparison.rs
├── replica_divergence.rs
├── missing_segments.rs
├── conflicting_segments.rs
├── finality_evidence.rs
├── cross_ledger/
│   ├── mod.rs
│   ├── participant_reference.rs
│   ├── transaction_reference.rs
│   ├── participant_outcome.rs
│   ├── partial_commit.rs
│   ├── compensation_reference.rs
│   └── outcome_verification.rs
└── verification_report.rs
```

This is a future extension subject to the accepted distributed architecture.

Ledger-services shall inspect distributed financial evidence without implementing distributed consensus, leader election, networking or replication protocols.

A cross-organisation transaction must not be reported as completely committed when evidence establishes that only one participant has committed.

### 37\. Security context

```text
security_context/
├── mod.rs
├── caller_reference.rs
├── authorised_scope.rs
├── access_evidence.rs
├── evidence_binding.rs
├── disclosure_scope.rs
├── field_visibility.rs
├── query_scope.rs
├── export_scope.rs
├── cross_book_scope.rs
├── historical_access.rs
├── privileged_access_reference.rs
├── redaction.rs
└── verification.rs
```

Ledger-services shall consume trusted access context from authorised application boundaries.

It shall not independently implement identity, RBAC, ABAC, zero-trust policy evaluation or key management.

### 37.1 Multi-organisation sovereignty

| Area              | Requirement                              |
| ----------------- | ---------------------------------------- |
| Account lookup    | Restricted to authorised financial scope |
| Journal retrieval | No cross-organisation leakage            |
| Balance queries   | Authorised accounts and Books only       |
| Reconciliation    | Compatible authorised scopes             |
| Financial history | Historical access policies respected     |
| Evidence          | Minimum necessary disclosure             |
| Exports           | Explicitly authorised financial records  |
| Diagnostics       | No confidential cross-tenant information |

Cross-Book queries shall only operate through an explicitly authorised coordination context.

A request for a particular Book must not establish access merely because the Book identifier is known.

### 38\. Resource management

```text
resource_management/
├── mod.rs
├── budget.rs
├── query_budget.rs
├── memory_budget.rs
├── computation_budget.rs
├── pagination_budget.rs
├── streaming_budget.rs
├── evidence_budget.rs
├── verification_budget.rs
├── result_budget.rs
├── progress.rs
├── cancellation.rs
├── exhaustion.rs
└── continuation.rs
```

The crate shall avoid arbitrary hardcoded architectural capacity limits.

| Resource              | Scaling approach                      |
| --------------------- | ------------------------------------- |
| Accounts              | Indexed lookup and pagination         |
| Journal entries       | Streaming and bounded retrieval       |
| Historical records    | Incremental processing                |
| Financial dimensions  | Extensible filters                    |
| Reconciliation errors | Paginated investigation               |
| Integrity findings    | Bounded result sets with continuation |
| Financial precision   | Existing arbitrary-precision Money    |
| Large reports         | Streaming financial views             |
| Concurrent queries    | External resource-aware execution     |

Physical limits and security quotas remain necessary.

A resource limit must not silently produce an incorrect financial total.

### 39\. Performance architecture

```text
performance/
├── mod.rs
├── query_cost.rs
├── query_planning.rs
├── indexed_lookup.rs
├── batch_lookup.rs
├── incremental_aggregation.rs
├── streaming_aggregation.rs
├── reusable_snapshot.rs
├── projection_selection.rs
├── incremental_reconciliation.rs
├── incremental_verification.rs
├── memory_efficiency.rs
├── result_streaming.rs
└── performance_evidence.rs
```

The service shall support resource-efficient operation from mobile devices to large organisational deployments.

Offline mobile

Bounded memory, small query batches and incremental financial reads.

Desktop

Larger financial windows and local reconciliation.

Self-hosted server

Indexed concurrent queries and consistent financial snapshots.

Distributed deployment

Partition-aware financial reads and verified replica boundaries.

Reporting and reconciliation workloads shall not unnecessarily block authoritative posting.

Billions of financial records remain a scalability objective that requires measurable performance qualification.

### 40\. Compatibility

```text
compatibility/
├── mod.rs
├── legacy_accounts.rs
├── legacy_control_accounts.rs
├── legacy_double_entry.rs
├── legacy_integrity.rs
├── legacy_state_machine.rs
├── legacy_account_types.rs
├── legacy_templates.rs
├── legacy_tolerances.rs
├── legacy_name_resolution.rs
├── legacy_error_types.rs
├── legacy_responses.rs
├── version_negotiation.rs
├── migration_requirements.rs
├── deprecation.rs
└── verification.rs
```

### 40.1 Migration requirements

Existing callers shall be inspected before interfaces are removed or changed.

The five existing functional modules shall remain the public compatibility surface until their consumers are migrated.

Historical compatibility must not preserve incorrect financial results indefinitely.

Changes affecting existing API responses shall follow the repository's API versioning decisions and executable compatibility tests.

### 41\. Diagnostics and observability

```text
diagnostics/
├── mod.rs
├── error_codes.rs
├── severity.rs
├── error_context.rs
├── correlation_reference.rs
├── query_diagnostics.rs
├── reconciliation_diagnostics.rs
├── integrity_diagnostics.rs
├── lifecycle_diagnostics.rs
├── completeness_diagnostics.rs
├── resource_diagnostics.rs
├── performance_metrics.rs
├── redaction.rs
└── remediation.rs
```

Proposed service error identifiers include:

| Identifier                 | Meaning                                             |
| -------------------------- | --------------------------------------------------- |
| LS-ACCOUNT-NOT-CONFIGURED  | Required account purpose has no eligible assignment |
| LS-ACCOUNT-AMBIGUOUS       | Multiple unresolved candidates                      |
| LS-SCOPE-MISMATCH          | Invalid financial scope                             |
| LS-INCOMPLETE-RESULT       | Required financial records unavailable              |
| LS-STALE-SNAPSHOT          | Requested consistency not satisfied                 |
| LS-RECONCILIATION-MISMATCH | Financial positions differ                          |
| LS-INTEGRITY-FAILED        | Financial verification failed                       |
| LS-INVALID-TRANSITION      | Document lifecycle transition refused               |
| LS-STALE-REVISION          | Document revision changed                           |
| LS-POSTING-NOT-CONFIRMED   | No authoritative posting receipt                    |
| LS-RESOURCE-EXHAUSTED      | Configured resource budget exceeded                 |

Final identifiers shall be reconciled with the repository's existing error conventions.

Telemetry execution remains with runtime infrastructure.

### 42\. Exact monetary requirements

The crate shall use `vimbai_common::Money` for all authoritative monetary values.

| Operation                      | Requirement                |
| ------------------------------ | -------------------------- |
| Account balance                | Exact                      |
| Debit totals                   | Exact                      |
| Credit totals                  | Exact                      |
| Reconciliation variance        | Exact                      |
| Financial movement aggregation | Exact                      |
| Historical balance             | Exact                      |
| Control-account comparison     | Exact                      |
| Financial allocation evidence  | Exact                      |
| Monetary transport             | Decimal strings            |
| Display formatting             | Applicable explicit policy |

Ledger-services shall not convert monetary values into floating-point numbers for financial decisions.

The existing diagnostic formatting that converts floating-point error totals back into `Money` shall be removed from authoritative interfaces once the corresponding exact ledger-core result types are available.

The crate shall respect ADR-012's existing Book-currency model.

Multi-currency transaction evidence may be inspected without independently changing the Book's accounting denomination.

### 43\. Concurrency and transactional integrity

Ledger-services must support concurrent financial reads and safe updates to its own service records.

| Operation                    | Required guarantee                            |
| ---------------------------- | --------------------------------------------- |
| Account lookup               | Consistent applicable account configuration   |
| General ledger read          | Declared snapshot consistency                 |
| Trial balance                | Complete compatible financial totals          |
| Reconciliation               | Both sides evaluated at compatible boundaries |
| Integrity scan               | Stable verification scope                     |
| Document approval            | Revision-aware transition                     |
| Reconciliation resolution    | Atomic status and evidence update             |
| Financial history pagination | Stable ordering                               |
| Projection inspection        | Explicit financial watermark                  |

The service shall use the database adapter's approved transactional mechanisms.

It shall not implement a global ledger lock or a second concurrency engine.

### 44\. Enterprise accounting integration

Ledger-services shall provide generic financial record services to the wider accounting ecosystem.

| Capability            | Ledger-services contribution                |
| --------------------- | ------------------------------------------- |
| General accounting    | Journals, movements and balances            |
| Accounts receivable   | Subsidiary ledger verification              |
| Accounts payable      | Control-account reconciliation              |
| Inventory             | Financial movement reconciliation           |
| Fixed assets          | Carrying-value reconciliation               |
| Payroll               | Liability reconciliation                    |
| Tax                   | Financial evidence inspection               |
| Treasury              | Financial balance and movement queries      |
| Investment            | Financial record tracing                    |
| Equity                | Historical equity movement inspection       |
| Insurance             | Financial relationship reconciliation       |
| Budgeting             | Actual financial movement evidence          |
| Costing               | Dimension-based financial views             |
| Fund accounting       | Fund-level ledger evidence                  |
| Government accounting | Public financial record verification        |
| Consolidation         | Authorised underlying ledger evidence       |
| Risk                  | Financial exposure evidence                 |
| Compliance            | Historical financial evidence               |
| Audit                 | Independently inspectable financial records |

No business domain shall be imported directly into ledger-services to implement these capabilities.

Cross-domain coordination remains the application's responsibility.

### 45\. Integration with Vimbai's wider capabilities

### 45.1 Vimbai Intelligence

Ledger-services shall provide exact financial records, historical relationships, integrity findings and reconciliation evidence.

Intelligence may interpret those results but shall not replace them with probabilistic financial values.

### 45.2 Multimodal and OCR+

Imported financial documents may be linked to journal and transaction evidence.

Ledger-services shall not perform OCR, audio interpretation or multimodal extraction.

Extracted financial information remains untrusted until processed through the applicable validation and posting workflow.

### 45.3 Audit

Ledger-services shall provide financial evidence and reproducible verification reports.

The audit domain remains responsible for audit engagements, audit planning, audit conclusions and specialised assurance workflows.

### 45.4 Compliance

Ledger-services shall expose the financial evidence required to assess applicable accounting and regulatory policies.

It shall not independently implement IFRS, IPSAS, national accounting standards or regulatory rules.

### 45.5 Monetization

Subscription policies shall remain outside ledger-services.

Financial correctness, baseline integrity and the accuracy of permitted financial results must never be weakened according to subscription tier.

### 45.6 Payment independence

Ledger-services may record and inspect evidence of financial movements.

It shall not custody customer funds, initiate bank transfers or become a payment-processing system.

### 46\. Proposed public interfaces

The following Rust interfaces illustrate the intended architecture. They are not existing repository symbols.

```rust
pub fn resolve_account(
    request: &AccountResolutionRequest,
    context: &LedgerServiceContext,
) -> Result<AccountResolution, LedgerServiceError>;
```

```rust
pub fn read_ledger(
    request: &LedgerReadRequest,
    context: &LedgerServiceContext,
) -> Result<LedgerView, LedgerServiceError>;
```

```rust
pub fn reconcile_control_account(
    request: &ReconciliationRequest,
    context: &LedgerServiceContext,
) -> Result<ReconciliationResult, LedgerServiceError>;
```

```rust
pub fn verify_financial_history(
    request: &HistoryVerificationRequest,
    context: &LedgerServiceContext,
) -> Result<FinancialVerificationReport, LedgerServiceError>;
```

```rust
pub fn transition_document(
    request: &DocumentTransitionRequest,
    context: &LedgerServiceContext,
) -> Result<DocumentTransitionResult, LedgerServiceError>;
```

Final signatures must preserve or explicitly migrate existing `Graph`, `BookScope`, `StoreError` and published service contracts.

The examples omit concrete store-access parameters for readability. They are design illustrations, not complete compilable implementations.

### 47\. Mandatory service invariants

| ID     | Requirement                                                        |
| ------ | ------------------------------------------------------------------ |
| LS-001 | No competing authoritative posting engine                          |
| LS-002 | No duplicate double-entry validator                                |
| LS-003 | No duplicate hash-chain implementation                             |
| LS-004 | No duplicate reversal validator                                    |
| LS-005 | No independent monetary representation                             |
| LS-006 | No floating-point authoritative monetary decisions                 |
| LS-007 | No silent monetary precision loss                                  |
| LS-008 | No silent truncation of financial totals                           |
| LS-009 | No incomplete result represented as complete                       |
| LS-010 | No arbitrary first-match account resolution                        |
| LS-011 | No silently invented control accounts                              |
| LS-012 | No unauthorised account resolution                                 |
| LS-013 | No cross-organisation financial leakage                            |
| LS-014 | No unauthorised historical queries                                 |
| LS-015 | No inconsistent financial snapshot represented as consistent       |
| LS-016 | No stale projection represented as current                         |
| LS-017 | No cached balance treated as independent financial truth           |
| LS-018 | No invalid stored amount silently converted to zero                |
| LS-019 | No nonzero variance represented as exact reconciliation            |
| LS-020 | No untrusted caller figures represented as independent evidence    |
| LS-021 | No fabricated financial integrity result                           |
| LS-022 | No critical integrity failure concealed by an aggregate pass rate  |
| LS-023 | No unsupported historical reconstruction claim                     |
| LS-024 | No destructive correction of posted history                        |
| LS-025 | No invalid lifecycle transition                                    |
| LS-026 | No unverified actor represented as an authorised approver          |
| LS-027 | No stale approval applied to changed document contents             |
| LS-028 | No concurrent transition history loss                              |
| LS-029 | No document represented as posted without authoritative commitment |
| LS-030 | No unauthorised reconciliation adjustment                          |
| LS-031 | No silent offline financial conflict acceptance                    |
| LS-032 | No partial distributed outcome represented as fully committed      |
| LS-033 | No unverified restoration represented as verified                  |
| LS-034 | No loss of financial identity during supported migration           |
| LS-035 | No arbitrary architectural record-count limits                     |
| LS-036 | No uncontrolled financial query resource consumption               |
| LS-037 | No confidential financial information leakage through diagnostics  |
| LS-038 | No first-party unsafe Rust                                         |
| LS-039 | No unauthorised crate dependencies                                 |
| LS-040 | No duplicate accounting policy engine                              |
| LS-041 | No duplicate audit engine                                          |
| LS-042 | No duplicate synchronization engine                                |
| LS-043 | No duplicate database implementation                               |
| LS-044 | No mandatory internet requirement for ordinary local reads         |
| LS-045 | No placeholder production implementation                           |
| LS-046 | No unapproved destructive migration                                |
| LS-047 | No competing source of financial truth                             |
| LS-048 | No financial correctness degradation based on subscription         |
| LS-049 | No unsupported regulatory compliance claims                        |
| LS-050 | No production readiness claim without executable evidence          |

### 48\. Comprehensive testing structure

```text
tests/
├── foundation.rs
├── service_context.rs
├── account_resolution.rs
├── account_ambiguity.rs
├── historical_account_resolution.rs
├── account_reference.rs
├── double_entry_delegation.rs
├── journal_read.rs
├── ledger_read.rs
├── exact_balances.rs
├── trial_balance.rs
├── subsidiary_ledgers.rs
├── control_accounts.rs
├── reconciliation.rs
├── reconciliation_errors.rs
├── reconciliation_reports.rs
├── integrity_checks.rs
├── authoritative_evidence.rs
├── history.rs
├── temporal_queries.rs
├── lifecycle.rs
├── lifecycle_concurrency.rs
├── approval_binding.rs
├── posting_receipt.rs
├── transaction_trace.rs
├── corrections.rs
├── financial_evidence.rs
├── projection_consistency.rs
├── ledger_views.rs
├── pagination.rs
├── streaming.rs
├── snapshot_consistency.rs
├── independent_verification.rs
├── financial_diagnostics.rs
├── recovery_verification.rs
├── portability.rs
├── offline_verification.rs
├── distributed_verification.rs
├── tenant_isolation.rs
├── resource_exhaustion.rs
├── compatibility.rs
├── property_tests.rs
├── regression_tests.rs
└── support/
    ├── mod.rs
    ├── fixtures.rs
    ├── books.rs
    ├── accounts.rs
    ├── journals.rs
    ├── balances.rs
    ├── reconciliation.rs
    ├── histories.rs
    ├── documents.rs
    ├── snapshots.rs
    ├── evidence.rs
    ├── generators.rs
    └── assertions.rs
```

Every integration test crate root shall also prohibit unsafe code in accordance with the repository's safety requirements.

### 48.1 Mandatory regression tests

| Scenario                                         | Expected result                                |
| ------------------------------------------------ | ---------------------------------------------- |
| Book contains more than 2,000 accounts           | Required account can still be resolved         |
| More than 2,000 reconciliation errors            | Complete summary or explicit incompleteness    |
| Multiple accounts share a purpose                | Explicit ambiguity                             |
| Account renamed                                  | Purpose resolution remains correct             |
| Missing control account                          | Explicit configuration failure                 |
| Malformed stored variance                        | Financial evidence error                       |
| Nonzero difference within tolerance              | Within-policy result, not exact reconciliation |
| Caller supplies fabricated matching totals       | Diagnostic result only                         |
| Journal history is truncated                     | Verification reports incomplete or failed      |
| Concurrent document approval                     | No lost transition history                     |
| Approved document is modified                    | Existing approval no longer sufficient         |
| Document status requests posting without receipt | Posting confirmation refused                   |
| Concurrent ledger queries and writes             | Snapshot consistency preserved                 |
| Stale projection                                 | Freshness disclosed                            |
| Cross-organisation query                         | Access refused                                 |
| Interrupted verification                         | Resumable or explicitly incomplete result      |
| Extremely large monetary values                  | Exact results within resource budgets          |
| Offline financial query                          | No unnecessary network dependency              |

### 48.2 Qualification checklist

### Ledger-services qualification

### 0/25

Account services

Purpose-based account resolution

Historical account resolution

Complete large-account retrieval

Ambiguity and missing-account handling

Financial reads

Exact ledger balances

Trial balance consistency

Arbitrary financial windows

Stable pagination and streaming

Snapshot consistency

Reconciliation and integrity

Control-account reconciliation

Explicit tolerance policies

Authoritative evidence verification

Independent history verification

Projection consistency

Lifecycle and security

Trusted actor evidence

Revision-bound approvals

Concurrent transition protection

Authoritative posting receipt binding

Organisation isolation

Resilience and qualification

Offline financial verification

Recovery verification

Portable financial history

Compatibility regression tests

Resource and performance tests

Repository-wide integration tests

 Copy qualification checklist

This checklist represents proposed qualification requirements. Unchecked items do not mean that all corresponding existing functionality is absent.

### 49\. Benchmark architecture

```text
benches/
├── account_resolution.rs
├── large_account_catalogue.rs
├── journal_queries.rs
├── ledger_streaming.rs
├── balance_aggregation.rs
├── trial_balance.rs
├── reconciliation.rs
├── integrity_scanning.rs
├── temporal_queries.rs
├── transaction_tracing.rs
├── pagination.rs
├── projection_reads.rs
├── history_verification.rs
└── resource_consumption.rs
```

Benchmarks shall measure:

| Metric                     | Purpose                            |
| -------------------------- | ---------------------------------- |
| Account-resolution latency | Efficient financial account lookup |
| Ledger query latency       | Responsive financial inspection    |
| Aggregation throughput     | Large financial windows            |
| Reconciliation throughput  | Large subsidiary ledgers           |
| Verification throughput    | Large historical records           |
| Memory consumption         | Offline and constrained devices    |
| Query completeness         | Correctness at scale               |
| Projection lag             | Financial freshness                |
| Concurrent read behaviour  | Isolation and responsiveness       |

Benchmark workload sizes shall be configurable.

No performance claim shall be published without reproducible measurements.

### 50\. Examples

```text
examples/
├── resolve_account.rs
├── read_general_ledger.rs
├── read_account_balance.rs
├── read_trial_balance.rs
├── reconcile_control_account.rs
├── inspect_financial_history.rs
├── query_historical_position.rs
├── trace_transaction.rs
├── verify_financial_integrity.rs
├── verify_restored_history.rs
└── inspect_offline_financial_state.rs
```

Examples shall demonstrate the published service interfaces without creating competing implementations.

### 51\. Dependency architecture

Application and accounting consumers

### Ledger-services

Financial reading, reconciliation, lifecycle and verification

Ledger-core

Financial integrity

Database adapter

Existing R2 exception

Common

Shared monetary and foundational types

The crate shall retain the existing permitted dependency structure.

It must not independently depend on accounting domains, identity, RBAC, ABAC, security, offline-sync, application or API-server crates.

The existing repository dependency gate shall remain mandatory:

```bash
cargo run -p xtask -- boundaries
```

Any proposed architectural exception requires explicit approval and corresponding repository documentation.

### 52\. Per-file documentation standard

Every substantive proposed source file shall have an implementation contract before its design is frozen.

| Section         | Required specification                     |
| --------------- | ------------------------------------------ |
| Identity        | Exact repository-relative source path      |
| Purpose         | Why the file exists                        |
| Status          | Existing, proposed, incomplete or verified |
| Ownership       | Authoritative responsibility               |
| Exclusions      | Responsibilities belonging elsewhere       |
| Dependencies    | Approved prerequisites                     |
| Inputs          | Types and financial semantics              |
| Outputs         | Exact results and evidence                 |
| Invariants      | Applicable LS and ledger-core guarantees   |
| Algorithms      | Deterministic processing requirements      |
| Storage         | Approved store-access requirements         |
| Concurrency     | Snapshot and revision requirements         |
| Security        | Trusted context and disclosure boundaries  |
| Errors          | Explicit failure classifications           |
| Resources       | Computational and memory requirements      |
| Compatibility   | Existing interfaces and migration          |
| Integration     | Consumers and dependencies                 |
| Verification    | Executable test requirements               |
| Acceptance      | Completion conditions                      |
| Freeze criteria | Conditions for D4 design stabilization     |

The canonical documentation location shall follow the repository's existing documentation hierarchy.

New design documents must be indexed in `docs/README.md` and pass the existing documentation gate.

### 53\. Dependency-first implementation sequence

0

Phase 0

Repository reconciliation

Inspect all affected callers, binding decisions, existing work packages and ownership.

1

Phase 1

Existing correctness defects

Remove truncated financial answers, silent zero defaults and misleading integrity results.

2

Phase 2

Foundation and context

Exact types, scope, completeness and financial consistency contracts.

3

Phase 3

Account resolution

Purpose-based lookup, ambiguity handling and legacy migration.

4

Phase 4

Financial reading

Journals, ledger windows, balances and trial balance.

5

Phase 5

Reconciliation

Authoritative control relationships, discrepancies and reproducible reports.

6

Phase 6

Financial integrity

Evidence-based verification using ledger-core.

7

Phase 7

Document lifecycle

Trusted actors, atomic revisions and committed posting receipts.

8

Phase 8

Historical financial services

Temporal queries, financial tracing and correction inspection.

9

Phase 9

Projections and scalability

Consistent snapshots, streaming and incremental financial queries.

10

Phase 10

Recovery and portability

Financial restoration, migration and offline verification.

11

Phase 11

Advanced distributed verification

Replica comparison and cross-ledger outcome evidence.

12

Phase 12

Production qualification

Integration tests, adversarial verification, benchmarks and independent review.

These are proposed implementation dependencies, not replacements for the binding repository roadmap.

### 54\. Production acceptance criteria

The expanded crate shall not be declared production-ready until the following have been demonstrated:

* All authoritative monetary results remain exact.

* Account-purpose resolution works without arbitrary record-count truncation.

* Financial queries expose completeness and consistency.

* Reconciliation uses compatible authoritative evidence.

* Financial integrity checks delegate to ledger-core.

* Document lifecycle transitions are concurrency-safe.

* Posting confirmation requires authoritative committed financial effects.

* Financial history remains inspectable and traceable.

* Offline financial reading works without unnecessary internet dependencies.

* Financial restoration and migration can be independently verified.

* Organisation isolation is demonstrated through integration tests.

* Existing published interfaces are preserved or explicitly migrated.

* Resource exhaustion produces controlled outcomes.

* No duplicate financial authority is introduced.

* Repository safety, dependency and documentation gates pass.

* Required preflight and CI checks pass.

The repository's existing preflight requirement remains applicable:

```bash
./scripts/preflight.sh
```

No failing implementation shall be submitted as completed production work.

### 55\. Enterprise ledger requirements traceability

This maps the broader ledger requirements discussed throughout this conversation to the appropriate ledger-services responsibilities.

| Enterprise objective           | Ledger-services contribution                       |
| ------------------------------ | -------------------------------------------------- |
| Atomicity                      | Inspect and verify committed financial outcomes    |
| Consistency                    | Complete financial views and reconciliation        |
| Isolation                      | Snapshot-consistent reads                          |
| Durability                     | Inspect recovered committed financial history      |
| Immutability                   | Historical inspection and verification             |
| Determinism                    | Reproducible financial results                     |
| Idempotency                    | Inspect operation identities and lifecycle retries |
| Traceability                   | Source-to-ledger financial tracing                 |
| Recoverability                 | Financial restoration verification                 |
| Independence                   | Book and organisation-scoped services              |
| Confidentiality                | Authorised financial disclosure                    |
| Verifiability                  | Evidence-based verification reports                |
| Advanced accounting            | Generic financial record services                  |
| Multi-currency                 | Currency-aware financial inspection                |
| Arbitrary precision            | Exact monetary aggregation                         |
| Advanced concurrency           | Consistent queries and lifecycle preconditions     |
| Distributed ledger             | Financial replica and outcome verification         |
| Offline-first                  | Local financial inspection                         |
| Extreme resilience             | Recovery and consistency verification              |
| Cryptographic integrity        | Coordinate ledger-core verification                |
| Architectural scalability      | Indexed, paginated and streaming reads             |
| High performance               | Incremental aggregation and verification           |
| Financial lifecycle            | Existing document state service                    |
| Intelligent integrity          | Deterministic financial diagnostics                |
| Financial time machine         | Bitemporal financial queries                       |
| Multi-organisation sovereignty | Scoped financial evidence                          |
| Regulatory extensibility       | Historical policy and evidence references          |
| Observability                  | Structured financial service diagnostics           |
| Independent testing            | Executable service qualification                   |

### 56\. Non-negotiable architectural exclusions

Ledger-services shall not independently implement the following:

| Excluded responsibility                   | Authoritative owner                    |
| ----------------------------------------- | -------------------------------------- |
| Double-entry posting engine               | Ledger-core                            |
| Monetary arithmetic engine                | Common                                 |
| Cryptographic financial commitment engine | Ledger-core                            |
| Chart-of-accounts administration          | Accounting                             |
| IFRS and IPSAS policy engine              | Accounting                             |
| Tax calculation engine                    | Tax                                    |
| Budget management                         | Budgeting                              |
| Cost accounting workflows                 | Costing                                |
| Financial statement preparation           | Accounting                             |
| Audit engagement management               | Audit                                  |
| Regulatory policy management              | Compliance                             |
| Authentication                            | Identity                               |
| RBAC                                      | RBAC                                   |
| ABAC                                      | ABAC                                   |
| Zero-trust policy management              | Security                               |
| Database engine                           | Database adapters                      |
| Database schema migration                 | Database adapters                      |
| Synchronization protocol                  | Offline-sync                           |
| Distributed consensus                     | Infrastructure                         |
| Backup execution                          | Appropriate persistence infrastructure |
| Runtime scheduling                        | Runtime and worker                     |
| OCR                                       | Multimodal and OCR+                    |
| Artificial intelligence                   | Intelligence                           |
| Subscription management                   | Monetization                           |
| Payment processing                        | Outside ledger-services                |
| HTTP server                               | Application                            |
| User interface                            | Client applications                    |

### 57\. Final target architecture

### Vimbai financial infrastructure

Individuals · Households · Businesses · Governments

Application orchestration

Authorised financial use cases

Accounting domains

Business rules and financial workflows

Platform services

Security, synchronization and infrastructure

### Financial kernel

Ledger-services

Read · Resolve · Reconcile · Trace · Inspect · Verify

Ledger-core

Validate · Preserve invariants · Commit financial meaning · Verify integrity

Common primitives

Database adapters

Conceptual responsibility architecture, not a literal crate dependency graph. Ledger-core remains store-free.

Vimbai Ledger Services shall become a powerful, exact, scalable, secure, resilient and independently verifiable financial record service layer.

Its purpose is to make the authoritative ledger understandable, accessible, reconcilable and verifiable across every supported financial environment.

Ledger-core establishes financial correctness. Ledger-services establishes reliable access to, interpretation of and evidence about that financial correctness.

Together, they shall form one unified financial kernel without competing ledgers.

### 58\. Repository evidence and document readiness

| Inspection area                    | Status                                                  |
| ---------------------------------- | ------------------------------------------------------- |
| Current main commit                | Verified                                                |
| Existing crate directory           | Verified                                                |
| Cargo manifest                     | Inspected                                               |
| All six existing Rust source files | Retrieved and examined through selected source excerpts |
| Account-resolution limitations     | Identified                                              |
| Reconciliation limitations         | Identified                                              |
| Integrity-check limitations        | Identified                                              |
| Document lifecycle limitations     | Identified                                              |
| Existing double-entry delegation   | Verified                                                |
| Dependency rules                   | Inspected                                               |
| Roadmap                            | Partially inspected                                     |
| Documentation index                | Partially inspected                                     |
| Relevant ADR summaries             | Inspected                                               |
| Complete ADR contents              | Outstanding                                             |
| All affected callers               | Outstanding                                             |
| Open pull requests and work claims | Outstanding                                             |
| Per-file implementation contracts  | Outstanding                                             |
| Independent executable testing     | Not performed                                           |

This document expands the existing crate and incorporates the enterprise ledger requirements discussed throughout this conversation.

All newly listed directories, files, interfaces and invariant identifiers are proposed design elements, not claims that they already exist.

The complete ADR contents, affected callers, existing design work packages and repository work claims still require reconciliation before this design can be certified at D4. I have not modified the repository or created a pull request.

Current status: comprehensive repository-grounded crate design draft, with D4 as the target—not yet a frozen implementation specification.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 092 implementation handoff reconciliation.** Guard payment allocation and receipt against duplicate cash and competing capacity. See [operation contracts](../../../../review/BATCH-092-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-092-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 091 implementation handoff reconciliation.** Post one exact balanced owner journal only after scope and period qualify, and resolve unknown original effects. See [operation contracts](../../../../review/BATCH-091-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-091-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 090 implementation handoff reconciliation.** Replay each independently authorized journal under its original operation and period fence. See [operation contracts](../../../../review/BATCH-090-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-090-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 089 implementation handoff reconciliation.** Ledger receipt reflects approved exact intent and cannot repeat inventory consumption. See [operation contracts](../../../../review/BATCH-089-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-089-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 088 reconciliation.** A future posting receipt has a separate original ID and authority from inert draft admission. See [state model and fault oracle](../../../../review/BATCH-088-HUSTLE-STATE-AND-FAULT-ORACLE.md).

**Batch 087 implementation handoff reconciliation.** Independent posting evidence remains separate from admission or restore; never rewind history. See [operation contracts](../../../../review/BATCH-087-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-087-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 086 implementation handoff reconciliation.** Require exact durable journal receipt under the posting operation only, not a transport receipt. See [operation contracts](../../../../review/BATCH-086-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-086-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 085 implementation handoff reconciliation.** W2 cannot mark a sale Posted; a qualified future receipt requires independent ledger authority. See [operation contracts](../../../../review/BATCH-085-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-085-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 081 implementation handoff reconciliation.** Qualify release once per slice and resolve unknown outcomes by original operation identity. See [operation contracts](../../../../review/BATCH-081-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-081-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 080 implementation handoff reconciliation.** Bind exact contra to original journal evidence and reconcile original operation on unknown result. See [operation contracts](../../../../review/BATCH-080-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-080-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 079 implementation handoff reconciliation.** Only durable posting or original-operation resolution qualifies a balance. See [operation contracts](../../../../review/BATCH-079-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-079-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 078 implementation handoff reconciliation.** The actuals cut requires full cash leg coverage at a pinned watermark. See [operation contracts](../../../../review/BATCH-078-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-078-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 075 implementation handoff reconciliation.** Invoice draft, delivery proof and candidate amount are not durable posting or payment; protect fiscal scope and original outcome. See [operation contracts](../../../../review/BATCH-075-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-075-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 074 implementation handoff reconciliation.** Only owner-confirmed journal effect can certify carrying value; schedule or bank debit is not a durable Ledger receipt. See [operation contracts](../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 073 implementation handoff reconciliation.** A proposed reserve, approved write-off and independent recovery are not Ledger results; do not post twice through legacy fallback. See [operation contracts](../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 072 implementation handoff reconciliation.** Bank lines, clearing labels and statement agreements are not Ledger effects; durable owner receipt remains required. See [operation contracts](../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 071 implementation handoff reconciliation.** Ledger result independently qualifies posting; sale, custody and outside remittance are insufficient to infer that result. See [operation contracts](../../../../review/BATCH-071-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-071-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 070 implementation handoff reconciliation.** A qualified bank match does not establish posting; require versioned owner receipt, separate stages and no duplicate composite journal. See [operation contracts](../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 069 implementation handoff reconciliation.** Only Ledger Services outcome proves posting; manufacturing release, inspection and cost sums are independent evidence. See [operation contracts](../../../../review/BATCH-069-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-069-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 067 implementation handoff reconciliation.** Independent scoped posting results, period protection and original-id replay remain required; no posting proof from cash, invoice state or UI result. See [operation contracts](../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 066 implementation handoff reconciliation.** Local ledger admission and durable outcome remain scoped; a counterparty journal, allocation or group overlay never proves local posting. See [operation contracts](../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 065 implementation handoff reconciliation.** Ledger owns durable posting proof; contribution acknowledgment, bank observation and restricted-use eligibility do not establish posting. See [operation contracts](../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 064 implementation handoff reconciliation.** Ledger receipt is separate from cost, invoice or inventory evidence; use qualified processing identity under current journal fence. See [operation contracts](../../../../review/BATCH-064-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-064-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 063 implementation handoff reconciliation.** Require owner-confirmed durable opening result, valid period and idempotency; no second journal from subledger backfill or migration replay. See [operation contracts](../../../../review/BATCH-063-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-063-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 062 implementation handoff reconciliation.** Ledger posts only the authorized intent with qualified owner receipt; a parsed purchase document or approved expense cannot prove posting. See [operation contracts](../../../../review/BATCH-062-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-062-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** Require current durable write fence and exact owner result for both normal P2 correction and separately qualified P1 amendment. See [operation contracts](../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 059 implementation handoff reconciliation.** Use owner-authorized posting identity; retirement state and journal-shaped asset responses cannot prove a committed journal. See [operation contracts](../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Require durable, replayable owner evidence for payroll journal outcome; approval or payslip is not posting. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** Durable posting proof comes from Ledger Services; an Accounting preview, AR allocation or bank match cannot assert posting. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 056 implementation handoff reconciliation.** Authority remains consumer independent; project hold, receipt and release are not Ledger instructions or durable posting proofs. See [operation contracts](../../../../review/BATCH-056-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-056-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** Any separately authorized financial correction posts using stable original scoped intent and durable owner result. Do not automatically reverse or duplicate original journal. No Ledger Core edits. See [operation contracts](../../../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** No capture, provider settlement, bank credit or batch match constitutes a durable journal. Resolve separately authorized posting by original scoped owner receipt. See [operation contracts](../../../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Only exact original owner receipts certify durable journal effects. Reapplying a source to AP does not repost the original observed bank debit. Ledger Core unchanged. See [operation contracts](../../../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** Movement completion and cost allocation are not durable financial posting. Resolve any separately approved journal by original identity; no Ledger Core changes. See [operation contracts](../../../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** Only owning Ledger receipt certifies durable stock journal, scoped to exact posting intent and period. Keep stock owner outcomes separate and Ledger Core unchanged. See [operation contracts](../../../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Only owning durable Ledger receipt qualifies posting. Preserve receipt accrual-to-bill lineage to avoid double recognition. No Ledger Core change. See [operation contracts](../../../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Resolve original posting outcomes with independently qualified owner receipts. No return facade certifies posting. Ledger Core unchanged. See [operation contracts](../../../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Restore existing ledger records and independently verify original posting outcomes; never repeat posting to repair a missing read model or reconstruct a receipt. No Ledger Core change. See [operation contracts](../../../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** A matched statement item or approved operating review cannot substitute durable qualified posting evidence. Resolve lost results by original scoped operation; no Ledger Core changes. See [operation contracts](../../../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Resolve original immutable posting/correction by scoped identity after lost response; a daily summary or successor report cannot certify an irreversible accounting effect or offset. Ledger Core remains untouched. See [operation contracts](../../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 044 implementation handoff reconciliation.** The pilot does not imply Ledger posting; a permitted future posting needs its own exact operation, decision and durable owner receipt. Timeout after possible commit resolves original identity; never submit the sale as a new posting. See [operation contracts](../../../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 043 compatibility and cutover reconciliation.** A staged ledger generation must preserve original intent/resolver identities and authoritative receipts, reversal links and all post-cut acknowledged operations. Neither diagnostic tolerance nor aggregate equality certifies compatibility or original commitment. Do not change Ledger Core for this documentation work. [Implementation gates](../../../../review/BATCH-043-IMPLEMENTATION-GATES.md) · [Synthetic verification contracts](../../../../review/BATCH-043-ACCEPTANCE-INDEX.md). The existing text remains intact. No runtime check was run.

**Batch 104 reconciliation.** Close and posting share a durable commit fence; legacy paths are not proof of protected serialization or replay outcomes. See [depth review](../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md).

**Batch 110 reconciliation.** Preserve historical exact owner and evidence; separate control-report legacy tolerances from exact posting and recovery checks. See [depth review](../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md).
