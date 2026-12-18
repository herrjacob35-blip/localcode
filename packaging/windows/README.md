# Windows packaging

The release workflow produces a standalone x86-64 executable and SHA-256
checksum; it does not create an MSI or signed installer. Test on Windows
before distribution, since this environment only cross-compiles the Windows
target.

Runtime checks: native window creation, text editing, file save, clipboard,
DPI resize, close/recovery, and loopback-only local-model connection.
