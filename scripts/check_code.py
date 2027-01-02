#!/usr/bin/env python3
import ast
import io
import json
import pathlib
import re
import subprocess
import sys
import tokenize

MAX_LOOP_DEPTH = 2
MAX_CONTROL_DEPTH = 4
MAX_PY_FUNC_LINES = 80
MAX_FILE_LINES = 600
MAX_LINE_LENGTH = 120
MAX_FILE_BYTES = 1_000_000

SKIP_DIRS = {".git", "target", "node_modules", "dist", "misc-docs"}
SKIP_FILES = {"Cargo.lock", "package-lock.json", "pnpm-lock.yaml", "yarn.lock"}
JS_EXTS = {".js", ".mjs", ".cjs", ".jsx", ".ts", ".tsx"}
BRACE_EXTS = {".rs"} | JS_EXTS
CSS_EXTS = {".css", ".scss"}
YAML_EXTS = {".yml", ".yaml"}
LINE_LEN_EXTS = BRACE_EXTS | CSS_EXTS | {".py", ".sh", ".sql"}

LOOP_WORDS = {"for", "while", "do", "loop"}
CONTROL_WORDS = {"if", "else", "match", "switch", "try", "catch", "finally"}
REGEX_PREV_KW = {
    "return", "case", "throw", "typeof", "void", "delete",
    "in", "instanceof", "of", "new", "yield", "await", "else", "do",
}
REGEX_PREV_CHARS = set("=(,[!?:;&|+-*%^~{}")

MARKER_RE = re.compile(r"\b(" + "|".join(["TO" + "DO", "FIX" + "ME", "HA" + "CK", "XX" + "X"]) + r")\b")
CONFLICT_RE = re.compile(r"^(" + "<" * 7 + r"|" + "=" * 7 + r"|" + ">" * 7 + r")(\s|$)")

SECRET_RES = [
    ("aws-key", re.compile("AK" + "IA[0-9A-Z]{16}")),
    ("gh-token", re.compile("gh" + "p_[A-Za-z0-9]{36}")),
    ("gh-pat", re.compile("github_" + "pat_[A-Za-z0-9_]{22,}")),
    ("api-key", re.compile("(?<![A-Za-z0-9_])s" + "k-[A-Za-z0-9_-]{20,}")),
    ("slack-token", re.compile("xo" + "x[baprs]-[A-Za-z0-9-]{10,}")),
    ("private-key", re.compile("-" * 5 + "BEGIN [A-Z ]*PRIVATE KEY" + "-" * 5)),
]

SUPPRESSION_TOKENS = [
    "#[al" + "low(", "#![al" + "low(", "eslint-" + "disable",
    "@ts-" + "ignore", "@ts-" + "expect-error", "@ts-" + "nocheck",
    "no" + "qa", "type: ig" + "nore", "shellcheck dis" + "able",
]

LANG_BAD_TOKENS = {
    ".rs": [
        ("unsafe-code", re.compile(r"\bun" + r"safe\b")),
        ("dbg-macro", re.compile(r"\bdb" + r"g!\s*\(")),
        ("shell-exec", re.compile(r'Command::new\s*\(\s*"(sh|bash|cmd|powershell)"\s*\)')),
    ],
    "js": [
        ("eval-call", re.compile(r"\bev" + r"al\s*\(")),
        ("new-function", re.compile(r"\bnew\s+Func" + r"tion\s*\(")),
        ("dangerous-html", re.compile(r"dangerouslySetInner" + r"HTML")),
        ("inner-html", re.compile(r"\.inner" + r"HTML\s*=")),
        ("console-log", re.compile(r"\bconsole\." + r"log\s*\(")),
        ("shell-exec", re.compile(r"\bshell\s*:\s*tr" + r"ue\b")),
    ],
    ".py": [
        ("eval-call", re.compile(r"\b(ev" + r"al|ex" + r"ec)\s*\(")),
        ("os-system", re.compile(r"\bos\.sys" + r"tem\s*\(")),
        ("shell-exec", re.compile(r"\bshell\s*=\s*Tr" + r"ue\b")),
        ("debugger", re.compile(r"\b(break" + r"point|pdb\.set_trace)\s*\(")),
    ],
}

MD_LINK_RE = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")
MD_HEADING_RE = re.compile(r"^#{1,6}\s+(.*)$")
YAML_SCALAR_RE = re.compile(r"^(\s*)([A-Za-z0-9_-]+):\s*[|>][-+]?\s*$")


def run_git(args):
    res = subprocess.run(["git", *args], capture_output=True, text=True, check=False)
    return [line for line in res.stdout.splitlines() if line] if res.returncode == 0 else None


def list_target_files(root, staged, explicit):
    if explicit:
        return [pathlib.Path(p) for p in explicit]
    if staged:
        return [root / n for n in (run_git(["diff", "--cached", "--name-only", "--diff-filter=ACMR"]) or [])]
    tracked = run_git(["ls-files"]) or []
    untracked = run_git(["ls-files", "--others", "--exclude-standard"]) or []
    return [root / n for n in sorted(set(tracked) | set(untracked))]


def is_skipped(rel):
    return bool(set(rel.parts) & SKIP_DIRS) or rel.name in SKIP_FILES


def is_env_file(name):
    return (name == ".env" or name.startswith(".env.")) and name != ".env.example"


def line_no(text, idx):
    return text.count("\n", 0, idx) + 1


def add_err(errors, rel, ln, rule, msg):
    errors.append(f"{rel}:{ln}: [{rule}] {msg}")


def read_rust_raw(text, i):
    if text[i] != "r":
        return None
    j = i + 1
    while j < len(text) and text[j] == "#":
        j += 1
    return (j - i - 1, j + 1) if j < len(text) and text[j] == '"' else None


def skip_quoted(text, i, quote, allow_escape):
    n = len(text)
    i += 1
    while i < n:
        if allow_escape and text[i] == "\\":
            i += 2
            continue
        if text[i] == quote:
            return i + 1
        i += 1
    return n


def skip_block_comment(text, i, nested):
    n, depth, i = len(text), 1, i + 2
    while i < n and depth > 0:
        pair = text[i : i + 2]
        if nested and pair == "/*":
            depth += 1
            i += 2
        elif pair == "*/":
            depth -= 1
            i += 2
        else:
            i += 1
    return i


def is_js_regex_start(prev_kind, prev_val):
    if prev_kind == "start":
        return True
    if prev_kind == "punct" and prev_val in REGEX_PREV_CHARS:
        return True
    return prev_kind == "word" and prev_val in REGEX_PREV_KW


def skip_js_regex(text, i):
    n, i, in_class = len(text), i + 1, False
    while i < n:
        ch = text[i]
        if ch == "\n":
            return i
        if ch == "\\":
            i += 2
            continue
        if ch == "[":
            in_class = True
        elif ch == "]":
            in_class = False
        elif ch == "/" and not in_class:
            i += 1
            while i < n and text[i].isalpha():
                i += 1
            return i
        i += 1
    return n


def is_rust_char_lit(text, i):
    if i + 2 >= len(text):
        return False
    if text[i + 1] == "\\":
        end = text.find("'", i + 2)
        return end != -1 and end - i <= 12
    return text[i + 2] == "'"


def read_ident(text, i):
    j = i + 1
    while j < len(text) and (text[j].isalnum() or text[j] == "_"):
        j += 1
    return j, text[i:j]


def tokenize_brace(text, is_rust):
    tokens, comments, n, i, prev_kind, prev_val = [], [], len(text), 0, "start", ""
    while i < n:
        ch = text[i]
        pair = text[i : i + 2]
        if ch.isspace():
            i += 1
        elif pair == "//":
            comments.append((i, "//"))
            nl = text.find("\n", i)
            i = n if nl == -1 else nl + 1
        elif pair == "/*":
            comments.append((i, "/*"))
            i = skip_block_comment(text, i, is_rust)
        elif not is_rust and text.startswith("<!--", i):
            comments.append((i, "<!--"))
            end = text.find("-->", i + 4)
            i = n if end == -1 else end + 3
        elif is_rust and ch == "r" and (raw := read_rust_raw(text, i)) is not None:
            end = text.find('"' + "#" * raw[0], raw[1])
            i = n if end == -1 else end + raw[0] + 1
            prev_kind, prev_val = "str", ""
        elif is_rust and ch == "b" and i + 1 < n and text[i + 1] in {'"', "'"}:
            i = skip_quoted(text, i + 1, text[i + 1], True)
            prev_kind, prev_val = "str", ""
        elif ch == '"' or (not is_rust and ch in {"'", "`"}):
            i = skip_quoted(text, i, ch, True)
            prev_kind, prev_val = "str", ""
        elif is_rust and ch == "'":
            if is_rust_char_lit(text, i):
                i, prev_kind, prev_val = skip_quoted(text, i, "'", True), "str", ""
            else:
                i, prev_val = read_ident(text, i)
                prev_kind = "lifetime"
        elif not is_rust and ch == "/" and is_js_regex_start(prev_kind, prev_val):
            i, prev_kind, prev_val = skip_js_regex(text, i), "regex", ""
        elif ch.isalpha() or ch == "_":
            j, word = read_ident(text, i)
            tokens.append((i, "word", word))
            i, prev_kind, prev_val = j, "word", word
        else:
            tokens.append((i, "punct", ch))
            i, prev_kind, prev_val = i + 1, "punct", ch
    return tokens, comments


def classify_block(word):
    if word in LOOP_WORDS:
        return "loop"
    return "ctrl" if word in CONTROL_WORDS else "other"


def check_brace_file(rel, text, is_rust, errors, line_offset=0):
    tokens, comments = tokenize_brace(text, is_rust)
    for pos, kind in comments:
        add_err(errors, rel, line_no(text, pos) + line_offset, "no-comments", f"Comment '{kind}' forbidden.")
    stack, loop_d, ctrl_d, paren_d, first_word = [], 0, 0, 0, None
    for pos, kind, val in tokens:
        if kind == "punct" and val in {"(", ")"}:
            paren_d = paren_d + 1 if val == "(" else max(0, paren_d - 1)
        elif paren_d > 0:
            continue
        elif kind == "word" and first_word is None:
            first_word = val
        elif kind == "punct" and val == ";":
            first_word = None
        elif kind == "punct" and val == "{":
            frame = classify_block(first_word)
            first_word = None
            stack.append(frame)
            loop_d += frame == "loop"
            ctrl_d += frame in {"loop", "ctrl"}
            ln = line_no(text, pos) + line_offset
            if loop_d > MAX_LOOP_DEPTH:
                add_err(errors, rel, ln, "loop-depth", f"Loop depth {loop_d} > {MAX_LOOP_DEPTH}.")
            if ctrl_d > MAX_CONTROL_DEPTH:
                add_err(errors, rel, ln, "block-depth", f"Control depth {ctrl_d} > {MAX_CONTROL_DEPTH}.")
        elif kind == "punct" and val == "}" and stack:
            first_word = None
            frame = stack.pop()
            loop_d -= frame == "loop"
            ctrl_d -= frame in {"loop", "ctrl"}


def check_css(rel, text, errors):
    n, i = len(text), 0
    while i < n:
        if text[i] in {"'", '"'}:
            i = skip_quoted(text, i, text[i], True)
        elif text[i : i + 2] == "/*":
            add_err(errors, rel, line_no(text, i), "no-comments", "CSS comment forbidden.")
            i = skip_block_comment(text, i, False)
        else:
            i += 1


def check_html(rel, text, errors):
    pos = 0
    while (idx := text.find("<!--", pos)) != -1:
        add_err(errors, rel, line_no(text, idx), "no-comments", "HTML comment forbidden.")
        end = text.find("-->", idx + 4)
        pos = len(text) if end == -1 else end + 3


def check_sql(rel, text, errors):
    n, i = len(text), 0
    while i < n:
        ch, pair = text[i], text[i : i + 2]
        if ch in {"'", '"'}:
            i = skip_quoted(text, i, ch, ch == '"')
        elif pair == "--":
            add_err(errors, rel, line_no(text, i), "no-comments", "SQL comment '--' forbidden.")
            nl = text.find("\n", i)
            i = n if nl == -1 else nl + 1
        elif pair == "/*":
            add_err(errors, rel, line_no(text, i), "no-comments", "SQL comment '/*' forbidden.")
            i = skip_block_comment(text, i, False)
        else:
            i += 1


def check_hash_comments(rel, text, errors, allow_shebang=True, allow_triple=False):
    n, i = len(text), 0
    if allow_shebang and text.startswith("#!"):
        nl = text.find("\n")
        i = n if nl == -1 else nl + 1
    while i < n:
        ch = text[i]
        if allow_triple and text[i : i + 3] in {'"""', "'''"}:
            end = text.find(text[i : i + 3], i + 3)
            i = n if end == -1 else end + 3
        elif ch in {"'", '"'}:
            i = skip_quoted(text, i, ch, ch == '"')
        elif ch == "#":
            add_err(errors, rel, line_no(text, i), "no-comments", "Comment '#' forbidden.")
            nl = text.find("\n", i)
            i = n if nl == -1 else nl + 1
        else:
            i += 1


def check_dockerfile(rel, text, errors):
    for lineno, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith("#"):
            add_err(errors, rel, lineno, "no-comments", "Dockerfile comment forbidden.")


def check_python(rel, text, errors):
    try:
        for tok in tokenize.generate_tokens(io.StringIO(text).readline):
            if tok.type == tokenize.COMMENT and not (tok.start[0] == 1 and tok.string.startswith("#!")):
                add_err(errors, rel, tok.start[0], "no-comments", "Python comment forbidden.")
    except tokenize.TokenError as exc:
        add_err(errors, rel, 1, "syntax", f"Python tokenize failed: {exc}")
        return
    try:
        tree = ast.parse(text)
    except SyntaxError as exc:
        add_err(errors, rel, exc.lineno or 1, "syntax", f"Python syntax error: {exc.msg}")
        return
    doc_targets = (ast.Module, ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)
    for node in ast.walk(tree):
        if isinstance(node, doc_targets) and node.body:
            first = node.body[0]
            if isinstance(first, ast.Expr) and isinstance(first.value, ast.Constant):
                if isinstance(first.value.value, str):
                    add_err(errors, rel, first.lineno, "no-comments", "Python docstring forbidden.")
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
            span = (node.end_lineno or node.lineno) - node.lineno + 1
            if span > MAX_PY_FUNC_LINES:
                add_err(errors, rel, node.lineno, "func-length", f"'{node.name}' is {span} lines.")
    check_py_depths(rel, tree, 0, 0, errors)


def check_py_depths(rel, node, loops, ctrls, errors):
    is_parent_if = isinstance(node, ast.If)
    for child in ast.iter_child_nodes(node):
        is_elif = is_parent_if and isinstance(child, ast.If) and child in node.orelse
        is_loop = isinstance(child, (ast.For, ast.AsyncFor, ast.While))
        is_ctrl = not is_elif and (is_loop or isinstance(child, (ast.If, ast.Try, ast.Match)))
        nl = loops + is_loop
        nc = ctrls + is_ctrl
        if is_loop and nl > MAX_LOOP_DEPTH:
            add_err(errors, rel, child.lineno, "loop-depth", f"Loop depth {nl} > {MAX_LOOP_DEPTH}.")
        if is_ctrl and nc > MAX_CONTROL_DEPTH:
            add_err(errors, rel, child.lineno, "block-depth", f"Control depth {nc} > {MAX_CONTROL_DEPTH}.")
        check_py_depths(rel, child, nl, nc, errors)


def scan_yaml_line_hash(line):
    in_sq, in_dq, i, n = False, False, 0, len(line)
    while i < n:
        ch = line[i]
        if in_dq and ch == "\\":
            i += 2
            continue
        if ch == "'" and not in_dq:
            in_sq = not in_sq
        elif ch == '"' and not in_sq:
            in_dq = not in_dq
        elif ch == "#" and not in_sq and not in_dq and (i == 0 or line[i - 1].isspace()):
            return True
        i += 1
    return False


def check_yaml(rel, text, errors):
    lines, i = text.splitlines(), 0
    while i < len(lines):
        line = lines[i]
        if not line.strip():
            i += 1
            continue
        indent = len(line) - len(line.lstrip())
        if scan_yaml_line_hash(line):
            add_err(errors, rel, i + 1, "no-comments", "YAML comment '#' forbidden.")
        m = YAML_SCALAR_RE.match(line)
        if not m:
            i += 1
            continue
        start, j, block = i + 1, i + 1, []
        while j < len(lines):
            bl = lines[j]
            if bl.strip() and len(bl) - len(bl.lstrip()) <= indent:
                break
            block.append(bl if bl.strip() else "")
            j += 1
        if m.group(2) == "script":
            check_brace_file(rel, "\n".join(block), False, errors, start)
        elif m.group(2) == "run":
            check_hash_comments(rel, "\n".join(block), errors, allow_shebang=False)
        i = j


def check_json(rel, text, errors):
    try:
        json.loads(text)
    except json.JSONDecodeError as exc:
        add_err(errors, rel, exc.lineno, "json", f"Invalid JSON: {exc.msg}")


def slugify_heading(raw):
    clean = re.sub(r"`([^`]*)`", r"\1", raw)
    clean = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", clean).strip().lower()
    return re.sub(r"\s+", "-", re.sub(r"[^\w\s-]", "", clean)).strip("-")


def collect_md_anchors(path):
    anchors, in_fence = set(), False
    for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
        if line.lstrip().startswith("```"):
            in_fence = not in_fence
            continue
        if not in_fence and (m := MD_HEADING_RE.match(line)):
            anchors.add(slugify_heading(m.group(1)))
    return anchors


def check_markdown_links(root, path, rel, text, errors, anchor_cache):
    in_fence = False
    for lineno, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith("```"):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        for m in MD_LINK_RE.finditer(line):
            target = m.group(1).strip().split()[0]
            if not target or target.startswith(("http://", "https://", "mailto:")):
                continue
            file_part, _, frag = target.partition("#")
            dest = (path.parent / file_part).resolve() if file_part else path.resolve()
            if file_part and not dest.exists():
                add_err(errors, rel, lineno, "broken-link", f"Missing target '{file_part}'.")
                continue
            if not (frag and dest.suffix.lower() == ".md"):
                continue
            if dest not in anchor_cache:
                anchor_cache[dest] = collect_md_anchors(dest)
            if frag.lower() not in anchor_cache[dest]:
                add_err(errors, rel, lineno, "broken-anchor", f"Missing '#{frag}' in '{dest.relative_to(root)}'.")


def check_line_patterns(rel, lineno, line, ext, errors):
    if MARKER_RE.search(line):
        add_err(errors, rel, lineno, "no-marker", "Deferred work marker forbidden.")
    for tok in SUPPRESSION_TOKENS:
        if tok in line:
            add_err(errors, rel, lineno, "no-suppression", f"Suppression '{tok}' forbidden.")
    key = "js" if ext in JS_EXTS else ext
    for name, rx in LANG_BAD_TOKENS.get(key, ()):
        if rx.search(line):
            add_err(errors, rel, lineno, name, f"Disallowed pattern ({name}).")


def check_common_text(rel, text, ext, is_md, errors):
    lines = text.splitlines()
    if text and not text.endswith("\n"):
        add_err(errors, rel, len(lines), "eof-newline", "Missing final newline.")
    if not is_md and len(lines) > MAX_FILE_LINES:
        add_err(errors, rel, 1, "file-length", f"File has {len(lines)} lines (max {MAX_FILE_LINES}).")
    for lineno, line in enumerate(lines, 1):
        if CONFLICT_RE.match(line):
            add_err(errors, rel, lineno, "conflict-marker", "Merge conflict marker.")
        if not is_md and line.endswith((" ", "\t")):
            add_err(errors, rel, lineno, "trailing-ws", "Trailing whitespace.")
        if "\t" in line and rel.name != "Makefile" and ext != ".go":
            add_err(errors, rel, lineno, "no-tabs", "Tab character forbidden.")
        if ext in LINE_LEN_EXTS and len(line) > MAX_LINE_LENGTH:
            add_err(errors, rel, lineno, "line-length", f"Length {len(line)} > {MAX_LINE_LENGTH}.")
        if not is_md:
            check_line_patterns(rel, lineno, line, ext, errors)
        for name, rx in SECRET_RES:
            if rx.search(line):
                add_err(errors, rel, lineno, "secret", f"Potential secret ({name}).")


def check_syntax_by_type(rel, path, text, ext, errors):
    dispatch = {
        ".css": check_css, ".scss": check_css, ".html": check_html,
        ".sql": check_sql, ".py": check_python, ".json": check_json,
        ".yml": check_yaml, ".yaml": check_yaml,
        ".rs": lambda r, t, e: check_brace_file(r, t, True, e),
        ".sh": lambda r, t, e: check_hash_comments(r, t, e, True),
        ".toml": lambda r, t, e: check_hash_comments(r, t, e, False, True),
    }
    if ext in JS_EXTS:
        check_brace_file(rel, text, False, errors)
    elif ext in dispatch:
        dispatch[ext](rel, text, errors)
    elif rel.name == "pre-commit":
        check_hash_comments(rel, text, errors, True)
    elif path.name == "Dockerfile" or path.name.endswith(".Dockerfile"):
        check_dockerfile(rel, text, errors)


def check_file(root, path, errors, anchor_cache):
    rel = path.resolve().relative_to(root)
    if is_skipped(rel) or not path.is_file():
        return
    if is_env_file(path.name):
        add_err(errors, rel, 1, "no-env", "Committed .env file forbidden.")
        return
    if path.stat().st_size > MAX_FILE_BYTES:
        add_err(errors, rel, 1, "file-size", f"File exceeds {MAX_FILE_BYTES} bytes.")
        return
    try:
        text = path.read_text(encoding="utf-8")
    except UnicodeDecodeError:
        return
    ext = path.suffix.lower()
    is_md = ext == ".md"
    check_common_text(rel, text, ext, is_md, errors)
    if is_md:
        check_markdown_links(root, path, rel, text, errors, anchor_cache)
    else:
        check_syntax_by_type(rel, path, text, ext, errors)


def main(argv):
    staged = "--staged" in argv
    explicit = [a for a in argv if a != "--staged"]
    root = pathlib.Path.cwd().resolve()
    files = list_target_files(root, staged, explicit)
    errors, anchor_cache = [], {}
    for path in files:
        check_file(root, path, errors, anchor_cache)
    if errors:
        sys.stderr.write("\n".join(errors) + f"\nFailed with {len(errors)} violation(s).\n")
        return 1
    sys.stdout.write(f"OK ({len(files)} file(s) checked).\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
