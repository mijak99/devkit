# 0019. Mermaid diagrams drawn in the browser with vendored mermaid.js
Status: Accepted
Date: 2026-11-14
Specs: WEB-013

## Context
Design documents and ADRs hold ```` ```mermaid ```` blocks, which item pages show as code. Drawing them needs a Mermaid renderer inside the binary, with no CDN (ADR 0015), under the page's `script-src 'self'` policy, and a diagram from a committed file must not be able to run script or fetch anything. Markdown is rendered on the server (ADR 0018), so rendering diagrams there too would be the consistent choice if a good renderer existed.

## Decision
The page draws diagrams with mermaid.js 11.17.2, vendored as `crates/devkit-web/src/ui/mermaid.min.js` and served from `/mermaid.js`. The script loads only on a page that has a diagram. It runs with `securityLevel: "strict"` and without HTML labels, and each diagram's SVG is shown as an `<img>`, in a light and a dark rendering picked by `prefers-color-scheme`. An SVG shown as an image runs no script and loads no resources, whatever mermaid lets through.

## Alternatives
- Rendering SVG on the server with `mermaid-rs-renderer`: keeps all rendering in Rust as ADR 0018 does, but the crate is in early development and its output does not match Mermaid's yet, it adds about 37 crates, and it writes a font cache to the user's home directory.
- mermaid.js 12.x: the newest major, but 5.5 MB against 3.5 MB, for diagram types the repository does not use.
- Inserting mermaid's SVG into the page: diagrams could follow the page's CSS variables, but the strict security level and its sanitizer would be the only guard against a crafted diagram.

## Consequences
- The binary grows by about 3.5 MB; a page without a diagram does not load it.
- Diagrams look as they do on GitHub, for every diagram type mermaid supports.
- The vendored file is updated by hand: download the package from npm, check its integrity hash, replace the file and the version named in `web.md`.
- Text in a diagram cannot be selected or linked, since it is an image.
