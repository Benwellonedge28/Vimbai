# Ownership

This file owns the context module surface contract for Automation `context`. The planned target `src/context/mod.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 525.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:525](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L525).

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Definitions are data for a closed approved set of internal business actions. No arbitrary scripts or live remote destinations, intrusion, offensive tasks, money movement or executing user-provided code. Defaults do not silently enable actions or grant rights. Keep effects scoped and permission-gated. Expose mapped local interfaces: `actor_context.rs`, `authority_context.rs`, `automation_context.rs`, `book_context.rs`, `causation_context.rs`, `confidentiality_context.rs`, `correlation_context.rs`, `device_context.rs`, `execution_context.rs`, `jurisdiction_context.rs`, `organisation_context.rs`, `resource_context.rs`, `temporal_context.rs`. Importing a module is inert and gives no execution authority.

**File-specific invariant:** The future inert facade enumerates exactly actor_context.rs, authority_context.rs, automation_context.rs, book_context.rs, causation_context.rs, confidentiality_context.rs, correlation_context.rs, device_context.rs, execution_context.rs, jurisdiction_context.rs, organisation_context.rs, resource_context.rs, temporal_context.rs. Context descriptors preserve source Book, definition and operation-reference editions independent of permissions, actual identities and action results. Enumeration never performs an operation, grants authority or migrates source. Direct owner-local child contracts: `actor_context.rs.md`, `authority_context.rs.md`, `automation_context.rs.md`, `book_context.rs.md`, `causation_context.rs.md`, `confidentiality_context.rs.md`, `correlation_context.rs.md`, `device_context.rs.md`, `execution_context.rs.md`, `jurisdiction_context.rs.md`, `organisation_context.rs.md`, `resource_context.rs.md`, `temporal_context.rs.md`.

# Integration

```text
scoped authorized automation description and qualified capability metadata
   ↓
context module surface
   ↓
inert allowed automation definitions
```

Preserve original scoped source and exact evidence; approved graph, simulated step, effect admission, execution and independently confirmed owner results are distinct.

# Scalability

No semantic limit is imposed on eligible context module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityDenied`, `DefinitionInvalid`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AutomationId`, `BookId`, `DefinitionEdition`, `CapabilityRef`, `Purpose`, `SchemaEdition`, `OwnerApproval`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [J](../../AUTOMATION-ACCEPTANCE-163.md#j) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Context C1/v1 references B1 and C1/v2 B2; distinct context revisions and no inherited authority.

Original acceptance trace: `rust/crates/domains/automation/AUTOMATION-ACCEPTANCE-163.md#j`. This is design qualification only; execution and owner acceptance remain NotRun.
