gpui: Animations with a duration of zero no longer panic in debug builds or
pass `NaN` to the animator in release builds. A oneshot animation renders its
end state right away, and a repeating one stays at its start state.
