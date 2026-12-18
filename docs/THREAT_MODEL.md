# Threat Model

## Assets

User source files, unsaved buffer contents, local configuration, recovery data,
and prompts/context sent to a local model are sensitive. Loss or disclosure of
these assets is a primary risk.

## Trust boundaries

- Project files and configuration are untrusted input.
- Model output is untrusted text and must never be executed or auto-applied.
- A model server is a local service but is not assumed to be safe or well-formed.
- Optional language servers and git are child processes, not part of the trusted
  editor core.
- The network boundary is loopback-only by default; any future opt-in to a
  non-loopback server requires a persistent warning.

## Mitigations implemented through Phase 12

Bound parsers and protocol sizes; use timeouts; normalize project paths; save
atomically; preview AI context; require diff approval; never invoke a shell;
keep logging free of file contents and prompts by default; and provide a safe
mode that disables optional integrations.

Panic reports are written to the state directory and contain version, OS,
location, panic payload, and backtrace only, not buffer/file contents. The
logging and AI-history paths remain local. Child processes use fixed argument
arrays; shell execution is not available. Network access remains
loopback-only unless explicitly enabled, and JSON/config/gitignore parsers
are bounded or mutation-tested.
