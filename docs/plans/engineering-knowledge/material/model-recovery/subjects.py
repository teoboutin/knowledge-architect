"""Measure design subjects in a git revision.

Usage: python3 -I subjects.py <repo> <rev>
Reads every docs/design.md or docs/design/*.md (excluding test fixtures and README.md)
via `git show`, splits level-three entries and reports structural statistics.
"""
import re
import subprocess
import sys
import statistics

repo, rev = sys.argv[1], sys.argv[2]


def git(*args):
    return subprocess.run(["git", "-C", repo, *args], capture_output=True, text=True, check=True).stdout


files = [
    f for f in git("ls-tree", "-r", "--name-only", rev).splitlines()
    if re.search(r"(^|/)docs/design(\.md|/[^/]+\.md)$", f)
    and "tests/projects" not in f
    and not f.endswith("README.md")
]

subjects = []
for f in files:
    text = git("show", f"{rev}:{f}")
    cur = None
    fence = False
    for line in text.splitlines():
        if line.startswith("```"):
            fence = not fence
        if not fence and re.match(r"^#{1,3} ", line):
            if cur:
                subjects.append(cur)
            cur = None
            if line.startswith("### "):
                cur = {"file": f, "title": line[4:], "lines": []}
            continue
        if cur is not None:
            cur["lines"].append(line)
    if cur:
        subjects.append(cur)


def stats(s):
    body = "\n".join(s["lines"])
    words = len(body.split())
    paras = [p for p in re.split(r"\n\s*\n", body) if p.strip()]
    bold_lead = sum(1 for p in paras if p.lstrip().startswith("**") and not p.lstrip().startswith("**Relies on"))
    h4 = sum(1 for l in s["lines"] if re.match(r"^#{4,6} ", l))
    relies = "**Relies on:**" in body
    title = re.sub(r"`##[a-z0-9-]+`", "", s["title"]).strip()
    return words, len(paras), bold_lead, h4, relies, len(title.split())


rows = [stats(s) for s in subjects]
n = len(rows)
print(f"rev={rev} files={len(files)} subjects={n}")
if not n:
    sys.exit()
w = [r[0] for r in rows]
print("words: median", statistics.median(w), "p90", sorted(w)[int(n * 0.9)], "max", max(w))
print(">=300 words:", sum(1 for x in w if x >= 300), " >=600:", sum(1 for x in w if x >= 600))
print("subjects with >=1 bold-led paragraph:", sum(1 for r in rows if r[2]))
print("  of those >=300 words:", sum(1 for r in rows if r[2] and r[0] >= 300))
print("subjects with level4+ headings:", sum(1 for r in rows if r[3]))
print("subjects with Relies on:", sum(1 for r in rows if r[4]))
tw = [r[5] for r in rows]
print("title words: median", statistics.median(tw), "p90", sorted(tw)[int(n * 0.9)], "max", max(tw))
print("titles >=25 words:", sum(1 for x in tw if x >= 25))
big = sorted(zip(w, [s["file"] for s in subjects], [s["title"][:90] for s in subjects]), reverse=True)[:5]
for b in big:
    print("  big:", b)
