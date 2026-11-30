# Host access and native effects

**Implemented:** `audiacore-host` (contracts) and `audiacore-host-native` (standard OS implementation). [Contracts](../../../crates/audiacore-host/src/lib.rs) · [native adapter](../../../crates/audiacore-host-native/src/lib.rs)

`FileHost` exposes optional reads, whole-regular-file writes and removal. `FileReadAuthority` and `FileWriteAuthority` independently define an explicit authorised root.

`ProcessHost` / `ProcessChild` describe process launch/ownership. `ProcessAuthority` is an executable-path allow-list; `ProcessRequest` carries program, arguments, environment and stdio policy.

The standard native adapter uses `cap-std` for capability-oriented filesystem access and native process operations.

**Important:** a file authority permits an effect, but does not prove ownership of a pre-existing file. Process launch authority is **not** a sandbox for the launched child.

Applications can supply another implementation of the narrow host traits without changing consuming capabilities.

## Native effect guarantees

File requests use ordinary Rust paths, either relative to the authorised root
or absolute beneath it. Parent-directory components are rejected rather than
lexically collapsed (including paths through symlinks). Root/prefix components
inside relative requests and targets without a file name are rejected. The
root is an explicit trusted path, not a pinned directory identity. Actual
filesystem containment remains with cap-std; path syntax validation alone
is not a security boundary.

The native adapter creates Unix staging files with mode at most 0600 (subject to
umask) and preserves existing ordinary rwx mode bits on regular-file replacement.
It does not copy ownership, set-ID bits, extended attributes, ACLs, or other inode
metadata. Windows file creation inherits platform/directory security; ACL preservation
and private-file creation are not promised. Use trusted directories and applications
must not assume a generic file authority is a sandbox or an ACL policy. Rename commits
the replacement before Unix parent-directory synchronization; a synchronization error
can therefore mean content was replaced but durability was not confirmed.

Waiting on a native process uses std Child::wait and closes stdin still owned by the
child wrapper. A pipe transferred via take_stdin is caller-owned and must be closed by
the caller. Drain potentially large piped stdout and stderr concurrently; waiting is
not a communication or process-tree supervision API.

The native adapter rejects non-regular targets. Reads may follow a contained
symlink to a regular file; dangling links are errors, and write/remove reject
symlink leaves. Check target metadata and opened handle type; Unix opens use
cap-fs-ext nonblocking mode to avoid FIFO open hangs if a target is replaced.
This does not make regular-file I/O nonblocking, prevent all device-open
effects, or eliminate all directory/target races. Use trusted directories.
Temporary files use short independent names in the destination directory,
exclusive creation and collision retry; valid long destination leaf names do
not inflate staging names.

Process request Debug omits argument contents and environment values, while
retaining argument count, paths, and environment key names. Those metadata
fields must not contain secrets. This does not hide command-line arguments
from operating-system inspection or from explicit argument access.
