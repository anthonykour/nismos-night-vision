# Nismo's Night Vision

**Build candidate 1.0.2** — Pending gameplay testing.

**Nismo6921** · v1.0.2 · Horizon Nightly 2026-12-30 (`66610a2`) · Minecraft 26.4.1

[Previous published release](https://github.com/anthonykour/nismos-night-vision/releases/download/v1.0.1/nismos_night_vision.hmod) · [Report a problem](https://github.com/anthonykour/nismos-night-vision/issues/new)

Type `/nv` to toggle night vision for yourself. The host saves your preference with your player data and renews a hidden effect while enabled.

| Command | Action |
| --- | --- |
| `/nv` | Toggle your setting |
| `/nv on` | Enable night vision |
| `/nv off` | Stop renewing the effect and clear the matching mod effect |

All players on a host running this mod can use the command for themselves. It accepts no other player name. Ordinary potion effects take priority. An effect from another mod with identical hidden, ambient flags, duration range and amplifier may be indistinguishable. Use `/nv off` before uninstalling to clear your saved preference.

## Installation

1. Close Horizon. Put `nismos_night_vision.hmod` in the instance's `horizon-mods/` directory. Keep only one copy.
2. Open `horizon-mods.txt` next to `options.txt`. Add or update this line.

   ```text
   mod.nismos_night_vision:true
   ```

3. Restart Horizon and check **Options → Mods**. Enter a world and try `/nv on` in a dark area.

The default Linux instance path used for development is `~/.local/share/horizon/`. The host must run the mod. Other nightlies and dedicated servers have not been verified.

## Build from source

Use the matching Horizon SDK and Rust 1.99.1. From the repository root in fish:

```fish
rustup toolchain install 1.99.1 --component rust-src --target wasm32-unknown-unknown
rustup override set 1.99.1
set sdk 66610a21ef0f07dd79a9c333f58d96a10c3b4186
cargo install --locked --git https://github.com/horizon-rust/horizon --rev $sdk cargo-horizon-mod
set -e HORIZON_SDK_BASE
cargo horizon-mod build --wasm
cargo horizon-mod fits target/horizon-mod/nismos_night_vision.hmod --build $sdk
```

## Multiplayer notice

Night vision starts off for new players. The host must install the mod and the player must opt in with `/nv`. A saved preference can re-enable it on reconnect. Some servers may disallow this feature or flag it through anti-cheat. Check the server rules before use.

## License

© 2026 Nismo6921 · [CC BY-NC-SA 4.0](LICENSE) for the original mod code and documentation. Third-party components retain their own licenses. See [NOTICE.md](NOTICE.md).
