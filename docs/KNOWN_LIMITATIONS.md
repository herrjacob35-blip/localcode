# Known Limitations

This repository is early development. It can show a blank native window on
Linux/X11 and Windows, but it does not yet provide rendered UI, editing,
file/project operations, syntax highlighting, a network client, or an AI
assistant. No release binary is available.

Planned limitations for the first release include no macOS support, no terminal,
limited original-font Unicode coverage, and no complex text shaping or
right-to-left layout. The current X11 backend delivers raw keycodes rather than
layout-translated text and supports clipboard payloads only up to 16 KiB.
Windows has only been cross-compiled in this environment, not runtime-tested.
These limitations will be revised as implementation progresses; planned
behavior must not be mistaken for shipped functionality.
