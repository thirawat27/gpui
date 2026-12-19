gpui: `path_for_auxiliary_executable` now resolves helper filenames beside
the running executable on Windows, Linux and FreeBSD. Windows adds `.exe`
if omitted. The returned path need not exist.
