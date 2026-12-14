# Findings 121–150 — Revision 100

Design-only reconciliation. Original register evidence retained verbatim. All findings remain open. No source-level verification or migration approval.


## OVL-121 — Application design authority and historical baseline

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application`, `application/automation-hands`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`.
- Original destination: Retain historical baseline as dated evidence, update current inventory and align both designs with master ownership register. Clarify Ledger Core validates store-free invariants, database commits atomically, Application coordinates; no independent posting engine.
- Original acceptance: Both designs agree on package boundaries, commitment evidence and migration sequence; proposed modules distinguished from implemented modules.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Application
- Calculations decision: No posting or orchestration
- Specific acceptance gate: Pure result cannot constitute a receipt; verify dependency graph.
- Status: design reviewed; implementation evidence pending.


## OVL-122 — Exact monetary ingress

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `adapters/wire`, `common/currency`, `accounting`.
- Original destination: Common Money owns exact decimal semantics; Wire validates canonical decimal inputs and explicit legacy conversions; Database preserves exact representations without silently substituting zero. Distinguish optional fields from corrupt required facts.
- Original acceptance: Large integers beyond binary64 exact range, fractional decimals, malformed and absent amounts are tested across HTTP, native and storage; no silent precision loss or fabricated zero.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Common Money
- Calculations decision: Exact decimal ingress; no binary64 conversion
- Specific acceptance gate: 9007199254740993 + 1 = 9007199254740994; malformed and absent required values fail.
- Status: design reviewed; implementation evidence pending.


## OVL-123 — Book ownership and storage scope

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/books`, `platform/tenancy`, `platform/access-control`, `security`, `application`, `accounting`.
- Original destination: Books and Tenancy own membership and ownership; Application supplies verified scoped authority; Database enforces typed access scopes and separates author attribution from ownership. Reconcile shared financial record visibility with approved Book ownership ADRs.
- Original acceptance: Two authorised members see the same authoritative Book facts where policy permits; revoked and cross-Book callers cannot access them; user-private records remain private. Verify all shared-record callers.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Books/Tenancy
- Calculations decision: No ownership or scope decisions
- Specific acceptance gate: Identical authorised numerical inputs yield same result irrespective of caller; access tested externally.
- Status: design reviewed; implementation evidence pending.


## OVL-124 — Journal persistence versus financial validation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `kernel/ledger-services`, `accounting`, `application`.
- Original destination: Ledger Core owns financial invariants; Accounting prepares recognised entries; Database atomically enforces persistence constraints, predecessor uniqueness and receipt. Restrict raw record mutation of protected financial families to validated posting contracts. Synthetic test fixtures are not proof of a production bypass.
- Original acceptance: Prove every reachable financial writer validates exact balanced lines, authorised accounts and canonical hash before commit; concurrent append and failure injection demonstrate no partial writes or forks.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Ledger Core/Database
- Calculations decision: No journal validation or commit
- Specific acceptance gate: Balanced numerical totals do not imply a valid journal; verify no posting APIs.
- Status: design reviewed; implementation evidence pending.


## OVL-125 — Backend selection and legacy file safety

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `runtime`, `apps/worker`, `apps/local-runtime`, `apps/sync-server`, `apps/api-server`.
- Original destination: Database owns one backend selection contract for each deployment profile; Runtime and executables consume it. SQLite is device authority under ADR-007; explicitly classify legacy file support and migration. Do not assume instance-local locking protects separate processes.
- Original acceptance: All cooperating processes open the same intended backend; test separate processes, crash durability, failed writes, migration and recovery. Confirm actual local engine selection before removing legacy support.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Database
- Calculations decision: No backend selection
- Specific acceptance gate: Same input yields same output offline and server; no storage imports.
- Status: design reviewed; implementation evidence pending.


## OVL-126 — Schema migration and recovery authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `data`, `platform/books`.
- Original destination: Database owns physical schema and migration execution; Data owns migration governance and verification; infrastructure supplies backup facilities. Preserve numbered migration history and require explicit recovery plan for destructive rollback.
- Original acceptance: Test upgrade, interruption, unsupported schema, backup restoration and data-preserving recovery; rollback must not silently destroy financial history.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Database/Data
- Calculations decision: No schema or recovery
- Specific acceptance gate: Version numerical contracts independently of database migration; preserve historical vectors.
- Status: design reviewed; implementation evidence pending.


## OVL-127 — Portable dump and record registry

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `data`, `platform/books`.
- Original destination: Database owns faithful streaming export/import; domains own record semantics; Data and Books own portability policy and verification. Establish a versioned record registry with complete coverage and authenticated manifests; do not rederive historical relationships.
- Original acceptance: Round-trip all supported kinds and edges, including unknown-version handling, exact money, protected journal history and encrypted content; prove completeness and atomic restoration.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Database/Data/Books
- Calculations decision: No export/import
- Specific acceptance gate: Exact values survive external round trip; no archive APIs.
- Status: design reviewed; implementation evidence pending.


## OVL-128 — Gateway authentication parity and route exemptions

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/gateway`, `platform/identity`, `platform/tenancy`, `platform/access-control`, `security`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`.
- Original destination: Identity owns token verification; Tenancy and Access Control own authorisation; Gateway owns transport enforcement and validated route manifest. Use explicit method/path exemption contracts and fail closed on invalid manifests; verify trusted identity header handling and parity across deployments.
- Original acceptance: Test protected routes with lookalike prefixes, malformed manifests, forged headers, revoked membership and equivalent local/cluster decisions. No bypass is asserted without route reachability evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Gateway/Identity
- Calculations decision: No authentication
- Specific acceptance gate: No token or route dependencies; external route parity remains open.
- Status: design reviewed; implementation evidence pending.


## OVL-129 — Wire canonical calculation and error contracts

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/wire`, `application`, `accounting`, `taxation`, `pensions`, `risk`, `common/currency`.
- Original destination: Wire owns transport representation only; Application routes to reconciled canonical calculation owners. Common owns exact value types; retain native and HTTP compatibility through explicit versioned adapters. Separate pure calculation errors from storage errors.
- Original acceptance: Native and HTTP paths return equivalent typed results and errors for identical inputs; canonical calculator changes propagate to all consumers without duplicate arithmetic or silent defaults.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Wire/Application/Common
- Calculations decision: One canonical calculator and typed errors
- Specific acceptance gate: Native and HTTP adapters must agree for exact decimals and missing inputs; no storage error conflation.
- Status: design reviewed; implementation evidence pending.


## OVL-130 — Stored response evidence versus request echo

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `application`, `adapters/wire`, `kernel/ledger-services`.
- Original destination: Database returns authoritative persisted facts and receipts; Application/Wire may separately label request echoes but never use them as proof of storage or financial commitment.
- Original acceptance: Simulate omitted persisted fields and failed/partial writes; response cannot claim a field was stored or a financial operation committed without authoritative evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Database/Application
- Calculations decision: No commitment evidence
- Specific acceptance gate: A computed 100 is not a persisted 100; failed write cannot change pure result into receipt.
- Status: design reviewed; implementation evidence pending.


## OVL-131 — Compose deployment store drift

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/compose`, `infrastructure/kubernetes`, `adapters/database`, `apps/worker`, `apps/sync-server`, `apps/api-server`.
- Original destination: Database owns backend selection; Compose must use the approved PostgreSQL deployment contract, with legacy Neo4j only in explicitly isolated migration profiles. Align engine, worker and sync store identity.
- Original acceptance: All supported deployment profiles share the intended store; no silent fallback or split Books; integration startup and posting/recovery tests pass.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Database/Infrastructure
- Calculations decision: No deployment store configuration
- Specific acceptance gate: No environment-dependent numerical defaults.
- Status: design reviewed; implementation evidence pending.


## OVL-132 — Network policy flow completeness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/security`, `infrastructure/kubernetes`, `adapters/gateway`, `security`.
- Original destination: Infrastructure Security owns network policy requirements; Kubernetes renders least-privilege bidirectional flow rules for actual gateway, engine, sync, database, broker and telemetry dependencies. Do not substitute network trust for application authorisation.
- Original acceptance: Rendered policies permit required flows and deny unrelated flows in a policy-enforcing cluster; external policies and CNI behaviour must be verified before declaring an outage.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Infrastructure Security
- Calculations decision: No network access
- Specific acceptance gate: Run numerical tests without network; no transport dependency.
- Status: design reviewed; implementation evidence pending.


## OVL-133 — Operational telemetry target drift

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/monitoring`, `infrastructure/compose`, `infrastructure/kubernetes`, `runtime`, `platform/admin`.
- Original destination: Monitoring owns telemetry discovery and operational health; deployment manifests supply actual targets and environment identity. Runtime and applications emit measured health, not fabricated Admin status.
- Original acceptance: Every required deployed process is observed; absent metrics are distinguishable from healthy zero values; no retired service targets or false environment labels.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Monitoring/Runtime
- Calculations decision: No telemetry discovery
- Specific acceptance gate: Missing observation distinct from measured zero; no health claims.
- Status: design reviewed; implementation evidence pending.


## OVL-134 — Dashboard and metric contract reconciliation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/monitoring`, `runtime`, `infrastructure/compose`.
- Original destination: Monitoring owns versioned metric catalogue and dashboard provisioning; retain distinct dashboards only for distinct audiences, with canonical metric units and labels.
- Original acceptance: Dashboards and alerts query emitted metrics with tested units, labels and missing-data semantics; provisioning verifies unique identities.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Monitoring
- Calculations decision: No dashboards
- Specific acceptance gate: Units explicit; no metric catalogue or provisioning.
- Status: design reviewed; implementation evidence pending.


## OVL-135 — Memory utilisation alert arithmetic

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/monitoring`, `runtime`.
- Original destination: Monitoring owns operational alert expressions; use measured usage divided by applicable capacity or resource limit; define missing or unlimited capacity explicitly.
- Original acceptance: Rule tests demonstrate 50% does not trigger a 90% threshold, 95% does after duration, and missing capacity is not reported as healthy.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Monitoring/Common Financial Math
- Calculations decision: Delegate generic ratio; no alert evaluation
- Specific acceptance gate: 50/100=0.5; 95/100=0.95; absent or zero capacity undefined; threshold external.
- Status: design reviewed; implementation evidence pending.


## OVL-136 — Immutable release and supply-chain authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/docker`, `infrastructure/kubernetes`, `infrastructure/compose`, `infrastructure/security`.
- Original destination: Docker owns reproducible image construction; Kubernetes and Compose consume approved immutable release identities; Infrastructure Security owns provenance and vulnerability policy. Preserve locked Cargo build.
- Original acceptance: Release manifests identify immutable digests and provenance; rollback restores verified release; no mutable production tags; dependency and image verification evidence retained.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Infrastructure/Release
- Calculations decision: No release orchestration
- Specific acceptance gate: Pin dependency versions in workspace; reproduce vectors with recorded algorithm version.
- Status: design reviewed; implementation evidence pending.


## OVL-137 — Worker liveness and distributed execution

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/kubernetes`, `infrastructure/monitoring`, `apps/worker`, `runtime`, `application/automation-hands`.
- Original destination: Runtime owns durable execution leases and fencing; Worker reports real progress and graceful drain; Kubernetes owns placement/restarts. Single replica is not proof of exactly-once effects.
- Original acceptance: Stalled worker detected; restart and overlapping workers cannot duplicate financial effects; missed occurrences recover under explicit policy.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Runtime
- Calculations decision: No leases or scheduling
- Specific acceptance gate: Repeated evaluation deterministic; no exactly-once financial claim.
- Status: design reviewed; implementation evidence pending.


## OVL-138 — Health and readiness contract

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/docker`, `infrastructure/compose`, `infrastructure/kubernetes`, `infrastructure/monitoring`, `apps/sync-server`, `apps/api-server`.
- Original destination: Applications expose distinct liveness/readiness and dependency state; Docker and deployment profiles bind probes to actual configured ports; Monitoring consumes truthful status.
- Original acceptance: Rendered probes match listening ports; missing required store prevents readiness but not necessarily liveness; worker has appropriate non-HTTP health evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Applications/Monitoring
- Calculations decision: No readiness endpoints
- Specific acceptance gate: No listener or health service; numerical error distinct from service readiness.
- Status: design reviewed; implementation evidence pending.


## OVL-139 — Secret and infrastructure security contract

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `infrastructure/security`, `infrastructure/compose`, `infrastructure/kubernetes`, `platform/identity`, `adapters/database`.
- Original destination: Infrastructure Security owns secret provisioning, rotation and deployment trust boundaries; Identity owns signing policy; Database owns connection configuration. Explicitly isolate development defaults from production; verify credential names and actual consumers.
- Original acceptance: Production fails closed on missing or development credentials; rotation and least privilege verified; documentation matches actual secret consumers; no claim of encryption merely from named key.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Infrastructure Security
- Calculations decision: No secrets
- Specific acceptance gate: Pure inputs contain no credentials; no environment secret reads.
- Status: design reviewed; implementation evidence pending.


## OVL-140 — Canonical MFA verification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/identity`, `security`, `platform/access-control`, `application`, `adapters/gateway`.
- Original destination: Platform Identity owns enrolment, proof verification and replay protection. Consolidate all MFA paths on genuine factor verification; retire legacy acceptance, invalidate untrusted historical factor evidence and provide secure re-enrolment. Security consumes verified factor evidence, not caller assertions.
- Original acceptance: Every protected operation requiring MFA rejects invalid, expired or replayed proofs; atomic challenge consumption across concurrent requests; recovery and offline enrolment tested.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Identity
- Calculations decision: No MFA
- Specific acceptance gate: No factor verification or challenge state.
- Status: design reviewed; implementation evidence pending.


## OVL-141 — Permission vocabulary and token freshness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/identity`, `platform/access-control`, `platform/capabilities`, `security`, `application`.
- Original destination: RBAC owns permission grants; Capabilities owns capability identifiers and availability, Identity authenticates and issues scoped claims. Security and Application enforce current policy with explicit revocation and offline freshness rules.
- Original acceptance: Role removal and account suspension invalidate or constrain previously issued authorisation within documented bounds; no token grants an unassigned capability.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Access Control/Identity
- Calculations decision: No permissions
- Specific acceptance gate: No token claims in mathematical API.
- Status: design reviewed; implementation evidence pending.


## OVL-142 — Session lifecycle and concurrency

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/identity`, `runtime`, `adapters/database`, `adapters/gateway`, `security`.
- Original destination: Identity owns session lifecycle and evidence. Runtime and Database provide concurrency and atomic persistence; Gateway consumes session validity. Define rotation races, revocation, trusted time and response minimisation.
- Original acceptance: Concurrent validation and rotation cannot resurrect revoked sessions or cause uncontrolled lockouts; expiry and response disclosure match documented policy.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Identity
- Calculations decision: No sessions
- Specific acceptance gate: No clock-dependent session logic; explicit dates only where mathematical.
- Status: design reviewed; implementation evidence pending.


## OVL-143 — Role assignment identity and audit history

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/access-control`, `platform/tenancy`, `platform/identity`, `security`, `audit`, `adapters/database`.
- Original destination: RBAC owns immutable assignment identity and grant/revoke lifecycle; Tenancy supplies scope, Identity supplies actor, Security authorises elevation and Audit independently verifies history. Database enforces uniqueness and atomicity.
- Original acceptance: Identifier collision cannot overwrite another grant; concurrent grants are deterministic; revocation preserves evidence and expiry is validated.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Access Control/Audit
- Calculations decision: No role assignments
- Specific acceptance gate: No grant identifiers or mutation history.
- Status: design reviewed; implementation evidence pending.


## OVL-144 — Typed exact ABAC comparisons

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/access-control`, `security`, `common`, `adapters/wire`.
- Original destination: ABAC owns typed predicates; Common Money and Units supply exact comparisons. Security combines outcomes, treating missing or invalid mandatory evidence as indeterminate rather than permission.
- Original acceptance: Large and fractional monetary thresholds compare exactly with currency and unit checks; missing/type mismatch cannot bypass mandatory restrictions.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Common Money/Units; ABAC external
- Calculations decision: Exact comparison only through Common
- Specific acceptance gate: 9007199254740993 > 9007199254740992; currency mismatch rejected; missing evidence not permission.
- Status: design reviewed; implementation evidence pending.


## OVL-145 — Cryptographic primitives and canonical encodings

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/identity`, `common`, `security`, `infrastructure/security`, `kernel/ledger-core`.
- Original destination: Identity owns protocol semantics, Common owns shared vetted primitives where appropriate; Infrastructure Security owns deployment key protection. Preserve protocol-specific encodings and independent verification; avoid unnecessary custom crypto.
- Original acceptance: Strict protocol parsing, known-answer vectors, malformed input rejection, secure entropy failures and versioned compatibility tested; no claim that existing JWT signature verification is broken without inspection.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Common/Identity
- Calculations decision: No cryptography
- Specific acceptance gate: No custom hash or signature implementation; provenance external.
- Status: design reviewed; implementation evidence pending.


## OVL-146 — Credential policy and algorithm migration

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/identity`, `security`, `runtime`, `infrastructure/security`.
- Original destination: Identity owns versioned password and recovery policy; Security supplies assurance requirements, Runtime resource budgets, Infrastructure Security secret protection. Review applicable standards and support safe algorithm upgrades without truncation.
- Original acceptance: Legacy hashes migrate safely on verified authentication; Unicode and length behaviour explicit; resource exhaustion controlled; recovery cannot bypass required assurance.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Identity/Runtime
- Calculations decision: No credential algorithms
- Specific acceptance gate: No password inputs or recovery policy; computational budgets only for numerical work.
- Status: design reviewed; implementation evidence pending.


## OVL-147 — Unified policy evaluation and evidence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `security`, `platform/access-control`, `platform/identity`, `platform/tenancy`, `application`, `adapters/database`, `audit`.
- Original destination: Security owns final business enforcement outcome, ABAC predicates, RBAC grants, Identity verified authentication and Tenancy scope. Application binds decision and obligations to exact operation and policy version before mutation.
- Original acceptance: Conflicting deny wins; unknown clearance and missing mandatory evidence cannot grant access; approval and step-up are bound to operation and checked before commitment; decision evidence independently verifiable.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Security
- Calculations decision: No enforcement
- Specific acceptance gate: Numerical threshold result cannot confer permission; no policy engine.
- Status: design reviewed; implementation evidence pending.


## OVL-148 — Goodwill and CGU impairment

- Screening: Direct Calculations rewrite
- Original rewrite keys: `accounting`, `assets`, `common/valuation`, `calculations/group_accounting`.
- Original destination: Accounting owns IAS 36 recognition and CGU policy; Assets supplies carrying amounts; Valuation supplies evidenced fair value less disposal costs and value in use; Group Accounting owns consolidation-specific goodwill allocation.
- Original acceptance: Reject missing valuation evidence and invalid carrying amounts; allocate losses subject to asset floors, distinguish permitted reversals from prohibited goodwill reversals, reconcile exact totals.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Accounting/Valuation; allocation candidate pending
- Calculations decision: Preserve goodwill allocation; no CGU policy or recognition
- Specific acceptance gate: Carrying 150 incl goodwill 20, recoverable 110: loss 40; goodwill 20 then remaining 20 subject to supplied floors; infeasible allocation explicit; no goodwill reversal decision.
- Status: design reviewed; implementation evidence pending.


## OVL-149 — Financial instrument classification

- Screening: Direct Calculations rewrite
- Original rewrite keys: `accounting`, `contracts`, `investment`, `common/standards`, `calculations/ifrs`.
- Original destination: Accounting owns framework-specific classification; Contracts and Investment supply instrument terms and actual business model evidence; IFRS calculation implements versioned tests.
- Original acceptance: Test debt, equity and derivatives separately; evaluate contractual cash flows and business model independently; reject unsupported classification; preserve evidence and permitted elections.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Accounting/Contracts/Investment/Standards
- Calculations decision: Preserve numerical contractual cash-flow tests; no classification engine
- Specific acceptance gate: Principal 100 plus supplied interest 5 =105; cash-flow arithmetic alone cannot establish SPPI or business model; preserve existing tests until migrated.
- Status: design reviewed; implementation evidence pending.


## OVL-150 — Expected credit loss measurement

- Screening: Direct Calculations rewrite
- Original rewrite keys: `risk`, `receivables`, `accounting`, `common/statistics`, `common/financial_math`, `calculations/ifrs`.
- Original destination: Risk owns evidenced credit models; Accounting owns applicable impairment methodology and stage determination; IFRS calculation consumes versioned scenarios, exposure and discount inputs.
- Original acceptance: Validate probability bounds, stage-specific horizons, discounted cash shortfalls and scenario weights; distinguish missing from zero; no arbitrary multipliers or maximum across incompatible stages.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Risk/Accounting; Market Risk candidate; Common Financial Math/Statistics
- Calculations decision: Consolidate scenario-weighted discounted credit shortfalls; stage and model external
- Specific acceptance gate: Weights .6/.4, shortfalls 10/30 at one period, discount factor 1/1.1: 18/1.1; reject invalid weights, missing horizon or incompatible stages; no arbitrary multipliers.
- Status: design reviewed; implementation evidence pending.
