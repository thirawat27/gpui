#!/usr/bin/env bash
set -euo pipefail

case "${1:-}" in
    x11) export GPUI_TEST_COMPOSITOR=X11 ;;
    wayland) export GPUI_TEST_COMPOSITOR=Wayland ;;
    *) echo "Usage: $0 x11|wayland" >&2; exit 2 ;;
esac

platform=(--locked -p gpui_platform --no-default-features --features "$1")
backend=(--locked -p gpui_platform_linux --no-default-features --features "$1" --lib)
cargo test "${platform[@]}" --test native --test lifecycle --no-run
cargo test "${backend[@]}" --no-run

run_tests() {
    cargo test "${platform[@]}" --test native --test lifecycle
    cargo test "${backend[@]}" isolated_display_input_and_clipboard -- --ignored
}

unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET
export LIBGL_ALWAYS_SOFTWARE=1
export XDG_RUNTIME_DIR
XDG_RUNTIME_DIR="$(mktemp -d)"
compositor_pid=''
wm_pid=''
cleanup() {
    local status=$?
    if [[ -n "$wm_pid" ]]; then
        kill "$wm_pid" 2>/dev/null || true
        wait "$wm_pid" 2>/dev/null || true
    fi
    if [[ -n "$compositor_pid" ]]; then
        if (( status != 0 )) && [[ -f "$XDG_RUNTIME_DIR/sway.log" ]]; then
            cat "$XDG_RUNTIME_DIR/sway.log" >&2
        fi
        kill "$compositor_pid" 2>/dev/null || true
        wait "$compositor_pid" 2>/dev/null || true
    fi
    rm -rf "$XDG_RUNTIME_DIR"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
trap 'exit 129' HUP

if [[ "$1" == x11 ]]; then
    # Keep the compose test's keymap when the last client disconnects.
    coproc { exec Xvfb -displayfd 1 -screen 0 1024x768x24 -nolisten tcp -noreset; }
    compositor_pid=$COPROC_PID
    read -r -t 15 display <&"${COPROC[0]}"
    export DISPLAY=":$display"
    export GPUI_TEST_ISOLATED_DISPLAY="$DISPLAY"
    # Give dead_acute a stable keycode before GPUI loads the XKB keymap.
    setxkbmap -layout us -variant intl
    # Keep exercising unmanaged X11 before testing EWMH requests.
    unset GPUI_TEST_WINDOW_MANAGER
    run_tests
    # Openbox runs its startup command after it takes over the display.
    openbox --sm-disable --startup "touch '$XDG_RUNTIME_DIR/openbox-ready'" &
    wm_pid=$!
    for _ in {1..100}; do
        if [[ -f "$XDG_RUNTIME_DIR/openbox-ready" ]]; then
            cargo test "${platform[@]}" --test native -- --ignored
            exit
        fi
        kill -0 "$wm_pid" || break
        sleep 0.1
    done
    echo 'Openbox did not register with Xvfb.' >&2
    exit 1
fi

# GPUI needs a wl_seat even without input; Sway provides one under its headless backend.
# Let the test windows request their own sizes instead of tiling them.
printf 'xwayland disable\noutput HEADLESS-1 resolution 1024x768\nfor_window [app_id="^gpui-native-test$"] floating enable\n' > "$XDG_RUNTIME_DIR/sway.conf"
WLR_BACKENDS=headless WLR_HEADLESS_OUTPUTS=1 WLR_RENDERER=pixman \
    sway -c "$XDG_RUNTIME_DIR/sway.conf" > "$XDG_RUNTIME_DIR/sway.log" 2>&1 &
compositor_pid=$!
for attempt in {1..100}; do
    for socket in "$XDG_RUNTIME_DIR"/wayland-*; do
        if [[ -S "$socket" ]]; then
            export WAYLAND_DISPLAY="${socket##*/}"
            export GPUI_TEST_ISOLATED_DISPLAY="$WAYLAND_DISPLAY"
            export GPUI_TEST_WINDOW_MANAGER=1
            run_tests
            exit
        fi
    done
    kill -0 "$compositor_pid" || break
    sleep 0.1
done
echo 'Sway did not create a Wayland socket.' >&2
exit 1
