# Extensible-enum equality task — exact baseline only

Targets MC 1.21.1 / protocol 767 / NeoForge 21.1.248.
`provenance/extensible-enums.json` pins the source files this codec was read
from. No upstream implementation is redistributed. This is a source audit plus
synthetic Rust tests. It is **not** an execution of Minecraft's `StreamCodec`
against the official runtime, and it is **not** the query/setup Java
differential in `tests/reference`.

## Audited layout

`ExtensibleEnumDataPayload` is a collection of `CheckExtensibleEnums.EnumEntry`,
not a map codec. Each entry is:

1. class name, `ByteBufCodecs.STRING_UTF8` (`Class.getName()`, not a `ResourceLocation`)
2. `NetworkedEnum.NetworkCheck.name()`, also `STRING_UTF8`
   (`CLIENTBOUND`, `SERVERBOUND`, `BIDIRECTIONAL`)
3. `ByteBufCodecs.optional(ExtensionData.STREAM_CODEC)`

`ExtensionData` is `VAR_INT` vanilla count, `VAR_INT` total count, then a
collection of the added constant names (`totalCount - vanillaCount` names,
declaration order, vanilla prefix omitted). `ExtensibleEnumAcknowledgePayload`
is `StreamCodec.unit` (zero bytes, not `00`).

`NetworkInitialization` registers both on the version-`1` optional registrar:
data `configurationToClient`, ack `configurationToServer`.
`CheckExtensibleEnums.start` sends the data payload to every non-memory
`NEOFORGE` connection, whether or not a mod negotiated the channel. This
client's explicit profile answers the modded query, so its connections are
that type. Handling the payload still requires the server to accept the
channel. Which of "payload arrives" or "unnegotiated send is refused" happens
on a real server was not re-checked here; see `docs/configuration-task-audit.md`.

## Equality

`agrees` follows `handleClientboundPayload`:

- A class missing on one side is a mismatch only when the other side is extended.
- If neither side is extended, the class matches and the network check is not compared.
- Otherwise the network check, both counts, and the added names (order-sensitive) must be equal.
- A mismatch or a malformed body produces no acknowledgment and fails the epoch.

An empty map is an **explicit** host assertion that it has no networked
extensible enums. It is not a default, and it still disagrees with any extended
remote class. The default `Loader::new` does not install the task, does not
advertise the channels, and still refuses `neoforge:extensible_enum_data`.
`Loader::new_with_extensible_enums` is the only opt-in. It does not opt into
feature flags, does not load classes, and does not add enum constants.
`extensible_enums_checked()` is task-local and is cleared by failure, close,
and `finish_configuration`. Finish stays refused.

The Horizon companion is unchanged aside from a contract test that a peer
cannot select these channels when the host never attested an inventory.

## Local policy, stricter than the audited Java

- At most 256 classes, 256 added names, and counts up to 4096. Bodies stay within the crate's 32767-byte cap.
- Class and constant names are non-empty ASCII Java identifier segments (class names may contain `.`). Longer-than-1024 and general UTF-8 strings fail.
- The optional flag must be the byte `0` or `1`.
- Duplicate class names and duplicate added names fail. Java's `toMap` also fails closed on a duplicate class; duplicate constant names are a local refusal.
- The added-name list length must equal `totalCount - vanillaCount`. A short list throws in Java; a longer list is only partly compared. Both fail here.
- Trailing bytes fail. Encoding sorts by class name. Decoding accepts any order, which is what the server's map collector does.

No tracker point. The `enums` row stays `not_started` until a hosted run of this exact source exists and the row's "actual host enum semantics" are real, not this explicit inventory argument. **32/100. CANNOT JOIN.** Both finish refusals and the default split/flag/enum opt-outs remain.
