# Messaging and events

**Implemented now:** `audiacore-events`, a caller-owned ordered in-memory event stream. [Source](../../../crates/audiacore-events/src/) · [integration tests](../../../crates/audiacore-events/tests/stream.rs)

Use `EventStream<E>` with `EventStreamId` and `EventPolicy`; append events using `EventId`, `CorrelationId`, and optional `CausationId`. Read via `iter()` or `page_after(EventCursor, limit)`. Sequence numbers are monotonic. Bounded retention can expire old cursors.

**This is not yet a queue/broker:** no subscribers, publication, acknowledgements, durable delivery, retries, or transport abstraction are implemented.

## Target direction — not yet an API

AudiaCore must have **one canonical message/delivery model**, rather than a second queue engine alongside a separate event engine. That model should carry events, commands, requests, responses and work with their distinct semantics. An application may compose zero, one, or multiple implementations, such as standard in-process delivery and independently maintained MQTT/NATS transports. The same core semantics apply across them, though transport guarantees can differ.

An in-process default may live in this repository as an **optional crate**. External implementations are obtained through Cargo and explicitly wired by application bootstrap. No automatic runtime implementation override is implied.

Detailed research, decisions, and open questions: [active messaging research ledger](work/standards-and-queue.md). Global ownership decisions: [core capabilities](../../architecture/core-capabilities.md).

A writable EventStream is not Clone: duplicating its sequence allocator would
fork a stream identity. Copy individual envelopes for read-only snapshots. Callers
still own uniqueness of stream and event identifiers across separately constructed
streams; cross-process identity and delivery enforcement are not implemented.

A bounded retention limit is a maximum retained event count, not an upfront
allocation. Storage grows as events arrive; eviction occurs before insertion
when the limit is reached. This is not a byte budget or delivery backpressure.
