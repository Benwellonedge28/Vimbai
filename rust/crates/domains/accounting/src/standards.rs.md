# standards.rs design contract

**Contract:** TRUST7-052 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/standards.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve configured profile and effective edition, preserve exact policies in reports/plans.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AccountingProfileUnavailable cannot substitute another active profile. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-052-A1

Explicitly requested absent edition refuses despite matching report name. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Applicability edition distinct from catalog activation

### Ownership

This file owns selection of approved effective Accounting policy edition for a purpose.

### Does not own

This file does not own creating or interpreting legal requirements beyond the source edition, or posting.

### Invariants

Legacy activate_standard adds a named catalog item to organization configuration. Qualified lookup requires approved edition, entity and effective purpose/date. Catalog presence or matching display label is insufficient. If overlapping active rules lack an explicit authority decision do not choose by input order; restart with approved successor while preserving historical pinned results.

### Integration

~~~text
Configured organization and approved policy edition
   ↓
Applicability edition distinct from catalog activation
   ↓
Recognition rules and reporting
~~~

### Scalability

Resolve bounded effective candidate sets while preventing a partial search claiming unique applicability.

### Determinism

Entity, purpose, approved cut and edition precedence determine results; pin them on each historical decision.

### Resource safety

Retain legacy labels and immutable approvals; do not activate unknown configuration automatically.

### Errors

PendingConfiguration, ApplicabilityConflict, EditionOutOfScope.

### Serialization

Entity/purpose IDs, catalog label, approved edition/interval, decision and result state.

### Testing

**Proposed; NotRun.** Catalog label exists but no eligible approved edition for the organization/date: PendingConfiguration. New activation never backdates an earlier recorded result.


## Candidate 122: future owner-local module boundary (design-only; NotRun)

The live flat source `src/standards.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md` line 446; direct owner-local child documentation verified: registry.rs, framework.rs, applicability.rs, effective_dates.rs, versioning.rs, jurisdiction.rs, transitions.rs, interpretation.rs, requirements.rs, compliance/mod.rs, frameworks/mod.rs, validation/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Standards catalogue facade retains explicit framework ID, edition and supplied requirement evidence metadata. National/SME/public-sector profiles and supplied assessment records remain distinct; no catalogue read adopts law or certifies accounting treatment.

Proposed acceptance (NotRun): Two synthetic framework definitions share title but differ scope and edition IDs, and one assessment has missing evidence reference. Reader keeps independently identified rows and reports missing coverage without selecting a policy or journal.

Named existing case: `rust/crates/domains/accounting/ACCOUNTING-QUALIFICATION-ACCEPTANCE-106.md#acc106-07` (NotRun).

### Ownership

This file owns the planned `src/standards/mod.rs` responsibility in the [Accounting design](../ACCOUNTING-DESIGN.md). Expose standards registry, policy configuration and assessment contracts while preserving current routes and independent rule publication authority.

The Rust file is not present at the pinned baseline.

[Standards implementation at 2187ba1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/standards.rs): configuration replacement deletes the old row before creating its successor; the compliance route defaults omitted validation rows to pass and replaces stored checks for the organization within the queried rows. Those legacy outcomes are not qualified evidence. Preserve compatibility explicitly; the new results must not inherit these defaults.

### Does not own

This file does not own authoritative standards text or legal interpretation, independently verified facts, currency primitives, numerical algorithms, identity, journal persistence or external filings. Versioned configuration packages require approval from the responsible authority.

### Invariants

Validate scoped `FrameworkId, EditionId, PurposeId, AuthorityRef, EffectiveRange` before evaluation. Expose standards registry, policy configuration and assessment contracts while preserving current routes and independent rule publication authority. Emit a result with stable rule ID, configuration edition, evidence coverage and cutoff; the filed and posted states require separate authoritative evidence. Only successful qualification may reach the next stage.

### Integration

```text
Approved framework editions and jurisdiction classifications
   ↓
Accounting standards/mod
   ↓
Selected versioned requirement set
```

Evaluate and record the evidence cut without mutating source facts. Callers must explicitly request assessment or treatment; catalog lookup cannot authorize either.

### Scalability

No semantic limit is imposed on version history, reporting scopes or evidence sets. Stream stable pages under configured work budgets; unfinished evaluation yields a resumable checkpoint and cannot be marked complete.

### Determinism

The same authorized edition, effective scope, evidence cut and canonical inputs must yield identical decisions regardless of insertion or delivery order. Use approved precedence to resolve genuine policy choices; identical sorting scores do not prove priority.

### Resource safety

Use safe Rust and validate before allocating large inputs. Stage replacement results, limit per-page working memory, and publish only with the same expected revision. Cancellation leaves the last approved revision reachable.

### Errors

Distinguish `PendingConfiguration or RuleConflict` from InvalidInput and UnknownOutcome; return a typed code, offending requirement or field, and evidence needed to proceed. A missing result is not Pass. Keep incompatible input and unmet mandatory rules on separate paths.

### Serialization

Version `FrameworkId, EditionId, PurposeId, AuthorityRef, EffectiveRange` with canonical IDs and explicit typed outcomes. Maintain original signed amount/unit, explicit unknown versus zero, and effective dates separately from recorded timestamps. Persist evidence references, not private raw attachments.

### Testing

Run [ACC106-07](../ACCOUNTING-QUALIFICATION-ACCEPTANCE-106.md#acc106-07) and a focused positive/negative fixture for the file rule: Expose standards registry, policy configuration and assessment contracts while preserving current routes and independent rule publication authority. Assert which approved revision and evidence produced the decision and that no unqualified journal or filing occurred. These are proposed tests, not baseline behavior.
