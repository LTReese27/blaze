# Blaze

<p align="center">
  <em>A sessionless personal AI agent, forked from <a href="https://github.com/Grizzly-Endeavors/residuum">Residuum</a>.</em>
</p>

Create an agent. Tell it what you need. That's it.

Blaze is a fork of [Residuum](https://github.com/Grizzly-Endeavors/residuum), the personal agent framework by Grizzly Endeavors. One continuous thread per agent, no context loss: your agents remember everything, pick up where you left off, and run on your machine.

## What Your Agents Do

- **No more re-explaining yourself.** Your agents remember everything. Come back after a week and they know what you were working on, what was decided, what's still open.
- **No more juggling apps.** Talk to your agents from your computer, your phone, the web. It's all the same conversation.
- **No more busywork.** Morning briefings, tracking deadlines, keeping tabs on what matters — they handle it and stay quiet when there's nothing to report.
- **No more starting over.** Hand something to your agent and walk away. It'll be done when you get back.

## This Fork

Blaze is the same harness under its own name:

| Rebranded | Kept |
|---|---|
| Binary and CLI: `blaze serve` | Internal crate names (`residuum-core`, …) for easy upstream merges |
| Data and config: `~/.blaze/` | Teams integration file names (`.env.residuum`, `appPackage.residuum.zip`) |
| Web UI, docs, bundled skills | Cloud/tunnel endpoints still point at the upstream Residuum Cloud service |
| Self-update source: this repo's releases | The macOS chat app under `mac/` keeps its Residuum naming |

`blaze update` checks this fork's releases, never upstream's, so an update can't overwrite Blaze with a Residuum binary.

## Build from Source

The fork publishes no install script or release binaries yet, so build it locally.

Prerequisites: Rust via [rustup](https://rustup.rs) (the repo pins a toolchain in `rust-toolchain.toml`) and Node.js 22+ with npm.

```bash
git clone https://github.com/LTReese27/blaze.git
cd blaze
(cd web && npm ci && npm run build)   # web UI, embedded into the binary
cargo build --release                 # -> target/release/blaze
./target/release/blaze serve
```

The web app opens at `http://localhost:7700`. A setup screen walks you through connecting your AI provider and creating your first agent.

Debug and test builds don't need the web build. `just` lists the full recipe set if you have it installed.

## Works With

Claude, ChatGPT, Gemini, open models on Fireworks, and local models. If one goes down, your agents switch to a backup automatically.

## For Developers

Architecture, design decisions, build instructions, and code standards: [CONTRIBUTING.md](CONTRIBUTING.md) and the [docs/](docs/) directory, inherited from upstream.

## Credits & License

Blaze exists because of [Residuum](https://github.com/Grizzly-Endeavors/residuum) by Bear Flinn and Grizzly Endeavors. Everything here builds on that work.

MIT — see [LICENSE](LICENSE), upstream's license, retained.
