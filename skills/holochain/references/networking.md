# Networking and Conductor Configuration (0.7)

Everything here is read from `holochain_conductor_api 0.7.0` (`src/config/conductor.rs`, byte-identical in 0.7.1), `holochain_p2p 0.7.1` (`Cargo.toml`) and `kitsune2_bootstrap_srv 0.5.0`. If a field is not listed here, check those sources rather than guessing: `ConductorConfig` is `#[serde(deny_unknown_fields)]`, so an invented key is a startup error, not a silent no-op.

## What changed in 0.7

The whole transport layer was replaced.

| 0.6 | 0.7 |
|---|---|
| tx5 / WebRTC transport, optional `transport-iroh` feature | iroh over QUIC, unconditional. `grep tx5 holochain_p2p/Cargo.toml` returns nothing |
| `signal_url` pointing at an SBD signal server | `relay_url` pointing at an iroh relay |
| `webrtc_config` | gone. Use `advanced` for direct Kitsune2 tuning |
| `transport-iroh` cargo feature on the `holochain` crate | removed. `holochain_p2p` enables `kitsune2/transport-iroh` and `iroh-relay` itself |

Kitsune2 is on the `0.5` line. `holochain_p2p 0.7.1` requires `^0.5.1` for `kitsune2`, `kitsune2_api`, `kitsune2_core`, `kitsune2_transport_iroh` and `kitsune2_bootstrap_srv`. Holochain 0.7.1 locks kitsune2 0.5.1 and iroh 1.1.0; Holochain 0.7.2 locks kitsune2 0.5.4 and iroh 1.5.0 (the `Cargo.lock` of each tag, as read in Sensorica/nixos-holochain PR #138). The 0.7.0 line pinned `0.5.0`. The 0.7.2 changelog lists no wire or protocol change, and a 0.7.2 conductor reports `proto_ver: 2`; a 0.7.2 conductor against a stock 0.7.1 bootstrap server discovers peers (tested, two edgenodes). A 0.7.2 conductor talking to a 0.7.1 conductor was **not** tested.

Client-side, the per-connection flag is `is_direct`. It replaced `is_webrtc` in `kitsune2_api 0.4` (the Holochain 0.6.1 line), so only code written against 0.6.0 still reads `is_webrtc`. See `client.md`.

## Minimal conductor config

This is the example from the `holochain_conductor_api` module documentation, unedited:

```yaml
---
## Configure the keystore to be used.
keystore:
  ## Use an in-process keystore with default database location.
  type: lair_server_in_proc

## Configure an admin WebSocket interface at a specific port.
admin_interfaces:
  - driver:
      type: websocket
      port: 1234
      allowed_origins: "*"

## Configure the network.
network:
  ## Use the Holochain-provided dev-test bootstrap server.
  bootstrap_url: https://dev-test-bootstrap2.holochain.org

  ## Use the iroh relay server.
  relay_url: https://use1-1.relay.n0.iroh-canary.iroh.link./
```

`relay_url` above is the default and shows the form for an iroh relay that serves from its root. For your own bootstrap-and-relay server, read "The relay URL form depends on the Holochain version" below before copying a `/relay` suffix.

`allowed_origins` is not optional and not defaulted. A browser UI that gets no response from the admin or app port is usually being rejected on origin, not on port.

## `NetworkConfig`, field by field

Serialized under `network:` in `conductor-config.yaml`, `snake_case`, unknown fields rejected.

| Field | Type | Default | What it does |
|---|---|---|---|
| `bootstrap_url` | URL | `https://dev-test-bootstrap2.holochain.org` | The Kitsune2 bootstrap server used for WAN peer discovery |
| `relay_url` | URL | `https://use1-1.relay.n0.iroh-canary.iroh.link./` | The iroh relay used when a direct connection cannot be established |
| `base64_auth_material_bootstrap` | `Option<String>` | none | Auth material if your bootstrap service requires it. Base64 url-safe, no padding |
| `base64_auth_material_relay` | `Option<String>` | none | Same, for the relay service |
| `request_timeout_s` | `u64` | `60` | Request/response roundtrip timeout, in seconds |
| `target_arc_factor` | `u32` | `1` | Multiplier applied to arc-size hints from Kitsune2 |
| `report` | `ReportConfig` | `None` | Kitsune2 reporting output |
| `advanced` | `Option<JSON>` | none | Raw Kitsune2 module config. `bootstrap_url`, `relay_url` and `request_timeout_s` are merged into it at startup; the other fields above are not |

### "Default" here means the Rust `Default` impl, not a serde default

`bootstrap_url` and `relay_url` are the two fields in the table with no `#[serde(default)]`. The distinction matters when you hand-write `conductor-config.yaml`:

- Omit the whole `network:` block and you get every value in the table, because `ConductorConfig` marks the field `#[serde(default)]` and falls back to `NetworkConfig::default()`.
- Write a partial `network:` block that sets, say, only `request_timeout_s`, and startup fails with `missing field bootstrap_url`. Once the key is present, both URLs are required.

So a `network:` block is all-or-nothing on those two. Every other field in the table is individually optional.

### The two defaults you should not ship with

`dev-test-bootstrap2.holochain.org` is named "dev-test" for a reason, and the default relay is an iroh **canary** host. Both are fine for development and neither is a production commitment by anyone. A hApp you distribute should point at infrastructure you or your community controls. See "Running your own bootstrap server" below.

### `request_timeout_s` sets two timeouts, not one

Setting it derives one more value, in `NetworkConfig::to_k2_config`:

```
request_timeout_s              = 60   (what you set)
direct-connection attempt      = 22   floor(3/8 of request_timeout_s), irohTransport.connectTimeoutS, before falling back to relay
```

So halving the request timeout also halves how long a peer waits before giving up on a direct connection and paying the relay's latency. Tune it as one number with two consequences.

The 0.7 doc comment on the field still lists a third value, a "single transport message" timeout at floor(1/2), and calls the second the "webrtc connection" timeout. Both are leftover wording from the tx5 era: 0.6 wrote the 1/2 value to `tx5Transport.timeoutS`, and 0.7's `to_k2_config` sets no such key. The mechanism behind the 3/8 value is iroh's direct-path attempt before relay fallback.

### `target_arc_factor` and leecher nodes

`1` is normal operation: honour Kitsune2's arc-size hints as given. Set it to `0` for a node that should not contribute to gossip at all, which the field documentation calls a "leecher node".

A zero-arc node still reads from the DHT, but it stores nothing on behalf of the network. That is a legitimate configuration for a mobile or ephemeral client, and a bad one for the majority of a network's nodes: if everyone leeches, nobody holds the data.

### `report`

```yaml
network:
  report:
    json_lines:
      days_retained: 7
      fetched_op_interval_s: 60
```

`ReportConfig` is an externally tagged enum (no `type:` key): the variant name is the key, and its fields nest under it. Two variants only: `None` (the default, no reporting) and `JsonLines { days_retained, fetched_op_interval_s }`. Useful when diagnosing gossip behaviour over hours rather than seconds.

### `advanced`

Direct Kitsune2 module configuration, as raw JSON. The named fields above are merged into it at startup: `bootstrap_url` becomes the `serverUrl` key of the `coreBootstrap` module, `relay_url` becomes `irohTransport.relayUrl`, and `request_timeout_s` sets `irohTransport.connectTimeoutS`. Anything you set directly in `advanced` for the same key is what the named field overwrites, so do not set both.

Use it only when you know which Kitsune2 module you are configuring. Module names seen in the 0.7 sources include `k2Gossip` (with keys like `initiateIntervalMs`) and the bootstrap module's `serverUrl`.

### The first call to a peer right after launch

A conductor that has just started does not know where its peers are yet: it learns them from the bootstrap server and from gossip. Until it has, a `call_remote` to a given agent can fail with a network error even though that agent is online.

This is reported from practice, not measured: in one 0.7 app, a reader opening a capability-granted view right after launch got a network error, and retrying for up to about two minutes fixed it ([field report](https://github.com/Soushi888/holochain-agent-skills/discussions/12)).

So treat a failed first `call_remote` as possibly transient: retry with backoff for a bounded time, tell the user the app is still connecting, and only then report the peer as unreachable. Remember that 0.7 also reports a remote function's own `Err` as a network error (`patterns.md` § Cross-Zome Calls, "`call_remote`: a refusal arrives as `NetworkError`"), so read the message before retrying a refusal.

## Test-only network switches

`disable_bootstrap`, `disable_publish` and `disable_gossip` exist on `NetworkConfig` but are gated behind the `test-utils` cargo feature. They are how Sweettest builds isolated networks. They are not available on a stock conductor binary, and a config file naming them will fail to parse.

## Running your own bootstrap server

The server is a standalone binary, `kitsune2-bootstrap-srv`, shipped by the `kitsune2_bootstrap_srv` crate (`0.5.1` or later for the 0.7.1 line, which requires `^0.5.1`). The holonix `main-0.7` default devShell already ships it, built from kitsune2 `v0.5.4` since holonix moved to Holochain 0.7.2 (`v0.5.2` before), so inside `nix develop` no install is needed.

```
cargo install kitsune2_bootstrap_srv --version 0.5.4 --locked
kitsune2-bootstrap-srv --production --listen 0.0.0.0:443 --tls-cert cert.pem --tls-key key.pem
```

It runs in a **testing** configuration by default, with deliberately light resource settings, and switches to production settings only with `--production`:

| Setting | Testing | Production |
|---|---|---|
| `--listen` | `127.0.0.1:0` | `0.0.0.0:443` and `[::]:443` |
| `--worker-thread-count` | 2 | 4 x cpu count |
| `--request-listen-duration-ms` | 10ms | 2s |
| `--prune-interval-ms` | 10s | 60s |
| `--max-entries-per-space` | 32 | 32 |

`--tls-cert` and `--tls-key` require each other, both PEM encoded. `--allowed-origins` defaults to allowing any origin. `--json` switches tracing output to JSON.

A bootstrap server holds nothing but agent info: it is how peers find each other, not where data lives. Losing it partitions new joiners, not existing peers who already know each other.

The relay is a separate protocol, but not necessarily a separate server: `kitsune2_bootstrap_srv` 0.5 builds with its default `iroh-relay` feature and serves an iroh relay from the same listener (the library's `no_relay_server` config turns it off). Holochain uses iroh's relay protocol, so any iroh relay will do, including that one.

### The relay URL form depends on the Holochain version

When the relay is your own `kitsune2-bootstrap-srv`, the `relay_url` you hand the conductor changes between 0.7.1 and 0.7.2:

| Conductor | `relay_url` for a bootstrap server at `host:443` | Evidence |
|---|---|---|
| Holochain **0.7.2** (iroh 1.5.0), plain HTTP | `http://host:443`, **no `/relay` path** | Tested: two 0.7.2 edgenodes found each other in 4 s against the holonix-built server and 13 s against the stock 0.7.1 `kitsune2-bootstrap-srv` |
| Holochain 0.7.2, plain HTTP, URL ending in `/relay` | Does not work: no home relay, no peer URL published, `dump-network-stats` shows `"peer_urls":[]`, for the 300 s the test waited | Tested, and reproduced as a failing falsifier |
| Holochain **0.7.1** (iroh 1.1.0) | the documented `/relay` suffix, `http(s)://host:443/relay` | Documented form, **not re-run**: the 0.7.1 behaviour with the root form was not tested, so do not claim the root form is wrong or right there |
| Holochain 0.7.2 over **HTTPS** with the `/relay` suffix | unknown | Not tested: only plain HTTP was run, and a trusted certificate may let the QAD probe give the conductor a home relay either way |

Why: iroh 1.5.0 joins `relay` and `ping` onto the configured relay URL, and the bootstrap server answers both at its root. With `http://host:443/relay` the latency probe asks for `/relay/ping`, gets a 404 (visible in the conductor's iroh debug log), and the probe over QAD fails on a self-signed certificate, so the net report names no preferred relay. The symptom is peers that never see each other's URL, not an error at startup. It is the same trap whether you set `relay_url` in `conductor-config.yaml`, `relayUrl` in `kangaroo.config.ts`, or a NixOS module option.

A project that supports both 0.7.1 and 0.7.2 conductors cannot assume one form is right for both; set the URL per conductor version, or test the form you ship on the version you ship. Source: Sensorica/nixos-holochain PR #138 (merge commit `aa9391d`), whose VM tests ran the cases above.

## Other conductor config fields worth knowing

From `ConductorConfig` in the same file:

| Field | Note |
|---|---|
| `data_root_path` | Databases and compiled wasm live under here. Required by the time the config builds a conductor |
| `keystore` | `lair_server_in_proc` for a self-contained conductor, or a separate lair server |
| `admin_interfaces` | A list of `{ driver: { type: websocket, port, allowed_origins } }`. Omit in production if nothing should manage the conductor remotely |
| `wasm_backend` | Only needed when more than one wasm backend is compiled in |
| `db_sync_level` | SQLite `PRAGMA synchronous`. Leave alone unless you have measured a reason |
| `db_max_readers` | Defaults to twice the CPU count, minimum 8. Related to the authority-response concurrency limit; change both or neither |
| `tracing_override` | Overrides the environment tracing config. See `debugging.md` |

## Related

- `debugging.md` for reading what the network is actually doing at runtime
- `client.md` for `dumpNetworkStats` and `dumpNetworkMetrics` from TypeScript
- `deployment.md` for wiring these values into a Kangaroo build
