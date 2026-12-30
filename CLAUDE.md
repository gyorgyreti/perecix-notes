# Perecix contributor and release guidance

The shared maintainer workflow is `../perecix-internal/kozos/ai-kiadasi-folyamat.md`. Read it before maintainer development or release work, together with the product-specific instructions. Use the Perecix Deploy MCP for authorized releases. If the private guide is unavailable, follow the public contribution documentation for ordinary development and do not initiate a Perecix release.

## Finding the shared guide on a fresh checkout

- Private maintainer repository: [perecix-internal](https://github.com/gyorgyreti/perecix-internal.git).
- Canonical [shared guide on main](https://github.com/gyorgyreti/perecix-internal/blob/main/kozos/ai-kiadasi-folyamat.md).
- If the sibling checkout is missing, an authorized maintainer can read the exact guide using authenticated GitHub access. If a local checkout is needed, clone the private repository into the parent workspace as `perecix-internal` (from that parent: `git clone https://github.com/gyorgyreti/perecix-internal.git perecix-internal`), only with the owner's permission and existing authorized access. Never overwrite an existing folder or unknown checkout, disclose credentials, or bypass a missing permission. If the private guide cannot be obtained, stop maintainer release work; public contribution remains possible.
