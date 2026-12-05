# Third-party notices

Softfern Core is MIT licensed. The complete license for the project is in
[LICENSE](LICENSE).

## Hugeicons free icons

The `softfern-icons` crate redistributes a curated subset of the Hugeicons free
icon set (Stroke Rounded). The artwork is bundled as SVG files under
`crates/softfern-icons/assets/icons/`.

- Upstream project: <https://github.com/hugeicons/hugeicons>
- Pinned revision: `d6da3bbb86dab22c2a6659430cce2782f699a115`
- License: MIT
- Bundled notice: `crates/softfern-icons/assets/HUGEICONS-LICENSE.md`

Hugeicons Pro icons are a separate commercial product. They are not included in
this repository and must not be added to the `softfern-icons` crate.

The upstream MIT notice is reproduced below:

```text
MIT License

Copyright (c) 2025 Hugeicons

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Rust dependencies

Runtime dependencies such as Iced, Serde, `directories`, `thiserror`, `tracing`,
and TOML are resolved by Cargo and are not vendored in this repository. Their
license terms are available from their respective crates and are recorded in the
Cargo dependency graph. Applications that redistribute a compiled binary should
review the notices of the dependencies they include.
