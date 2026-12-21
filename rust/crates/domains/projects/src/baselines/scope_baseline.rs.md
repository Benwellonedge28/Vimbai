<!-- Scope baseline pointer controls; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact approved scope baseline in historical or current view.

# Does not own

This file does not own performing work or repricing.

# Invariants

An approved earlier baseline A retained; a proposed changed B cannot silently replace after another approval advances pointer.

# Integration

~~~text
Authorized scope and approval chain
   ↓
Scope baseline pointer controls
   ↓
Change admission
~~~

# Scalability

Index scope revisions by stable project ID.

# Determinism

Pin original active pointer expected by command.

# Resource safety

Hold stale cases instead of rebuilding automatically.

# Errors

StaleRevision.

# Serialization

Record original scope and effective approval evidence.

# Testing

**Proposed; NotRun.** Stale proposed successor never rebaselines.
