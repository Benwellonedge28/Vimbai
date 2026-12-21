# Hustle Book catalog profile contract

**Design only · not registered or enabled.** Proposed stable catalog key: `hustle`. Display name: **Hustle Book**. This profile enables a simpler experience for informal trading and side hustles. It is not an industry profile or a legal form. The catalog supplies a descriptor to the universal Books engine; no separate Rust crate, ledger, accounting engine, storage format or synchronization authority is proposed.

The following filenames are the expected declarative assets **if** the universal Book registry approves this shape. This ZIP contains only the Markdown contract, not these JSON files or executable migrations.

| Planned asset | Required data | Reviewer negative control |
|---|---|---|
| `definition.json` | Stable profile key and immutable edition, display/localization keys, plain-language scope, descriptor lineage | Duplicate key or unknown required edition cannot resolve; industry or proprietor type is not inferred from the key. |
| `capabilities.json` | Feature requests by reusable capability ID/edition, launch stage, and required provider dependencies. Entitlements and policy decisions are separate owner results. | Missing stock, restore, or costing qualification disables the dependent claim; product listing, payment, or a descriptor must not grant access. |
| `configuration_schema.json` | Exact supported Book/hustle scope and currency references, generic preferences, bounded and typed resource inputs; data model references supplied by owners | Unknown currency never receives a guessed FX rate; invalid scope cannot reach a protected operation. No hardcoded legal or revenue classification. |
| `lifecycle_profile.json` | Explicit onboarding, archive/reopen rules, recovery and upgrade conditions, and named owner for each transition | An installed profile cannot activate on an unsupported device, erase past financial history, or silently switch to a different legal entity. |
| `navigation_profile.json` | Generic Today, quick actions, debts, stock and performance navigation with established semantics and clear pending/incomplete feedback | Hiding, showing or renaming a button neither bypasses authorization nor silently changes a posted operation. |
| `compatibility.json` and planned `migrations/` | Current-reader/writer compatibility and explicit direction, named prerequisites and owner-reviewed non-destructive offer for migrations | No automatic legacy Business/Personal/Sole Trader remapping. Rename/display evolution does not rewrite Book ID, journal operation, or evidence. A separate entity needs a distinct Book and approved handoff. |

## Activation and effect rules

1. Authenticate actor and bind tenant/Book scope before catalog activation. Check that the exact profile edition is admitted and that the required owner interfaces are reachable. Store descriptor identity without widening authority or accepting an unsupported feature silently.
2. Resolve requested capability, active entitlement, and current protection conditions separately. Registry registration is not runtime feature enablement. Disable an unavailable capability with a visible reason; essential offline access and exact record safety are not made conditional on an optional paid feature.
3. Keep Accounting recognition, Ledger Core invariants, Ledger Services orchestration, qualified storage effects and external payment recording in their existing owners. The profile requests authorized actions and displays outcomes. It never holds or transfers money.
4. Confirm posting only from verified outcome evidence. Local draft, locally accepted durable effect, externally synchronized state and externally observed payment are distinct. Recovery or migration must retain source identity and verified historical facts.
5. Accept implementation only after exact scope/permission, offline restart, encrypted restore, compatibility and ledger acceptance are observed. No test result is implied here.

See [product and pilot scope](../../../docs/profiles/hustle/HUSTLE-BOOK-DESIGN.md), [authority and transitions](../../../docs/profiles/hustle/HUSTLE-BOOK-AUTHORITY.md), and [14 acceptance cases](../../../docs/profiles/hustle/HUSTLE-BOOK-ACCEPTANCE.md).


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/platform/books/catalog/book_types/hustle/PROFILE-CONTRACT.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/books/catalog/book_types/hustle/PROFILE-CONTRACT.md#L3). Pinned owner-local profile explicitly describes Hustle as design-only and a stable catalog key with no separate ledger or accounting engine.

Reconciliation rule: Distinguish declared profile catalog metadata from implemented availability and confirmed ledger evidence; design documentation shall not report Hustle enabled or replace its explicit key with another profile label.

File-specific proposed acceptance (NotRun): A synthetic catalog contains Hustle descriptor revision H1 and Sole Trader descriptor S1, with no corresponding runtime availability proof for H1. The design view must retain H1 and mark implementation and enablement unqualified rather than substitute S1.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns the design for informal-trader profile and local sales workflow.

## Does not own

This file does not own stock, accounting, settlement authority or legal classification.

## Invariants

Revision 73 source evidence: Pinned source rust/crates/platform/books/catalog/book_types/hustle/PROFILE-CONTRACT.md (blob e8ade33ffa7524b9337e2ace49ad6be16fecdcfd): The pinned standalone Hustle contract says it is not registered or enabled.

Required behavior: When support is unqualified, explicit Hustle is unavailable. Never substitute Business as a successful creation.

Retain canonical Book and legacy identity; a descriptor is not a grant. Preserve the profile-specific fixture and exact effects stated in the retained design.

Preserve USD12.34 as exact 1,234 minor units with the initial operation key and bytes. Local save and inert admission leave stock and journal unchanged.

A USD20 split tender of USD8 physical cash and USD12 external mobile money has an independently confirmed USD11.50 bank settlement only after a USD0.50 fee is itemized and the deposit is observed.

USD12.34 sale and USD5.75 qualified cost yield USD6.59 posted margin only at the matching cut. Half-return credit USD6.17 and qualified USD3.25 cost recovery give USD3.67 later margin; no automatic cash refund.

## Integration

```text
approved profile descriptor, scoped facts and independent owner evidence
   ↓
hustle Book profile
   ↓
provisional sale, later verified inventory and posting
```

## Scalability

No semantic limit is imposed on the legitimate number of scoped records or operations supported by this design. Bound working-set size, staged bytes and concurrent tasks by explicit policy; unfinished work has an incomplete state.

## Determinism

Bind version, exact inputs and stable operation identity before effects; resolve equivalent retries to the original qualified result.

## Resource safety

Use bounded, restartable work. Clean up temporary state without deleting committed evidence; do not emit sensitive bytes in logs.

## Errors

Separate refusal, conflict, incomplete evidence and unknown outcome. Preserve existing caller compatibility and do not infer commit from timeout.

## Serialization

Use the declared versioned owner formats. Keep stable IDs, exact typed values and immutable evidence references; a projection is not a replacement for originals.

## Testing

Use the detailed acceptance and compatibility cases below. Observe owner state independently and include one realistic refusal. Proposed cases remain NotRun.

MT01 and RT01: recover original alongside empty financial/stock effect sets and verify exactly one inert admission on lost reply. These are implementation acceptance criteria, not new pass results.

BK09 and BK14: no duplicate sales/cash posting; chargeback or fee is a separate observation and authorized effect. Proposed fixture; NotRun.

ST02, ST05 and ST06: verify independently counted movement, original FIFO layers, both financial effects and the preserved original report. Proposed fixture; NotRun.

BK73-04 (NotRun): Choose explicit Hustle while current server exposes legacy-only creation. Expected: Client cannot present Hustle as durably created or send Business as a substitute. Qualified end-to-end path retains explicit Hustle and records after restore. BK73-16 (NotRun): A rollout changes compatibility readers, and old builds cannot safely represent a new explicit profile. Expected: Keep a qualified legacy representation where supported; otherwise hide unavailable new creation behind negotiation, not lossy projection.


---




---

## Hustle Book: informal enterprise as one universal-profile consumer

Retains the prior phased design. It does not require business registration, legal formalisation, managed cloud or upgrade. A sole trader can choose simplicity. No explicit pricing or trial activation. Do not tailor the core Book, Sync or ledger engine to a Hustle category.

- **First workflow:** one pre-enrolled eligible Book, offline USD12.34 cash-sale draft, force-stop/reopen, exact 1234 minor units and original ID. Check current authorization and dedicated capability before offering; unknown capability leaves it local. Independent inert receipt cannot become Posted. No automatic inventory, tax, money transfer, fiscal receipt or new Book enrollment. See [the original slice](../../../../offline-sync/OFFLINE-SYNC-CONTRACT.md).
- **Successor:** separately qualified SKU and stock issue, exact layer cost, return custody, approved correction and external refund application, in that order. The shared Book descriptor grants no permission to post or issue stock. See [stock](../../../../../domains/accounting/ACCOUNTING-CONTRACT.md#stock-cost-return-and-refund) and [refund application](../../../../../domains/accounting/ACCOUNTING-CONTRACT.md#stock-cost-return-and-refund).
- **Growth:** stay Hustle as long as eligible; no revenue-triggered upgrade. Same subject and same Book may undergo authorized revision with archival compatibility. Distinct entity requires separate Book and does not acquire existing receivables, stock or grants. See [profile growth](../../../../offline-sync/OFFLINE-SYNC-CONTRACT.md#activation-recovery-and-growth).
- **Status:** Saved, Synced as draft and Posted require increasing tiers of independent owner proof. On ambiguous commit later use original request/receipt identity; retention and lawful private evidence are not an automatic new disclosure.

### Migration checkpoint

Recovery keeps an offline sale’s exact bytes and original operation identity. Do not use a former legacy tier as an implicit mapping. An approved same-owner descriptor revision keeps the Book ID; keep unresolved requests on their original protocol and resolve through the owner, even if the new profile no longer exposes that route for new requests. Apply the [shared transition](../../../../offline-sync/OFFLINE-SYNC-CONTRACT.md) and verify cases MT01–MT03 in the [same acceptance suite](../../../PROFILE-ACCEPTANCE.md).

---

### Revision 12: exact replay checkpoint

**Fixture:** USD12.34 offline sale. Preserve 1,234 cents and original wire bytes. The inert draft may be accepted without stock movements; actual inventory issue and revenue/cost posting still require separate authorizations and receipts.

Use the [shared effect receipt and retry contract](../../../../offline-sync/OFFLINE-SYNC-CONTRACT.md) for implementation. Qualify this fixture with the owner store and current permissions after restart; check the explicit no-effect paths in the [profile acceptance suite](../../../PROFILE-ACCEPTANCE.md).

---

### Revision 13: display and export boundary

Label provisional local capture separately from posted sales and margin; do not export an unposted draft labeled as fiscal or verified ledger evidence. Meet the [shared report release contract](../../../../../domains/reporting/REPORTING-DESIGN.md) and the relevant [Book export qualification](../../../PROFILE-ACCEPTANCE.md).


#### Revision 73: Book identity and authority evidence

Pinned source rust/crates/platform/books/catalog/book_types/hustle/PROFILE-CONTRACT.md (blob e8ade33ffa7524b9337e2ace49ad6be16fecdcfd): The pinned standalone Hustle contract says it is not registered or enabled.

Proposed: When support is unqualified, explicit Hustle is unavailable. Never substitute Business as a successful creation.

Acceptance: BK73-04 (NotRun): Choose explicit Hustle while current server exposes legacy-only creation. Expected: Client cannot present Hustle as durably created or send Business as a substitute. Qualified end-to-end path retains explicit Hustle and records after restore. BK73-16 (NotRun): A rollout changes compatibility readers, and old builds cannot safely represent a new explicit profile. Expected: Keep a qualified legacy representation where supported; otherwise hide unavailable new creation behind negotiation, not lossy projection.
