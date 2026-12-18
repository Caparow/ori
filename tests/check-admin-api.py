"""Exercise the packaged admin API with two independent project databases."""
from base64 import b64encode
from contextlib import ExitStack, closing
from hashlib import sha256
import http.client
import json
import os
from pathlib import Path
import re
import runpy
import sqlite3
import subprocess
import sys
import tempfile
import time
from urllib.error import HTTPError
from urllib.parse import urlencode
from urllib.request import Request, urlopen

start = runpy.run_path(str(Path(__file__).parent / "support/daemon.py"))["start_daemon"]
ADMIN = Path(__file__).resolve().parents[1] / "src/admin"
# Plan 3.5: /admin/portal.css concatenates these files in this order.
CSS_ORDER = ("tokens", "base", "shell", "tree", "project", "needs", "workspace", "decision", "timeline", "dialog",
             "forms", "files", "search")
MODULES = ("app", "api", "dom", "tree", "project", "decision", "needs", "workspace", "timeline", "task", "forms",
           "files", "search")
# Plan 3.3 import graph; vocabulary is the daemon's /admin/vocabulary.js.
IMPORTS = {
    "app": {"api", "dom", "project", "needs", "workspace", "decision", "timeline", "task", "forms", "files", "search",
            "vocabulary"},
    "project": {"dom", "tree", "timeline", "decision", "files"},
    "needs": {"dom", "decision", "timeline"},
    "task": {"dom", "decision", "timeline", "files"},
    "workspace": {"dom", "tree"},
    **{name: {"dom"} for name in ("decision", "timeline", "files", "forms", "search", "tree")},
    "api": set(),
    "dom": set(),
}
RETIRED = ("/admin.js", "/admin-tree.js", "/admin-details.js", "/admin-workspace.js", "/admin.css",
           "/admin-workspace.css", "/project", "/artifact", "/record", "/item")
SEMANTIC_FIX = "Restart the daemon with `ori serve --search-vectors usearch`."
# Tree rows and their markers keep their box width: no horizontal margin or border on them.
TREE_BOXES = re.compile(r"\.(row|gut|flowdot|cell|indent|guide|rowmain|disc|need|chip)\b|\[role=treeitem\]")
WIDTH_PROPERTIES = re.compile(r"(^|;)\s*(margin|margin-(left|right|inline(-start|-end)?)|border|border-width|"
                              r"border-(left|right|inline(-start|-end)?))\s*:")
COLOUR = re.compile(r"#[0-9a-fA-F]{3,8}\b|\b(rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\(")
# CSS Color Module Level 4 named colours; transparent and currentcolor are allowed.
NAMED_COLOURS = frozenset("""aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond blue
blueviolet brown burlywood cadetblue chartreuse chocolate coral cornflowerblue cornsilk crimson cyan darkblue darkcyan
darkgoldenrod darkgray darkgreen darkgrey darkkhaki darkmagenta darkolivegreen darkorange darkorchid darkred darksalmon
darkseagreen darkslateblue darkslategray darkslategrey darkturquoise darkviolet deeppink deepskyblue dimgray dimgrey
dodgerblue firebrick floralwhite forestgreen fuchsia gainsboro ghostwhite gold goldenrod gray green greenyellow grey
honeydew hotpink indianred indigo ivory khaki lavender lavenderblush lawngreen lemonchiffon lightblue lightcoral
lightcyan lightgoldenrodyellow lightgray lightgreen lightgrey lightpink lightsalmon lightseagreen lightskyblue
lightslategray lightslategrey lightsteelblue lightyellow lime limegreen linen magenta maroon mediumaquamarine
mediumblue mediumorchid mediumpurple mediumseagreen mediumslateblue mediumspringgreen mediumturquoise
mediumvioletred midnightblue mintcream mistyrose moccasin navajowhite navy oldlace olive olivedrab orange orangered
orchid palegoldenrod palegreen paleturquoise palevioletred papayawhip peachpuff peru pink plum powderblue purple
rebeccapurple red rosybrown royalblue saddlebrown salmon sandybrown seagreen seashell sienna silver skyblue slateblue
slategray slategrey snow springgreen steelblue tan teal thistle tomato turquoise violet wheat white whitesmoke yellow
yellowgreen""".split())
WORD = re.compile(r"(?<![\w-])[a-zA-Z]+(?![\w-])")
REDUCED_MOTION = "@media(prefers-reduced-motion:reduce)"
# Plan 3.2 homes for shared and module-owned classes and ids.
HOMES = {
    **{name: "base" for name in (".btn", ".link-btn", ".icon-btn", ".close-x", ".page-head", ".panel", ".calm", ".seg",
                                 ".cols", ".rail", ".rail-sec", ".chip", ".need", ".tag", ".sev", ".who", ".actor", ".fstate",
                                 ".meter", ".qrow", ".path", ".refusal", ".readerr", ".menu", ".tabs", ".zone",
                                 ".count-you", ".count-neutral", ".tabcount", ".kbd", ".kbd-hint", ".id", ".muted", ".faint",
                                 ".sr", ".chip-fit", ".ico", ".md-prose", ".skel", ".budget-due", ".input-wrap",
                                 ".input-clear", ".ctrl-select", ".ctrl-input", ".filter-chip")},
    **{name: "base" for name in (".tree", ".tree-tools", ".tree-cols", ".more-row", ".empty-tree", ".mark",
                                 ".hint", ".panel-head", ".ctx")},
    ".search-input-wrap": "search",
    ".toast": "shell",
    ".toast-close": "shell",
    **{name: "dialog" for name in ("#modal", ".task-work", ".dlg-frame", ".dlg-head", ".dlg-title", ".dlg-sub", ".dlg-body",
                                   ".dlg-foot")},
}
ANCHOR = re.compile(r"[.#][\w-]+")
PRIMITIVE = re.compile(r"^\s*((\w+|S)\s*:\s*)?(S|-?\d[\d_.e]*|true|false|null)\s*$")
STRING = re.compile(r'"(?:[^"\\]|\\.)*"|\'(?:[^\'\\]|\\.)*\'')
BLANK_STRING = re.compile(r'"\s*"|\'\s*\'')
NUMBER = re.compile(r"-?(\d[\d_]*(\.\d+)?([eE][+-]?\d+)?|0[xXoObB][\da-fA-F_]+)")
BLANK_REGEX = re.compile(r"/\s*/([a-z]*)")
CONSTANT = re.compile(r"(?:export\s+)?const\s+([A-Za-z_$][\w$]*)\s*=\s*(.*);", re.S)
IMPORT = re.compile(r'import\s*(\{[\w\s,$]*\}|\*\s*as\s+[\w$]+)\s*from\s*"(/admin/\w+\.js)"\s*;')
FUNCTION = re.compile(r"(?:export\s+)?(?:async\s+)?function\s*\*?\s*([\w$]+)\s*\(")
CLASS = re.compile(r"(?:export\s+)?class\s+[\w$]+(?:\s+extends\s+[\w$.]+)?\s*\{")
BOOT = "boot(window);"
# Characters after which a slash starts a regular expression rather than a division.
REGEX_PRECEDERS = set("(,=:[!&|?{};+-*%<>~^")
REGEX_KEYWORDS = ("return", "typeof", "case", "do", "else", "in", "of", "void", "yield", "await")
GLOBALS = ("window", "document", "Date", "Intl", "navigator", "location", "history", "sessionStorage", "localStorage",
           "fetch", "setTimeout", "setInterval", "requestAnimationFrame", "confirm", "alert", "prompt", "globalThis",
           "self", "MutationObserver", "EventSource", "matchMedia", "performance", "navigation", "top", "parent",
           "frames", "opener", "addEventListener", "removeEventListener", "crypto", "queueMicrotask", "Function", "eval")
# Plan 3.3: parameters named like globals, accepted inside the function that declares them.
PARAMETERS = {
    "api": {"createApi": {"fetch", "location"}},
    "dom": {"createClock": {"Intl", "Date"}, "createDrafts": {"window"}, "createStorage": {"sessionStorage"},
            "el": {"document"}},
}
CONTRAST_TEXT = 4.5
CONTRAST_UI = 3.0
SEPARATION = 1.2
TOKEN = re.compile(r"--([\w-]+):light-dark\((#[0-9A-Fa-f]{6}),(#[0-9A-Fa-f]{6})\)")


class RuleError(AssertionError):
    """A source rule refused a file; the message starts with the rule's name."""

    def __init__(self, rule, detail):
        super().__init__(f"{rule}: {detail}")
        self.rule = rule


def require(condition, rule, detail):
    if not condition:
        raise RuleError(rule, detail)


def balanced(text, start, opening, closing):
    """Index just past the bracket that closes the one at start."""
    depth = 0
    for index in range(start, len(text)):
        depth += {opening: 1, closing: -1}.get(text[index], 0)
        if depth == 0:
            return index + 1
    raise AssertionError("unbalanced " + opening)


def split_top(text):
    parts, depth, start = [], 0, 0
    for index, char in enumerate(text):
        depth += {"(": 1, "[": 1, "{": 1, ")": -1, "]": -1, "}": -1}.get(char, 0)
        if char == "," and depth == 0:
            parts.append(text[start:index])
            start = index + 1
    return [part.strip() for part in parts + [text[start:]] if part.strip()]


def blank(text):
    """The source with comments, strings, template-literal text and regular-expression contents replaced by spaces.

    Offsets and newlines are kept. Template substitutions stay code and are scanned the same way, so strings and
    templates nested in them are blanked too.
    """
    out = list(text)

    def clear(begin, end):
        for position in range(begin, end):
            if out[position] != "\n":
                out[position] = " "

    def word_before(position):
        match = re.search(r"([\w$]+)\s*$", text[:position])
        return match.group(1) if match else ""

    def template(index):
        """Blank the text of the template literal opening at index; returns the index after its closing backtick."""
        position = segment = index + 1
        while text[position] != "`":
            if text[position] == "\\":
                position += 2
            elif text.startswith("${", position):
                clear(segment, position + 2)
                close = code(position + 2, True)
                clear(close, close + 1)
                position = segment = close + 1
            else:
                position += 1
        clear(segment, position)
        return position + 1

    def code(index, substitution):
        """Scan code from index; inside a substitution, stop at its closing brace and return that brace's index."""
        last, depth = ("{" if substitution else ""), 0
        while index < len(text):
            char = text[index]
            if text.startswith("//", index):
                end = text.find("\n", index)
                end = len(text) if end < 0 else end
                clear(index, end)
                index = end
            elif text.startswith("/*", index):
                end = text.index("*/", index + 2) + 2
                clear(index, end)
                index = end
            elif char in "\"'":
                end = index + 1
                while text[end] != char:
                    end += 2 if text[end] == "\\" else 1
                clear(index + 1, end)
                index, last = end + 1, char
            elif char == "`":
                index, last = template(index), char
            elif char == "/" and (last in REGEX_PRECEDERS or last == "" or word_before(index) in REGEX_KEYWORDS):
                end, in_class = index + 1, False
                while in_class or text[end] != "/":
                    if text[end] == "\\":
                        end += 1
                    elif text[end] == "[":
                        in_class = True
                    elif text[end] == "]":
                        in_class = False
                    end += 1
                clear(index + 1, end)
                index, last = end + 1, "/"
            else:
                if substitution and char == "}" and depth == 0:
                    return index
                depth += {"{": 1, "}": -1}.get(char, 0)
                if not char.isspace():
                    last = "a" if (char.isalnum() or char in "_$") else char
                index += 1
        assert not substitution, "unterminated template substitution"
        return index

    code(0, False)
    return "".join(out)


def top_forms(blanked):
    """(start, end) of each top-level form: from an unindented, non-blank line at depth 0 to the next such line."""
    starts, depth, line_start = [], 0, True
    for index, char in enumerate(blanked):
        if line_start and depth == 0 and not char.isspace():
            starts.append(index)
        line_start = char == "\n"
        depth += {"(": 1, "[": 1, "{": 1, ")": -1, "]": -1, "}": -1}.get(char, 0)
    return [(start, (starts + [len(blanked)])[number + 1]) for number, start in enumerate(starts)]


def body_end(blanked, start):
    """End of the brace block that starts at the first { at or after start."""
    return balanced(blanked, blanked.index("{", start), "{", "}")


def frozen_literal(blanked, value):
    if not value.startswith("Object.freeze(") or balanced(value, len("Object.freeze"), "(", ")") != len(value):
        return False
    literal = value[len("Object.freeze("):-1].strip()
    if not literal or literal[0] + literal[-1] not in ("[]", "{}"):
        return False
    elements = split_top(BLANK_STRING.sub("S", literal)[1:-1])
    return all(PRIMITIVE.match(element) for element in elements)


def check_form(name, text, blanked, boots):
    """Plan 3.3 top-level allowlist for one form; returns the import specifier of an import form."""
    form = blanked.strip()
    lead = len(blanked) - len(blanked.lstrip())
    original = text[lead:lead + len(form)]
    if form.startswith("import"):
        match = IMPORT.fullmatch(original)
        require(match, "allowlist", f"{name}.js import form: {original[:80]}")
        return match.group(2)
    if (match := FUNCTION.match(form)) is not None:
        require(body_end(form, form.index(")", match.end() - 1)) == len(form), "allowlist",
                f"{name}.js statement after function {match.group(1)}")
        return None
    if CLASS.match(form) is not None:
        require(body_end(form, 0) == len(form), "allowlist", f"{name}.js statement after a class")
        require(not re.search(r"(?<![\w$.])static(?![\w$])", form), "allowlist", f"{name}.js static class member")
        return None
    if (match := CONSTANT.fullmatch(form)) is not None:
        constant, value = match.group(1), match.group(2).strip()
        require(re.fullmatch(r"[A-Z][A-Z0-9_]*", constant), "allowlist", f"{name}.js constant name {constant}")
        regex = BLANK_REGEX.fullmatch(value)
        require(BLANK_STRING.fullmatch(value) or NUMBER.fullmatch(value) or
                (regex and not set(regex.group(1)) & set("gy")) or frozen_literal(form, value),
                "allowlist", f"{name}.js value of {constant}: {original[:80]}")
        return None
    if form == BOOT:
        require(name == "app", "allowlist", f"boot(window); in {name}.js")
        boots.append(form)
        return None
    raise RuleError("allowlist", f"{name}.js top-level form: {original[:80]}")


def check_globals(name, text, blanked):
    """Plan 3.3 globals rule: outside app.js a browser global appears only as a property access or an object key."""
    allowed = []
    for match in FUNCTION.finditer(blanked):
        if match.start() == 0 or blanked[match.start() - 1] == "\n":
            parameters = PARAMETERS.get(name, {}).get(match.group(1))
            if parameters:
                allowed.append((match.start(), body_end(blanked, blanked.index(")", match.end() - 1)), parameters))
    pattern = re.compile(r"(?<![\w$])(" + "|".join(GLOBALS) + r")(?![\w$])")
    for match in pattern.finditer(blanked):
        before = blanked[:match.start()].rstrip()
        after = blanked[match.end():].lstrip()
        if before.endswith(".") and not before.endswith(".."):
            continue
        if after.startswith(":") and before[-1:] in ("{", ","):
            continue
        if any(start <= match.start() < end and match.group(1) in names for start, end, names in allowed):
            continue
        line = text.count("\n", 0, match.start()) + 1
        raise RuleError("globals", f"{name}.js:{line} {match.group(1)}")


def check_modules(root):
    graph = {}
    for name in MODULES:
        text = (root / f"{name}.js").read_text()
        blanked = blank(text)
        require(not re.search(r"(?<![\w$.])import\s*\(", blanked), "allowlist", f"dynamic import in {name}.js")
        boots = []
        specifiers = [check_form(name, text[start:end], blanked[start:end], boots) for start, end in top_forms(blanked)]
        require(boots == ([BOOT] if name == "app" else []), "allowlist", f"{name}.js has {len(boots)} boot(window);")
        graph[name] = {s.removeprefix("/admin/").removesuffix(".js") for s in specifiers if s is not None}
        if name != "app":
            check_globals(name, text, blanked)
    require(graph == IMPORTS, "import graph",
            {k: (graph.get(k), IMPORTS.get(k)) for k in IMPORTS if graph.get(k) != IMPORTS.get(k)})


def media(prelude):
    return re.sub(r"\s*([:()])\s*", r"\1", " ".join(prelude.lower().split()))


def selector_key(selector):
    return re.sub(r"\s*([>+~,])\s*", r"\1", " ".join(selector.split()))


def css_rules(text):
    """(context, selector, body) per style rule; context is "" or the normalised @media/@container prelude."""
    rules = []

    def parse(block, context):
        position = 0
        while (brace := block.find("{", position)) >= 0:
            end = balanced(block, brace, "{", "}")
            prelude, body = " ".join(block[position:brace].split()), block[brace + 1:end - 1]
            if prelude.startswith(("@media", "@container")):
                assert not context, "nested " + prelude
                parse(body, media(prelude))
            elif not prelude.startswith("@keyframes"):
                rules.extend((context, selector_key(selector), body) for selector in split_top(prelude))
            position = end
    parse(re.sub(r"/\*.*?\*/", "", text, flags=re.S), "")
    return rules


def named_colour(body):
    values = " ".join(declaration.split(":", 1)[1] for declaration in body.split(";") if ":" in declaration)
    return next((word for word in WORD.findall(re.sub(r"--[\w-]+", " ", values)) if word.lower() in NAMED_COLOURS),
                None)


def class_emitters(root):
    emitters = {}
    for module in MODULES:
        source = (root / f"{module}.js").read_text()
        for expression in re.findall(r"(?:\bclass\s*:|\.className\s*=|\.classList\.(?:add|toggle)\()([^,};\n]+)", source):
            for literal in STRING.findall(expression):
                for name in literal[1:-1].split():
                    emitters.setdefault("." + name, set()).add(module)
    for value in re.findall(r'class="([^"]+)"', (root / "index.html").read_text()):
        for name in value.split():
            emitters.setdefault("." + name, set()).add("app")
    return emitters


def check_styles(root):
    defined = {}
    anchors = {}
    for name in CSS_ORDER:
        for context, selector, body in css_rules((root / f"{name}.css").read_text()):
            where = (context, selector)
            require(where not in defined, "selector repeat",
                    f"{selector} in {context or 'top level'} of {name}.css and {defined.get(where)}.css")
            defined[where] = name
            require("!important" not in body or context == REDUCED_MOTION, "important", f"{name}.css {selector}")
            if name != "tokens":
                require(not COLOUR.search(body), "colour", f"colour literal in {name}.css {selector}")
                word = named_colour(body)
                require(word is None, "colour", f"named colour {word} in {name}.css {selector}")
            subject = re.split(r"[\s>+~]+", selector)[-1]
            if TREE_BOXES.search(subject) and "::" not in subject and not re.search(r":(before|after)\b", subject):
                require(not WIDTH_PROPERTIES.search(body), "tree box", f"{selector} in {name}.css changes the box width")
            if (anchor := ANCHOR.search(selector)) is not None:
                anchors.setdefault(anchor.group(0), {}).setdefault(name, []).append(context or "top level")
    emitters = class_emitters(root)
    for anchor, files in anchors.items():
        home = HOMES.get(anchor)
        if home is None and anchor.startswith("."):
            modules = emitters.get(anchor, set())
            require(len(modules) == 1, "home", f"{anchor} needs an explicit home, emitters {sorted(modules)}")
            module, = modules
            home = {"app": "shell", "dom": "base", "task": "dialog"}.get(module, module)
        require(len(files) == 1 and (home is None or home in files), "home",
                f"{anchor} styled in {sorted(files)}" + (f", home {home}.css" if home else ""))


def check_sources(root):
    expected = {f"{name}.js" for name in MODULES} | {f"{name}.css" for name in CSS_ORDER} | {
        "index.html", "favicon.ico", "favicon.svg", "apple-touch-icon.png",
    }
    assert {path.name for path in root.iterdir()} == expected, sorted({path.name for path in root.iterdir()} ^ expected)
    check_styles(root)
    check_modules(root)


def probe(rule, file, addition, remove=None):
    """Apply edits to a copy of src/admin and require the named rule to refuse them."""
    with tempfile.TemporaryDirectory(prefix="ori-admin-probe-") as tmp:
        copy = Path(tmp)
        for path in ADMIN.iterdir():
            (copy / path.name).write_bytes(path.read_bytes())
        if remove is not None:
            name, pattern = remove
            source = copy / name
            remaining, removed = re.subn(pattern, "", source.read_text(), flags=re.M)
            assert removed, f"probe removal {pattern!r} did not match in {name}"
            source.write_text(remaining)
        target = copy / file
        target.write_text(target.read_text() + addition)
        try:
            check_sources(copy)
        except RuleError as error:
            assert error.rule == rule, f"probe {addition.strip()!r} in {file} refused by {error.rule}, not {rule}: {error}"
            return str(error)
        raise AssertionError(f"probe {addition.strip()!r} in {file} was accepted")


def wrapped(statement):
    return "\nfunction probe(c) {\n  " + statement + "\n}\n"


PROBES = (
    ("allowlist", "needs.js", "\nlet x = 1;\n"),
    ("allowlist", "needs.js", "\nvar x = 1;\n"),
    ("allowlist", "needs.js", "\nconst A = [];\n"),
    ("allowlist", "needs.js", "\nconst A = {};\n"),
    ("allowlist", "needs.js", "\nconst A = new Map();\n"),
    ("allowlist", "needs.js", "\nconst a = 1;\n"),
    ("allowlist", "needs.js", "\nconst A = /x/g;\n"),
    ("allowlist", "needs.js", "\nconst A = /x/y;\n"),
    ("allowlist", "needs.js", "\nconst A = Object.freeze({a: {}});\n"),
    ("allowlist", "needs.js", "\nfoo();\n"),
    ("allowlist", "needs.js", '\nexport * from "/admin/dom.js";\n'),
    ("allowlist", "needs.js", '\nexport { el } from "/admin/dom.js";\n'),
    ("allowlist", "needs.js", "\nexport { A };\n"),
    ("allowlist", "needs.js", '\nimport "/admin/dom.js";\n'),
    ("allowlist", "needs.js", "\nimport { el } from '/admin/dom.js';\n"),
    ("allowlist", "needs.js", wrapped('import("/admin/dom.js");')),
    ("allowlist", "dom.js", "\nboot(window);\n"),
    ("allowlist", "app.js", "\nboot(window);\n"),
    ("allowlist", "needs.js", "\nclass A { static n = 0; }\n"),
    ("allowlist", "needs.js", "\nconst A = `x`;\n"),
    ("globals", "project.js", wrapped("return document.title;")),
    ("globals", "tree.js", wrapped("return new Date();")),
    ("globals", "needs.js", wrapped("history.back();")),
    ("globals", "needs.js", wrapped("return globalThis.document;")),
    ("globals", "needs.js", wrapped("return { location };")),
    ("globals", "needs.js", wrapped("return [...history];")),
    ("globals", "needs.js", wrapped("return c ? location : 0;")),
    ("globals", "needs.js", wrapped("return `${document.title}`;")),
    ("allowlist", "needs.js", wrapped("return `${import('/admin/task.js')}`;")),
    ("globals", "needs.js", wrapped("`${history.back()}`;")),
    ("globals", "needs.js", wrapped("return top.document;")),
    ("globals", "needs.js", wrapped("return Function('return document')();")),
    ("selector repeat", "base.css", "\n.a>.b{color:var(--ink)}\n.a > .b{color:var(--ink)}\n"),
    ("selector repeat", "base.css",
     "\n@media (max-width: 760px){.probe{color:var(--ink)}}\n@media (max-width:760px){.probe{color:var(--ink)}}\n"),
    ("selector repeat", "base.css",
     "\n@media (MAX-WIDTH:760px){.probe{color:var(--ink)}}\n@media (max-width:760px){.probe{color:var(--ink)}}\n"),
    ("colour", "base.css", "\n.probe{color: red}\n"),
    ("colour", "base.css", "\n.probe{background: rebeccapurple}\n"),
    ("tree box", "tree.css", "\n.row.probe{margin-left:4px}\n"),
    ("tree box", "tree.css", "\n.rowmain.probe{margin-left:4px}\n"),
    ("tree box", "tree.css", "\n@container tree (max-width: 680px){.row.probe{margin-left:4px}}\n"),
    ("colour", "base.css", "\n@container tree (max-width: 680px){.probe{color:red}}\n"),
    ("home", "forms.css", "\n.find{display:none}\n", ("shell.css", r"^\.find\{[^}]*\}\n")),
    ("home", "forms.css", "\n@media (max-width:760px){.find{display:none}}\n"),
    ("home", "project.css", "\n.project-flows .probe,.needs-flows .probe{display:none}\n",
     ("needs.css", r"^\.needs-flows [^\n]*\n")),
)


def check_probes():
    for rule, file, addition, *removal in PROBES:
        print(f"probe {file} {addition.strip()!r}: {probe(rule, file, addition, *removal)}")


def luminance(colour):
    channels = [int(colour[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    linear = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]
    return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]


def contrast(a, b):
    high, low = sorted((luminance(a), luminance(b)), reverse=True)
    return (high + 0.05) / (low + 0.05)


def check_contrast():
    """Text reaches 4.5:1, non-text control/focus lines reach 3.0:1 on all surfaces, and --muted stays 1.2x --faint."""
    tokens = {name: (light, dark) for name, light, dark in TOKEN.findall((ADMIN / "tokens.css").read_text())}
    backgrounds = ["surface", "canvas", "raised", "hover", *sorted(name for name in tokens if name.endswith("-soft"))]
    assert len(backgrounds) == 11, backgrounds
    failures = []
    for scheme, index in (("light", 0), ("dark", 1)):
        pairs = [("faint", background) for background in backgrounds] + [
            ("on-you", "you"), ("toast-ink", "toast-bg"), ("toast-action", "toast-bg"),
        ]
        for text, background in pairs:
            ratio = contrast(tokens[text][index], tokens[background][index])
            print(f"contrast {scheme} --{text} on --{background}: {ratio:.2f}")
            if ratio < CONTRAST_TEXT:
                failures.append(f"{scheme} --{text} on --{background} {ratio:.2f}")
        ui_pairs = [(token, background) for token in ("control-line", "focus") for background in backgrounds] + [
            ("toast-focus", "toast-bg"),
        ]
        for ui_token, background in ui_pairs:
            ratio = contrast(tokens[ui_token][index], tokens[background][index])
            print(f"contrast ui {scheme} --{ui_token} on --{background}: {ratio:.2f}")
            if ratio < CONTRAST_UI:
                failures.append(f"{scheme} --{ui_token} on --{background} {ratio:.2f}")
        muted = contrast(tokens["muted"][index], tokens["canvas"][index])
        faint = contrast(tokens["faint"][index], tokens["canvas"][index])
        print(f"separation {scheme} --muted/--faint on --canvas: {muted:.2f}/{faint:.2f} = {muted / faint:.3f}")
        if muted / faint < SEPARATION:
            failures.append(f"{scheme} --muted/--faint separation {muted / faint:.3f}")
    assert not failures, "token contrast: " + "; ".join(failures)


def check_assets(url, port):
    def get(path, headers=None):
        return urlopen(Request(url + path, headers=headers or {}), timeout=15)

    for retired in RETIRED:
        try:
            get(retired).close()
        except HTTPError as error:
            assert error.code == 404, (retired, error.code)
        else:
            raise AssertionError(f"Retired portal URL still served: {retired}")
    served = [(f"/admin/{name}.js", "text/javascript", (ADMIN / f"{name}.js").read_bytes()) for name in MODULES]
    served.append(("/admin/portal.css", "text/css", b"".join((ADMIN / f"{name}.css").read_bytes() for name in CSS_ORDER)))
    served.append(("/", "text/html", (ADMIN / "index.html").read_bytes()))
    for path, kind, body in served:
        with get(path) as response:
            assert response.headers.get_content_type() == kind, (path, response.headers["Content-Type"])
            assert response.headers["Cache-Control"] == "no-store", path
            assert "script-src 'self'" in response.headers["Content-Security-Policy"], path
            assert "style-src 'self'" in response.headers["Content-Security-Policy"], path
            assert response.read() == body, path
    with get("/admin/api/settings") as response:
        assert json.load(response) == {"semantic_search": False, "semantic_fix": SEMANTIC_FIX}
    for headers in ({"Host": "example.test:" + port}, {"Origin": "https://other.example"}):
        try:
            get("/admin/api/settings", headers).close()
        except HTTPError as error:
            assert error.code == 403, (headers, error.code)
        else:
            raise AssertionError(f"settings served despite {headers}")



def check(binary, root):
    with ExitStack() as stack:
        cli = start(stack, binary, root / "home", os.environ)
        url = "http://127.0.0.1:" + cli[2]
        for name, kind in (("favicon.ico", "image/x-icon"), ("favicon.svg", "image/svg+xml"),
                           ("apple-touch-icon.png", "image/png")):
            with urlopen(url + "/" + name, timeout=15) as icon:
                assert icon.status == 200, name
                assert icon.headers.get_content_type() == kind, name
                body = icon.read()
                assert body and body == (ADMIN / name).read_bytes(), name
                if name == "favicon.ico":
                    assert body[:6] == bytes.fromhex("000001000200")
                elif name == "favicon.svg":
                    assert re.search(rb"<title\b[^>]*>Ori</title>", body)
                    style = body.split(b"<style>", 1)[1].split(b"</style>", 1)[0]
                    digest = b64encode(sha256(style).digest()).decode()
                    assert f"'sha256-{digest}'" in icon.headers["Content-Security-Policy"]
        check_assets(url, cli[2])

        def request(path, body=None, *, headers=None, status=200):
            default = {"Origin": url} if body is not None else {}
            if isinstance(body, dict):
                body = json.dumps(body).encode()
                default["Content-Type"] = "application/json"
            req = Request(url + "/admin/api/" + path, data=body, headers={**default, **(headers or {})})
            try:
                response = urlopen(req, timeout=15)
            except HTTPError as error:
                response = error
            with response:
                data = response.read()
                assert response.status == status, (path, response.status, data)
                return json.loads(data) if response.headers.get_content_type()=="application/json" else data

        def op(name, project, **params):
            return request("call/" + name, {"project": str(project), **params})

        def status(**args):
            return request("call/project_status", {"all": True, **args})

        def search(**args):
            return request("call/task_list", {"all": True, **args})

        assert status()["counts"]["projects"] == 0
        a, b = [root / name for name in ("alpha", "beta")]
        for project in (a,b):
            project.mkdir()
            assert request("call/project_add", {"project": str(project), "key":"SHARED"}) == {"project": str(project), "key": "SHARED"}
        def add(project, title, desc, **params):
            return op("task_add", project, type="task", author={"kind":"owner"}, title=title, desc=desc, **params)["id"]
        ids = {}
        for project, name, state in [(a,"FIRST-01","in-progress"), (a,"SECOND-01","blocked"), (b,"THIRD-01","planned")]:
            ids[name] = add(project, "Task " + name, "¡Ängström! + 100%", status=state)
        op("flow_start", a, author={"kind":"owner"}, task=ids["FIRST-01"])
        op("task_log", b, author={"kind":"owner"}, task=ids["THIRD-01"], text="Reviewed ledger path")
        # The reader must see an external commit even when it preserves the logical generation.
        def first_title():
            return op("task_show", a, task=ids["FIRST-01"])["title"]
        assert first_title() == first_title() == "Task FIRST-01"
        dbfile = a / ".ori/ledger.db"
        with closing(sqlite3.connect(dbfile)) as db:
            for title in ("External change", "Task FIRST-01"):
                db.execute("UPDATE work_nodes SET data=json_set(data,'$.title',?) WHERE id=(SELECT owner FROM task_ids WHERE public_id=?)", [title,ids["FIRST-01"]])
                db.commit()
                assert first_title() == title
        page=status()
        assert page["counts"]["projects"]==2 and page["counts"]["open_tasks"]==3
        assert page["counts"]["blocked"]==1 and page["counts"]["running_flows"]==1
        assert [v["id"] for v in page["blocked"]]==[ids["SECOND-01"]]
        q=op("project_status",a)
        assert q["counts"]["open_tasks"]==2 and q["counts"]["running_flows"]==1
        assert op("flow_list",a)["items"][0]["task_id"]==ids["FIRST-01"]
        needle = op("task_list",a,text="ängström",limit=1)
        assert len(needle["items"])==1 and needle["next_cursor"]
        stable = needle["next_cursor"]
        assert len(op("task_list",a,text="ängström",limit=1,cursor=stable)["items"])==1
        op("task_log",a,author={"kind":"owner"},task=ids["FIRST-01"],text="changed")
        stale = request("call/task_list",{"project":str(a),"text":"ängström","limit":1,"cursor":stable},status=409)
        assert stale["code"]=="cursor_stale",stale
        req = {"project":str(b),"task":ids["THIRD-01"],"title":"unauthorized"}
        for origin in ("null","https://other.example"):
            request("call/task_update",req,headers={"Origin":origin},status=403)
        assert op("task_show",b,task=ids["THIRD-01"])["title"]=="Task THIRD-01"
        initial=op("task_show",a,task=ids["FIRST-01"])
        op("task_update",a,author={"kind":"owner"}, task=ids["FIRST-01"],if_revision=initial["revision"],title="Revised")
        conflict=request("call/task_update",{"author":{"kind":"owner"},"project":str(a),"task":ids["FIRST-01"],"if_revision":initial["revision"],"title":"Older"},status=409)
        assert conflict["code"]=="conflict"
        params={"project":str(a),"task":ids["FIRST-01"],"name":"evidence"}
        raw=bytes(range(256))*5000
        upload=request("artifacts/upload?"+urlencode(dict(params,filename="résumé.bin")),raw,headers={"Content-Type":"application/octet-stream"})
        assert upload["sha256"]==sha256(raw).hexdigest()
        published, = op("timeline", a, task=ids["FIRST-01"], event=["artifact_add"])["items"]
        assert published["author"] == {"kind":"owner"}
        download="artifacts/download?"+urlencode(dict(params,revision=upload["revision"]))
        assert request(download)==raw
        assert request(download, headers={"Range":"bytes=123-679813"},status=206)==raw[123:679814]
        assert request(download, headers={"Range":"bytes=-13"},status=206)==raw[-13:]
        request(download,headers={"Range":"bytes=999999999-"},status=416)
        # Disconnect after one full chunk has been durably accepted.
        incomplete = http.client.HTTPConnection("127.0.0.1", cli[2], timeout=5)
        interrupted = dict(params, name="interrupted",filename="partial.bin")
        incomplete.putrequest("POST","/admin/api/artifacts/upload?"+urlencode(interrupted))
        for key,value in {"Content-Type":"application/octet-stream","Content-Length":"900000","Origin":url}.items():
            incomplete.putheader(key,value)
        incomplete.endheaders()
        incomplete.send(raw[:300000])
        with closing(sqlite3.connect((a/".ori/ledger.db").as_uri()+"?mode=ro",uri=True)) as db:
            pending = lambda: db.execute("SELECT upload,next_offset FROM artifact_uploads WHERE name='interrupted'").fetchone()
            deadline = time.monotonic()+5
            while not ((row := pending()) and row[1]>0):
                assert time.monotonic() < deadline, "first chunk was never acknowledged"
                time.sleep(.01)
            stage = a/".ori/storage/.staging"/row[0]
            incomplete.close()
            deadline=time.monotonic()+5
            while pending() or stage.exists():
                assert time.monotonic() < deadline, "interrupted upload retained private staging"
                time.sleep(.01)
        with closing(sqlite3.connect((a/".ori/ledger.db").as_uri()+"?mode=ro",uri=True)) as db:
            assert db.execute("SELECT count(*) FROM work_nodes WHERE kind='task'").fetchone()==(2,)
        a.rename(root/"offline")
        page=status()
        assert page["counts"]["projects"]==2 and page["counts"]["open_tasks"]==1
        assert any(v.get("error") and v["project"]==str(a) for v in page["projects"])
        (root/"offline").rename(a)
        second_beta=add(b,"Duplicate ID across projects","Ängström")
        hits=search(text="ängström")
        assert {(v["project"],v["id"]) for v in hits["items"] if v["id"]==second_beta}=={(str(a),ids["SECOND-01"]),(str(b),second_beta)}
        assert [v["id"] for v in search(attention="blocked")["items"]]==[ids["SECOND-01"]]
        assert [v["id"] for v in search(flow_state="running")["items"]]==[ids["FIRST-01"]]
        for field in ("status","view","flow_state"):
            error=request("call/task_list",{"all":True,field:"invalid"},status=400)
            assert error["code"]=="invalid_argument", error
        assert request("call/task_list",{"all":True,"limit":257},status=400)["code"]=="invalid_argument"
        cursor=search(limit=1)["next_cursor"]
        assert isinstance(cursor,str)
        for changes in ({"view":"archived"},{"text":"another"},{"root":True},{"status":"blocked"},{"flow_state":"running"}):
            error=request("call/task_list",{"all":True,**changes,"cursor":cursor},status=409)
            assert error["code"]=="cursor_stale",error
        actual=[]; cursor=None
        while True:
            chunk=search(limit=1,**({"cursor":cursor} if cursor else {}))
            actual.extend([(v["project"],v["id"]) for v in chunk["items"]])
            cursor=chunk["next_cursor"]
            if not cursor: break
        assert actual==[(v["project"],v["id"]) for v in search()["items"]]
        hydrated=json.loads(subprocess.check_output(cli+["mcp","call","task_list",json.dumps({"all":True,"text":"ängström"})],cwd=a))
        assert hydrated["items"]==hits["items"]
        for number in range(12):
            project=root/f"project-{number:02d}"
            project.mkdir()
            request("call/project_add",{"project":str(project)})
        last=add(project,"Cross the empty projects","Final ledger")
        page=search(text="Final ledger",limit=1)
        found=[]
        while True:
            found.extend(v["id"] for v in page["items"])
            if not page["next_cursor"]: break
            page=search(text="Final ledger",limit=1,cursor=page["next_cursor"])
        assert found==[last]
        print("Portal assets and source rules, settings, live dashboard counts, searchable tasks, independent projects, cursor invalidation, write guards, uploads and downloads verified.")


if __name__ == "__main__":
    check_sources(ADMIN)
    check_probes()
    with tempfile.TemporaryDirectory(prefix="ori-admin-api-") as tmp:
        check(str(Path(sys.argv[1]).resolve(strict=True)),Path(tmp).resolve())
    check_contrast()
    print("Token contrast verified.")
