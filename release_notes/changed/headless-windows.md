gpui_platform: Apps started with `headless()` can now open windows on Windows
and macOS as well as Linux. These windows show nothing, but lay out, shape text
with the system's text engine and run frames. Previously, opening one failed on
Windows and tried to open a real window on macOS. A Windows app that asked for real
windows but can't show them, such as one started over SSH, still gets an error.
To open headless windows instead, call `App::request_windowing` with
`WindowingRequest::Headless`.
