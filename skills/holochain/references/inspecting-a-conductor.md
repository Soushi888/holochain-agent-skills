# Inspecting a Running Conductor

`debugging.md` reads a conductor with logs and `hc-client` admin calls.
`source-chain.md` reads your own chain from inside a zome.
This file is the third surface: seeing a whole running network at once, as a picture, and deciding which of the surfaces to reach for.

The picture comes from [holo-inspector](https://github.com/happenings-community/holo-inspector), a browser inspector for a running Holochain 0.7 conductor.
Everything below about it was read from its README and its book (`docs/src/`) on the `release/v0.1.0` integration branch, which is not a tagged release yet.
Its command line and its limits can still move, so check its README before quoting a flag to someone.

## Pick the surface

| You want to know | Use | Where |
|---|---|---|
| What my zome did, or why something failed | Logs: `RUST_LOG` and `WASM_LOG` | `debugging.md` |
| One fact, from a terminal or a script: what is installed, what grants are in force, network figures, what a zome function returns | `hc-client` admin and zome calls | `debugging.md` |
| What my own chain holds, from inside a zome | `query()` and the info host functions | `source-chain.md` |
| The shape of the whole network: records and links on each DNA as a graph, each member's source chain, how far each action has got through validation, which peers each cell knows | The holo-inspector page | this file |

The agent's rule of thumb: the page is for the human, and the `hc-client` calls are for the agent.
When the person says "show me", "let me look" or "what does the network look like", give them the command to run holo-inspector and the adapter they need.
When the agent itself needs a fact to carry on, it reads that fact with `hc-client` and does not wait for a person to look at a page.
Check the project's own rules before starting any process on someone's behalf.

### Agent tools on the same core

holo-inspector's roadmap lists an MCP server for agents as a planned direction that does not exist yet.
The idea is to expose what the page reads (records, links, validation state, peers) as tools an agent can call, so an agent can check a running network the way a person checks the page.
Until that ships, this skill sends the human to the page and the agent to `hc-client`.
Do not tell anyone a tool for this exists, and do not invent tool names.

## What holo-inspector is

- A development tool you point at the admin ports of conductors you run yourself.
- It reads a **Holochain 0.7** conductor through its admin websocket, for any hApp, with no change to the hApp.
- It serves a local page on `127.0.0.1` that refreshes every 3 seconds while Live is on.
- It is read-only: it lists apps, dumps each cell's state, dumps network stats and reads DNA definitions, and never grants, installs or changes anything.
- It is not a production monitor, and it is not for other Holochain lines.

`hc playground` cannot read a 0.7 conductor, because its only build speaks the 0.5 admin protocol (holo-inspector's README says so).
`debugging.md` covers where the playground still shows up on a 0.7 project and what not to trust in it.

## Running it

It is not on npm yet, so it runs from a checkout.
It needs **Node 22.18 or later, not Bun**: `@holochain/client`'s admin websocket handshake fails under Bun with "Expected 101".
Bun is fine for `bun install` and for its tests.

```bash
git clone https://github.com/happenings-community/holo-inspector
cd holo-inspector
bun install
```

```bash
node bin/holo-inspector.mts --demo                                          # bundled data, no conductor needed
node bin/holo-inspector.mts --admin 41001,41002                             # one or more conductors, by admin port
node bin/holo-inspector.mts --admin 41001 --adapter ./inspector.config.ts   # with type names and role labels
```

Its book says that from the v0.1.0 release on, the repository is a Nix flake that runs without a checkout: `nix run github:happenings-community/holo-inspector -- --demo`.

| Flag | Meaning |
|---|---|
| `--admin <ports>` | Admin ports of the conductors to read, comma separated. Required unless `--demo` |
| `--adapter <file>` | A TypeScript or JSON module that names types and labels roles. Default is `genericAdapter` |
| `--port <n>` | Port to serve the page on. Default is a free port |
| `--no-open` | Print the URL and do not open the browser |
| `--demo` | Serve the bundled capture, with a `demo data` badge. Cannot be combined with `--admin` or `--adapter` |

- It prints one line with the URL and keeps running until stopped.
- It can start beside the conductors, because it connects on the page's first request and keeps trying when a conductor is down. A conductor it cannot read shows as a red line on the page.
- The admin port is the one `hc-client call --port` takes, so `debugging.md` § Finding the conductor applies.
- With several conductors, each app id gets the conductor's number (`my_app#1`, `my_app#2`), so members that installed the same app id stay apart.

## Naming the types: adapters

An action carries only the **index** of its entry and link types, and no admin call returns their names.
Without an adapter the page shows `zome_resource #2`, not `EconomicResource`.
An adapter file supplies the names, role labels and colours, the page title and the role the entry graph opens on.

```ts
import { composeZomeNames, zomeNamesFromSource, type InspectorAdapter } from 'holo-inspector';
import { hreaZomeNames } from 'holo-inspector/hrea';

const adapter: InspectorAdapter = {
  title: 'My hApp inspector',
  roles: {
    my_role: { label: 'My app', colour: '#4720b7' },
    hrea: { label: 'hREA', colour: '#0ea5e9' }
  },
  defaultRole: 'my_role',
  zomeNames: composeZomeNames(hreaZomeNames, zomeNamesFromSource('./dnas/my_dna/zomes/integrity'))
};

export default adapter;
```

- **`zomeNamesFromSource(dir)`** reads `EntryTypes` and `LinkTypes` variant names, in declaration order, from `<dir>/<crate>/src/lib.rs`, for a zome named `<crate>_integrity` or just `<crate>`.
  The match is by name only, so a hApp whose zome names differ from their crate directories is not covered and needs its own `zomeNames` function.
- **The hREA fragment** (`holo-inspector/hrea`) is a ready `zomeNames` for the embedded hREA integrity zome, taken from hREA `happ-0.5.0-beta.1`. Compose it with your own source reader when the hApp embeds the hREA DNA.
- **`genericAdapter`** is the floor: the title is generic and every type shows by index.
- **A JSON adapter** labels and colours roles and sets the title, but cannot carry a function, so types still show by index. Use a TypeScript file to name types.
- The adapter file is run by Node itself, so it must be plain erasable TypeScript, with no enums and no namespaces.
- Type names are read once per DNA and kept for the life of the process, so restart the inspector after changing a DNA.

## Reading the page

- **Entry graph, per DNA.** Each record is a node. An edge is either a link or a hash held in an entry's field.
- **Source chain, per member.** Each member's actions, with the validation progress of each.
- **Network view.** One box per DHT space, meaning one DNA hash, holding every cell that joined it. Cells of different DHTs never connect. Remote agents are counted, never drawn, because the inspector sees only the conductors it reads.
- **Clone cells** are separate cells, keyed `<app id>/<role>/<clone id>`, and each clone gets its own record graph in the DNA selector. A provisioned cell shows as `provisioned`.

### Private entries are hidden by default

`dumpFullState` returns the full content of a private app entry from its author's own chain on Holochain 0.7.2, and also system private entries such as a capability grant's secret.
So holo-inspector hides them: a private record stays as a lock-marked node with its entry type, hash, author and time, and nothing else.
The toolbar's **Show private entries** reads them, for that browser tab only.
A screenshot or a saved `/api/graph` response taken with the defaults holds no private content, and one taken with the toggle on does not.
Never turn the toggle on for a capture that will be shared, pasted into an issue, or handed to an agent.

## Limits

- **Holochain 0.7 only.**
- **A full dump every 3 seconds** with Live on, through `dumpFullState` for each cell. That suits a dev network of a few hundred records and not a long-running one.
- **Type names need an adapter or the source.**
- **Not published.** No release or npm package yet, so installing from GitHub does not work and it runs from a checkout.
- **Reading ports from a launcher** is not built: you pass the admin ports yourself.

## Related

- `debugging.md` for logs, `hc-client` and the live dev network probes
- `source-chain.md` for introspection from inside a zome
- `cell-cloning.md` for what a clone cell is
- `troubleshooting.md` when you have a literal error string
