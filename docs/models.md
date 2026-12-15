# Models

Which models this skill has been run with, what that run showed, and what field reports say about smaller ones.
Every row below names its source in this repository or links the public post it comes from.
Nothing here is a benchmark, and the skill has no per-model test suite.

## What was run

The repository records one model, in one harness, in two end-to-end runs.

| Run | Date | Model and harness | Task | Result |
|---|---|---|---|---|
| A | 2026-08-17 | GLM 5.3 via opencode | Add a `Comment` entry type with CRUD, validation and a `PostToComments` link | Six files written, `cargo build --release --target wasm32-unknown-unknown` exit 0 on the first try |
| B | 2026-08-19 | GLM 5.3 via opencode | Membrane gating plus a source-chain query | `E2E_WASM_BUILD_EXIT=0`, both wasm files built |

Both runs carry a caveat recorded in [Release Gate v1.0](release-gate-1.0.md): the agent was not isolated from the maintainer's own context, so the compile evidence stands but how much the skill alone contributed does not.
A re-run under verified isolation is still open.

No other model is recorded anywhere in the repository, in tests, the changelog, CI or the evaluation files.
In particular, no Claude model, no GPT model and no Gemini model has a recorded run, and no small or local model has been tried and written down.
The skill is developed in Claude Code, but which Claude model did the work is not recorded, so this page does not claim one.

The routing regression guard (`scripts/eval/run-eval.sh`) never invokes a model.
It checks that trigger words in `SKILL.md` still cover a fixed set of prompts, so it says nothing about any model's behaviour.

## What field reports say about smaller models

Two public posts bear on this, both reported to this repository and neither a measurement.

- On 2026-09-10, [@EricDoriean](https://x.com/EricDoriean/status/2098159197716427225) said that even with the skill loaded, small models remain frustrating for Holochain work, and that he would not be confident using them for production.
- On 2026-10-09, [@WeAreFlowsta](https://x.com/WeAreFlowsta/status/2108480948182618521) recommended frontier models for this work.

Treat both as the experience of two users, not as a result this project reproduced.

## What to expect, and how to help

The skill is text that an agent reads, so it cannot add capability the model lacks.
Holochain's HDK and HDI change between minor versions, and the skill's value is that it holds the current shapes; a model still has to follow them, keep a large context in hand and read compiler output well.
The safest course today is a frontier model, with `cargo build --release --target wasm32-unknown-unknown` and the Sweettest suite as the judge of its output rather than the model's own account.

If you run the skill on another model, a [field report](https://github.com/Soushi888/holochain-agent-skills/discussions/new?category=field-reports) that names the model, the harness and whether the build passed is the most useful thing you can send.
It is how this page grows a row.
