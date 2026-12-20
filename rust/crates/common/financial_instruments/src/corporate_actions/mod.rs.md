<!-- Src Corporate Actions interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `action_definition.rs`, `conversion.rs`, `effective_date.rs`, `ex_date.rs`, `record_date.rs`. The pinned owner design declares `src/corporate_actions/mod.rs` at line 810.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `action_definition`, `bonus_issue`, `buyback`, `conversion`, `dividend`, `effective_date`, `ex_date`, `merger`, `record_date`, `redemption`, `reverse_split`, `rights_issue`, `spin_off`, `stock_split`, `tender_offer`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent. Verify the declared composition of these previously qualified child contracts: `action_definition.rs`, `conversion.rs`, `effective_date.rs`, `ex_date.rs`, `record_date.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved issuer/venue action evidence
   ↓
Src Corporate Actions interface composition
   ↓
Instrument corporate-action terms
~~~

# Scalability

No semantic limit is imposed on valid corporate actions records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by effective and recorded cutoff, then action identity and applicable listing. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded query/transition steps; preserve historical editions and scope at resumption.

# Errors

Use typed InvalidTransition / AmbiguousIdentifier / CursorInvalid / OutsideCoverage outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `action_ref`, `instrument_id`, `dates`, `terms_rev`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Corporate actions and bitemporal discovery (NotRun). An approved 2-for-1 split is announced but not applied. Keep approved terms and original instrument edition visible; no register quantity changes. After an independently confirmed versioned action, preserve the historical cutoff and retain separate effective status. Identical display symbols from different scopes remain discoverable as separate candidates. For this module, compare closure over `action_definition.rs`, `conversion.rs`, `effective_date.rs`, `ex_date.rs`, `record_date.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
