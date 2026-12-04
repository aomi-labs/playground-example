# Aomi playground example

A working Aomi package you can fork, change and publish in a few minutes. It
has four small tools and no API keys, so you can learn the whole path before
you write anything real.

A **package** is a set of tools plus skills (markdown instructions) that
Aomi's agent can use. You write it in Rust, compile it to a WebAssembly
component, test it on your machine, and upload it to Aomi Build with the CLI.
Aomi never sees or compiles your source.

## What's here

| Path | What it is |
| --- | --- |
| `aomi.toml` | The project: your publisher and the list of packages. |
| `packages/playground/aomi.toml` | The package: name, skills, allowed network hosts, secrets, tool flags. |
| `packages/playground/src/lib.rs` | Lists the tools with `aomi_sdk::package!` and runs the fixtures under `cargo test`. |
| `packages/playground/src/tools.rs` | `greet` and `about`. |
| `packages/playground/src/cafe.rs`, `src/menu.json` | `menu_search` and `order_total` over a fixed menu. |
| `packages/playground/skills/*.md` | What the model reads: `playground.md` (greetings, builds) and `cafe.md` (the menu). |
| `packages/playground/fixtures/*.json` | One tool call each, with its exact expected result. |
| `.github/workflows/check.yml` | CI: build for `wasm32-wasip2`, `cargo test`, `aomi build doctor`, `aomi build test`. |
| `.github/workflows/publish.yml` | Optional: publish from GitHub Actions instead of your machine. |

The model sees each tool as `<package>_<tool>`, for example `playground_greet`.

## The publish path

```mermaid
flowchart LR
  subgraph you["Your repo and your machine"]
    A["Edit a tool<br/>src/ · skills/ · fixtures/"] --> B["aomi build test<br/>wasm build + fixtures in the sandbox"]
    B --> C["aomi build publish --promote"]
  end
  subgraph aomi["Aomi Build (aomi.build)"]
    C -->|"builder key"| D["Release N<br/>live, unlisted"]
    D -->|"activation codes"| E["Your testers"]
    D -->|"Aomi reviews it"| F["Listed in the Library"]
  end
```

## Steps

### 1. Get your own copy

Click **Use this template** (or fork) on GitHub, then clone your copy.

You need:

- Rust. `rust-toolchain.toml` pins the version and the `wasm32-wasip2` target,
  so rustup installs both the first time you build.
- Node 24 and the Aomi CLI, pinned to 2.0.1:

  ```sh
  npm install -g @aomi-labs/cli@2.0.1
  ```

  Write the version. Plain `@aomi-labs/cli` still installs 0.2.0, which has
  no `aomi build`.

### 2. Sign in to Aomi Build

Open [aomi.build](https://aomi.build) and sign in with GitHub. Your
**publisher** is created for you: your GitHub login, lowercased. You don't
choose it.

Put that login in the root `aomi.toml`, replacing the placeholder:

```toml
[project]
publisher = "your-github-login"
```

### 3. Make a builder key

On aomi.build, open **Keys**, give the key a name, leave **Allows** on
**Publish and promote**, and create it. It is shown once. Export it in the shell
you publish from:

```sh
export AOMI_BUILDER_KEY=...
aomi build whoami     # shows your publisher and what the key may do
```

### 4. Edit a tool

Change something small first. For example, in
`packages/playground/src/tools.rs` make `greet` say "Hi" instead of "Hello",
then update `fixtures/greet.json` and `fixtures/greet-excited.json` to match.
Bump `BUILD` in `src/lib.rs` so `about` shows which build answered.

To add a tool: copy `Greet`, give it a new `NAME`, add it to
`aomi_sdk::package!(...)` in `src/lib.rs`, add a `[tools]` line in the
package's `aomi.toml`, mention it in a skill, and add at least one fixture.

To rename the package, change `name` in `packages/playground/aomi.toml` and
`Cargo.toml`, the folder name, the `path` in the root `aomi.toml`, and the tool
names in `skills/*.md`.

### 5. Test

```sh
cargo test              # runs every fixtures/*.json natively
aomi build doctor       # runs publish's checks without building
aomi build test         # builds for wasm32-wasip2 and runs the fixtures in the real sandbox
```

A fixture is one tool call and its exact result:

```json
{
  "tool": "greet",
  "args": { "name": "Ada", "excited": true },
  "expect": { "data": { "greeting": "Hello, Ada!" } }
}
```

An error case names the error code instead: `"expect": { "error": "empty_name" }`.
A tool that calls an API lists its recorded replies under `exchanges`; see the
[SDK examples](https://github.com/aomi-labs/aomi-sdk/tree/main/sdk/examples).

CI runs the same commands in `.github/workflows/check.yml`.

### 6. Publish

```sh
aomi build publish --promote
```

This builds the package, uploads it, and makes the new release live. It prints
`package <you>/playground  release N  sha256:...  live N`. Publishing the same
content again makes no new release. To roll back, promote an older number:
`aomi build promote package playground <N>`.

To publish from GitHub Actions instead, add the `AOMI_BUILDER_KEY` repository
secret and run the **Publish** workflow from the Actions tab.

For staging, set `AOMI_BUILD_URL=https://staging.aomi.build` (CLI) or pick the
staging `build-url` (workflow). Staging has its own accounts and keys.

### 7. Try it with activation codes

A new package is live but **unlisted**: nobody can find it by name, you
included. Reach it with an activation code:

```sh
aomi build codes create playground     # prints a code, shown once
```

Each tester (you too) then runs:

```sh
aomi login                               # sign in to Aomi
aomi library activate                    # paste the code when asked
aomi library on <you>/playground         # turn it on
aomi -p "Greet Ada, excitedly"
aomi -p "What do two Nebula Lattes and a Moon Mochi cost?"
```

Run `aomi library on` even after activating: a package that Aomi has not
reviewed yet stays off until you turn it on. `aomi build codes revoke` ends a
code for everyone who used it.

### 8. Get listed

To list the package in the Library, Aomi reviews the release's capability
envelope: its network hosts, secret slots, transaction kinds and signature
domains. After that, a release with the same or a narrower envelope stays
verified. One that widens it, for example by adding a host, waits for review
again.

## The SDK pin

`aomi-sdk` 8 is not on crates.io yet (crates.io stops at 7.0.0), so
`packages/playground/Cargo.toml` pins the git revision that Aomi's runtime
uses:

```toml
aomi-sdk = { git = "https://github.com/aomi-labs/aomi-sdk", rev = "6bbd16f855dca1c257696fed220833951246138d" }
```

Keep it. `aomi build tool add` writes `aomi-sdk = "8"`, which does not resolve
yet, so replace that line with the pin when you use it.

## Next steps

- Call an API: add the host to `[network] hosts`, use `aomi_sdk::http`, and
  record the reply in a fixture. A key goes in a `[[secrets]]` slot, set with
  `aomi build secret set playground <SLOT>`. The package never sees its value.
- Stage a transaction: see the EVM and Solana examples in
  [aomi-sdk](https://github.com/aomi-labs/aomi-sdk/tree/main/examples).
- SDK reference: [aomi-sdk/sdk/README.md](https://github.com/aomi-labs/aomi-sdk/blob/main/sdk/README.md).
