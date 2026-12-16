use std::sync::Arc;

use anyhow::{Context, Result};
use gpui::{DevicePixels, PlatformAtlas, Scene, Size};
use windows::Win32::Graphics::Direct3D11::D3D11_REQ_TEXTURE2D_U_OR_V_DIMENSION;

use crate::FontRenderingParams;
use crate::directx_devices::DirectXDevices;
use crate::directx_renderer::D3D11Renderer;

/// Headless frames start from opaque black, like the Metal and wgpu headless renderers.
const CLEAR_COLOR: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// Renders scenes into an offscreen Direct3D 11 texture, with the same pipelines
/// that draw GPUI windows on Windows.
pub struct D3D11HeadlessRenderer {
    renderer: D3D11Renderer,
    #[cfg(feature = "bench-support")]
    gpu_frame_profiler: profiler::GpuFrameProfiler,
}

impl D3D11HeadlessRenderer {
    /// Creates a renderer on the first adapter that supports GPUI's feature level.
    /// Machines without a GPU get the WARP software adapter.
    pub fn new() -> Result<Self> {
        let devices = DirectXDevices::new().context("Creating DirectX devices")?;
        let renderer = D3D11Renderer::new_offscreen(&devices, headless_font_rendering_params())
            .context("Creating headless DirectX renderer")?;
        Ok(Self {
            #[cfg(feature = "bench-support")]
            gpu_frame_profiler: profiler::GpuFrameProfiler::new(renderer.device_context().clone()),
            renderer,
        })
    }

    fn render(&mut self, scene: &Scene, size: Size<DevicePixels>) -> Result<()> {
        anyhow::ensure!(
            size.width.0 > 0
                && size.height.0 > 0
                && size.width.0 as u32 <= D3D11_REQ_TEXTURE2D_U_OR_V_DIMENSION
                && size.height.0 as u32 <= D3D11_REQ_TEXTURE2D_U_OR_V_DIMENSION,
            "invalid headless render target size: {size:?}"
        );
        self.renderer.try_resize(size)?;
        self.renderer.render(scene, CLEAR_COLOR)?;
        self.renderer.check_device()
    }

    #[cfg(test)]
    fn render_target(&self) -> Option<windows::Win32::Graphics::Direct3D11::ID3D11Texture2D> {
        self.renderer.render_target()
    }
}

/// Fixed text rendering parameters, so output doesn't depend on the machine's
/// ClearType settings. These match the wgpu renderer's defaults.
fn headless_font_rendering_params() -> FontRenderingParams {
    FontRenderingParams {
        gamma_ratios: gpui::get_gamma_correction_ratios(1.8),
        grayscale_enhanced_contrast: 1.0,
        subpixel_enhanced_contrast: 0.5,
        is_bgr: false,
    }
}

impl gpui::PlatformHeadlessRenderer for D3D11HeadlessRenderer {
    fn render_scene_to_image(
        &mut self,
        scene: &Scene,
        size: Size<DevicePixels>,
    ) -> Result<gpui::BgraImage> {
        self.render(scene, size)?;
        self.renderer
            .read_render_target(gpui::WindowBackgroundAppearance::Opaque)
    }

    fn render_scene(&mut self, scene: &Scene, size: Size<DevicePixels>) -> Result<()> {
        #[cfg(feature = "bench-support")]
        let frame = self.gpu_frame_profiler.begin_frame()?;
        self.render(scene, size)?;
        #[cfg(feature = "bench-support")]
        self.gpu_frame_profiler.end_frame(frame)?;
        // Submit the frame without waiting for it, like presenting a window would.
        self.renderer.flush();
        Ok(())
    }

    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.renderer.sprite_atlas()
    }

    #[cfg(feature = "bench-support")]
    fn take_gpu_stats(&mut self) -> Result<gpui::GpuStats> {
        let stats = self.gpu_frame_profiler.take_stats()?;
        self.renderer.check_device()?;
        Ok(stats)
    }
}

#[cfg(feature = "bench-support")]
mod profiler {
    use std::collections::VecDeque;
    use std::time::{Duration, Instant};

    use anyhow::{Context, Result};
    use windows::Win32::Foundation::S_OK;
    use windows::Win32::Graphics::Direct3D11::{
        D3D11_ASYNC_GETDATA_DONOTFLUSH, D3D11_QUERY_DATA_PIPELINE_STATISTICS,
        D3D11_QUERY_DATA_TIMESTAMP_DISJOINT, D3D11_QUERY_DESC, D3D11_QUERY_PIPELINE_STATISTICS,
        D3D11_QUERY_TIMESTAMP, D3D11_QUERY_TIMESTAMP_DISJOINT, ID3D11Asynchronous,
        ID3D11DeviceContext, ID3D11Query,
    };
    use windows::core::Interface;

    /// How long `take_stats` waits for the GPU to finish the pending frames.
    const READ_TIMEOUT: Duration = Duration::from_secs(30);

    /// The queries recorded around one frame.
    pub(super) struct FrameQueries {
        /// Makes the timestamps comparable and reports their frequency.
        disjoint: ID3D11Query,
        start: ID3D11Query,
        end: ID3D11Query,
        statistics: ID3D11Query,
    }

    /// One frame's results.
    struct FrameStats {
        frame_time: Option<Duration>,
        vertex_shader_invocations: u64,
        fragment_shader_invocations: u64,
    }

    /// Measures frames submitted by `render_scene` with GPU queries: a start and
    /// end timestamp and the pipeline statistics of each frame.
    ///
    /// Rendering never waits on the GPU. Finished frames are read as later frames
    /// are submitted, and the rest are waited for when stats are taken.
    pub(super) struct GpuFrameProfiler {
        device_context: ID3D11DeviceContext,
        /// Frames whose queries haven't been read yet, in submission order.
        pending: VecDeque<FrameQueries>,
        /// Read queries, reused by later frames.
        free: Vec<FrameQueries>,
        stats: gpui::GpuStats,
    }

    impl GpuFrameProfiler {
        pub(super) fn new(device_context: ID3D11DeviceContext) -> Self {
            Self {
                device_context,
                pending: VecDeque::new(),
                free: Vec::new(),
                stats: gpui::GpuStats::default(),
            }
        }

        pub(super) fn begin_frame(&mut self) -> Result<FrameQueries> {
            let frame = match self.free.pop() {
                Some(frame) => frame,
                None => self.create_frame_queries()?,
            };
            // SAFETY: the queries were created on this context's device, and every
            // `Begin` is paired with an `End` in `end_frame`.
            unsafe {
                self.device_context.Begin(&frame.disjoint);
                self.device_context.End(&frame.start);
                self.device_context.Begin(&frame.statistics);
            }
            Ok(frame)
        }

        pub(super) fn end_frame(&mut self, frame: FrameQueries) -> Result<()> {
            // SAFETY: `begin_frame` began these queries on this context.
            unsafe {
                self.device_context.End(&frame.statistics);
                self.device_context.End(&frame.end);
                self.device_context.End(&frame.disjoint);
            }
            self.pending.push_back(frame);
            // Read what has finished so a long measurement doesn't keep every
            // frame's queries alive.
            while let Some(frame) = self.pending.front() {
                let Some(stats) = self.read_frame(frame, false)? else {
                    break;
                };
                self.record(stats);
            }
            Ok(())
        }

        pub(super) fn take_stats(&mut self) -> Result<gpui::GpuStats> {
            let deadline = Instant::now() + READ_TIMEOUT;
            while let Some(frame) = self.pending.front() {
                // The first wait flushes the context, so the GPU has every frame.
                let stats = loop {
                    if let Some(stats) = self.read_frame(frame, true)? {
                        break stats;
                    }
                    anyhow::ensure!(
                        Instant::now() < deadline,
                        "timed out waiting for GPU frame queries"
                    );
                    std::thread::yield_now();
                };
                self.record(stats);
            }
            Ok(std::mem::take(&mut self.stats))
        }

        fn create_frame_queries(&self) -> Result<FrameQueries> {
            // SAFETY: every device context belongs to a device.
            let device = unsafe { self.device_context.GetDevice() }?;
            let create = |query| -> Result<ID3D11Query> {
                let desc = D3D11_QUERY_DESC {
                    Query: query,
                    MiscFlags: 0,
                };
                let mut query = None;
                // SAFETY: `desc` is a valid query description, and `CreateQuery`
                // writes the new query to `query`.
                unsafe { device.CreateQuery(&desc, Some(&mut query))? };
                query.context("creating GPU frame query")
            };
            Ok(FrameQueries {
                disjoint: create(D3D11_QUERY_TIMESTAMP_DISJOINT)?,
                start: create(D3D11_QUERY_TIMESTAMP)?,
                end: create(D3D11_QUERY_TIMESTAMP)?,
                statistics: create(D3D11_QUERY_PIPELINE_STATISTICS)?,
            })
        }

        /// Adds the oldest pending frame's stats and recycles its queries.
        fn record(&mut self, stats: FrameStats) {
            if let Some(frame_time) = stats.frame_time {
                self.stats.frame_times.push(frame_time);
            }
            self.stats
                .vertex_shader_invocations
                .push(stats.vertex_shader_invocations);
            self.stats
                .fragment_shader_invocations
                .push(stats.fragment_shader_invocations);
            let frame = self.pending.pop_front().unwrap();
            self.free.push(frame);
        }

        /// Returns a frame's stats, or `None` if the GPU hasn't finished the frame
        /// yet. `flush` submits pending work to the GPU so that a frame being
        /// waited on can finish.
        fn read_frame(&self, frame: &FrameQueries, flush: bool) -> Result<Option<FrameStats>> {
            // The disjoint query ends last, so once it's ready the others are too.
            let Some(disjoint) =
                self.query_data::<D3D11_QUERY_DATA_TIMESTAMP_DISJOINT>(&frame.disjoint, flush)?
            else {
                return Ok(None);
            };
            let start = self.query_data::<u64>(&frame.start, flush)?;
            let end = self.query_data::<u64>(&frame.end, flush)?;
            let statistics =
                self.query_data::<D3D11_QUERY_DATA_PIPELINE_STATISTICS>(&frame.statistics, flush)?;
            let (Some(start), Some(end), Some(statistics)) = (start, end, statistics) else {
                return Ok(None);
            };

            // A disjoint frame's timestamps aren't comparable, for example because
            // the GPU clock changed, so only its invocation counts are kept.
            let frame_time = (!disjoint.Disjoint.as_bool()
                && disjoint.Frequency > 0
                && end >= start)
                .then(|| Duration::from_secs_f64((end - start) as f64 / disjoint.Frequency as f64));
            Ok(Some(FrameStats {
                frame_time,
                vertex_shader_invocations: statistics.VSInvocations,
                fragment_shader_invocations: statistics.PSInvocations,
            }))
        }

        /// Returns a query's result, or `None` while the GPU is still working on it.
        fn query_data<T: Default>(&self, query: &ID3D11Query, flush: bool) -> Result<Option<T>> {
            let mut data = T::default();
            let flags = if flush {
                0
            } else {
                D3D11_ASYNC_GETDATA_DONOTFLUSH.0 as u32
            };
            let query: ID3D11Asynchronous = query.cast()?;
            // SAFETY: `data` is a `T`, the result type of this query, and lives
            // for the whole call. The wrapper in `windows` maps `S_FALSE` (not
            // ready yet) to `Ok`, so this calls through the vtable to see it.
            let result = unsafe {
                (Interface::vtable(&self.device_context).GetData)(
                    Interface::as_raw(&self.device_context),
                    query.as_raw(),
                    (&raw mut data).cast(),
                    std::mem::size_of::<T>() as u32,
                    flags,
                )
            };
            result.ok().context("reading GPU frame query")?;
            Ok((result == S_OK).then_some(data))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::PlatformHeadlessRenderer;
    use windows::Win32::Graphics::Direct3D11::{ID3D11DeviceChild, ID3D11DeviceContext};
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1};
    use windows::core::{GUID, IUnknown, Interface};

    fn device_size(width: i32, height: i32) -> Size<DevicePixels> {
        Size {
            width: DevicePixels(width),
            height: DevicePixels(height),
        }
    }

    fn solid_quad(x: f32, y: f32, width: f32, height: f32, color: gpui::Hsla) -> gpui::Quad {
        use gpui::{BorderStyle, Bounds, ContentMask, Corners, Edges, Point, Quad};

        let bounds = Bounds {
            origin: Point {
                x: x.into(),
                y: y.into(),
            },
            size: Size {
                width: width.into(),
                height: height.into(),
            },
        };
        Quad {
            order: 0,
            border_style: BorderStyle::Solid,
            bounds,
            content_mask: ContentMask { bounds },
            background: color.into(),
            border_color: color,
            corner_radii: Corners::default(),
            border_widths: Edges::default(),
        }
    }

    /// A scene whose draw leaves resources in every slot the renderer binds.
    fn quad_and_path_scene() -> Scene {
        use gpui::{Bounds, ContentMask, PaintedPath, PathBuilder, point, px, size};

        let mut builder = PathBuilder::fill();
        builder.move_to(point(px(4.), px(4.)));
        builder.line_to(point(px(28.), px(4.)));
        builder.line_to(point(px(16.), px(28.)));
        builder.close();
        let content_mask = ContentMask {
            bounds: Bounds::new(point(px(0.), px(0.)), size(px(32.), px(32.))),
        };

        let mut scene = Scene::default();
        scene.insert_primitive(solid_quad(0.0, 0.0, 32.0, 32.0, gpui::red()));
        scene.insert_primitive(PaintedPath::new(
            builder.build().unwrap(),
            1.,
            content_mask,
            gpui::blue().into(),
        ));
        scene.finish();
        scene
    }

    /// Returns the objects bound to the context that belong to a renderer.
    fn bound_resources(context: &ID3D11DeviceContext) -> Vec<ID3D11DeviceChild> {
        fn push<T: Interface>(resources: &mut Vec<ID3D11DeviceChild>, bound: &[Option<T>]) {
            resources.extend(bound.iter().flatten().map(|bound| bound.cast().unwrap()));
        }

        let mut resources = Vec::new();
        let (mut target, mut depth) = ([None], None);
        let (mut vertex_views, mut pixel_views) = ([const { None }; 4], [const { None }; 4]);
        let (mut vertex_buffers, mut pixel_buffers) = ([const { None }; 2], [const { None }; 2]);
        let (mut vertex_shader, mut pixel_shader) = (None, None);
        // SAFETY: every getter writes at most the length of the array it is given.
        unsafe {
            context.OMGetRenderTargets(Some(&mut target), Some(&mut depth));
            context.VSGetShaderResources(0, Some(&mut vertex_views));
            context.PSGetShaderResources(0, Some(&mut pixel_views));
            context.VSGetConstantBuffers(0, Some(&mut vertex_buffers));
            context.PSGetConstantBuffers(0, Some(&mut pixel_buffers));
            context.VSGetShader(&mut vertex_shader, None, None);
            context.PSGetShader(&mut pixel_shader, None, None);
        }
        push(&mut resources, &target);
        push(&mut resources, &[depth]);
        push(&mut resources, &vertex_views);
        push(&mut resources, &pixel_views);
        push(&mut resources, &vertex_buffers);
        push(&mut resources, &pixel_buffers);
        push(&mut resources, &[vertex_shader]);
        push(&mut resources, &[pixel_shader]);
        resources
    }

    #[test]
    fn dropping_a_renderer_destroys_its_resources_without_another_frame() -> Result<()> {
        const MARKER: GUID = GUID::from_u128(0x6d0f4b0e_39d5_4a53_9d0c_0b7f0f6a3920);

        let devices = DirectXDevices::new()?;
        let context = &devices.device_context;
        let mut renderer =
            D3D11Renderer::new_offscreen(&devices, headless_font_rendering_params())?;
        renderer.try_resize(device_size(32, 32))?;
        renderer.render(&quad_and_path_scene(), CLEAR_COLOR)?;

        // Objects hold a reference to their private data until D3D11 destroys
        // them, so the marker's reference count tells how many are left.
        // Any COM object that nothing else references can be the marker.
        // SAFETY: the call has no preconditions.
        let marker: IUnknown = unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }?.cast()?;
        let reference_count = || {
            let reference = std::mem::ManuallyDrop::new(marker.clone());
            // SAFETY: this releases the reference that `clone` just added.
            unsafe { (Interface::vtable(&*reference).Release)(Interface::as_raw(&*reference)) }
        };
        let unmarked = reference_count();
        for resource in bound_resources(context) {
            // SAFETY: both objects are alive, and the resource keeps its own reference.
            unsafe { resource.SetPrivateDataInterface(&MARKER, &marker) }?;
        }
        assert!(reference_count() > unmarked);

        drop(renderer);
        assert_eq!(reference_count(), unmarked);
        Ok(())
    }

    #[test]
    fn headless_renderer_reuses_target_for_same_size() -> Result<()> {
        let mut renderer = D3D11HeadlessRenderer::new()?;

        renderer.render_scene(&Scene::default(), device_size(16, 16))?;
        let first = renderer.render_target();
        assert!(first.is_some());

        renderer.render_scene(&Scene::default(), device_size(16, 16))?;
        assert_eq!(renderer.render_target(), first);

        renderer.render_scene(&Scene::default(), device_size(16, 17))?;
        assert_ne!(renderer.render_target(), first);
        Ok(())
    }

    #[cfg(feature = "bench-support")]
    #[test]
    fn headless_renderer_measures_each_rendered_frame_on_the_gpu() -> Result<()> {
        let mut renderer = D3D11HeadlessRenderer::new()?;

        let mut quad_scene = Scene::default();
        quad_scene.insert_primitive(solid_quad(0.0, 0.0, 32.0, 32.0, gpui::red()));
        quad_scene.finish();

        let mut two_quad_scene = Scene::default();
        two_quad_scene.insert_primitive(solid_quad(0.0, 0.0, 32.0, 32.0, gpui::red()));
        two_quad_scene.insert_primitive(solid_quad(0.0, 0.0, 16.0, 16.0, gpui::blue()));
        two_quad_scene.finish();

        let frame_count = 9;
        for frame in 0..frame_count {
            let scene = if frame % 2 == 0 {
                &quad_scene
            } else {
                &two_quad_scene
            };
            renderer.render_scene(scene, device_size(32, 32))?;
        }
        // Readback frames aren't measured.
        renderer.render_scene_to_image(&quad_scene, device_size(32, 32))?;

        let stats = renderer.take_gpu_stats()?;
        // Frames whose timestamps were disjoint have no time.
        assert!(stats.frame_times.len() <= frame_count);
        assert_eq!(stats.vertex_shader_invocations.len(), frame_count);
        assert_eq!(stats.fragment_shader_invocations.len(), frame_count);
        // Invocations are deterministic, and drawing another quad runs more shaders.
        for (frame, invocations) in stats.vertex_shader_invocations.iter().enumerate() {
            assert_eq!(invocations, &stats.vertex_shader_invocations[frame % 2]);
        }
        if let [quad_frame, two_quad_frame, ..] = stats.vertex_shader_invocations.as_slice() {
            assert!(two_quad_frame > quad_frame && *quad_frame > 0);
        }

        let stats = renderer.take_gpu_stats()?;
        assert!(stats.frame_times.is_empty());
        assert!(stats.vertex_shader_invocations.is_empty());
        Ok(())
    }
}
