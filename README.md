# extuxer-plugins

Plugins for [extuxer](https://github.com/Zexolver/extuxer), the cross-client plugin system for
Fluxer: each one a single `.wasm` file that works in any client hosting extuxer (like
[termiflux](https://github.com/Zexolver/termiflux)).

## Plugins

| Plugin | What it does |
|---|---|
| [Platform Indicators](plugins/platform-indicators) | 📱 next to people on a phone, 🖥 next to people on a computer, in messages, member lists and DMs |
| [Template](plugins/template) | A word of your choice after your own name: the starting point for a new plugin |

Fluxer only tells clients whether someone is on a phone, not whether a computer is running
the desktop app or a browser, so Platform Indicators marks computers as one (unlike Vencord's
plugin for Discord, which gets all three).

## Installing

Download a plugin's `.wasm` from the [releases](https://github.com/Zexolver/extuxer-plugins/releases)
and add it in your client's **Extuxer** settings (in termiflux: Settings → Extuxer → Add a
plugin, with the file's path or its link).

## Making one

1. Copy `plugins/template` to `plugins/your-plugin`, and change its `Cargo.toml` name and its
   manifest (`id`, `name`, `description`, `settings`).
2. Write what it does in `event` (see the [API](https://github.com/Zexolver/extuxer/blob/main/docs/api.md)
   for the events and calls).
3. Build: `cargo build --release --target wasm32-unknown-unknown` (once: `rustup target add
   wasm32-unknown-unknown`). The plugin is `target/wasm32-unknown-unknown/release/your_plugin.wasm`.

## License

MIT OR Apache-2.0, at your choice.
