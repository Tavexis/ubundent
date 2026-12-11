# UBUNDENT Security Policy

## Supported Versions

| Version | Supported |
|---------|-----------|
| 0.1.x   | ✅ Yes    |
| < 0.1.0 | ❌ No     |

As a pre-1.0 project, only the latest minor release receives security updates.

## Reporting a Vulnerability

**Please do NOT report security vulnerabilities through public GitHub issues.**

Instead, email us at **security@ubundent.dev** (or use GitHub Security Advisories).

Include:
- Description of the vulnerability
- Steps to reproduce
- Potential impact
- Suggested fix (if any)
- Your contact information

We will:
- Acknowledge receipt within 48 hours
- Provide initial assessment within 7 days
- Keep you informed of progress
- Credit you in the advisory (if desired)

## Security Model

### Threat Model

UBUNDENT is a **local developer tool** with the following trust boundaries:

```
┌─────────────────────────────────────────────────────────┐
│                    User's Machine                        │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐  │
│  │  UBUNDENT    │  │  Target App  │  │  Kernel/OS   │  │
│  │  (Collector) │──▶│  (Monitored) │  │  (/proc)     │  │
│  └──────┬───────┘  └──────────────┘  └──────┬───────┘  │
│         │                                    │          │
│         ▼                                    │          │
│  ┌──────────────┐                            │          │
│  │   SQLite DB  │◀───────────────────────────┘          │
│  │ (Local Only) │                                     │
│  └──────────────┘                                     │
└─────────────────────────────────────────────────────────┘
```

**Assumptions:**
- User controls the machine (no remote attackers)
- Target application is user's own code or trusted software
- Kernel/procfs is not maliciously compromised
- Database is not shared with untrusted parties

### Data Collection

**What UBUNDENT Collects:**
- Process metadata (PID, PPID, command line, start time, state)
- Resource usage snapshots (CPU, memory, FDs, threads)
- Process lifecycle events (start, exit, disappear)
- Timestamps (monotonic + wall-clock)
- Investigation metadata (name, configuration, timestamps)

**What UBUNDENT Does NOT Collect:**
- Network traffic
- File contents
- Memory contents
- Keystrokes
- Environment variables (unless in command line)
- Authentication tokens, passwords, secrets
- Any data not explicitly listed above

### Privacy Controls

| Control | Description |
|---------|-------------|
| **Argument Redaction** | Configurable regex patterns to redact sensitive CLI args |
| **No Telemetry** | Zero network communication by default |
| **Local Storage** | Database in `~/.local/share/ubundent/` (user-only perms) |
| **No Cloud** | No upload, sync, or remote APIs |
| **Retention Policy** | Auto-cleanup of old investigations (configurable) |

### Redaction Configuration

```toml
[collection]
redaction_patterns = [
    "(?i)password",
    "(?i)secret",
    "(?i)token",
    "(?i)api[_-]?key",
    "(?i)private[_-]?key",
    "-----BEGIN.*PRIVATE KEY-----",
]
```

Redaction applies to command-line arguments before storage.

## Security Requirements

### For Users

- **Keep UBUNDENT updated** — Install security releases promptly
- **Protect database** — `~/.local/share/ubundent/ubundent.db` contains process metadata
- **Review redaction rules** — Ensure sensitive args are redacted for your workflows
- **Don't run as root** — UBUNDENT works without root; avoid unnecessary privileges

### For Developers

- **Never log sensitive data** — Use `tracing` with `sensitive` field attributes
- **Validate all inputs** — CLI args, config, database content
- **Use safe process APIs** — `std::process::Command`, no shell interpolation
- **Handle untrusted DB content** — Validate on read, not just write
- **Minimize unsafe code** — Document every `unsafe` block

## Vulnerability Classes

### High Priority

| Class | Example | Mitigation |
|-------|---------|------------|
| Command Injection | User input passed to shell | Never use shell; `Command::new()` only |
| Path Traversal | Config path escapes sandbox | Validate paths; use `std::path` APIs |
| SQL Injection | User input in queries | Prepared statements only; no string concat |
| Privilege Escalation | Collector requires root | Design for non-root operation |

### Medium Priority

| Class | Example | Mitigation |
|-------|---------|------------|
| Info Disclosure | Secrets in command line | Redaction patterns; config validation |
| DoS via Resource Exhaustion | Unbounded event collection | Configurable limits; backpressure |
| Database Corruption | Malformed DB crashes app | Integrity checks; graceful degradation |

### Low Priority

| Class | Example | Mitigation |
|-------|---------|------------|
| Timing Attacks | Event timing reveals info | Not applicable (local tool) |
| Side Channels | Cache timing in analysis | Not applicable (no secrets processed) |

## Dependency Security

- **Cargo.lock committed** — Reproducible builds
- **Automated auditing** — `cargo-audit` in CI (weekly + on PR)
- **Dependency policy** — `cargo-deny` checks licenses, maintenance, duplicates
- **Minimal deps** — Each dependency justified in `Cargo.toml`
- **Pinned GitHub Actions** — Immutable SHAs for third-party actions

## Secure Development Practices

### Code Review Checklist

- [ ] No `unwrap()`/`expect()` on external input
- [ ] No shell command construction with user input
- [ ] All SQL uses prepared statements
- [ ] Paths validated with `canonicalize()` or similar
- [ ] No logging of command lines without redaction
- [ ] Unsafe blocks documented and minimal
- [ ] Error messages don't leak sensitive info

### Testing Security

- Fuzz parsing code (CLI args, config, DB content)
- Test with malicious procfs entries (simulated)
- Test database corruption handling
- Test resource limit enforcement

## Incident Response

If a vulnerability is discovered:

1. **Confirm** — Reproduce and assess impact
2. **Contain** — Disable affected feature if needed
3. **Fix** — Develop and test patch
4. **Release** — Patch release within 7 days for high/critical
5. **Disclose** — Security advisory with CVE (if applicable)
6. **Postmortem** — Document root cause and prevention

## Security Contacts

- **Security Email**: security@ubundent.dev
- **GPG Key**: Available on request
- **Response Time**: 48 hours acknowledgment, 7 days assessment

## Hall of Fame

We recognize responsible disclosure:

| Researcher | Vulnerability | Date |
|------------|---------------|------|
| *(none yet)* | | |

---

*This policy is reviewed quarterly. Last updated: 2026-12-11*