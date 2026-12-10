<div align="center">
  <img src="https://raw.githubusercontent.com/TypeType-Video/TypeType/main/assets/banner.svg" alt="TypeType" width="100%">
  <h1>TypeType Plugin Template</h1>
  <p>A working TypeType server plugin to start your own from.</p>
</div>

You want to know the current position of TypeType about AI ? Go check [this](https://github.com/TypeType-Video/TypeType/blob/dev/AI_TRANSPARENCY.md).

A working TypeType server plugin to start from. The default build is a video service that answers `search` and
`video` with fake videos; `--features account` builds a plugin that users turn on for their own account, which
receives what they play. Both come with everything a plugin needs: the protocol types, unit tests, and a CI that
builds the `.wasm`, checks it with the TypeType engine and publishes an attested release.

## Start with your AI agent

In the plugin catalog of your instance, pick your agent to get a command that creates a plugin project from the
template, with the instructions your agent reads. You can also run it yourself:

```sh
curl -fsSL https://raw.githubusercontent.com/TypeType-Video/TypeType-Plugin-Template/main/install.sh | sh -s -- claude
```

Replace `claude` with `codex`, `opencode`, `gemini`, `cursor` or `copilot` for another agent.

## Start

1. Click **Use this template** on GitHub and clone your new repository.
2. Follow [AGENTS.md](AGENTS.md): what to rename, the manifest, the functions, the errors, the network rules, and
   how to test and publish. The same guide is a skill in `.claude/skills/typetype-plugin`, so an AI agent can
   follow it too.

## Build and test

```sh
rustup target add wasm32-unknown-unknown
cargo test
cargo build --release --target wasm32-unknown-unknown
```

Then check the `.wasm` with the `typetype-plugin` tool, which runs it in the same engine and with the same limits as
the server:

```sh
./typetype-plugin validate target/wasm32-unknown-unknown/release/typetype_plugin_example.wasm
./typetype-plugin test target/wasm32-unknown-unknown/release/typetype_plugin_example.wasm
./typetype-plugin run target/wasm32-unknown-unknown/release/typetype_plugin_example.wasm search example
```

[AGENTS.md](AGENTS.md) says how to build the tool from TypeType-Server-Go.

## Publish

Add a square `icon.png` at the root (64 to 512 pixels, at most 64 KiB, no SVG) to show an icon in the catalog. Push a
tag `v<version>` that matches `Cargo.toml`: the CI attests the build and publishes the release. Then open a
pull request on [TypeType-Plugins](https://github.com/TypeType-Video/TypeType-Plugins) to list it.

## License

The template is under [MIT-0](LICENSE): copy it, no attribution needed, and give your plugin any free license.
