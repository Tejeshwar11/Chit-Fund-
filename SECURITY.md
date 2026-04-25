# Security Policy

## Supported Versions

| Version | Supported |
|---|---|
| 1.x | ✅ |
| < 1.0 | ❌ |

## Reporting a Vulnerability

**Do NOT open a public GitHub issue for security vulnerabilities.**

Please report security issues to: **security@chitchain.xyz**

Include:
1. Description of the vulnerability
2. Steps to reproduce
3. Potential impact
4. Suggested fix (optional)

We aim to respond within **48 hours** and resolve critical issues within **7 days**.

## Bug Bounty

| Severity | Reward |
|---|---|
| Critical (fund drain, exploit) | Up to $50,000 |
| High (partial exploit, privilege escalation) | Up to $10,000 |
| Medium (DoS, data corruption) | Up to $2,500 |
| Low (informational) | Up to $500 |

## Security Architecture

- Smart contract upgrades require **3-of-5 multisig** timelock
- Emergency pause capability for governance
- Collateral system prevents member defaults from draining pool
- All funds held in PDAs, never in EOAs
- VRF randomness is verifiable on-chain

## Known Limitations

- Pool organizer can delay `start_pool` indefinitely (mitigated by timeout in V2)
- VRF oracle downtime can delay winner selection (fallback planned for V2)
- Maximum 100 members per pool (Solana account size constraint)
