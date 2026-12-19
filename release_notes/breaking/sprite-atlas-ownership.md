gpui: `PlatformWindow::sprite_atlas` and `PlatformHeadlessRenderer::sprite_atlas`
now return `Rc<dyn PlatformAtlas>`. Custom backends should store and return
`Rc` instead of `Arc` and keep atlas access on the renderer's thread.
