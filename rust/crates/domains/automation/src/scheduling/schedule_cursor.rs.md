<!-- Schedule Cursor For Automation; planned design only, no implementation claimed. -->

# Ownership

This file owns schedule cursor for Automation. The pinned owner design declares `src/scheduling/schedule_cursor.rs` at line 844.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Advance only after recording eligible or deliberately skipped due occurrences; missed processing cannot mutate their identity.

# Integration

~~~text
authorised business trigger and scoped action evidence
   ↓
Schedule Cursor For Automation
   ↓
authorised runtime and domain-effect consumer
~~~

# Scalability

No semantic limit is imposed on qualified workflow instances, occurrences or retained receipts. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, workflow cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, definition and step identity, receipt type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

**Proposed; NotRun.** Daylight-saving fall-back produces two same wall-clock times and a later blackout creates missed runs. Expected: Use configured fold and misfire rules under pinned zone/calendar version with stable occurrence IDs and bounded replay.
