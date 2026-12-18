# Telemetry service

The Star Citizen game client can host a local gRPC service,
`GameTelemetryService`. A client application connects to this service
and receives a stream of telemetry frames from the game.

## Turn on the telemetry service

The telemetry service is off by default. To turn it on, add this line
to the `user.cfg` file in your game installation folder:

```
server.game.telemetry.enabled = 1
```

The game builds that include the telemetry service also show these
settings in the game options, in the Comms category.

| Setting | Default | Description |
|---|---|---|
| `server.game.telemetry.enabled` | `0` | Starts the telemetry service. |
| `server.game.telemetry.trigger.actions.enabled` | `0` | Lets clients trigger game actions with `TriggerGameAction`. |
| `server.game.telemetry.debug.displayinfo` | `0` | Adds performance and connection statistics to each frame (`GameFrame.debug`). |
| `grpc.client.server.port` | `2942` | TCP port of the service. Accepted range: 1024 to 65535. |
| `grpc.client.server.external` | `0` | `0`: accept connections from this computer only (`127.0.0.1`). `1`: accept connections from all network interfaces (`0.0.0.0`). |

> **Warning:** The service requires a passphrase, but it doesn't encrypt
> the connection. If you set `grpc.client.server.external` to `1`, a
> device on the network path can read the passphrase and your telemetry.
> With the passphrase, any device that can reach your computer on the
> service port can read your telemetry. If you also turn on trigger
> actions, that device can send game actions. Use this setting only on a
> network that you trust.

## API

The schemas are in `crates/sc-telemetry-proto/proto/sc/game/telemetry/v1/`:

- `api.proto`: the service and its request and response messages.
- `types.proto`: the message types of a telemetry frame.

The service has three RPCs:

| RPC | Type | Description |
|---|---|---|
| `TelemetryStream` | Server streaming | Sends a stream of `TelemetryStreamResponse` frames, about 20 frames a second by default. |
| `ListTriggerableActions` | Unary | Returns the game actions that a client can trigger, and which of them a client can hold. |
| `TriggerGameAction` | Unary | Presses a game action, or holds it for `hold_ms` milliseconds (10 seconds at most). |

### Passphrase

Every call must send the passphrase in this gRPC metadata entry:

```
authorization: Bearer <passphrase>
```

`Bearer ` is case-sensitive. To get the passphrase, copy it in the game
from **Options > Comms**.

| Status code | Cause |
|---|---|
| `UNAUTHENTICATED` | The passphrase is missing or wrong. |
| `RESOURCE_EXHAUSTED` | A client sent a burst of wrong passphrases. For up to one second after the burst, every call fails with this code, even a call with the right passphrase. |
| `UNAVAILABLE` | The game doesn't have a passphrase yet. |

When the player makes a new passphrase, the game closes the open
streams with `UNAUTHENTICATED`. Your client must then get the new
passphrase from the player. A retry with the old passphrase fails again.

### Telemetry frames

Each `TelemetryStreamResponse` contains a `FrameHeader` and a set of
optional sub-frames. A sub-frame is present only while its data applies.

| Field | Message | Present |
|---|---|---|
| `header` | `FrameHeader` | Always. `sequence` increases by 1 for each frame. |
| `game` | `GameFrame` | Always. Game state, menu state and game mode. |
| `vehicle` | `VehicleFrame` | While you control a vehicle. |
| `weapons` | `WeaponsFrame` | While weapon controls are available. |
| `turret` | `TurretFrame` | While you operate a manned turret. |
| `actor` | `ActorFrame` | While your player character exists. Vitals, location, contract and economy state. |
| `events` | `EventsFrame` | Discrete events since the last frame, such as spawn, death and seat changes. |
| `force_feedback` | `ForceFeedbackFrame` | Force feedback and haptic data for input devices. |

Some data changes rarely. For example, the game sends
`ActorContract.details` only when `ActorContract.revision` changes.
Keep the last value that you received.

### Trigger game actions

`TriggerGameAction` works only when
`server.game.telemetry.trigger.actions.enabled` is `1`. The game accepts
only the actions that `ListTriggerableActions` returns.

The service returns `TRIGGER_GAME_ACTION_STATUS_RATE_LIMITED` in these
cases:

- A client triggers the same action again within 200 milliseconds.
- A hold of the same action is still active.

The service returns `TRIGGER_GAME_ACTION_STATUS_FILTERED` when the game
blocks the action, for example during a cutscene or while a menu is
open.

## Write your own client

The SDK is for Rust. Use the SDK crates: they connect with the
passphrase, stream frames, reconnect after a failure, format field
values and trigger game actions. See [Rust crates](rust-crates.md).

To start, read [Quick start](rust-crates.md#quick-start): a complete
client in about 50 lines,
`crates/sc-telemetry-client/examples/quickstart.rs`.

The Telemetry Viewer source, in `tools/telemetry-viewer/`, is a complete
desktop application that uses the crates.

The schemas in `crates/sc-telemetry-proto/proto/` are standard Protocol
Buffers files. A client in another language must send the passphrase
metadata with every call. See [Passphrase](#passphrase). The SDK has no
samples for other languages.

## Compatibility

Read [SCHEMAS.md](../SCHEMAS.md) before you release a client. The
schemas can change in each game patch.
