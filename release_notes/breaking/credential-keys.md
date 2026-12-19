gpui: Windows and Linux now use caller-supplied credential keys without
adding a Zed namespace. [Update credential lookups](#migration) before
shipping an upgrade.

## Update credential lookups

Use the same stable, application-specific key (for example,
`com.example.myapp:github.com`) for `App::write_credentials`,
`App::read_credentials` and `App::delete_credentials`. The key may be
visible in the system credential manager, so don't include secrets in it.

On Windows and Linux, passing the same URL as before no longer finds
existing entries. GPUI leaves those entries untouched. Migrate entries
your application owns or prompt users to sign in again. Storage on macOS
and iOS is unchanged.
