# Third-party notices

Code and data in this repository that came from other projects, with their licenses. Dependencies that Cargo fetches are not listed here; they carry their own notices.

An entry names what was taken, the files it is in, the source with its commit, the copyright holders and the full license text. Add it in the same commit as the material. See [Sources](engineering-standards.md#sources).

## zscript_parser

Bloodstone's parser builds on [zscript_parser](https://github.com/UZDoom/zscript_parser) by **Jessica Russell (Gutawer)**, commit `d3b41b8f34907ef645183a6ffceee260667eabd1`. Files that contain adapted code, however much it changed:

| File | Adapted from | What |
|---|---|---|
| [token.rs](../src/parse/token.rs) | [its tokenizer.rs](https://github.com/UZDoom/zscript_parser/blob/d3b41b8f34907ef645183a6ffceee260667eabd1/src/tokenizer.rs) | The tables of keywords and signs |
| [tokenize.rs](../src/parse/tokenize.rs) | [its tokenizer.rs](https://github.com/UZDoom/zscript_parser/blob/d3b41b8f34907ef645183a6ffceee260667eabd1/src/tokenizer.rs) | The structure of the tokenizer and its rules for numbers |

License: MIT.

Copyright 2022 Jessica Russell

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

## Redlink

The rules, documents and repository tools (`xtask`, the version-loc-diff script) were adapted from [Redlink](https://github.com/RedlinkRider/Redlink), which has the same owner and license.
