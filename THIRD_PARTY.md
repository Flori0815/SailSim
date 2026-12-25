# Fremdcode

`crates/sim-core/src/hull/mod.rs`, `foil/mod.rs` und `aero/orc.rs` sind
Übertragungen der Formeln aus Python-VPP nach Rust
(https://github.com/marinlauber/Python-VPP, Commit
`9b9fe8f3f63d902a1df207691109e42932d0a9bb`). Dessen Lizenz:

```
MIT License

Copyright (c) 2020 Marin Lauber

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

Die ORC-Tabellen aus demselben Repo sind hier **nicht** enthalten, weil die
Rechte an den ORC-Daten unklar sind. `scripts/fetch_orc.sh` lädt sie lokal.
