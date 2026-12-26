# GPUI website

[gpui.rs](https://gpui.rs) and its documentation are built with [Astro](https://astro.build). You'll find the [pages](src/pages/) and [components](src/components/) in `src/`.

## Run locally

With Node.js 22.23.4 or newer and [pnpm](https://pnpm.io/installation) installed, run these commands from `website/`:

```sh
pnpm install
pnpm dev
```

Open [localhost:4321](http://localhost:4321). To preview a production build, run `pnpm build` followed by `pnpm preview`.

You don't need a GitHub token to run the site. If GitHub rate-limits the contributors list, you can set `GITHUB_PERSONAL_ACCESS_TOKEN` in `website/.env`.

## Edit the docs

Edit chapters in [docs/src](../docs/src/) and update [SUMMARY.md](../docs/src/SUMMARY.md) to add or reorder chapters in the sidebar. If you change a [Rust example](../crates/gpui/examples/), restart the dev server to refresh its snippets.

Run `pnpm test:docs` to build the site and check both HTML and Markdown output. The build also refreshes the local search index.

## Run the homepage demo (optional)

The site works without Rust. To build the [interactive counter](demos/counter/), install [rustup](https://rustup.rs/) and [Trunk](https://trunk-rs.github.io/trunk/), then run:

```sh
rustup target add wasm32-unknown-unknown
pnpm demo:build
```

Refresh the homepage and select **Run the demo**.
