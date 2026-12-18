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
