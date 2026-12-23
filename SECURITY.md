# Security policy

Snipdraft handles screen content and stores screenshots locally. Its privacy requirement is binding: no upload, telemetry, account, or network runtime behavior.

## Reporting

Do not publish exploit details, credentials, or personal screenshots in a public issue. Open a minimal public issue asking for a private reporting channel, or contact the repository owner through GitHub without including sensitive data. Include the affected version or commit, platform/session type, reproduction steps, and the security impact once a private channel is available.

## Scope

Relevant reports include unintended network access, path traversal or overwrite in screenshot storage, unsafe subprocess invocation, OCR data leakage, clipboard exposure beyond the requested text/image, and desktop shortcut or permission issues. Snipdraft does not provide a security sandbox around the user's desktop; local screenshots remain readable by the user's account until deleted.
