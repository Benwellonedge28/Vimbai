# Vimbai Ledger Core — Financial Semantics

## As built, 2027-01-01

This section states what the code and tests show today. The design below it is kept as written.

### Purpose

What a posted entry means, stated once, so every component that reads or writes the ledger reads it the same way. Sections 7 to 20 and 71
to 78 of [RECONCILED-REQUIREMENTS.md](../../../RECONCILED-REQUIREMENTS.md) are the requirements; the predicates named here are in the
[invariant catalogue](../invariants/INVARIANT-CATALOGUE.md), which stays the single authority for each rule.

### Scope

The meaning of an entry, a line, a scope, a reversal and a committed history. Not in scope: which accounts exist (Accounting's chart),
what a policy allows (Accounting and Books), who may post (Security), and how an entry is stored (Database).

### Definitions

| Term | Meaning | In code |
| --- | --- | --- |
| Book | The one scope a ledger history belongs to; an organisation may hold several | `foundation::scope::LedgerScope` |
| Entry | A dated set of lines posted together, with the operation that asked for it | `model::entry::Entry` |
| Line | One movement on one account in one currency: a debit or a credit, never both | `model::line::Line` |
| Amount | An exact decimal of Common `Money`, at most six places in a journal | `vimbai_common::Money`, `monetary::precision` |
| Figure | An amount that may be known, absent, withheld or unknown | `foundation::types::Figure` |
| Operation | The request that produced an entry; the same operation posts once | `foundation::identifiers::OperationId` |
| Reversal | A new entry that is the whole mirror of an earlier one | `corrections::reversal` |
| Commitment | A digest over the canonical bytes of an entry and the commitment before it | `integrity::hash_chains` |
| Checkpoint | A commitment at a position, vouched for from outside the ledger | `integrity::checkpoints` |

### Semantics

1. **Movement.** A line with debit d and credit c moves d − c on its account in its currency. Exactly one of d and c is above zero.
2. **Effect of an entry.** The effect of entry E on account a in currency k is Σ over E's lines on (a, k) of (debit − credit). For every k the
   effects on all accounts sum to zero (LC-001). Effects in different currencies are never added (LC-017).
3. **Scope.** An entry, every line in it, the entry a reversal takes back, a kept balance and a checkpoint belong to one Book, and the
   kernel refuses any mixture (LC-010). An identifier means nothing outside its scope and namespace (`foundation::types::Namespaced`).
4. **Time.** An entry has the day it takes effect, which may be absent for a draft and must be present to post, and the time it was
   recorded, which the store sets. The effective day decides which period and balance it counts in; the recorded time decides nothing
   financial.
5. **Balance.** The balance of (a, k) after position n is the sum of the effects of entries 1..n. A kept balance at n, moved forward by the
   effects of n+1..m, equals the balance at m; where it does not, the entries win (`balance_integrity`).
6. **Correction.** A posted entry is never changed or removed (LC-012, LC-013). A mistake is answered by a reversal, whose effect is the
   exact negation of the original's on every (account, currency, dimensions), followed where needed by a new entry. A reversal is whole
   and happens once (LC-014, LC-015); a partial reversal is refused, by the owner's decision of 2027-01-01.
7. **Money of a reversal.** A reversal is in the currency of the entry it takes back, even after the Book changes the money it keeps
   (LC-016).
8. **Repeat.** Two postings under one operation are one posting when their content is the same and a refusal when it differs (LC-022).
9. **History.** The committed history of a Book is the ordered list of its entries' commitments from its genesis. A walk that verifies
   shows the entries supplied are linked and unchanged; it does not show none are missing after the last (LC-029). Only a trusted
   checkpoint shows that.

### Assumptions

- Amounts enter the kernel already as `Money`; parsing text is the caller's and refuses rather than guesses.
- The chart, the period rules and the policy in force are supplied by their owners; the kernel does not look them up.

### Exclusions

Tax, valuation, revenue recognition, consolidation and reporting are meanings Accounting and Books give to effects. The kernel keeps
the effects exact and leaves their meaning to them.

### Example and counterexample

Sale of 25.00 USD: lines (cash, debit 25.00) and (sales, credit 25.00); the effect is +25.00 on cash and −25.00 on sales, summing to zero.
Counterexample: a reversal with (cash, credit 12.50) and (sales, debit 12.50) has effects that do not negate the original's, and is
refused as `PartialReversalUnsupported` (`a_reversal_is_the_whole_mirror_once_and_never_a_part`).

### Open obligations

Allocation (section 18), dimensions beyond being carried and committed (16), period constraints (18) and policy evidence (17) are not yet
given semantics in code; their rows in the invariant catalogue are Open.

## The design

**Status:** proposed normative design; implementation and independent qualification pending.

**Authority:** `LEDGER-DESIGN.md`, sections 7–20, 71–78; latest alias dispositions control physical paths.

## Purpose and scope

Define exact movements, scope, effects, policy evidence, temporal meaning and correction semantics; reference canonical predicates.

## Specific contract and counterexample

For each monetary line exactly one of debit and credit is positive and the other is zero. Aggregate by authoritative scope and currency identity; never net unrelated currencies. Bind business treatment to versioned evidence. Corrections append new effects; the original remains readable. Counterexample: equal numeric totals in two unrelated currencies do not establish balance.

## Ownership and assumptions

Common owns exact primitives; ledger-core owns financial predicates and commitment semantics; Database owns durable execution; Application composes authoritative context. External policy, identity, transport and replication are not reimplemented here. Historical evidence is interpreted using its original approved profile.

## Detailed normative requirements

The following retained source sections provide the complete applicable parent requirements. Their original numbering is intentional for traceability; later parent reconciliation decisions take precedence over superseded physical paths.

## 7. Foundation

Preserve the original foundation vocabulary and contracts. All paths below are relative to `src/`. Each table is a file inventory and responsibility contract; module roots expose only the listed responsibilities and contain no competing implementation.

| File under foundation/ | Contract and acceptance |
|---|---|
| mod.rs | Controlled exports; private construction of validated evidence. |
| types.rs | Ledger-specific vocabulary; reuse Common primitives. |
| identifiers.rs | Typed ledger identities wrapping Common identifiers; reject invalid scope bindings. |
| scope.rs | Book and organisation binding; no membership lookup. |
| versions.rs | Explicit supported contract and integrity versions; refuse unknown versions. |
| capabilities.rs | Describe supported verification profiles, not commercial entitlements. |
| errors.rs | Single typed financial error taxonomy; distinguish invalid, conflict, incomplete, unsupported and exhausted. |
| results.rs | Exact validation and verification outcomes; no float totals or false success. |
| evidence.rs | Typed references and bindings; references alone do not establish trust. |
| limits.rs | Re-export resource_management budget contract; no second budget implementation. |
| contracts.rs | Shared kernel contract vocabulary; no database or runtime dependencies. |

Inputs are typed Common values and explicit authoritative context. Outputs are typed values or errors. Test malformed identifiers, mismatched scopes, unknown versions and missing evidence. No second Money type, identifier generator, clock or cryptographic primitive.

## 8. Financial model

| File under model/ | Exclusive responsibility and acceptance |
|---|---|
| mod.rs | Controlled model exports. |
| account_reference.rs | Stable account identity; reject absent or wrong-scope reference. |
| book_reference.rs | Stable Book identity; no Book lifecycle. |
| organisation_reference.rs | Optional organisation binding consistent with authoritative tenancy evidence. |
| journal_reference.rs | Stable journal identity. |
| transaction_reference.rs | Operation reference using transaction identity contract. |
| source_reference.rs | Originating event/document reference; no document storage. |
| entry.rs | Single authoritative financial entry representation. |
| line.rs | Single authoritative line representation with identity, account, movement and dimensions. |
| movement.rs | Exact Money and side binding; use direction.rs. |
| direction.rs | Debit/credit vocabulary; no negative conventional movements. |
| amount.rs | Common Money re-export or validated binding, never another decimal engine. |
| quantity.rs | Optional exact quantity and versioned unit reference; no unit conversion engine. |
| provenance.rs | Source and policy evidence associations. |
| metadata.rs | Versioned metadata with explicit committed versus noncommitted fields. |
| revision.rs | Contract revision references, never mutable posted revisions. |
| immutable_record.rs | Committed record wrapper with private construction and commitment evidence. |

A validated record binds journal and transaction identifiers, organisation and Book, account, debit or credit, currency, effective accounting date, recording time, source, policy revision, integrity version, predecessor and dimensions. Required fields depend on explicit versioned journal profiles; missing required fields fail. Model types do not manage accounts, Books, organisations or documents. Draft, validated, prepared and committed states must be distinct; no caller may fabricate a committed state from a draft. Quantity is not money and does not substitute for a monetary balancing side. Test exact round trips, cross-scope references and immutable-record construction.

## 9. Financial invariants

The original nested structure is retained. All predicates are pure; validation composes them and never duplicates their arithmetic.

| File under invariants/ | Contract |
|---|---|
| mod.rs | Export predicates. |
| catalogue.rs | Stable LC identifiers (retain LC-001–050). |
| invariant_id.rs | Typed invariant identifier. |
| evaluation.rs | Predicate result vocabulary. |
| violations.rs | Structured violation evidence. |
| composition.rs | Deterministic composition, not a second validation engine. |
| double_entry/mod.rs | Expose exact double-entry predicates. |
| double_entry/balance.rs | Compare exact totals for equality, no tolerance. |
| double_entry/line_structure.rs | Exactly one positive side per conventional monetary line. |
| double_entry/minimum_structure.rs | At least two monetary lines, an accounting invariant rather than capacity limit. |
| double_entry/non_negative.rs | Reject negative debit or credit. |
| double_entry/exact_totals.rs | Delegate to monetary/exact_totals.rs. |
| double_entry/compound_entries.rs | Apply the same predicates to arbitrary compound entries. |
| identity/mod.rs | Export identity predicates. |
| identity/journal_identity.rs | Validate journal identity and supplied uniqueness evidence. |
| identity/transaction_identity.rs | Delegate operation identity semantics to transaction/. |
| identity/line_identity.rs | Detect duplicate line identities. |
| identity/source_identity.rs | Validate source bindings under the applicable profile; do not assume one source means one journal. |
| scope/mod.rs | Export scope checks. |
| scope/book.rs | Enforce Book binding. |
| scope/organisation.rs | Enforce organisation binding. |
| scope/account.rs | Validate account scope evidence. |
| scope/cross_scope.rs | Reject cross-scope postings absent approved coordination contract. |
| history/mod.rs | Export history predicates. |
| history/immutability.rs | Reject destructive committed-record changes. |
| history/continuity.rs | Delegate chain continuity to integrity/. |
| history/uniqueness.rs | Define uniqueness requirements; Database enforces atomically. |
| history/correction_linkage.rs | Delegate correction matching to corrections/. |
| history/historical_consistency.rs | Verify versioned historical meaning. |
| conservation/mod.rs | Export conservation checks. |
| conservation/monetary.rs | Delegate to monetary/conservation.rs. |
| conservation/currency.rs | Delegate denomination checks to currency/. |
| conservation/quantity.rs | Check supplied like-unit conservation where applicable; no conversion engine. |
| conservation/batch.rs | Check declared batch conservation without hiding an invalid individual journal. |

For conventional monetary journals, sum(debits) = sum(credits) exactly. Each side is nonnegative and exactly one side per line is positive. Example: debit inventory 1000, debit recoverable tax 150, credit supplier payable 1150; both totals equal 1150. Balance alone proves neither authorisation nor economic legitimacy. Test one-sided, zero, negative, compound, tiny and large exact amounts; reject mixed denominations where no valid functional-currency context exists. No universal nonnegative account balance rule.

## 10. Validation

| File under validation/ | Contract |
|---|---|
| mod.rs | Public validation boundary. |
| request.rs | Typed input intent and profile. |
| report.rs | Exact totals and stable violations. |
| context.rs | Explicit authoritative snapshots and resource budget. |
| engine.rs | Single orchestration of invariant predicates. |
| composition.rs | Ordered check plan; reuse invariants/composition.rs. |
| completeness.rs | Identify missing required evidence. |
| determinism.rs | Establish deterministic check ordering; no ambient time or randomness. |
| structural/mod.rs | Structural checks. |
| structural/journal.rs | Validate entry structure using invariant predicates. |
| structural/lines.rs | Delegate line checks. |
| structural/identifiers.rs | Delegate identity checks. |
| structural/references.rs | Validate required reference presence and binding. |
| structural/metadata.rs | Validate profile-specific metadata. |
| financial/mod.rs | Financial check composition. |
| financial/double_entry.rs | Invoke single exact validator. |
| financial/amounts.rs | Invoke monetary checks. |
| financial/currencies.rs | Invoke currency checks. |
| financial/dimensions.rs | Invoke dimension checks. |
| financial/periods.rs | Invoke period evidence checks. |
| financial/conservation.rs | Invoke conservation checks. |
| contextual/mod.rs | Context evidence checks. |
| contextual/account_snapshot.rs | Bind authoritative account state/version. |
| contextual/policy_snapshot.rs | Bind policy revision. |
| contextual/period_snapshot.rs | Bind period state/version. |
| contextual/book_snapshot.rs | Bind Book scope and version. |
| contextual/history_snapshot.rs | Bind ledger head and history version. |
| batch/mod.rs | Batch validation composition. |
| batch/entries.rs | Validate every entry individually. |
| batch/dependencies.rs | Check declared dependency consistency. |
| batch/completeness.rs | Refuse incomplete required effect sets. |
| batch/atomic_effects.rs | Bind complete atomic group requirements. |

Inputs are immutable explicit facts. Outputs distinguish valid, invalid, incomplete context, unsupported version, resource exhaustion, integrity failure and stale-state conflict. Validated values have private construction and bind exact input and context. No database lookup, policy invention or caller assertions treated as authoritative proof. Test determinism, missing evidence, stale versions and invalid entries hidden inside balanced batches.

## 11. Journal integrity model

| File under journal/ | Contract |
|---|---|
| mod.rs | Journal contract exports. |
| header.rs | Header profile and required fields. |
| entry.rs | Reuse model/entry.rs; no competing type. |
| line.rs | Reuse model/line.rs. |
| compound.rs | Compound journal structure using invariant predicates. |
| identity.rs | Reuse model references and identity predicates. |
| source.rs | Source binding rules. |
| classification.rs | Extensible versioned journal category references. |
| metadata.rs | Reuse model metadata; define journal-specific requirements. |
| sequence.rs | Checked sequence contract; no wall-clock ordering assumption. |
| linkage.rs | Predecessor and correction references. |
| lifecycle_contract.rs | Financial intent/validated/prepared/committed distinctions. |
| immutable_payload.rs | Bind exact canonical payload; delegate encoding. |
| draft_constraints.rs | Draft eligibility only, not durable posting. |
| posted_constraints.rs | Require commitment evidence and immutable record. |
| batch.rs | Journal grouping contract; reuse transaction atomic group. |
| verification.rs | Compose authoritative journal predicates. |

Support general, compound, subsidiary-reference, opening, closing, reversal, adjustment, reclassification, recurring-reference, consolidation-reference, fund-accounting and statistical-reference entries without a permanently closed category enumeration. Statistical references cannot bypass monetary posting invariants. Accounting constructs business journals and owns operational drafts. Test lifecycle transitions and category extension without changing financial predicates.

## 12. Posting authority

| File under posting/ | Contract |
|---|---|
| mod.rs | Controlled posting API. |
| request.rs | Posting request contract. |
| context.rs | Reuse validation context with execution evidence. |
| intent.rs | Exact financial intent; reuse model entry. |
| validated_intent.rs | Private validated wrapper bound to request and state. |
| effect.rs | Exact financial movement effect. |
| effect_set.rs | Complete indivisible financial effects. |
| preconditions.rs | Compose expected head, versions, uniqueness and authority bindings. |
| postconditions.rs | Required durable record, sequence and receipt relationships. |
| constraints.rs | Compose existing invariant checks. |
| receipt_contract.rs | Reuse transaction/receipt.rs; no competing receipt. |
| rejection.rs | Typed rejection using foundation errors. |
| provenance.rs | Bind source and authority evidence. |
| batch/mod.rs | Batch posting interface. |
| batch/model.rs | Reuse transaction atomic group. |
| batch/validation.rs | Delegate to validation/batch. |
| batch/dependencies.rs | Reuse transaction dependencies. |
| batch/effect_set.rs | Compose complete effects. |
| batch/verification.rs | Verify complete committed group. |
| verification/mod.rs | Posting evidence checks. |
| verification/intent_binding.rs | Compare exact intent commitment. |
| verification/effect_binding.rs | Verify effects correspond to intent. |
| verification/receipt_binding.rs | Delegate receipt verification. |
| verification/committed_record.rs | Verify durable record evidence and postconditions. |

Accounting constructs intent; Application obtains trusted authority and policy evidence; Database supplies authoritative state; Core validates and prepares effects and commitment plan; Database atomically enforces preconditions and persists records, head, uniqueness and receipt; execution layer returns durable outcome; independent verification checks history. Validation is not a reusable permission. Any changed financial content or state requires revalidation. Test altered intent, stale head, partial effects and fabricated receipts. Core does not execute SQL, authenticate, schedule or retry.

## 13. Financial transaction contracts

| File under transaction/ | Contract |
|---|---|
| mod.rs | Transaction contract exports. |
| identity.rs | Scoped operation identity using Common identifiers. |
| envelope.rs | Versioned operation envelope. |
| intent.rs | Bind posting intent without duplicate model. |
| effect.rs | Reuse posting effects. |
| atomic_group.rs | Complete indivisible financial group. |
| dependencies.rs | Validate declared dependency graph; reject cycles where ordering is required. |
| ordering.rs | Deterministic group ordering. |
| lifecycle.rs | Prepared, committed, rejected, conflict and uncertain states. |
| transition_constraints.rs | Permitted transitions and evidence requirements. |
| outcome.rs | Distinguish committed, rejected, conflict and unknown outcomes. |
| receipt.rs | Single durable receipt contract binding scope, identity, fingerprint, records and commitment. |
| provenance.rs | Source and authority bindings. |
| idempotency/mod.rs | Idempotency semantics. |
| idempotency/operation_identity.rs | Reuse scoped transaction identity. |
| idempotency/payload_binding.rs | Versioned canonical fingerprint of operation and payload. |
| idempotency/duplicate_equivalence.rs | Exact same identity and payload equivalence. |
| idempotency/conflicting_reuse.rs | Reject same identity with different payload. |
| idempotency/receipt_binding.rs | Verify returned prior outcome corresponds to original request. |
| verification/mod.rs | Transaction evidence verification. |
| verification/transaction.rs | Verify transaction bindings. |
| verification/atomic_group.rs | Verify complete group evidence. |
| verification/dependencies.rs | Verify required dependency outcomes. |
| verification/outcome.rs | Verify durable outcome evidence; never infer commit from timeout. |

New identity is eligible for validation; identical retry returns the existing authoritative outcome if committed; conflicting payload is rejected; interrupted unknown outcome must be resolved against persistence before another effect. Durable idempotency records and uniqueness constraints are atomically persisted with financial effects. Test concurrent identical requests, conflicting reuse, crash before/after commit and lost response. Database owns execution; Core owns equivalence and receipt semantics.

## 14. Exact monetary integrity

| File under monetary/ | Contract |
|---|---|
| mod.rs | Exact monetary contract exports. |
| contract.rs | Common Money as sole authoritative representation. |
| amount_validation.rs | Reject malformed or unsupported monetary values; no default zero. |
| exact_totals.rs | Single authoritative exact accumulation using Common arithmetic. |
| comparison.rs | Exact equality and ordering using Common. |
| sign.rs | Conventional movement sign checks; reuse invariant rules. |
| conservation.rs | Verify exact equality of supplied totals. |
| precision/mod.rs | Precision evidence checks. |
| precision/representation.rs | Validate exact decimal representation via Common. |
| precision/scale_constraints.rs | Validate explicit versioned boundary constraints, not universal internal scale. |
| precision/precision_loss.rs | Detect loss at conversion or interchange boundary. |
| precision/canonical_amount.rs | Delegate generic decimal encoding to Common and ledger field rules to canonicalisation. |
| precision/validation.rs | Compose precision checks. |
| rounding/mod.rs | Rounding evidence contracts. |
| rounding/policy_reference.rs | Bind applicable external rounding policy. |
| rounding/rounding_evidence.rs | Verify supplied rounding evidence; Common owns arithmetic. |
| rounding/residual_validation.rs | Require explicit residual assignment. |
| rounding/conservation.rs | Delegate to monetary/conservation.rs. |
| allocation/mod.rs | Allocation evidence contracts. |
| allocation/allocation_evidence.rs | Bind source amount and supplied allocations. |
| allocation/residuals.rs | Verify explicit residual treatment. |
| allocation/verification.rs | Verify sum of allocations equals source exactly. |

No f32/f64 in target financial interfaces, arithmetic or outputs. Use arbitrary-precision Common Money, exact decimal strings, explicit rounding policies and configurable resource budgets. No universal two-, six- or ten-place internal scale, tolerance, silent truncation, overflow or invalid-to-zero substitution. Currency display is external. Support historical, current and future currency identities including non-ISO and redenominated currencies; currency registry and subdivision definitions belong to Common/Currency. Nondecimal subdivision ratios may use exact rational metadata; amounts not exactly representable in decimal require an explicit approved representation or rounding policy, never silent approximation.

The existing six-decimal interchange contract remains authoritative until formally amended and versioned. Legacy ten-decimal float validation must be retired through consumer migration. A value such as 0.000000000001 must never silently become zero; if the active wire version cannot represent it, reject explicitly or use an approved newer version. Historical committed bytes and meanings remain unchanged. Do not fabricate precision lost in historical data.

For allocation A = sum(a_i) exactly. Common owns allocation and rounding algorithms; Accounting selects applicable policy; Core verifies conservation and evidence. Tests cover very small and large values, different decimal scales representing equal values, malformed inputs, explicit boundary refusal, residual conservation, currency mismatch and resource exhaustion. All modules above depend only on approved kernel/Common contracts; facades delegate and contain no duplicate authoritative arithmetic.

### Original requirement preservation — section 14

Common remains the sole decimal, rounding and allocation arithmetic authority. Ledger-specific exact accumulation and conservation predicates must be reused by all validation paths. A representation conversion must report loss before any commitment; a rejected interchange value must not be replaced by zero. Preserve legacy verification separately from new posting eligibility.

## 15. Currency integrity

The kernel validates denomination bindings and conservation, not exchange-rate discovery, currency registration or accounting treatment. Preserve existing accounting exchange.rs, fx_balances.rs, fx_revaluation.rs and fx_settlement.rs responsibilities. ADR-012 governs the functional currency of each ledger. Transaction and reporting currencies are distinct; unrelated denominations cannot be summed as though identical. Bind rate provenance, effective date, policy revision and conversion results where applicable. Currency identities must support historical, present and future definitions without a fixed ISO enumeration or universal decimal scale.

| File under currency/ | Exclusive contract |
|---|---|
| mod.rs | Export currency integrity contracts. |
| reference.rs | Consume versioned Common currency identity; reject unresolved references. |
| denomination.rs | Bind amount to denomination and definition revision. |
| functional_currency.rs | Verify ledger functional currency against authoritative context. |
| transaction_currency.rs | Preserve original transaction denomination and amount. |
| reporting_currency.rs | Bind reporting denomination without treating presentation as posting. |
| amount_binding.rs | Verify exact amount and currency association. |
| conversion_evidence.rs | Bind supplied conversion result to source, rate and policy; delegate arithmetic to Common. |
| rate_reference.rs | Identify authoritative rate evidence, not fetch rates. |
| rate_version.rs | Reject missing or mismatched rate revision. |
| balance_constraints.rs | Invoke sole double-entry predicate on applicable functional amounts. |
| settlement_constraints.rs | Verify supplied settlement evidence against applicable denomination contract. |
| revaluation_constraints.rs | Verify references and conservation of externally prepared revaluation effects. |
| rounding_constraints.rs | Delegate to monetary rounding evidence checks. |
| verification.rs | Compose currency checks and report incomplete evidence explicitly. |

Acceptance: mixed currencies cannot accidentally balance; unknown or expired definitions are resolved using effective-date evidence, not defaults; historical redenomination does not alter committed records; explicit residuals conserve amounts. Banking owns approved rate records; Common Market Data owns observations; Accounting determines translation and recognition. No float conversion or duplicate FX engine.

### Original requirement preservation — section 15

Currency identity is not merely a display code. Bind the authoritative definition revision and effective date; preserve original and functional amounts separately. Reporting translation cannot mutate committed effects. Common/Currency owns definitions, Banking approved rates, Common Market Data observations and Accounting treatment. No kernel rate catalogue or FX engine.

## 16. Accounting dimensions

Dimensions may describe departments, projects, funds, programmes, branches, cost centres, grants, contracts and future user-defined classifications. Registries and business vocabulary remain external. No fixed maximum dimension count; explicit resource budgets protect validation. Preserve historical identities and schema revisions.

| File under dimensions/ | Exclusive contract |
|---|---|
| mod.rs | Export dimension contracts. |
| reference.rs | Typed reference to authoritative dimension definition. |
| assignment.rs | Bind dimension value to movement identity. |
| dimension_set.rs | Represent supplied assignments without silent deduplication. |
| schema_reference.rs | Identify applicable external schema. |
| version.rs | Bind schema revision to validation context. |
| scope.rs | Verify Book and organisation scope using foundation checks. |
| cardinality.rs | Verify supplied schema cardinality, not hardcoded limits. |
| required_dimensions.rs | Verify required assignments against authoritative evidence. |
| combination_constraints.rs | Verify supplied allowed combinations without owning classification policy. |
| canonical_order.rs | Delegate deterministic ordering to canonicalisation. |
| verification.rs | Compose checks and return typed violations. |

Acceptance: reject missing required dimensions, cross-scope references and ambiguous duplicates; preserve exact allocations and reversal dimension bindings; deterministic encoding under reordered input where schema defines unordered sets. Accounting owns dimension policy; Common Classification owns reusable classification vocabulary.

### Original requirement preservation — section 16

Dimension cardinality and permitted combinations are external schema facts, not kernel business rules. Preserve historical assignments even after a registry changes. Scope, canonical ordering and duplicate detection delegate to their existing canonical predicates.

## 17. Accounting policy constraints

Ledger Core is accounting-standard neutral. It verifies financial effects against explicit authoritative constraint evidence, not an independent recognition or measurement engine. IFRS, IFRS for SMEs, IPSAS, national GAAP, fund accounting, encumbrance accounting, management accounting, consolidation, Islamic accounting and cash/accrual accounting remain supported through external policy contracts. This does not itself establish regulatory compliance.

| File under accounting_constraints/ | Exclusive contract |
|---|---|
| mod.rs | Export policy evidence contracts. |
| policy_reference.rs | Identify applicable policy authority and record. |
| policy_version.rs | Bind immutable revision. |
| policy_snapshot.rs | Carry trusted policy facts and validity context. |
| effective_period.rs | Verify applicability to financial effective date. |
| constraint_set.rs | Represent approved typed constraints, not arbitrary executable policy. |
| evaluation.rs | Compose kernel predicates against supplied constraints; unknown kinds are unsupported. |
| evidence.rs | Bind policy decision to exact intent and context. |
| account_constraints.rs | Verify supplied account eligibility and scope evidence. |
| recognition_constraints.rs | Verify binding to external recognition decision. |
| classification_constraints.rs | Verify supplied classification evidence. |
| measurement_constraints.rs | Verify exact supplied amounts and measurement evidence. |
| basis_constraints.rs | Bind cash/accrual or other approved basis evidence. |
| fund_constraints.rs | Apply explicitly supplied fund conservation constraints. |
| commitment_constraints.rs | Verify encumbrance-effect evidence without managing commitments. |
| consolidation_constraints.rs | Verify supplied elimination and adjustment effects. |
| statistical_constraints.rs | Distinguish nonmonetary records from authoritative monetary postings. |
| verification.rs | Report applicable, missing, invalid or unsupported evidence. |

Acceptance: stale policy revisions and mismatched intent digests fail; absent evidence is indeterminate, never success. Accounting owns standards interpretation and account management; Application obtains trusted evidence. Statistical quantities use Common Units and cannot substitute for monetary balance.

### Original requirement preservation — section 17

A valid evidence binding does not prove the external accounting decision is correct. Report structural integrity and policy-evidence verification separately. Accounting owns recognition, measurement, classification, basis and consolidation decisions; unsupported constraint kinds refuse rather than execute arbitrary supplied rules.

## 18. Financial period constraints

Accounting manages periods and calendars; Core validates supplied period evidence. Database atomically enforces relevant revisions at commit, including concurrent closure. ADR-013 continuous reporting does not require closing periods. Effective date and recording order remain distinct.

| File under period_constraints/ | Exclusive contract |
|---|---|
| mod.rs | Export period evidence contracts. |
| period_reference.rs | Identify applicable period. |
| period_snapshot.rs | Carry authoritative state and revision. |
| calendar_reference.rs | Bind external calendar definition. |
| effective_date.rs | Verify date applicability using Common temporal primitives. |
| open_period.rs | Verify evidence permitting ordinary posting. |
| closed_period.rs | Reject ordinary posting where policy forbids it. |
| adjustment_period.rs | Verify explicit adjustment permission. |
| backdating.rs | Bind approved effective date without changing commit sequence. |
| reopening_evidence.rs | Verify authorised reopening evidence and revision. |
| closing_preconditions.rs | Emit required state preconditions, not execute closure. |
| concurrent_closure.rs | Delegate revision conflict checks to concurrency contracts. |
| verification.rs | Compose period checks. |

Acceptance: closure between preparation and commit causes conflict or authorised revalidation; missing snapshot fails closed; historical reports remain reproducible without mandatory period closure. No period scheduler or calendar engine.

### Original requirement preservation — section 18

Period management and reopening authorisation remain Accounting and Application responsibilities. Bind the exact period revision and effective date to the intent; Database must atomically compare the revision at commitment. A reporting cutoff is not a posting closure.

## 19. Balance integrity

For an applicable account, closing balance = opening balance + sum of signed committed movements. Normal-balance convention comes from the authoritative financial model. Derived balances, cached views and reports are not independent financial truth. No universal prohibition on negative account balances. Ledger Services owns operational projections and reconciliation under ADR-002/009; Core owns pure integrity predicates.

| File under balance_integrity/ | Exclusive contract |
|---|---|
| mod.rs | Export pure balance verification contracts. |
| balance_reference.rs | Bind account, denomination, scope and history boundary. |
| movement.rs | Interpret signed effect from authoritative movement model. |
| exact_delta.rs | Use sole exact monetary accumulation for movement delta. |
| opening_balance.rs | Verify supplied opening evidence against history boundary. |
| closing_balance.rs | Verify supplied closing value equals opening plus delta. |
| running_balance.rs | Verify supplied sequence of balances incrementally; no projection store. |
| conservation.rs | Delegate to monetary conservation predicate. |
| control_totals.rs | Verify supplied control totals, not compute business reconciliation reports. |
| trial_balance_constraints.rs | Verify exact applicable debit/credit totals. |
| projection_contract.rs | Specify evidence needed to verify derived views. |
| snapshot_contract.rs | Bind snapshot to ledger head and version. |
| discrepancy.rs | Describe exact mismatch and affected evidence. |
| verification.rs | Compose pure balance checks. |

Acceptance: replay and supplied projections agree exactly; stale or incomplete history cannot certify current balances; unrelated currencies remain separate; no duplicate balance database or arithmetic engine.

### Original requirement preservation — section 19

Verify the identity closing = opening + signed movements only over a complete, scoped, denomination-consistent history. Normal-balance conventions are supplied facts. Ledger-services owns projections and reconciliation; the kernel checks supplied evidence without a second balance store or independent reporting engine.

## 20. Corrections, reversals and adjustments

Original journals remain immutable. Full reversal negates each original movement with exact multiplicity, account, currency, scope and applicable dimensions. For example debit Expense 500 and credit Bank 500 is reversed by credit Expense 500 and debit Bank 500; both records remain in history. Aggregate equivalence alone does not establish exact reversal. Existing one-full-reversal uniqueness must be enforced atomically by persistence. Partial reversal is a conditional extension, not authority to bypass existing uniqueness: requires explicit approved policy and compatible contract amendment, with cumulative eligibility checked atomically. Otherwise use authorised adjustment workflows.

| File under corrections/ | Exclusive contract |
|---|---|
| mod.rs | Export correction contracts. |
| correction_reference.rs | Identify correction and original commitment. |
| reason.rs | Bind supplied reason reference without interpreting business policy. |
| original_binding.rs | Verify immutable original identity and digest. |
| reversal/mod.rs | Export exact reversal predicates. |
| reversal/exact_match.rs | Single authoritative multiset comparison using exact Money. |
| reversal/line_multiplicity.rs | Preserve duplicate counts in matching; no aggregate-only equivalence. |
| reversal/account_binding.rs | Verify matching account references. |
| reversal/currency_binding.rs | Verify original denomination and exact amount bindings. |
| reversal/dimension_binding.rs | Verify applicable dimension identity and revision. |
| reversal/full_reversal.rs | Compose complete mirrored movement checks and uniqueness precondition. |
| reversal/partial_reversal.rs | Conditional approved extension; verify eligible residual and cumulative limits, otherwise unsupported. |
| reversal/verification.rs | Compose exact reversal evidence checks. |
| adjustment/mod.rs | Export adjustment contracts. |
| adjustment/effect.rs | Validate supplied new effects via normal posting rules. |
| adjustment/linkage.rs | Bind original and adjustment identities. |
| adjustment/constraints.rs | Verify external adjustment policy evidence. |
| adjustment/verification.rs | Compose adjustment checks. |
| reclassification/mod.rs | Export reclassification contracts. |
| reclassification/source.rs | Bind supplied source movement evidence. |
| reclassification/destination.rs | Bind destination account and scope evidence. |
| reclassification/conservation.rs | Delegate exact conservation checks. |
| reclassification/verification.rs | Compose reclassification checks. |
| restatement/mod.rs | Export restatement evidence contracts. |
| restatement/historical_binding.rs | Bind historical records without mutation. |
| restatement/policy_revision.rs | Bind externally authorised revised policy. |
| restatement/correction_chain.rs | Verify linked correction continuity. |
| restatement/verification.rs | Compose restatement evidence checks. |

Acceptance: reject wrong amount, currency, account, dimension, duplicate multiplicity, original identity or scope; concurrent duplicate reversal cannot both commit; corrections preserve original bytes; unsupported partial reversal refuses explicitly. Accounting determines treatment, Database enforces durable uniqueness, existing reversal.rs delegates to this single implementation.

### Original requirement preservation — section 20

Preserve exact movement multiplicity and original identity, not merely aggregate net equality. Accounting selects correction treatment; Database enforces atomic uniqueness. Partial reversals remain unsupported until approved policy and compatible persistence contracts exist. Never alter the original committed record.

## 71. Ledger-core and Accounting ownership boundaries

Normative refinement of sections 3, 17, 42–48 and 62. ADR-002 remains controlling. Accounting decides recognition, measurement, classification, presentation, correction eligibility and policy; Core decides universal financial validity. Application obtains authoritative context and coordinates; Database commits atomically; Ledger Services reads and verifies. No Core dependency on Accounting or domain-specific policy execution. A balanced entry is not evidence of compliance with a standard.

Repository evidence: Accounting inventory at the pinned commit contains ACCOUNTING-DESIGN.md (blob 45404e67b84fb97a78f2ea72f032278400e48935), Cargo.toml and 44 Rust source files (inventory, not a fresh behavioural audit). The following boundary mapping is normative target ownership, not a claim of implemented conformance.

| Existing Accounting source | Accounting-side responsibility | Kernel contract |
|---|---|---|
| accruals.rs, revenue_recognition.rs, expenses.rs, depreciation.rs | Recognition and timing | Exact effects, original linkage, period preconditions |
| bad_debts.rs, doubtful_debts.rs, stock_adjustments.rs, suspense.rs | Measurement and correction policy | Conservation and immutable correction |
| chart.rs, departments.rs, fund_accounting.rs | Chart and dimension policy | Stable scoped references and supplied constraints |
| document_currency.rs, exchange.rs, fx_balances.rs, fx_revaluation.rs, fx_settlement.rs | Functional currency treatment and rate selection | Exact amounts, currency identity and evidence binding |
| periods.rs, year_end_close.rs | Period and closure policy | Versioned period constraints and commit-time recheck |
| opening_balances.rs, subsidiary_journals.rs, bookkeeping.rs, ledger_book.rs | Posting intent and accounting lifecycle | One validation authority, complete effects and receipt binding |
| company_accounting.rs, intercompany.rs | Entity accounting and elimination decisions | Per-Book conservation and participant evidence |
| balance_sheet.rs, cash_flow.rs, cash_flow_schedule.rs, ifrs_reports.rs, trading_account.rs | Statement semantics and presentation | Verified underlying movements and cutoff evidence |
| aged_payables.rs, aged_receivables.rs, ageing.rs, bank_reconciliation.rs | Accounting reconciliation and ageing semantics, subject to domain reconciliation | Exact comparison predicates only |
| cashbook.rs, payroll.rs, tax.rs, tax_ledger.rs, taxes.rs | Accounting mapping of business facts; specialist domains retain their own authority | Exact effect integrity, no tax/payroll engine |
| facts.rs, measures.rs, progress.rs, find.rs, standards.rs, lib.rs | Accounting facts, measures, discovery and public orchestration interfaces | Typed financial facts and policy references only |

Accounting shall not reimplement balance or reversal predicates. Core shall not choose account roles, generate recognition schedules, select rates, calculate tax, interpret standards or construct statements. Common owns Money and reusable primitives; Calculations owns reusable mathematical methods. Existing accounting modules may require separate reconciliation with specialist domains; this document does not transfer their ownership unilaterally.

## 72. Accounting policy-independent financial validation

Accept a typed intent and immutable context containing scope, account identities, currency definitions, policy revision, applicable period and explicit constraint evidence. Accounting produces policy decisions; Application verifies provenance and supplies context. Core checks supported structural constraints and mandatory invariants, not arbitrary executable policy scripts. Unknown mandatory constraints, absent required evidence or unsupported versions refuse validation. A policy cannot disable universal invariants. Cash/accrual, IFRS, IPSAS, US GAAP, national and fund accounting use the same kernel. Policy evidence is not certification of compliance. Historical verification uses original versions, not current rules. Tests: same balanced intent under different supported policies; unsupported constraint; forged scope; stale policy; attempted invariant override. Expected results distinguish invalid, incomplete and unsupported.

## 73. Financial invariant composition

Define predicates P_i(intent, context) with stable invariant IDs and typed outcomes. Acceptance requires every applicable mandatory predicate to pass; not-applicable requires explicit applicability evidence. Unknown or exhausted evaluation cannot pass. Evaluate dependency prerequisites before dependent predicates; report deterministic ordered failures. Contradictory constraints yield explicit refusal, not priority-based bypass. Implication is a documented proof relationship, never an excuse to skip a check without verified equivalence. Exact conservation is evaluated per authorised balancing scope using Common Money; no summation across unrelated currencies. Tests include permutation, compound entries, conflicting constraints, missing dependencies, arbitrary decimal magnitude and cancellation. Proof obligations link LC identifiers to existing section 52 models; no second invariant engine.

## 74. Financial effect-set completeness

Bind intent identity, scope, ordered canonical effects, required companion effects, read dependencies and expected state to a single commitment plan. Accounting declares required business effects; Core validates the declared set and structural dependencies, not whether an omitted economic event should have been recognised. Database atomically commits all mandatory effects and receipt or none. Reject duplicate effect IDs, dangling required links, mismatched scope, missing declared effects and changed intent. Cross-Book coordination requires approved participant protocol; each Book remains independently balanced. No partial success is labelled atomic. Test omitted register transition, duplicate journal, reordered canonical set, concurrent draft promotion and interrupted multi-effect commit. External integration tests must prove atomicity; pure tests only prove plan validity.

## 75. Validation certificates and durable commit evidence

A validation certificate is an opaque typed result minted only by the canonical validator, not an authentication credential or proof of persistence. Bind canonical intent digest, effect digest, context version, invariant version, policy and authority references, expected predecessor and read dependencies. Any change requires revalidation. A commitment plan is not a receipt. Database rechecks dependencies and authority conditions at the linearisation boundary and issues durable receipt only after successful commit. Core verifies receipt identity, effect commitment, sequence and predecessor against authoritative evidence. Uncertain outcomes require lookup of durable operation identity; absence must be distinguished from unavailable storage. Retry equivalent intent returns original receipt; conflicting intent refuses. Test forged certificate, altered effects, stale head, crash after commit before response, duplicate receipt and mismatched receipt scope. No new signing/key custody implementation.

## 76. Causal and referential financial integrity

Use immutable scoped identifiers and explicit typed relationship kinds for originals, corrections, source facts, dependencies and participant effects. Validate reference existence using supplied authoritative snapshots, not direct database reads. Database rechecks existence and version at commit. Reject ambiguous account numbers, cross-scope references without an approved coordination contract, self-reversal and cycles in relationships required to be acyclic. Wall-clock order is not causal proof; use sequence, predecessor and explicit dependency evidence. Distinguish missing evidence from invalid relationship. Accounting decides business causality and recognition; Core verifies declared relationship structure. Tests: duplicate account identity, missing original, stale account snapshot, reordered replication and valid historical references after account retirement.

## 77. Financial authority and finality contracts

Bind authority reference, scope, epoch, delegated capability and required freshness to intent and commitment. Identity, Tenancy and Security determine authority; Core validates binding and required evidence; Database enforces commit-time fencing. Independent offline Books may commit locally under their authority; shared replicas remain provisional unless approved authority and finality evidence permit commitment. Reject stale epochs, mismatched participants, replayed approvals and conflicting authoritative histories. Finality outcomes distinguish proposed, prepared, provisional, committed, partially committed, aborted, compensated and indeterminate. Compensation is a new authorised effect, never erasure. No consensus or network protocol in Core. Test partition, authority revocation, split-brain, stale fencing and ambiguous commit; external protocol conformance required.

## 78. Continuous financial projection integrity

Every durable commit exposes immutable effect identity and ordered history position for downstream consumption. Ledger Services owns projection construction, Accounting owns statement semantics, Reporting owns presentation. Core supplies exact movement and comparison predicates. Projection evidence binds scope, effective cutoff, recorded cutoff, history head, coverage and version. A projection is complete only when all required committed effects through its declared cutoff are included; lag and gaps must be explicit. No mandatory period close to obtain statements. Retroactive corrections affect effective-date views while recorded-date views preserve historical knowledge. No promise of instantaneous distributed projection convergence. Test replay, duplicate delivery, missing sequence, late correction, open-period report and snapshot mismatch. No materialised view or reporting engine in Core.

## Acceptance and evidence

Apply the acceptance criteria in the retained sections and the parent sections 88.11–88.18. Record canonical path, test revision, exact input, expected and observed outcome, evidence artifact and reviewer. No test or proof execution is claimed by this document.

## Financial semantic decision table — FS-01–06

| ID | Input condition | Required result |
|---|---|---|
| FS-01 | Functional currency group contains exact debit 0.1 and 0.2 against credit 0.3 | Balanced, subject to other applicable checks. |
| FS-02 | Same numeric totals but different unrelated currency identities | No balance assertion across those currencies. |
| FS-03 | Amount has more than six nonzero fractional places at existing journal wire boundary | Explicit incompatibility; never silently round. Internal exact arithmetic remains unrestricted by this boundary. |
| FS-04 | Original contains two identical lines and reversal contains one aggregated line | Reject exact reversal despite equal aggregate. |
| FS-05 | Policy evidence is absent, stale or unsupported | Incomplete or refused, never verified policy compliance. |
| FS-06 | Late correction affects a previously reported effective interval | Append new linked effects; retain original recording-time view and expose revised effective-time view through read owners. |

Financial equivalence is parameterized by scope, historical currency identity, policy version, canonical profile and applicable dimensions. Numeric equality alone cannot substitute for semantic equality. Recognition, valuation, tax and actuarial decisions remain with their designated external owners; the kernel checks their supplied financial effects and applicable evidence. No universal account sign constraint is introduced.

Acceptance requires exact decimal strings, explicit currency identities, historical profile references and expected typed outcomes in fixtures. Compare canonical and legacy entry points; compatibility cannot bypass authoritative predicates. The six-place wire restriction is not permission to round internal values or to exclude historical currencies from Common's representation.

## Revision history

- Initial supporting design: derived from Semantic Review 4 and the frozen 300-finding master reconciliation. Open source-level qualification remains binding.
- Qualification batch 1: explicit local obligations and counterexamples; execution evidence pending.

## Cross-document consistency qualification — pass 1

The controlling physical inventory is LEDGER-DESIGN.md sections 88.14–88.18 and 88.23. Earlier paths are historical requirement references, not instructions to create additional files. Resolve the following aliases before assigning implementation or verification work. All original obligations remain binding.

No explicit reference to the 32 reconciled source aliases was detected in this document by literal path matching.

The parent design controls ownership; approved ADRs control compatibility. This review does not certify semantic equivalence or executed conformance.

## Cross-document consistency qualification — pass 2

Apply the controlling interpretations in LEDGER-DESIGN.md section 88.24, including protected absence before retry, current authorization for receipt disclosure, observational verification and external activation authority. The following minimum evidence dependencies supplement, not replace, the local acceptance scenarios. Historical test references resolve through the canonical inventory. Execution remains pending.

| Local obligation | Parent LC dependencies | Minimum verification targets |
|---|---|---|
| FS-01 | LC-001, LC-002 | `tests/double_entry.rs`, `tests/exact_money.rs` |
| FS-02 | LC-016, LC-017 | `tests/currency_integrity.rs` |
| FS-03 | LC-003, LC-004, LC-033 | `tests/canonicalisation.rs`, `tests/exact_money.rs` |
| FS-04 | LC-014, LC-015 | `tests/exact_reversals.rs` |
| FS-05 | LC-019, LC-020, LC-021 | `tests/accounting_constraints.rs`, `tests/concurrency_contracts.rs`, `tests/resource_exhaustion.rs` |
| FS-06 | LC-012, LC-013, LC-034 | `tests/adjustments.rs`, `tests/journal_integrity.rs`, `tests/temporal_integrity.rs` |

## Cross-document consistency qualification — pass 3

Apply the exact line predicates before aggregate conservation; a balanced aggregate cannot cure an invalid line.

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


## Comprehensive semantic consistency — section 88.39

These controlling interpretations refine existing obligations; no prior requirement is removed. Acceptance remains pending execution.

- **SC-01:** Common Money is arbitrary precision; six decimal places constrain the active interchange profile only. Legacy ten-place float behavior is historical, not new posting authority. Acceptance: Reject nonzero seventh fractional digit at old wire boundary; preserve exact internal value and historical bytes.
- **SC-02:** Currency identity includes version and denomination; exact rational subdivision metadata does not authorize a second Money representation. Nonterminating decimal conversion requires explicit approved policy. Acceptance: A redenomination or one-third subdivision cannot silently change committed amount or currency.
- **SC-03:** Allocation residual is an explicit conserved component, not an unrecorded tolerance. If posted, it must be included exactly once in the complete effect set. Acceptance: Reject allocations whose rounded parts plus authorized residual do not equal the original.
- **SC-04:** Full reversal matches original line multiset with exchanged sides and atomic uniqueness. Partial reversal remains conditional; compensation is a new authorized operation. Acceptance: Two concurrent full reversals cannot both commit; aggregated lines cannot substitute for exact multiplicity.
- **SC-08:** Effective date and recording order are independent. Arbitrary reporting windows do not imply permission to post into a protected period. Acceptance: Backdated adjustment changes applicable report view without rewriting prior recording order.


## Interface and ownership consistency — section 88.40

Controlling design interpretations; executable acceptance pending.

- **SC-14 — Shared type ownership:** Common owns Money, shared identifiers and primitive versions; Core owns ledger-specific semantic wrappers and predicates. Wrappers preserve exact values and do not introduce independent monetary arithmetic or identity generation. Acceptance: Round-trip a large exact amount and typed identifier through Core without conversion to float or a second monetary representation. (Main design: 14; 41; 44; XO-01.)


## Physical responsibility uniqueness — section 88.41

- **SC-28:** `transaction/effect.rs` / `posting/effect.rs`. Consolidate delegation-only path. Transaction envelope references the canonical exact financial effect; no second effect type or arithmetic. Acceptance (pending): A substituted effect cannot pass transaction binding; exact amount survives without conversion.


## Monetary and distributed responsibility uniqueness — section 88.42

- **SC-39:** `src/monetary/rounding/conservation.rs` / `src/monetary/conservation.rs`. Consolidate delegation-only path; rounding evidence retains policy and residual binding, but exact conservation is checked by the canonical predicate. Acceptance (pending): A residual omitted from rounded allocations fails exact conservation.


## Portable, recovery and integrity ownership — section 88.43

- **SC-57:** `src/reconciliation_contracts/balance_evidence.rs` / `src/balance_integrity/verification.rs`. Retain conditional. Reconciliation binds external observation and cutoff to verified ledger balance; canonical balance verification owns arithmetic. Acceptance (pending): Equal balances at different cutoffs cannot establish reconciliation.


## Canonical inventory baseline — section 88.44

Resolve physical references through the 46 terminal aliases and 617-path register in LEDGER-DESIGN.md §88.44. All existing obligations remain binding at canonical destinations. This document does not authorize separate delegation-only files, new compatibility facades, or source-level readiness claims. Distinct composition, module exports, test coverage and dependency order remain subject to qualification.


## Module hierarchy qualification — section 88.45

Apply MH-01–MH-06 in LEDGER-DESIGN.md §88.45 to this specification. Resolve historical aliases before assigning implementation ownership. Candidate module paths do not authorize public exports or bypasses of validated types. Source declarations, consumer compatibility and executable coverage remain unverified.


## Implementation prerequisite alignment (88.46)

G1 exact monetary vocabulary precedes G2 financial predicates; no rounding or currency substitution is introduced by later gates. This is a proposed qualification prerequisite, not a verified import graph. Existing obligations remain binding.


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

Use exact decimal expectations and historical currency cases. All 70 G8 artifact contracts are registered in the main design; no executable evidence is claimed. Existing obligations remain binding.


## Public API boundary qualification (main design §88.54)

Checked monetary values retain Common ownership and exact decimal semantics. All PE-01–PE-12 rules apply; proposed visibility does not certify actual Rust exports. Preserve earlier obligations and require source-level qualification before release.


## Protected public contract qualification (main design §88.55)

Checked values retain exact Common Money and historical currency meaning. PT-01–PT-08 apply in addition to earlier obligations. Actual symbol enforcement remains unverified.


## Legacy interface migration qualification (main design §88.56)

Exact decimal replacement must not infer lost precision from floats. LM-01–LM-08 supplement earlier requirements; executable qualification remains pending.


## Physical inventory qualification (main design §88.57)

No physical split may introduce a second monetary representation or financial predicate. All PI-01–PI-08 gates apply; actual physical approval and executable evidence remain pending.


## Dependency-derived implementation sequencing (main design §88.58)

Qualify exact monetary semantics before posting and migration. The semantic waves are planning aids only; actual dependencies, external approvals and applicable G0–G8 qualification gates remain mandatory. Tests accompany implementation; failed checks block promotion.


## Final cross-document consistency (main design §88.59)

Apply CC-01–CC-12 as controlling interpretations of retained historical proposals. This document has 20 distinct explicit Rust/JSON path references: 19 canonical and 1 historical aliases; none unresolved under the stated audit scope. Historical alias references do not authorize duplicate files. All applicable earlier obligations remain binding at their canonical destinations. Structural agreement does not establish executable conformance or D4 readiness.


## Final replacement candidate qualification (main design §88.60)

Apply FR-01–FR-12 and the controlling precedence in §88.60. This specification contributes exact financial semantics and historical currency to the release evidence. Retain all prior obligations and report missing or indeterminate evidence as pending, not passed. Record source revision, configuration, evidence digest and independent reviewer for applicable acceptance results. Owner approval of the documentation does not establish implementation or D4 readiness. No physical creation or incompatible contract change is authorized by this candidate.
