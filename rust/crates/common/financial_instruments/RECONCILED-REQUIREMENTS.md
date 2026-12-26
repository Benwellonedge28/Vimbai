> **Second half of the design, not a rival to it.** [FINANCIAL-INSTRUMENTS.md](RECONCILED-REQUIREMENTS.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](../docs/MOVED-FILES.md).

# Financial Instruments — authoritative consolidated design

Batch 325. Proposed design for collective review; original feature confirmation pending. No implementation admission. Existing OVL/CO/DA/FC registers, R1 and ADR-003 control. Root-internal semantic modules are the default pending package approval. No new dependency edges. Consumer independence is mandatory; consumer migration is external. XO-45 retains OVL-058, OVL-149, OVL-151 and LC-019/024/034. No Ledger Core amendment.

## Canonical file contracts
Nine functional and five assembly files. Signatures below are existing candidates, not approved APIs. Each functional file requires positive and negative cases, deterministic replay, typed budget exhaustion and independent verification. Assembly files contain no competing logic.

### FC-280 — `src/financial_instruments/classification/evidence.rs`
```rust
pub fn classification_evidence(instrument: &InstrumentDefinition, scheme: &SchemeEdition, budget: &mut WorkBudget) -> Result<ClassificationEvidence, InstrumentError>;
```
No accounting classification verdict.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-281 — `src/financial_instruments/classification/mod.rs`
Assembly only: evidence.rs. Verify visibility and no duplicate implementations.

### FC-282 — `src/financial_instruments/history/mod.rs`
Assembly only: revisions.rs. Verify visibility and no duplicate implementations.

### FC-283 — `src/financial_instruments/history/revisions.rs`
```rust
pub fn resolve_revision(id: &InstrumentRevisionId, snapshot: &InstrumentSnapshot, budget: &mut WorkBudget) -> Result<InstrumentRevision, InstrumentError>;
```
Immutable revision and lineage.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-284 — `src/financial_instruments/identity/mod.rs`
Assembly only: registry.rs. Verify visibility and no duplicate implementations.

### FC-285 — `src/financial_instruments/identity/registry.rs`
```rust
pub fn resolve_instrument(id: &InstrumentId, snapshot: &InstrumentSnapshot, budget: &mut WorkBudget) -> Result<InstrumentDefinition, InstrumentError>;
```
Reject unknown identity.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-286 — `src/financial_instruments/mod.rs`
Assembly only: classification, history, identity, terms. Verify visibility and no duplicate implementations.

### FC-287 — `src/financial_instruments/terms/cash_flows.rs`
```rust
pub fn cash_flows(terms: &InstrumentTerms, context: &PayoffContext, budget: &mut WorkBudget) -> Result<Vec<ContractualCashFlow>, InstrumentError>;
```
Distinguish conditional from fixed flows.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-288 — `src/financial_instruments/terms/collective.rs`
```rust
pub fn collective_terms(terms: &CollectiveTerms, budget: &mut WorkBudget) -> Result<ParticipationTerms, InstrumentError>;
```
No fabricated NAV.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-289 — `src/financial_instruments/terms/contingent.rs`
```rust
pub fn contingent_payoff(terms: &ContingentTerms, evidence: &ConditionEvidence, budget: &mut WorkBudget) -> Result<PayoffOutcome, InstrumentError>;
```
Unresolved conditions not zero.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-290 — `src/financial_instruments/terms/debt.rs`
```rust
pub fn debt_schedule(terms: &DebtTerms, calendar: &CalendarEdition, budget: &mut WorkBudget) -> Result<Vec<ContractualCashFlow>, InstrumentError>;
```
Exact principal and explicit accrual convention.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-291 — `src/financial_instruments/terms/derivatives.rs`
```rust
pub fn derivative_payoff(terms: &DerivativeTerms, observation: &QualifiedObservation, budget: &mut WorkBudget) -> Result<PayoffOutcome, InstrumentError>;
```
Payoff not fair value; reject missing observation.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-292 — `src/financial_instruments/terms/equity.rs`
```rust
pub fn equity_rights(terms: &EquityTerms, budget: &mut WorkBudget) -> Result<EquityRights, InstrumentError>;
```
No assumed dividend or market value.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-293 — `src/financial_instruments/terms/mod.rs`
Assembly only: cash_flows.rs, collective.rs, contingent.rs, debt.rs, derivatives.rs, equity.rs. Verify visibility and no duplicate implementations.


## Consolidated semantic requirements
Instrument identity is scoped by namespace and issuer; ticker is an alias. Immutable terms bind effective and recorded time; historical selection must not silently use latest. Generic contractual obligations reference immutable agreement revisions; no independently editable duplicate. Debt terms preserve exact principal, denomination, coupon convention, maturity or explicit perpetual status. Floating coupons require index, fixing date, observation revision, spread and declared fallback; missing fixing is unresolved. Explicit calendar and stub conventions govern schedules. Equity rights describe class rights, not holdings, votes executed or assumed dividends. Collective participation and redemption terms do not calculate NAV. Derivative terms bind underlying, strike, expression, exercise and settlement; unsupported expressions fail explicitly. A simple call payoff is max(S-K,0) times qualified multiplier with compatible dimensions and currency. Contingent obligations preserve trigger evidence, expiry and cap. Unknown trigger is neither false nor satisfied. Cash and physical settlement are distinct; payoff candidates do not prove delivery or finality. Partial settlement is not final settlement. Corporate actions reference new revisions or occurrences, never overwrite history. Classification evidence is not SPPI, recognition or accounting classification. No market ingestion, valuation arithmetic, holdings, operational lifecycle, settlement execution, persistent registry, authorization, journal or ledger engine. Generic numerical algorithms delegate to approved providers; exact decimal/rational terms, explicit approximation bounds and convergence failures. No implicit rounding or currency conversion. Six-decimal journal wire boundary is not internal precision. Missing offline edition is unavailable; conflicts remain explicit. Safe Rust, deterministic pure evaluation, bounded expressions and explicit work budgets; no arbitrary business caps. External authenticity, persistence and durable uniqueness remain external.

## Proposed regression obligations (not executed)
1. Reused ticker does not merge identities.
2. Historical amended coupon resolves original revision.
3. Missing maturity differs from perpetual.
4. Missing floating fixing differs from zero.
5. Valid call at strike yields zero.
6. Incompatible currencies reject without explicit conversion.
7. Unknown guarantee trigger remains unresolved.
8. Restricted redemption preserves restriction.
9. Partial settlement does not imply finality.
10. Unsupported payoff fails explicitly.
11. Changed classification label cannot establish SPPI.
12. Missing offline edition is unavailable.
13. Conflicting definitions are not silently merged.
14. Budget exhaustion cannot certify partial result.
15. Principal terms do not establish outstanding balance.
16. Instrument definition does not establish issuance or holdings.

## Evidence and precedence

- `common/rust/crates/common/assurance/FINANCIAL-INSTRUMENTS-ORIGINAL-CLOSURE-REVIEW.md` — retained evidence; historical consumer observations are not fresh findings.

- `common/rust/crates/common/specifications/financial_instruments/PAYOFF-SEMANTICS.md` — retained evidence; historical consumer observations are not fresh findings.

- `common/rust/crates/common/specifications/financial_instruments/INSTRUMENT-TERMS-AND-SETTLEMENT-CONTRACT.md` — retained evidence; historical consumer observations are not fresh findings.

- `common/rust/crates/common/financial_instruments/RECONCILIATION-WORKING.md` — retained evidence; historical consumer observations are not fresh findings.

Original repository document feature confirmation remains pending at pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. Earlier closure review inspected opening 13,000 characters only and heading inventory. All existing evidence retained. No Rust tests executed. Final types, provider qualification, packaging and freeze approval outstanding.


## B326 — Original feature confirmation, characters 1–15000

Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; source blob e72ed406ace20b4fbe4012841a8c694b2fe944f4; total 94495 characters. Historical source inspection e19ddb8775b4bf67f0ab47ed88d989c1d9852b4c is evidence, not a fresh audit. Standalone package proposal and D4 target are not approvals. Preserve the root Common package pending collective packaging decision.

### Objectives and exclusions
Universal coverage, extensibility, global applicability, historical preservation (matured, redeemed, delisted), offline operation, sovereignty, determinism, exactness, interoperability, modularity, scalability, security, resilience, compatibility and subscription-independent recognition. No mandatory provider. Failed imports cannot alter active immutable snapshots. No journal posting, ledger balances/hash chains, reporting, portfolios/holdings, trading/brokerage, payment or settlement execution, custody, valuation, ECL, taxation, generic contract execution, organisation/user management, database, cryptographic primitives or market retrieval. Historical operational ownership examples are migration evidence, not dependency edges or consumer registrations.

### Historical migration evidence
Unknown coupon frequency defaulted to monthly; reject or explicitly resolve rather than fabricate. Flat 20% interest tax belongs outside definitions. Caller outstanding quantity is not authoritative position evidence. Three voting-right categories must not close the rights vocabulary. Missing company association requires explicit issuer reference. Fixed 2000-record retrieval belongs to owning domain remediation. Missing denomination must not default to USD. String categories require versioned mappings preserving originals. Exact contractual rates differ from approximate risk/model inputs. No current defect claim or source modification.

### Debt taxonomy (partial original section 4.1)
Government, sovereign, municipal, corporate, supranational, treasury bonds, treasury bills, treasury notes, debentures, commercial paper, medium-term notes, zero-coupon, fixed-rate, floating-rate, inflation-linked, callable, puttable, convertible, perpetual, subordinated, secured, unsecured, covered and green bonds. These are extensible definitions, not closed enums. Combine issuer, denomination, seniority, security, coupon, optionality, maturity and purpose attributes independently; green label is not proof of certification. Preserve historical terms and unsupported extensions. FC280 classification evidence, FC285 identity, FC283 revisions, FC287 cash flows and FC290 debt terms retain canonical ownership; no new signatures or edges.

### Proposed regression obligations (not executed)
1. Unknown coupon frequency does not become monthly.
2. Missing denomination does not become USD.
3. Tax assumption cannot enter contractual coupon semantics.
4. Caller quantity does not establish holdings.
5. New voting-right definition requires no closed enum change.
6. Identical class labels across issuers remain distinct.
7. Exact contractual rate is not silently converted to approximate model input.
8. Failed registry import leaves active snapshot unchanged.
9. Matured or delisted identity remains historically resolvable.
10. Recognition is independent of subscription.
11. Callable floating-rate secured instrument retains all attributes.
12. Green label alone does not establish certification.

Next source offset 15001; section 4.1 continues. Collective qualification and freeze remain pending.


## B327 — Original taxonomy and structural feature confirmation

Source: `rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md`, pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, blob `e72ed406ace20b4fbe4012841a8c694b2fe944f4`, characters 15001–30000 of 94495. Sections 4 and partial 5. This is feature confirmation, not admission of the original proposed files or dependencies.

### Taxonomy completeness

FC290 debt: add social, sustainability-linked, catastrophe, distressed and private debt to the preceding 24 categories. Preserve issuer sector, rate basis, seniority, collateral, optionality, maturity and sustainability features independently. FC292 equity: ordinary, preference, participating, redeemable, convertible, non-voting, multiple-vote, restricted, private equity, partnership, cooperative and depositary receipt interests. Voting, dividends, liquidation preference, conversion and redemption are separate terms, not inferred holdings. FC290 credit: personal, commercial, syndicated, mortgage, revolving, overdraft, credit line, microfinance, promissory note, receivables financing and factoring. Demand, term, savings and certificate deposits are instrument definitions, not bank balances. Contractual schedule terms are distinct from operational repayment state.

FC291 derivatives: commodity/currency/equity/interest-rate futures; FX, commodity and non-deliverable forwards; call/put, European/American/Bermudan exercise, barrier, Asian, digital and basket options; interest-rate, currency, commodity, total-return, credit-default, variance and volatility swaps; warrants and embedded conversion/index-linked features. Preserve exercise style, observation path and settlement basis. No invented fixing, price or exercise. FC288 collective interests: mutual funds, ETFs, unit trusts, money-market, index, hedge, private equity, venture capital and REITs; no portfolio or NAV engine. FC289/290/291 structured instruments: asset-backed, mortgage-backed, collateralised debt/loan obligations, structured notes, credit-linked, principal-protected and securitised instruments; tranche identity and waterfall terms, no servicing or actual distributions. Principal protection is conditional on contractual terms, not a guarantee of realised recovery.

Islamic profiles: Sukuk certificates and underlying structures, Murabaha cost-plus sale, Mudarabah profit sharing, Musharakah partnership, Ijarah lease, Salam forward purchase, Istisna manufacture/construction, Wakalah agency, Qard loan and Takaful-related rights. Preserve contractual form; do not infer interest or certify Sharia compliance. Trade finance: letters of credit, bills of exchange, documentary credit, bank guarantees, trade receivables and bankers' acceptances. Digital: tokenised bonds, equity, fund interests, securities, contractual rights and asset-backed tokens; network/token references do not establish economic identity, custody or accounting classification. Environmental: carbon credits, emission allowances and certificates; insurance-linked: catastrophe bonds and other insurance-linked securities; hybrid: compound instruments, conversion features and component references. Royalty interests, revenue-sharing and pension-related financial rights are representable without declaring them universally financial instruments under IFRS/IPSAS/national standards. Custom definitions/templates/schema/registration/validation are declarative and bounded, not executable plugins. These are logical feature mappings to existing contracts, not new public APIs.

### Structural disposition

FC285 identity: instrument, definition, issue, series, class, tranche, namespace, external ID, canonical identity, resolution and collision. Distinguish identity from definition revision. Definition metadata: type, family, template, attributes, effective period, version, completeness and extensions. FC280 classification: taxonomy, category/group, contractual characteristics, negotiability, transferability, seniority, security, listing, maturity and underlying class, mappings and custom classifications. General taxonomy and standards metadata remain shared authorities; accounting classification is external.

Identification/reference groups: ISIN identifier/validation/checksum/mapping; CFI code/category/group/attributes/validation; FISN short name/validation; FIGI identifier/validation; CUSIP, SEDOL, UPI, DTI, MIC reference, LEI reference, local identifiers and cross-reference mappings. Preserve authority, edition, scope, provenance, validity and licensing; format validity is not authenticity or issuance. MIC identifies market context, LEI entity context, FISN descriptive name; none is universal instrument identity. No new registry or identifier engine duplicated.

FC285 registry reader/builder/registration/lookup/catalogue/query/pagination; indexes identity, external identifier, issuer, classification, currency, jurisdiction, maturity, temporal. FC283 snapshots: immutable ID, manifest, version, comparison and retention; federation registry identity, namespace authority, registry reference, conflict and reconciliation; local/organisation/private overlays are generic scoped data, not hardcoded consumers. Activation, durable storage, authorisation and conflict resolution remain external. Query budgets and continuation semantics use approved shared contracts; no fixed business limits.

Contractual terms confirmed so far: term identity/version, denomination, face/nominal/notional value, issue/redemption price, contractual rate, payment frequency, day-count/calendar reference, business-day convention, settlement and transfer terms, amendment, termination, conditions/triggers/thresholds/observation references. FC287/289/290/291/292 retain applicable terms; generic contract semantics, calendar calculations and numerical arithmetic remain authoritative elsewhere. Notional is not outstanding principal; issue price is not current market price. Original tree is a feature inventory only; retain the existing FC280–293 file layout and all approved signatures. Remaining condition structure continues in next source range.

### Proposed regression obligations (not executed)

1. Secured callable floating-rate debt preserves all characteristics.
2. Multiple voting and liquidation rights remain independent.
3. Deposit definition does not create account balance.
4. Non-deliverable forward retains settlement basis.
5. Asian option without required observations is unresolved.
6. Bermudan exercise dates are not treated as continuous exercise.
7. Fund definition does not invent holdings or NAV.
8. Tranche waterfall terms do not establish actual payment.
9. Principal-protected note retains conditions and issuer risk context.
10. Murabaha does not default to interest-bearing loan semantics.
11. Tokenised bond retains economic identity separately from network token.
12. Environmental certificate does not automatically qualify under an accounting standard.
13. Valid ISIN checksum does not prove issuance.
14. Reused external identifier across scopes produces explicit ambiguity.
15. Registry update preserves pinned historical snapshot.
16. Missing notional or denomination is not silently zero or USD.

No new canonical contracts, dependency edges, consumer registrations or implementation admission. Source confirmation cumulative 30000/94495; next offset 30001. Collective provider qualification and physical packaging remain pending.


## B328 — Original feature confirmation: characters 30001–45000
Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob e72ed406ace20b4fbe4012841a8c694b2fe944f4. Remaining directory proposal and sections 6–8.1 (partial). The following is a functional inventory, not additional file admission.

### Contractual feature disposition
- FC287 cash-flow definitions: payment, principal, coupon, dividend, distribution, fees, fixed/floating/index-linked/variable rates, step-up/down, payment in kind, deferred and contingent payment, schedule definitions. Preserve exact denomination and timing; missing fixing is unresolved, not zero. Calendar owns date conventions; numerical providers own generic calculations.
- FC290 debt: principal and interest obligations, maturity (fixed/perpetual/extension/early or partial redemption/termination), collateral eligibility, security interest, priority, margin, haircut, release, financial/affirmative/negative/reporting covenants, cross-default, cure and waiver terms. Generic obligations, conditions and covenants reference Contracts; no collateral custody, enforcement, outstanding position or default determination inferred from terms.
- FC292 equity: payment, voting, dividend, conversion, redemption, participation, liquidation, subscription and transfer rights. No actual holdings or declared dividend inferred. FC288 collective participation and distributions; FC289 contingent obligation, guarantee and performance conditions; FC291 underlying instrument/currency/commodity/index/benchmark/basket references, delivery obligations. No market retrieval, execution or valuation.
- FC285 identity: party, issuer, counterparty, guarantor, trustee, custodian, calculation agent and paying agent references and roles; issue, series, class, tranche, programme and offering definitions. Party role is not authorization. Market/listing reference, trading symbol, quotation convention, lot/tick size, listing period, settlement convention. Reference metadata not trading permission.
- FC283 history: announcement, issuance, activation, amendment, suspension, maturity, redemption, conversion, restructuring, default, cancellation, delisting and history; corporate-action definitions for dividend, split/reverse split, rights/bonus issue, tender offer, buyback, merger, spin-off, conversion, redemption, record/ex/effective dates. Definition or announcement is not completed action. Actual occurrence and position changes external. Predecessor/successor/underlying/component/equivalent-listing relationships, graph validation; equivalence scoped, no silent merge. Historical definition, identifier, terms, listing, issuer, lookup and timeline pinned to evidence.
- FC280 classification evidence: jurisdiction references, governing law, issuance/listing jurisdiction and legal reference use authoritative Jurisdiction; no legal determination. Discovery by identifier, issuer, name, classification, filter and ambiguity; generic indexing provider qualification pending. Validation identity, definition, classification, currency, terms, payments, maturity, parties, relationships, lifecycle, completeness and report. Provenance source/prospectus/contract/publication/evidence/field-level provenance/verification/licensing/history. Integrity canonical representation, digest, manifest, signature envelope, verifier and report use shared providers; no duplicate crypto or wire engine.
- Interoperability canonical schema/version, external mapping, import/export, JSON/CSV and reference data mapping; disclose loss. Legacy debenture/share class/investment/loan/IFRS asset mappings and compatibility report are migration evidence, not hardcoded consumers. Updates package/manifest/change set/delta/staging/verification/activation/rollback/conflict/recovery: validate immutable candidate, external transactional activation and recovery. Diagnostics registry health, coverage, integrity, compatibility and typed diagnostic.

### Logical data and verification inventory
Standards references ISIN/CFI/FISN/FIGI/CUSIP/SEDOL/UPI/DTI; classifications; templates debt/equity/credit/deposits/derivatives/funds/structured/Islamic/trade/digital/hybrid; contractual terms, reference datasets, history, schemas, snapshots, manifests and licences. Physical packaging and rights remain pending. Documentation covers architecture, contracts, decisions, standards, instrument specifications, data governance, security, migration, verification and file specifications. Original test groups: identity, standards, completeness, classification, registry, debt, equity, credit, deposits, derivatives, funds, structured, Islamic, trade, digital, hybrid, terms, rights, obligations, collateral, corporate actions, lifecycle, historical, provenance, integrity, updates, recovery, compatibility, interoperability, concurrency, property, fuzz, offline, scale, integration, fixtures. Six benchmark families: lookup, classification, registry loading, contractual validation, historical lookup, concurrent readers. No placeholder files or claimed executed tests.

### Standards and identities
Fourteen references: ISO 6166 ISIN, ISO 10962 CFI, ISO 18774 FISN, ISO 4914 UPI, ISO 24165 DTI, FIGI, CUSIP, SEDOL, ISO 10383 MIC, ISO 17442 LEI, ISO 4217, ISO 20022, FpML, FIX. No single mandatory identifier. IFRS 9/7, IAS 32, IFRS 13, IPSAS 41, AAOIFI and national framework facts are evidence, not accounting classification or SPPI decision. Standards owns metadata; Classification shared taxonomy. Original nine identity concepts: InstrumentId, InstrumentDefinitionId, InstrumentFamilyId, IssueId, SeriesId, ClassId, TrancheId, ListingId, RegistrySnapshotId. Eleven illustrative namespaces: isin, figi, cusip, sedol, upi, dti, issuer, private, organisation, historical, custom. Validate syntax, checksum, authority, temporal validity, collisions and cross-reference consistency independently of existence. Multiple listings can reference one instrument; same ticker can reference unrelated instruments.

### Original proposed model (historical, not admitted signature)
FinancialInstrumentDefinition fields: instrument_id, definition_id, identifiers, classification, names, issuance, denomination, contractual_terms, cash_flow_terms, parties Vec<InstrumentPartyReference>, rights Vec<FinancialRight>, obligations Vec<ContractualObligation>, collateral_terms Vec<CollateralTerms>, covenants Vec<CovenantDefinition>, maturity, underlying Vec<UnderlyingReference>, lifecycle, effective_period, relationships Vec<InstrumentRelationship>, jurisdictions Vec<JurisdictionReference>, provenance, extensions. Bind only through existing canonical contracts and collective type review. No portfolio balance, actual holdings, market valuation, impairment or ledger entry. Face value vs quantity owned; coupon vs interest received; maturity vs outstanding investment balance; issuer vs investor; redemption terms vs actual proceeds; contractual vs reporting currency; instrument vs accounting classification.

### Proposed regression obligations (not executed)
1. Payment in kind remains distinct from cash. 2. Deferred payment does not imply settlement. 3. Missing floating fixing is unresolved. 4. Perpetual differs from missing maturity. 5. Partial redemption terms do not mutate positions. 6. Guarantor role grants no permission. 7. Collateral eligibility is not proof of ownership. 8. Waiver is not performance. 9. Dividend announcement is not payment. 10. Split definition does not change holdings. 11. Two listings can share identity. 12. Same ticker can denote distinct instruments. 13. Valid checksum is not registration proof. 14. Historical issuer/terms resolved at pinned cutoff. 15. Failed update preserves active snapshot. 16. Lossy mapping explicitly reports omitted facts. 17. SPPI evidence is not accounting decision. 18. Definition contains no organisation-specific position.

B328 preserves FC280–293 and all existing graph edges, with no new implementation admission. Source continuation at 45001 of 94495. All seven gates remain open.


## REC-329 — Original contractual semantics confirmation

Source: pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, blob `e72ed406ace20b4fbe4012841a8c694b2fe944f4`, characters 45001–60000 of 94495; sections 9–22 and opening of 23. Historical proposals are feature evidence, not newly admitted signatures or files. Existing FC-280–293 and approved graph remain unchanged.

### Composition and debt terms (FC-290, FC-287)
A corporate, floating-rate, secured, callable, subordinated, inflation-linked, multi-currency-settled, sustainability-linked bond is one composable definition. Validate compatibility of each feature; do not infer that every combination is legally or economically valid. New combinations use versioned data, typed capabilities and declarative extensions. New computational semantics require reviewed implementation in the authoritative provider, never arbitrary executable definitions.

Preserve original BondTerms proposal fields: denomination, face_value, issue_date, maturity, coupon, redemption, seniority, collateral, optionality, covenants. ExactAmount is a historical proposed shared type, not a second Money engine. Fifteen bond characteristics: face value, issue price, coupon rate, coupon frequency, day count, maturity, redemption price, issuer call, holder put, conversion, collateral, seniority, covenants, default conditions, index linkage, sustainability conditions (sixteen when counted separately). Explicitly distinguish issuer call from holder put and contractual seniority from verified legal priority. Example government Series A: USD 1000 face, 8% annual fixed coupon, ten years, semiannual, redemption at face; illustrative only. Under a full regular half-year accrual assumption coupon is USD 40; actual schedule depends on approved calendar/day-count and terms. No market value, effective yield, impairment or carrying amount implied.

Sixteen cash-flow characteristics: fixed, floating, variable, principal, coupon, dividend, profit-sharing, payment-in-kind, deferred, contingent, index-linked, step-up/step-down, balloon, amortising principal, irregular schedules, multi-currency legs. Preserve contractual schedule definition separately from computed projection and actual settlement. Unknown frequency never defaults to monthly. Missing fixing is unresolved; no fabricated zero. Outstanding principal and accrued amounts require authoritative external state and calculation. Calendar and Financial Mathematics provide shared semantics under approved interfaces; no new dependency edge.

Ten numeric fields: face value exact monetary, issue price exact decimal, coupon rate exact decimal/rational, conversion ratio exact rational where applicable, participation rate exact decimal/rational, strike and notional exact monetary, share quantity exact integer/fraction, multiplier exact numeric, collateral threshold exact monetary/ratio. Preserve denomination, unit, basis and explicit quantization. Wire limitations must report loss rather than truncate. Approximate model inputs are separately qualified.

### Rights, obligations, collateral and conditions (FC-292, FC-289, FC-290)
Preserve rights to cash, another financial asset, dividends, profits, voting, conversion, redemption, subscription and liquidation proceeds. Preserve principal, interest, delivery, exchange, guarantee and other performance obligations. Terms do not establish actual ownership, exposure or outstanding obligations. Generic rights and conditions remain Contracts-owned. Eight collateral features: resource reference, eligibility, security interest, priority, margin requirement, haircut, substitution, release. No asset registry, collateral valuation, margin calculation, custody, enforcement or legal priority determination. Covenants: financial, affirmative, negative, reporting, cross-default, cure periods, waivers, contingent conditions. Threshold and comparator must reference applicable measurement definition and evidence; missing evidence is not satisfaction or breach. No automatic remedy or acceleration. Generic diagnostics available to any consumer.

### Underlying and derivative terms (FC-291)
Nine underlying categories: currency, security, commodity, interest rate, market index, inflation index, credit instrument, environmental asset, basket. Canonical references, not copied registries. Detect prohibited circular relationships with explicit work budgets; do not impose universal acyclicity on unrelated relationship kinds. Original DerivativeTerms proposal fields: underlying Vec<UnderlyingReference>, notional, contract_multiplier, payment_legs, optional strike, optional exercise, maturity, settlement, collateral. Preserve sixteen characteristics: instrument/commodity/currency/multiple underlying, multiplier, notional, strike, exercise style, expiration, physical/cash settlement, multiple legs, conditional settlement, barriers, observation periods, embedded options. Payoff semantics under canonical contract only; pricing, sensitivities, hedge effectiveness, margin exposure and simulation remain external. Missing observation is not zero payoff; contractual settlement type does not prove settlement occurred.

### Equity, structured instruments and parties (FC-292, FC-288, FC-289)
Twelve equity characteristics: par value, no-par, voting ratios, dividend preferences, cumulative/noncumulative distributions, participation, redemption, conversion, liquidation preferences, transfer restrictions, subscription, classes/series. No-par differs from missing par. No assumed dividends or actual holdings. Authorised, issued, repurchased and held counts remain external operational state. Convertible bond component relationships do not decide accounting separation. Structured instruments preserve tranche definitions, contractual priorities, underlying and waterfall terms, not a distribution engine. Nine party roles: issuer, borrower, lender, guarantor, trustee, custodian, paying agent, calculation agent, counterparty. Roles do not confer permissions. Public definitions omit unnecessary holder data; private bilateral references subject to external access control.

### Listings and lifecycle (FC-285, FC-283, FC-280)
Nine listing attributes: market reference, symbol, listing date, delisting date, quotation convention, trading denomination, lot size, tick size, settlement convention. Trading denomination may differ from contractual denomination; no implicit FX. No order book, matching, brokerage, execution or live price retrieval. Lifecycle is temporal, extensible and may contain overlapping or reversible statuses. Delisted may remain outstanding; default may precede restructuring; matured may retain unresolved payment obligations. Maturity, delisting, redemption and extinguishment are not synonyms. Preserve evidence and immutable revisions, never infer actual operational state from definition. Corporate action table begins at source boundary; remaining details pending next confirmation.

### Proposed regression obligations (not executed)
1. Composite bond retains all eight characteristics without duplicate implementations.
2. Unsupported executable extension rejected.
3. Issuer call and holder put distinct.
4. Regular illustrative coupon USD 40 only with stated assumptions.
5. Unknown coupon frequency unresolved.
6. Contractual schedule does not prove payment.
7. Missing fixing not zero.
8. Exact conversion ratio survives round trip.
9. Wire precision loss explicit.
10. Rights definition not ownership evidence.
11. Collateral haircut not current valuation.
12. Missing covenant measurement not compliance or breach.
13. Prohibited underlying cycle rejected within budget.
14. Missing barrier observation unresolved.
15. Physical settlement terms not delivery evidence.
16. No-par distinct from missing par.
17. Convertible components do not decide accounting separation.
18. Tranche waterfall terms do not execute distributions.
19. Trading currency not automatically denomination.
20. Delisted outstanding instrument remains resolvable.
21. Matured unpaid instrument not extinguished.
22. Default and later restructuring preserve historical evidence.

No tests executed; no provider qualification, package approval, implementation admission or freeze claimed.


## REC-330 — Historical, registry and security confirmation
Source pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, blob `e72ed406ace20b4fbe4012841a8c694b2fe944f4`, characters 60001–75000/94495, sections 23–33 and opening 34. No new admitted contracts.

### Corporate actions and history (FC-283, FC-292)
Preserve dividend distribution terms and dates, stock split exact ratio, reverse split consolidation ratio, rights issue subscription terms, bonus distribution ratio, tender offer terms, buyback conditions, merger replacement relationships, spin-off distribution relationships, conversion terms, redemption conditions, restructuring amended terms. Actual entitlements, holdings adjustments, ownership and postings external. Historical share_events.rs and corporate_events.rs migration evidence requires external verification, not a fresh audit. Eight temporal attributes: issuance, effective, amendment, publication, maturity, recording, verification, revision. Amendment effective January 1 recorded January 15: as-known January 10 excludes later knowledge; effective-history query with later knowledge includes applicable amendment. Preserve prior referenced revision; never silently overwrite. Distinguish publication from recording and verification.

### Registry (FC-285)
Six logical scopes: baseline categories/schemas/templates; licensed public definitions; historical matured/redeemed/delisted; federated independent sources; private organisation; local offline/custom. Generic scopes, no consumer registration. Universal category support does not imply exhaustive worldwide instrument coverage. Immutable snapshot identity pinned for operation; no update changes historical transaction meaning. Namespace isolation, controlled publication, explicit conflicts, deterministic reconciliation with evidence; no automatic private disclosure. Original illustrative trait FinancialInstrumentRegistry: resolve(&self, query: &InstrumentQuery) -> Result<InstrumentResolution, InstrumentError>; definition(&self, id: &InstrumentDefinitionId) -> Result<InstrumentDefinitionRef, InstrumentError>; search(&self, query: &InstrumentSearch) -> Result<InstrumentSearchResult, InstrumentError>; snapshot_id(&self) -> &RegistrySnapshotId. Historical proposal only, canonical FC signatures unchanged. Template registration, contractual validation, historical resolution, identifier mapping, import, snapshot comparison and authenticated update validation are feature requirements under existing contracts or external providers; no new interface admission. Ordinary lookup no network/database/runtime requirement. Custom private loans, family financing, community bonds, cooperative shares, private investment contracts, unlisted securities and local arrangements use namespaced versioned schemas. Unsupported semantics explicit, no fallback to existing type.

### Governance and updates
Ten source categories: national numbering agencies identifiers; ANNA-related reference sources international data; exchanges listings; central securities depositories reference data; governments sovereign terms; issuers prospectuses/terms; regulatory filings published information; fund administrators fund definitions; contractual documents private terms; approved digital registries token references. Field-level authority, source provenance, publication dates, verification, licensing and integrity metadata. Exchange listing authority does not establish coupon authority. No redistribution without rights. Ten update stages: obtain authorised definition; verify authenticity/licensing; parse canonical schema; resolve identifiers/currencies/parties; validate terms/relationships; detect conflicts/duplicates; immutable candidate revision; integrity/compatibility verification; external atomic activation; retain prior definitions/recovery evidence. Network, storage, signing, distribution and transactional activation external; failed imports cannot corrupt active snapshot. No hidden I/O.

### Offline and security
Eight local operations when required inputs installed: identify local instruments, validate terms, register private definitions (external persistence/authorization), retrieve templates, resolve local identifiers, access historical definitions, import local packages (candidate validation), validate available signatures (approved verifier and trust material). External retrieval requires connectivity; live prices Market Data. Removable media, local files, self-hosted registries and authenticated peer distribution external adapters. Offline registration not remote acceptance.
Thirteen threats and protections: identity substitution/canonical verification; forged identifiers/source verification; term manipulation/immutable authenticated revisions; coupon manipulation/exact validation and provenance; false issuer/authoritative party references; malicious definitions/declarative schema validation; private access/external security; downgrade/version and rollback policy; conflicting definitions/explicit deterministic reconciliation; malformed imports/safe parsing and budgets; cross-organisation contamination/namespace isolation; circular references/relationship validation; historical replacement/immutable retention. No new crypto, executable metadata or security engine. Digest or syntax alone not authenticity.

### Scale and external migration
Ten scale requirements: indexed canonical and external identifier lookup; indexed or storage-assisted issuer search; temporal indexes; paginated/streaming catalogue; incremental budgeted imports; external atomic activation; pinned concurrent readers; storage-backed large datasets; no arbitrary custom instrument count. Storage-neutral semantics, no requirement to load worldwide registry on mobile; configurable budgets and explicit exhaustion. External provider qualification pending. Historical migration examples only: Equity retains issuance, outstanding quantities, redemption, journal preparation and organisation state (debentures, issued_share_capital, share_classes, share_events, share_premium, share_redemption, shares); Finance retains portfolios, quantities, performance, costs and history (investment_monitoring, trade_finance, personal_finance, discounting, internal_rate_return, net_present_value); Treasury retains debt, cash, repayments and liquidity (debt_management, foreign_exchange, sovereign_treasury, treasury_management, treasury_policy, treasury_reporting, treasury_risk). No hardcoded consumers. Eight IFRS distinctions: contractual coupon vs effective interest; principal vs amortised cost; payment conditions vs SPPI; category vs accounting classification; maturity vs measurement horizon; default terms vs ECL; conversion feature vs accounting component assessment; rights vs recognition/derecognition. Valuation and financial calculations external; historical capital_valuation references do not approve dependency edges. Ledger Core historical tree evidence only; no mutation.

### Proposed regression obligations (not executed)
1. Split ratio exact without changing holdings.
2. Merger replacement does not merge unrelated identities.
3. Effective January 1 amendment recorded January 15 preserves both historical views.
4. Pinned snapshot unchanged during update.
5. Private definition not publicly disclosed.
6. Missing worldwide instrument explicit unresolved.
7. Custom local instrument without ISIN valid when schema permits.
8. Unsupported custom semantics explicit failure.
9. Exchange listing evidence not coupon authority.
10. Unknown redistribution rights prevent publication by owning infrastructure.
11. Failed candidate import leaves active snapshot unchanged.
12. Offline lookup works with installed definitions.
13. Missing trust material not successful signature verification.
14. Forged identifier syntax not authoritative registration.
15. Downgrade candidate requires external policy decision.
16. Circular reference rejected where prohibited within budget.
17. Streaming lookup respects budget without fixed business count.
18. Contractual coupon not effective interest or ledger posting.

No tests executed; no implementation admission, freeze or new dependency edges.

## REC-331 — Integration, errors and verification confirmation
Pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, blob `e72ed406ace20b4fbe4012841a8c694b2fe944f4`, characters 75001–90000/94495, sections 34–43 and opening 44.

### Boundaries and interoperability
Illustrative orchestration: resolve immutable instrument definition; resolve denomination and exact Money; external domain validates ownership, intent and state; calculation provider computes amounts; Accounting determines recognition/classification/journal treatment; Ledger Services/Core validates and commits authorised postings; Reporting produces statements. No mandatory workflow or new dependency edges. Continuous accounting external, no period-close dependency imposed by instrument definitions; time-dependent accrual, valuation and impairment use applicable evidence/date externally. Preserve double-entry, monetary line validation, hash chain and reversal authority in Ledger Core.
Fourteen semantic relationships: Currency denomination/settlement; Money exact values; Units quantities; Commodities identities; Jurisdiction governing law; Calendar business days/day counts; Classification taxonomy; Standards identifiers/versions; Market Data benchmark/price references; Valuation contractual inputs; Financial Mathematics parameters; Contracts primitives; Statistics model inputs; Economic Events instrument references. These are not admitted Cargo edges. Existing canonical contracts govern.
Ten generic diagnostic meanings: missing coupon, conflicting identifiers, upcoming maturity, inconsistent currencies, invalid conversion ratio, missing issuer, outdated definition, duplicate security, incomplete collateral, unsupported characteristic. External Intelligence combines authorised evidence for missed payments, covenant breaches, liquidity pressures and exposure concentrations. No competing intelligence engine. Nine book examples (personal, household, community, sole trader, company, government, financial institution, international organisation, future books) migration evidence only; no book registry or subscription dependency. Recognition independent of subscription; analytics/valuation/reporting monetisation external.

### Error meanings
Preserve 36 original semantic errors without automatically admitting enum variants: UnknownInstrument, AmbiguousInstrument, InvalidIdentifier, InvalidIdentifierChecksum, IdentifierCollision, NamespaceConflict, UnauthorisedNamespace, UnknownInstrumentType, UnsupportedInstrumentType, InvalidDefinition, IncompleteDefinition, InvalidClassification, InvalidCurrencyReference, InvalidPartyReference, InvalidContractualTerms, InvalidCouponTerms, InvalidPaymentFrequency, InvalidMaturity, InvalidConversionRatio, InvalidUnderlyingReference, InvalidCollateralReference, InvalidRelationship, CircularRelationship, InvalidLifecycleTransition, InvalidEffectivePeriod, DefinitionNotFound, SnapshotNotFound, SnapshotConflict, UnsupportedSchema, UnsupportedExtension, UntrustedSource, IntegrityFailure, SignatureVerificationFailure, RegistryUpdateRejected, ResourceBudgetExceeded, CompatibilityFailure. Typed machine-readable localisable errors; distinguish absent, ambiguous, invalid, unsupported, untrusted and exhausted. Namespace authorisation evidence supplied by external authority, not inferred from syntax. No invented defaults.

### Migration disposition
Original M1 relevant repository/consumer inspection (consumer part external); M2 identify duplicate fields (external migration evidence); M3 preserve behavioural fixtures (provider and external owner); M4 canonical identity/definition; M5 identifiers; M6 contractual primitives/templates; M7 immutable registry semantics (storage external); M8 generic compatibility mappings; M9 debenture, M10 share-class, M11 investment references, M12 loan/credit, M13 IFRS inputs, M14 valuation/risk, M15 application/storage/wire, M16 Ledger Core compatibility, M17 removal of duplicated definitions by owning components; M18 production verification (independent and system evidence separately). Preserve readable legacy records and unresolved fields; never invent issuer, currency, coupon frequency or historical terms. Correcting monthly fallback is intentional compatibility change, not silent regression. No mandatory consumer registration or re-audit for independent design freeze.

### Verification and performance
Original three 100% targets: approved instrument families, approved identifier standards, historical definition preservation. Eight zero targets: canonical identity collisions in admitted authoritative scope, silent defaults, unresolved conflicts in activated authoritative snapshots, duplicate ledger, valuation and Money implementations, unsafe Rust in owned code, arbitrary hardcoded instrument-count limits. Collision detection does not imply all external identifiers globally unique. Candidate conflict evidence retained; external activation policy rejects unresolved authoritative conflicts. Targets not achieved evidence.
Nineteen suites: identity, standards, debt, equity, credit, derivatives, funds, structured, Islamic finance, historical, corporate actions, security, concurrency, recovery, offline, property, fuzz, scale, integration. Integration fixtures external where appropriate; debenture/share/loan/investment/IFRS before-after evidence required for migration, not provider registration. Seven deployment profiles: offline mobile, personal computer, small business, enterprise, financial institution, government, distributed federation. Benchmark report hardware, dataset size, memory, time, concurrency, storage; no unsupported universal throughput. Explicit work budgets and controlled failure.
Sixteen original file contract headings: Purpose, Status, Scope, Non-scope, Public contracts, Dependencies, Invariants, Data model, Error semantics, Security, Concurrency, Resource management, Compatibility, Verification, Acceptance criteria, Freeze criteria. Applicable AGENTS governance must be verified before freeze. Twelve D4 evidence groups: relevant source audit, ownership, acyclic graph, versioned schemas, templates, APIs, historical reproducibility, threat/trust model, source/licensing, consumer migration (external), acceptance tests, individual file contracts. Separate independent design freeze, provider qualification and system D4.

### Proposed regression obligations (not executed)
1. Instrument definition never posts a journal.
2. Historical terms available without period closure.
3. Missing coupon diagnostic not invented rate.
4. Duplicate candidate not automatic identity merge.
5. Upcoming maturity not evidence of missed payment.
6. Covenant threshold not breach without evidence.
7. Recognition unaffected by subscription or book type.
8. Unknown identifier distinguished from ambiguous.
9. Unsupported schema distinguished from malformed definition.
10. Valid checksum not namespace authority.
11. Exhaustion not empty successful result.
12. Untrusted signature not authenticated definition.
13. Legacy missing issuer remains unresolved.
14. Unknown frequency correction explicitly reported.
15. Conflicting candidate cannot silently activate.
16. Historical revisions remain readable after migration.
17. Benchmark records deployment and resource context.
18. No reverse consumer dependency or ledger implementation.

No tests executed; no new contracts or dependency edges. Next source offset 90001.

## REC-332 — Final source confirmation and specialist handoff

Source: pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, `rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md`, blob `e72ed406ace20b4fbe4012841a8c694b2fe944f4`, characters 90001–94495, sections 44–46. End of source reached. Cumulative source inspection 94495/94495 characters. Original checklist explicitly records 0/24 implementation acceptance; source confirmation is not implementation verification.

### Acceptance disposition

All original criteria remain obligations. The following qualification categories are reconciliation decisions, not new gates or evidence of passage. Independent means provider-owned; shared means qualification against the canonical shared providers; external means migration or integration owned outside this foundation; collective means workspace verification; final means independent system acceptance.

| Original criterion | Qualification | Required evidence |
|---|---|---|
| All approved financial instrument categories supported | Independent | Versioned templates and conformance vectors across approved scope |
| International securities identifiers supported | Independent | Applicable edition, syntax, checksum and authority distinction |
| Private and custom instruments supported | Independent | Namespaced declarative definitions, unsupported semantics explicit |
| Canonical instrument identities implemented | Independent | Stable scoped identities and collision tests |
| Exact contractual numeric values supported | Independent | Shared exact primitives, no silent quantization |
| Currency integration verified | Shared | Pinned denomination references, missing currency explicit |
| Historical definitions preserved | Independent | Immutable revision and effective/knowledge cutoff vectors |
| Contractual rights and obligations supported | Independent | Composable terms with generic contract references |
| Bond and debenture definitions reconciled | Independent | Canonical semantic mapping; operational migration external |
| Equity definitions reconciled | Independent | Extensible class rights; operational migration external |
| Loan definitions reconciled | Independent | Credit terms without operational balances |
| Investment references reconciled | External | Position migration and historical compatibility |
| IFRS calculation integration verified | External | Accounting-owned classification and measurement fixtures |
| Existing valuation engines preserved | External | Owning calculation components verify compatibility |
| No duplicated Ledger Core responsibilities | Independent | Boundary and dependency inspection |
| Authenticated registry updates implemented | Shared | Candidate verification with shared trust and external atomic activation |
| Offline operation verified | Independent | Installed snapshot lookup and validation without network |
| Concurrent snapshot access verified | Independent | Readers pin immutable snapshots; publication external |
| Organisation isolation verified | Shared | Scoped references plus external authorization and storage enforcement |
| Legacy financial records preserved | External | Original records and unresolved fields retained through migration |
| All applicable source files documented | Independent | Canonical file contracts and traceability |
| Safe Rust requirements satisfied | Independent | Build and source verification, not design assertion |
| Workspace and integration tests passing | Collective | Actual locked workspace test evidence |
| D4 and subsequent readiness gates independently verified | Final | Independent reviewer and owner approval |

Totals: 15 independent, 3 shared, 4 external, 1 collective, 1 final. All remain unverified as implementation acceptance. The original source's outstanding consumer audit, AGENTS.md inspection, currency reconciliation, file specifications and D4 certification are historical status evidence, not a new current source audit. Existing canonical specifications and migration evidence remain authoritative under the master precedence rules. No consumer registration or reverse dependency is introduced. Independent provider readiness is not contingent on enumerating every future consumer.

### Handoff

Financial Instruments owns identification, definition, classification evidence, instrument-specific contractual characteristics, rights and obligations, lifecycle metadata, immutable history, provenance, validation and versioned reference semantics. A supported instrument instance is a data operation; novel computational semantics require reviewed implementation in the appropriate owner. No arbitrary executable templates. No accounting recognition, posting, holdings, valuation, custody, payment execution, exchange or brokerage. Retain FC280–293 (nine functional and five assembly contracts), existing verification anchors and all canonical graph constraints. Original standalone package and directory proposals remain subordinate to collective packaging and interface binding. No new canonical contract, dependency edge, or implementation admission. All original sections inspected; specialist consolidation ready for collective review, not frozen. No Rust tests executed. Next specialist: Financial Mathematics, consolidate existing archive evidence first and use pinned repository for feature confirmation.
