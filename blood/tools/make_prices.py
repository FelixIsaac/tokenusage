#!/usr/bin/env python3
"""Turns the built-in price table in src/types.rs into blood/tu/prices_default.blood.

Run from the repository root: python3 blood/tools/make_prices.py
"""
import re, sys

src = open("src/types.rs").read()
start = src.index("pub fn default_table()")
body = src[start:src.index("/// Merge exact-match pricing overrides", start)]
KEYS = ["input", "output", "cache_creation", "cache_creation_1h", "cache_read", "reasoning_output"]
NAMES = ["inp", "out", "cw", "cw1", "cr", "rs"]


def block(text, at):
    """The text between the brace at or after `at` and its partner."""
    i = text.index("{", at)
    depth = 0
    for j in range(i, len(text)):
        depth += {"{": 1, "}": -1}.get(text[j], 0)
        if depth == 0:
            return text[i + 1:j], j + 1
    sys.exit("unbalanced braces")


def number(s):
    s = s.strip().replace("_", "")
    if s.startswith("Some("):
        s = s[5:-1]
    return None if s == "None" else float(s)


def flat(text):
    """Fields at the top level of a struct body, name -> source text."""
    out, depth, cur = {}, 0, ""
    for c in text + ",":
        if c in "({[":
            depth += 1
        if c in ")}]":
            depth -= 1
        if c == "," and depth == 0:
            if ":" in cur:
                k, v = cur.split(":", 1)
                out[k.strip()] = v.strip()
            cur = ""
        else:
            cur += c
    return out


def rates(f, base=None):
    vals = []
    for k in KEYS:
        v = number(f.get(k + "_per_million", "None"))
        if v is None:
            v = vals[2] if k == "cache_creation_1h" else 0.0
        vals.append(v)
    return vals


def show(v):
    return "Rates { " + ", ".join(f"{n}: {x!r}f64" for n, x in zip(NAMES, v)) + " }"


def option(f, key):
    if not f.get(key, "None").startswith("Some"):
        return ".None"
    return ".Some(" + show(rates(flat(block(f[key], 0)[0]))) + ")"


out = ["/// Built-in prices per million tokens. Made by tools/make_prices.py from src/types.rs; do not edit.",
       "namespace tu", "", "fn default_prices() -> Vec<(str, Rate)> {", "    let t: Vec<(str, Rate)> = []"]
count = 0
bodies = re.sub(r"//[^\n]*", "", body)
for m in re.finditer(r"table\s*\.prefixes\s*\.push\(\(\s*\"([^\"]+)\"\s*\.to_string\(\)\s*,\s*PricingRate", bodies):
    f = flat(block(bodies, m.end())[0])
    base = rates(f)
    tiers = []
    t = f.get("context_tiers", "vec![]")
    at = 0
    while "ContextTierRate" in t[at:]:
        inner, at = block(t, t.index("ContextTierRate", at))
        g = flat(inner)
        tiers.append(f"Tier {{ over: {int(number(g['threshold_tokens']))}u64, base: {show(rates(flat(block(g['standard'], 0)[0])))}, fast: {option(g, 'fast')}, ultra: {option(g, 'ultrafast')} }}")
    above = [number(f.get(k + "_above_per_million", "None")) for k in KEYS]
    above[3] = above[2]
    long = ".None"
    if any(x is not None for x in above):
        over = number(f.get("tier_threshold_tokens", "None"))
        merged = [b if a is None else a for a, b in zip(above, base)]
        long = f".Some(Long {{ over: {int(over if over is not None else 200000)}u64, base: {show(merged)} }})"
    out.append(f"    t.push((\"{m.group(1)}\", Rate {{ base: {show(base)}, fast: {option(f, 'fast')}, ultra: {option(f, 'ultrafast')}, tiers: [{', '.join(tiers)}], long: {long} }}))")
    count += 1
expected = len(re.findall(r"\.prefixes\s*\.push\(", bodies))
if count != expected:
    sys.exit(f"read {count} of {expected} prices")
out += ["    t", "}", ""]
open("blood/tu/prices_default.blood", "w").write("\n".join(out))
print(f"{count} prices")
