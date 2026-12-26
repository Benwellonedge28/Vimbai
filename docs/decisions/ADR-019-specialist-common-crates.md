# ADR-019: Where the specialist common crates and the runtime crate live

**Status:** accepted by the owner, 2026-12-26
**Depends on:** ADR-003 (one crate per business domain, crate families)
**Amends:** ADR-003, item 2, and adds rule R10 in `docs/architecture/dependency-rules.md`

## The problem

Sixteen crates are designed under `rust/crates/common/`: actuarial, calendar, classification, commodities, contracts,
currency, economic_events, financial_instruments, financial_math, internationalisation, jurisdiction, market_data, standards,
statistics, units and valuation. A seventeenth, `rust/crates/runtime`, sits directly under `crates/`.

When this was written the boundary gate recognised `crates/common` alone as the common family. It had no family for any of these
seventeen, so it would have reported each as unclassified. Rule R1 also forbids the common family every internal dependency, while the specialist
designs use `Money`, dates and other types from `vimbai_common`. None could be created as designed.

## Decision

1. **Add a family, "specialist", for crates one level below `crates/common/`.** They stay where their designs already are.
2. **A specialist crate may depend on `crates/common` and on other specialist crates, with no cycles.** It may not depend on
   the kernel, a calculation, a platform crate, an adapter, a domain or an app.
3. **`crates/common` itself does not change.** It still depends on nothing and still owns `Money`, identifiers and hashing.
4. **Every family that may use common may use specialist crates.**
5. **`runtime` becomes `rust/crates/platform/runtime`.** It is plumbing that applications share, and its design needs identity,
   security and storage, which rule R4 already allows.
6. **`common/contracts` is a specialist crate for business agreements**: typed parties, rights, obligations and terms.
   `domains/contracts` owns their lifecycle and storage (OVL-033). Neither is the root `contracts/` folder, which holds published
   API contracts under ADR-003.

## Alternatives considered

- **Make the sixteen modules inside `crates/common`.** This needs no gate change, and some reconciled requirements prefer it
  until packaging is approved. It puts several thousand files in the one crate everything depends on, so any change to
  actuarial tables would rebuild the ledger.
- **Move them under `calculations/`.** Most hold vocabulary and identity rather than arithmetic, and that family may use the
  kernel, which these must not.

## What changed when it was accepted

- `rust/xtask/src/boundaries.rs` has the specialist family and rule R10. `rust/xtask/tests/dependency_rules.rs` shows that a
  specialist importing any layer above the vocabulary is refused, and that `crates/common` still may not import a specialist.
- `docs/architecture/dependency-rules.md` states the same rule.
- The runtime designs moved to `rust/crates/platform/runtime`, and the paths other designs state were updated.

## Consequences

- The seventeen crates may now be created. None exists yet. Each still needs its own approved work and tests.
- Older text that calls these directories "proposed semantic components, not approved independent Cargo packages", or that
  prefers modules inside `crates/common` until packaging is approved, is settled by this decision.
- Approving where a crate lives does not approve every file its design lists.
