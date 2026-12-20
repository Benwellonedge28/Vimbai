<!-- Automations / compatibility adapter; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility adapter contract for Automation `automations/legacy`. The planned target `src/automations/legacy/compatibility_adapter.rs` appears in the [pinned master](../../../AUTOMATION-DESIGN.md) at source line 643.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects. No protected effect is executed here.

# Invariants

Definitions are data for a closed approved set of internal business actions. No arbitrary scripts or live remote destinations, intrusion, offensive tasks, money movement or executing user-provided code. Defaults do not silently enable actions or grant rights. Keep effects scoped and permission-gated. Preserve original compatibility adapter and approved versioned capabilities. Unsupported source content remains inert and incompatible migration cannot overwrite history. This is inert administrative evidence or status only. No action runs, no work is enqueued, and no protected outcome is inferred.

# Integration

~~~text
scoped authorized automation description and qualified capability metadata
   ↓
Automations / compatibility adapter
   ↓
inert allowed automation definitions
~~~

# Scalability

No semantic limit is imposed on eligible compatibility adapter work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityDenied`, `DefinitionInvalid`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AutomationId`, `BookId`, `DefinitionEdition`, `CapabilityRef`, `Purpose`, `SchemaEdition`, `OwnerApproval`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/automations/legacy/compatibility_adapter.rs, use an isolated fixture for this contract: Preserve original compatibility adapter and approved versioned capabilities. Remove one independently qualifying reference; report unavailable, incomplete, or unknown rather than promoting readiness.
