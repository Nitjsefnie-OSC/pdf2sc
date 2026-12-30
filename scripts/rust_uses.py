"""Which file of our Rust crates uses what of which other file, as far as that can be told without the compiler: for scripts/ahead.py.

One use is one item of another file, however often it is written: a function, a type, a constant, a method. It is found in
`use` lines, in paths (`super::x::y`, `crate::x::y`, `x::y`) and in calls of a method (`.y(`). A name that a list of modules
hands on (`pub use x::y;` in mod.rs) counts for the file where the item stands, not for the list.
Comments, texts and what stands under `#[cfg(test)]` are no use.

Not seen: a field of a type, the type of a value that is never named, a method that two files have or that the standard library
has too, and what a macro makes. Original code."""
import re

CRATES = ("*/Cargo.toml", "plugin/*/Cargo.toml", "reader/*/Cargo.toml", "slices/*/Cargo.toml")
# Comments, raw texts, texts, single letters; `'a` of a lifetime is none.
NO_CODE = re.compile(r"""//[^\n]*|/\*.*?\*/|\bb?r(#*)".*?"\1|"(?:\\.|[^"\\])*"|'(?:\\[^\n]+?|[^\\'\n])'""", re.S)
TEST = re.compile(r"#\[(?:cfg\((?:all\()?test\b[^\]]*|test)\]")
USE = re.compile(r"\buse\s+([^;]+);")
MOD = re.compile(r"\bmod\s+(\w+)\s*;")
DEFINED = re.compile(r"\b(?:fn|struct|enum|union|trait|type|const|static|macro_rules!)\s+(?:mut\s+)?(\w+)")
PATH = re.compile(r"(?<![\w:.$])\w+(?:\s*::\s*\w+)+")
CALL = re.compile(r"\.\s*(\w+)\s*(?:::\s*<[^;{}()]*>\s*)?\(")
METHOD = re.compile(r"\bfn\s+(\w+)\s*(?:<[^({]*>)?\s*\(\s*(?:&\s*)?(?:'\w+\s+)?(?:mut\s+)?self\b")
# Methods that the standard library has too: `.max(` does not say that it is ours.
STANDARD = set("""all any as_ref as_str chain clone cmp contains count entry eq extend filter find first fmt from get insert into
is_empty iter join keys last len lines map max min name next none open parse partial_cmp pop position push read remove rev round
set split sum take trim values write zip""".split())


def blank(found):
    return re.sub(r"[^\n]", " ", found[0])


def code_of(text):
    """The text without comments, texts and tests, each line where it was."""
    text = NO_CODE.sub(blank, text)
    while found := TEST.search(text):
        end, deep = found.end(), 0
        while end < len(text) and not (text[end] == ";" and deep == 0):
            deep += (text[end] in "([{") - (text[end] in ")]}")
            if text[end] == "}" and deep == 0:
                break
            end += 1
        text = text[: found.start()] + re.sub(r"[^\n]", " ", text[found.start() : end + 1]) + text[end + 1 :]
    return text


def leaves(tree):
    """`a::{b, c::{self, d as e}}` as [(path, the name that it gets here)]."""
    head, brace, rest = tree.partition("{")
    if not brace:
        path, _, other = " ".join(tree.split()).partition(" as ")
        parts = [part.strip() for part in path.split("::") if part.strip()]
        return [(parts, other or parts[-1])] if parts else []
    before = [part.strip() for part in head.split("::") if part.strip()]
    out, piece, deep = [], "", 0
    for letter in rest[: rest.rindex("}")] + ",":
        deep += (letter == "{") - (letter == "}")
        if letter != "," or deep:
            piece += letter
            continue
        for path, name in leaves(piece):
            if path == ["self"]:
                path, name = [], before[-1] if name == "self" else name
            out.append((before + path, name))
        piece = ""
    return out


def on_top(code):
    """The code outside of all braces: there a module names what it has."""
    out, deep = [], 0
    for letter in code:
        deep -= letter == "}"
        out.append(" " if deep else letter)
        deep += letter == "{"
    return "".join(out)


class Module:
    def __init__(self, path, crate, up, text):
        self.path, self.crate, self.up = path, crate, up
        self.root = up.root if up else self
        self.code = code_of(text)
        self.rest = USE.sub(blank, self.code)
        self.children, self.names, self.globs, self.use_lines = {}, {}, [], []
        for found in USE.finditer(self.code):
            for parts, name in leaves(found[1]):
                self.use_lines.append((parts, name, found.start()))
                if name == "*":
                    self.globs.append(parts[:-1])
                else:
                    self.names.setdefault(name, []).append(parts)
        self.defined = set(DEFINED.findall(on_top(self.code)))
        self.methods = set(METHOD.findall(self.code))
        self.calls = {call[1]: call.start() for call in reversed(list(CALL.finditer(self.rest)))}

    def has(self, name):
        return name in self.children or name in self.names or name in self.defined


class Rust:
    """All crates of a folder. `files`: each module that is no test, by its path."""

    def __init__(self, folder):
        self.files, self.roots, self.reach, self.owners = {}, {}, {}, {}
        for manifest in sorted({found for pattern in CRATES for found in folder.glob(pattern)}):
            text, start = manifest.read_text(encoding="utf-8"), manifest.parent / "src/lib.rs"
            name = re.search(r'^name = "([^"]+)"', text, re.M)
            if name and start.is_file():
                crate = name[1].replace("-", "_")
                others = re.findall(r"^([\w-]+)(?:\.workspace)? *=", text, re.M)
                self.reach[crate] = {crate} | {other.replace("-", "_") for other in others}
                self.roots[crate] = self.load(folder, start, crate, None)
        for module in self.files.values():
            for name in module.methods:
                self.owners.setdefault(name, []).append(module)

    def load(self, folder, file, crate, up):
        module = Module(file.relative_to(folder).as_posix(), crate, up, file.read_text(encoding="utf-8"))
        self.files[module.path] = module
        inside = file.parent if file.name in ("lib.rs", "mod.rs") else file.with_suffix("")
        for name in MOD.findall(module.code):
            for child in (inside / f"{name}.rs", inside / name / "mod.rs"):
                if child.is_file():
                    module.children[name] = self.load(folder, child, crate, module)
        return module

    def resolve(self, module, parts, item=True, seen=()):
        """(the module, the item in it, or None for the module itself); None for what is not ours.
        `item`: take the item, not the module, where the last name is both."""
        if (module, parts) in seen:
            return None
        seen, here, rest = (*seen, (module, parts)), module, list(parts)
        while rest and rest[0] in ("crate", "self", "super"):
            word = rest.pop(0)
            here = here.root if word == "crate" else here.up if word == "super" else here
            if here is None:
                return None
        if len(rest) == len(parts) and not here.has(rest[0]):
            if rest[0] in self.roots:
                here = self.roots[rest.pop(0)]
            elif not here.globs:
                return None
        while rest:
            name, last = rest[0], len(rest) == 1
            as_item = name in here.names or name in here.defined
            if name in here.children and not (last and item and as_item):
                here = here.children[rest.pop(0)]
            elif name in here.defined:  # before the names: `macro_rules! x` is followed by `pub(crate) use x;`
                return here, name
            elif name in here.names:
                found = []
                for path in here.names[name]:
                    # `use serde::X;` or `use other::{self}`: the first name is a crate
                    start = self.roots.get(path[0]) if path[0] == name and name not in here.children else here
                    if start:
                        path = path if start is here else ["crate", *path[1:]]
                        found.append(self.resolve(start, [*path, *rest[1:]], item, seen))
                return max(filter(None, found), key=lambda f: f[1] == rest[-1], default=None)
            elif not here.globs:
                return here, name
            else:
                found = [self.resolve(here, [*glob, *rest], item, seen) for glob in here.globs]
                found = [f for f in found if f and (f[1] is None or f[1] in f[0].defined)]
                return found[0] if found else None if here is module else (here, name)
        return here, None

    def uses_of(self, module):
        """{(the other file, the item): the first line that uses it}"""
        found = {}

        def add(target, at):
            if target and target[1] and target[0] is not module:
                key, line = (target[0].path, target[1]), module.code.count("\n", 0, at) + 1
                found[key] = min(line, found.get(key, line))

        for parts, name, at in module.use_lines:
            # A name can be a module and a function: `use super::read;` uses the function when `read` stands there without `::`.
            bare = name == "*" or re.search(rf"\b{name}\b(?!\s*::)", module.rest) is not None
            target = self.resolve(module, parts[:-1] if name == "*" else parts, bare)
            add((target[0], "*") if target and name == "*" else target, at)
        for path in PATH.finditer(module.rest):
            add(self.resolve(module, re.split(r"\s*::\s*", path[0])), path.start())
        for name, at in module.calls.items():
            owners = self.owners_of(module, name)
            if len(owners) == 1:
                add((owners[0], f".{name}()"), at)
        return found

    def owners_of(self, module, name):
        """The files that have a method of this name, among those that this file can reach."""
        if name in STANDARD or name in module.methods:
            return []
        return [owner for owner in self.owners.get(name, []) if owner.crate in self.reach[module.crate]]

    def unclear(self, module):
        """The methods that the file calls and that several files have: {name: those files}"""
        owners = {name: self.owners_of(module, name) for name in module.calls}
        return {name: [owner.path for owner in found] for name, found in owners.items() if len(found) > 1}
