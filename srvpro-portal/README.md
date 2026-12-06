# srvpro-portal

A mixed frontend/backend crate: it ships the srvpro web portal frontend together with the Rust plugin that serves it.

## Serving

Linking this crate into an `srvpro` binary starts a static file server for the portal:

- files are served from the `static_dir` configuration key, `portal` by default;
- `/api/manifest` returns the pages, topbar icons and configuration tabs registered by plugins;
- unknown paths fall back to `/index.html`, so the client-side router owns them.

With no `embedded-*` feature enabled nothing is embedded and the server only reads `static_dir`.

## Embedded pages

The frontend pages can use embedded pages inner this cargo pack and compiled directly into the final binary, so a release is a single file with no assets on disk. The plugin bundles ship as two pack files:

- `srvpro-portal.pack`: the shell (`index.html`, `assets/`, `vendor/`);
- `srvpro-portal-adapter.pack`: embedded plugin configurations.

## Feature flags

| Feature | Effect |
|---|---|
| `embedded-http` | Enable the embedded server: `PORTAL_PACKS`. Files from static dir always overrides embedded files. |
| `embedded-portal` | Registers and embeds `srvpro-portal.pack`, the shell bundle. Implies `embedded-http`. |
| `adapter` | Compiles the built-in adapter declarations: pages, icons and configuration tabs of the bundled plugins. |
| `embedded-adapter` | Registers and embeds `srvpro-portal-adapter.pack`, the per-plugin bundles. Implies `embedded-http` and `adapter`. |

`embedded-portal` and `embedded-adapter` are independent; enable both to embed the shell and the pages.

## Frontend layout

Each plugin ships one bundle, `dist/<plugin>.js`, built from a `.tsx` entry in `src/adapter/`. Its first line names the plugin:

```tsx
// SRVPRO_PLUGIN_NAME srvpro::example

export function Example() {
  return <div />
}
```

Its exports are referenced by name from `Page::export`, `Icon::export` or `ConfigTabContent::Component::export`.

## Registration slices

Plugins contribute to the portal by registering into these `linkme` slices:

| Slice | Purpose |
|---|---|
| [`PORTAL_PAGES`](https://docs.rs/srvpro-portal/latest/srvpro_portal/plugin/portal/static.PORTAL_PAGES.html) | Pages registered by plugins. |
| [`PORTAL_GLOBAL_PAGES`](https://docs.rs/srvpro-portal/latest/srvpro_portal/plugin/portal/static.PORTAL_GLOBAL_PAGES.html) | Pages which is always on ignoring plugin configuration. |
| [`PORTAL_ICONS`](https://docs.rs/srvpro-portal/latest/srvpro_portal/plugin/portal/static.PORTAL_ICONS.html) | Topbar icons registered by plugins. |
| [`PORTAL_GLOBAL_ICONS`](https://docs.rs/srvpro-portal/latest/srvpro_portal/plugin/portal/static.PORTAL_GLOBAL_ICONS.html) | Topbar icons which is always on ignoring plugin configuration. |
| [`PORTAL_CONFIG_TABS`](https://docs.rs/srvpro-portal/latest/srvpro_portal/plugin/portal/static.PORTAL_CONFIG_TABS.html) | Tabs on the settings page. |
| [`PORTAL_BOOTSTRAPS`](https://docs.rs/srvpro-portal/latest/srvpro_portal/plugin/portal/static.PORTAL_BOOTSTRAPS.html) | Scripts loaded before the shell renders. |
| [`PORTAL_PACKS`](https://docs.rs/srvpro-portal/latest/srvpro_portal/plugin/portal/static.PORTAL_PACKS.html) | Embedded packs. |


## Building

Build the frontend (a npm workspace in this directory):

```sh
npm run build
```

It writes `dist/` with the shell (`index.html`, `assets/`, `vendor/`) and one `*.js` / `*.css` per plugin.

Pack that directory into the two files the crate embeds:

```sh
find dist/index.html dist/assets dist/vendor -type f | web-static-pack-packer files-stdin dist srvpro-portal.pack
find dist -maxdepth 1 -type f ! -name index.html | web-static-pack-packer files-stdin dist srvpro-portal-adapter.pack
```

### Embedded

Build the binary with the packs compiled in:

```sh
cargo build -p srvpro-app --features embedded-portal,embedded-adapter
```

### Not embedded

Keep the frontend on disk and let the server read it from `static_dir` (`portal` by default):

```sh
mkdir -p portal
cp -r srvpro-portal/dist/. portal/
cargo build -p srvpro-app
```

## License

Licensed under the GNU Affero General Public License v3.0. See [LICENSE](../LICENSE).
