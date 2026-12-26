use super::super::{WindowsDragDropHandler, drop_files_global};
use super::{inspect_window_on, with_custom_title_bar};
use crate::{WindowsPlatform, system_settings::WheelScrollAmount};
use futures::{FutureExt, StreamExt, channel::mpsc};
use gpui::{
    App, Bounds, DispatchEventResult, FileDragPaths, FileDropEvent, InputHandler, MouseButton,
    Pixels, PlatformInput, PlatformInputHandler, Point, ScrollDelta, ScrollSource, UTF16Selection,
    Window, WindowBounds, point, px,
};
use std::{
    cell::{Cell, RefCell},
    ops::Range,
    path::PathBuf,
    rc::Rc,
};
use windows::Win32::{
    Foundation::{LPARAM, POINT, POINTL, WPARAM},
    Graphics::Gdi::ClientToScreen,
    System::{
        Com::{DVASPECT_CONTENT, FORMATETC, IDataObject, STGMEDIUM, STGMEDIUM_0, TYMED_HGLOBAL},
        Ole::{
            CF_HDROP, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_MOVE, DROPEFFECT_NONE, IDropTarget,
        },
        SystemServices::MODIFIERKEYS_FLAGS,
    },
    UI::{
        Input::KeyboardAndMouse::{GetCapture, VK_F8},
        Shell::SHCreateDataObject,
        WindowsAndMessaging::*,
    },
};

#[test]
fn function_key_messages_reach_the_window_in_order() -> anyhow::Result<()> {
    let platform = Rc::new(WindowsPlatform::for_window_tests()?);
    let (down, up) = inspect_window_on(
        platform.clone(),
        WindowBounds::Windowed,
        None,
        async move |_, hwnd, _| {
            let (send, mut received) = mpsc::unbounded();
            let inner = platform.window_for_test(hwnd).unwrap();
            inner.state.callbacks.input.set(Some(Box::new(move |event| {
                if matches!(event, PlatformInput::KeyDown(_) | PlatformInput::KeyUp(_)) {
                    let _ = send.unbounded_send(event);
                }
                DispatchEventResult {
                    propagate: false,
                    default_prevented: false,
                }
            })));
            // Key down goes through the message loop's accelerator translation.
            let key = WPARAM(VK_F8.0.into());
            let down = 1 | (0x42 << 16);
            // SAFETY: Both messages target a live test HWND and carry only values.
            unsafe {
                PostMessageW(Some(hwnd), WM_KEYDOWN, key, LPARAM(down)).unwrap();
                PostMessageW(Some(hwnd), WM_KEYUP, key, LPARAM(down | (3 << 30))).unwrap();
            }
            (received.next().await, received.next().await)
        },
    )?;
    assert!(
        matches!(down, Some(PlatformInput::KeyDown(event)) if event.keystroke.key == "f8" && !event.is_held)
    );
    assert!(matches!(up, Some(PlatformInput::KeyUp(event)) if event.keystroke.key == "f8"));
    Ok(())
}

#[test]
fn client_drag_captures_until_release_and_wheels_use_screen_coordinates() -> anyhow::Result<()> {
    let (captured, released, events, scale) =
        with_custom_title_bar(|window, hwnd, _, platform| {
            let inner = platform.window_for_test(hwnd).unwrap();
            let wheel_settings = &inner.system_settings.mouse_wheel_settings;
            wheel_settings
                .wheel_scroll_lines
                .set(WheelScrollAmount::Units(3));
            wheel_settings
                .wheel_scroll_chars
                .set(WheelScrollAmount::Units(3));
            let events = Rc::new(RefCell::new(Vec::new()));
            inner.state.callbacks.input.set(Some(Box::new({
                let events = events.clone();
                move |event| {
                    events.borrow_mut().push(event);
                    DispatchEventResult {
                        propagate: false,
                        default_prevented: false,
                    }
                }
            })));
            let coords = |x: i32, y: i32| LPARAM(((x & 0xffff) | (y << 16)) as isize);
            let mut screen = POINT { x: 64, y: 80 };
            // SAFETY: The HWND belongs to this UI thread. The messages contain only
            // packed integer coordinates, button flags and signed wheel deltas.
            unsafe {
                SendMessageW(hwnd, WM_LBUTTONDOWN, Some(WPARAM(1)), Some(coords(64, 80)));
                SendMessageW(hwnd, WM_MOUSEMOVE, Some(WPARAM(1)), Some(coords(160, 120)));
                let captured = GetCapture() == hwnd;
                SendMessageW(hwnd, WM_LBUTTONUP, None, Some(coords(160, 120)));
                let released = GetCapture().is_invalid();
                ClientToScreen(hwnd, &mut screen).ok().unwrap();
                for message in [WM_MOUSEWHEEL, WM_MOUSEHWHEEL] {
                    for delta in [120i16, -120] {
                        SendMessageW(
                            hwnd,
                            message,
                            Some(WPARAM((delta as u16 as usize) << 16)),
                            Some(coords(screen.x, screen.y)),
                        );
                    }
                }
                (captured, released, events, window.scale_factor())
            }
        })?;
    assert!(captured && released);
    let mut events = events.take().into_iter();
    let start = point(px(64. / scale), px(80. / scale));
    let end = point(px(160. / scale), px(120. / scale));
    assert!(
        matches!(events.next(), Some(PlatformInput::MouseDown(e)) if e.button == MouseButton::Left && e.position == start)
    );
    assert!(
        matches!(events.next(), Some(PlatformInput::MouseMove(e)) if e.pressed_button == Some(MouseButton::Left) && e.position == end)
    );
    assert!(
        matches!(events.next(), Some(PlatformInput::MouseUp(e)) if e.button == MouseButton::Left && e.position == end)
    );
    for (horizontal, sign) in [(false, 1.), (false, -1.), (true, -1.), (true, 1.)] {
        let Some(PlatformInput::Scroll(event)) = events.next() else {
            panic!("missing wheel event")
        };
        assert_eq!(event.position, start);
        assert_eq!(event.source, ScrollSource::Pointer);
        let ScrollDelta::Lines(delta) = event.delta else {
            panic!("expected discrete wheel")
        };
        let (axis, other) = if horizontal || event.modifiers.shift {
            (delta.x, delta.y)
        } else {
            (delta.y, delta.x)
        };
        assert_eq!(other, 0.);
        assert_eq!(axis.signum(), sign);
    }
    Ok(())
}

#[test]
fn page_scroll_wheel_setting_scrolls_one_page() -> anyhow::Result<()> {
    let (up, down) = with_custom_title_bar(|_, hwnd, _, platform| {
        let inner = platform.window_for_test(hwnd).unwrap();
        let delta = Rc::new(Cell::new(None));
        inner.state.callbacks.input.set(Some(Box::new({
            let delta = delta.clone();
            move |event| {
                if let PlatformInput::Scroll(event) = event {
                    delta.set(Some(event.delta));
                }
                DispatchEventResult {
                    propagate: false,
                    default_prevented: false,
                }
            }
        })));
        inner
            .system_settings
            .mouse_wheel_settings
            .wheel_scroll_lines
            .set(WheelScrollAmount::Page);
        let notch = |steps: i16| WPARAM((steps as u16 as usize) << 16);
        // SAFETY: The messages carry no pointers and target this live HWND.
        unsafe {
            SendMessageW(hwnd, WM_MOUSEWHEEL, Some(notch(120)), Some(LPARAM(0)));
        }
        let up = delta.take();
        // SAFETY: Same as above.
        unsafe {
            SendMessageW(hwnd, WM_MOUSEWHEEL, Some(notch(-120)), Some(LPARAM(0)));
        }
        let down = delta.take();
        (up, down)
    })?;
    assert!(
        matches!(up, Some(ScrollDelta::Pages(delta)) if delta == point(0.0, 1.0)),
        "expected one page up, got {up:?}"
    );
    assert!(
        matches!(down, Some(ScrollDelta::Pages(delta)) if delta == point(0.0, -1.0)),
        "expected one page down, got {down:?}"
    );
    Ok(())
}

#[test]
fn wheel_scroll_delta_keeps_lines_and_uses_pages_for_pagescroll() {
    use crate::window::events::wheel_scroll_delta;

    assert!(matches!(
        wheel_scroll_delta(true, 1.0, WheelScrollAmount::Page),
        ScrollDelta::Pages(delta) if delta == point(1.0, 0.0)
    ));
    assert!(matches!(
        wheel_scroll_delta(true, -1.0, WheelScrollAmount::Page),
        ScrollDelta::Pages(delta) if delta == point(-1.0, 0.0)
    ));
    assert!(matches!(
        wheel_scroll_delta(false, 2.0, WheelScrollAmount::Page),
        ScrollDelta::Pages(delta) if delta == point(0.0, 2.0)
    ));
    assert!(matches!(
        wheel_scroll_delta(true, 2.0, WheelScrollAmount::Units(3)),
        ScrollDelta::Lines(delta) if delta == point(6.0, 0.0)
    ));
    assert!(matches!(
        wheel_scroll_delta(false, 2.0, WheelScrollAmount::Units(3)),
        ScrollDelta::Lines(delta) if delta == point(0.0, 6.0)
    ));
}

#[test]
fn ime_character_commits_to_the_window_input_handler() -> anyhow::Result<()> {
    let platform = Rc::new(WindowsPlatform::for_window_tests()?);
    let text = inspect_window_on(
        platform.clone(),
        WindowBounds::Windowed,
        None,
        async move |cx, hwnd, _| {
            let inner = platform.window_for_test(hwnd).unwrap();
            let (send, mut commits) = mpsc::unbounded();
            inner
                .state
                .input_handler
                .set(Some(PlatformInputHandler::new(
                    cx.clone(),
                    Box::new(Commit(send)),
                )));
            // SAFETY: DefWindowProcW turns this UTF-16 unit into WM_CHAR on the live Unicode HWND.
            unsafe {
                SendMessageW(
                    hwnd,
                    WM_IME_CHAR,
                    Some(WPARAM('é' as usize)),
                    Some(LPARAM(1)),
                );
            }
            // DefWindowProcW can post WM_CHAR rather than dispatching it inline.
            let timeout = cx
                .background_executor()
                .timer(std::time::Duration::from_secs(10));
            futures::select! {
                text = commits.next().fuse() => text,
                _ = timeout.fuse() => None,
            }
        },
    )?;
    assert_eq!(text.as_deref(), Some("é"));
    Ok(())
}

/// Drops `data_object` on a window, then drags it in and out again. Returns the effects of
/// entering, moving and dropping, and the events the window got.
fn drag_and_drop(
    data_object: impl FnOnce() -> IDataObject + 'static,
) -> anyhow::Result<([DROPEFFECT; 3], Vec<FileDropEvent>)> {
    with_custom_title_bar(|_, hwnd, _, platform| {
        let inner = platform.window_for_test(hwnd).unwrap();
        let events = Rc::new(RefCell::new(Vec::new()));
        inner.state.callbacks.input.set(Some(Box::new({
            let events = events.clone();
            move |event| {
                if let PlatformInput::FileDrop(event) = event {
                    events.borrow_mut().push(event);
                }
                DispatchEventResult {
                    propagate: false,
                    default_prevented: false,
                }
            }
        })));
        let data_object = data_object();
        let target: IDropTarget = WindowsDragDropHandler::new(inner).into();
        let keys = MODIFIERKEYS_FLAGS(0);
        let position = POINTL { x: 64, y: 80 };
        // OLE passes in the effects that the drag source allows.
        let mut effects = [DROPEFFECT_COPY | DROPEFFECT_MOVE; 3];
        // SAFETY: The data object, the target and `effects` outlive the calls, which are made on
        // the thread that owns the live test HWND.
        unsafe {
            target
                .DragEnter(&data_object, keys, position, &mut effects[0])
                .unwrap();
            target.DragOver(keys, position, &mut effects[1]).unwrap();
            target
                .Drop(&data_object, keys, position, &mut effects[2])
                .unwrap();
            target
                .DragEnter(&data_object, keys, position, &mut { DROPEFFECT_COPY })
                .unwrap();
            target.DragLeave().unwrap();
        }
        (effects, events.take())
    })
}

fn empty_data_object() -> IDataObject {
    // SAFETY: No item list is passed in. The test's thread has initialized OLE.
    unsafe { SHCreateDataObject(None, None, None::<&IDataObject>).unwrap() }
}

#[test]
fn drag_without_files_is_refused_until_it_ends() -> anyhow::Result<()> {
    let (effects, events) = drag_and_drop(empty_data_object)?;
    assert_eq!(effects, [DROPEFFECT_NONE; 3]);
    assert!(events.is_empty(), "{events:?}");
    Ok(())
}

#[test]
fn drag_with_files_is_accepted_until_it_ends() -> anyhow::Result<()> {
    let path = PathBuf::from(r"C:\Temp\file.txt");
    let (effects, events) = drag_and_drop({
        let path = path.clone();
        move || {
            let data_object = empty_data_object();
            let global = drop_files_global(&FileDragPaths::new([(path, false)])).unwrap();
            let format = FORMATETC {
                cfFormat: CF_HDROP.0,
                dwAspect: DVASPECT_CONTENT.0,
                lindex: -1,
                tymed: TYMED_HGLOBAL.0 as _,
                ..Default::default()
            };
            let medium = STGMEDIUM {
                tymed: TYMED_HGLOBAL.0 as _,
                u: STGMEDIUM_0 { hGlobal: *global },
                pUnkForRelease: std::mem::ManuallyDrop::new(None),
            };
            // SAFETY: `format` and `medium` outlive the call and describe `global`. The data
            // object owns `global` once the call succeeds, so it is forgotten here.
            unsafe { data_object.SetData(&format, &medium, true).unwrap() };
            std::mem::forget(global);
            data_object
        }
    })?;
    assert_eq!(effects, [DROPEFFECT_COPY; 3]);
    let [
        FileDropEvent::Entered { paths, .. },
        FileDropEvent::Pending { .. },
        FileDropEvent::Submit { .. },
        FileDropEvent::Entered { .. },
        FileDropEvent::Exited,
    ] = events.as_slice()
    else {
        panic!("unexpected events: {events:?}");
    };
    assert_eq!(paths.paths(), [path]);
    Ok(())
}

struct Commit(mpsc::UnboundedSender<String>);

impl InputHandler for Commit {
    fn replace_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        _: &mut App,
    ) {
        let _ = self.0.unbounded_send(text.into());
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut App,
    ) -> Option<UTF16Selection> {
        None
    }
    fn marked_text_range(&mut self, _: &mut Window, _: &mut App) -> Option<Range<usize>> {
        None
    }
    fn text_for_range(
        &mut self,
        _: Range<usize>,
        _: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut App,
    ) -> Option<String> {
        None
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        _: &str,
        _: Option<Range<usize>>,
        _: &mut Window,
        _: &mut App,
    ) {
    }
    fn unmark_text(&mut self, _: &mut Window, _: &mut App) {}
    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        _: &mut Window,
        _: &mut App,
    ) -> Option<Bounds<Pixels>> {
        None
    }
    fn character_index_for_point(
        &mut self,
        _: Point<Pixels>,
        _: &mut Window,
        _: &mut App,
    ) -> Option<usize> {
        None
    }
}
