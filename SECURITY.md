# Security policy

## Reporting a vulnerability

Please do not report exploitable vulnerabilities in public issues. Use GitHub's
private vulnerability reporting feature for this repository. Include affected
versions, reproduction details, and potential impact. Do not include real user
files, secrets, or model prompts.

The project is in early development and has no supported release yet. We will
acknowledge reports and coordinate a fix and disclosure through the private
report.

## Security principles

The editor is intended to keep files and model traffic on-device, use bounded
parsers and network operations, and treat project data and AI output as
untrusted. See `docs/THREAT_MODEL.md`; the planned controls are not all
implemented in the current scaffold.
