# Ownership

This file owns the planned `src/governance/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Coordinate Project governance decisions through authority owners, without creating Book membership or privileged roles.

Design-only at the pinned repository revision.

Exact owner placement: `src/governance/mod.rs`, pinned master line 801.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership.

# Invariants

Coordinate Project governance decisions through authority owners, without creating Book membership or privileged roles. Require exact Project/Book scope and applicable `ProjectScope, DecisionId, ActionId, ProposalRevision, AuthorityRef`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

An advisory review cannot become an authoritative project approval without independent owner decision.

# Integration

```text
Projects proposal and owner-issued authority decision
   ↓
Projects governance/mod
   ↓
Accepted decision or blocked stage transition
```

Use owner-provided authority and source refs. When effects cross domains, validate handoff with original IDs and preserve explicit unknown dispositions.

# Scalability

No semantic limit is imposed on resource histories, attachments or scope. Use bounded pages or work budgets with a versioned cut. Partial data cannot yield an unqualified readiness state.

# Determinism

Keep exact Common values and units, pinned revisions and explicit cutoffs. Use stable keys and approved tie-breaks; inferred identity from display names or coincident totals is not deterministic qualification.

# Resource safety

Use safe Rust, bounded buffers, revocable access and resumable scoped workflows. Release uncommitted provisional reservations after controlled cancellation; reconcile prior uncertain commits by original operation identity.

# Errors

Distinguish `StaleApproval, WrongScope or AuthorityPending`, stale revision, invalid evidence and denied scope. Do not map unknown values to zero or missing attachments to acceptance.

# Serialization

Version the applicable `ProjectScope, DecisionId, ActionId, ProposalRevision, AuthorityRef` using exact Common typed units/amounts and purpose-limited references. Preserve absent, explicit null and zero and distinguish date-of-observation from acceptance and use. Do not duplicate confidential role or payroll details.

# Testing

File-specific proposed acceptance (NotRun): Review packet records endorsed and missing approver evidence; current decision remains unqualified and neither funding nor scope activates.

Original acceptance context: Run [PRJ113-06](../../PROJECTS-CONTROLS-ACCEPTANCE-113.md#prj113-06) plus focused positive and refusal tests for the module rule: Coordinate Project governance decisions through authority owners, without creating Book membership or privileged roles. Assert final accepted evidence and no unauthorized externally owned state changes. New behavior remains NotRun.
