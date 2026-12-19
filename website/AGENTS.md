# Working on the website

See [README.md](README.md) for setup, builds and deployment. Run the
commands below from `website/`.

- Edit chapter content in [docs/src/](../docs/src/). When changing docs
  rendering, preserve both HTML and Markdown output. Run `pnpm test:docs`.
- Restart the dev server after editing Rust examples to refresh excerpts.
- `pnpm build` can succeed without the live homepage counter. When changing
  the demo or its integration, run `pnpm demo:build` first, then open the
  homepage and choose **Run the demo** to verify the live preview.
- The counter is a separate Cargo workspace. Edit its [source](demos/counter/),
  not the generated assets in `public/demos/counter/`.
